//! Shared responsive business views written ONCE and mounted inside all 4 platform-native shells.
//! Uses native OS file dialogs (`pick_paths`, `pick_save_path`), `ImageSrc::rgba` 16-bit scanner viewport,
//! interactive 4-corner fiducial dragging + 2.5x loupe, dual-ICC gamut comparison, history trends,
//! self-contained HTML/CSV export, and live LAN wireless patch server with QR pairing.

use crate::charts::{chart_canvas, qr_code_view};
use crate::icons::IconId;
use crate::shells::RuntimeHandles;
use crate::tokens::{DialogButtonOrder, PlatformKind, PlatformTokens};
use crate::widgets::{
    action_button, banner, icon_action_button, metric_tile, progress_bar, section_card, switch_row,
};
use achroma_argyll::{BinaryAvailability, InstrumentFamily, manifest_for_current_target};
use achroma_charts::cie_plot::DISPLAY_P3_PRIMARIES;
use achroma_charts::{
    CieViewMode, CropRect, SpdSample, TrcCurves, TrendPoint, build_cie_comparison_plot,
    build_cie_plot, build_delta_e_heatmap, build_history_trend_plot, build_scanner_overlay,
    build_spd_plot, build_strip_workbench_grid, build_trc_plot, render_16bit_viewport_rgba,
    render_loupe_rgba,
};
use achroma_color::{TargetKind, TargetTemplate, Xy};
use achroma_core::{Action, AppState, DisplayPreset, Localizer, Route, SettingsTab, ShellOverride};
use achroma_hal::{DisplayPipelineStatus, UsbAccessState, WaylandPatchConfig, WaylandPatchHandle};
use achroma_net::{PatchPayload, WirelessPatchServer};
use achroma_session::{ColProjBundle, PrinterColorSpace, encode_untagged_16bit_chart_tiff};
use fluent_bundle::FluentValue;
use nsh_core::element::ImageSrc;
use nsh_core::file_dialog::{FileFilter, OpenDialog, SaveDialog};
use nsh_core::prelude::*;

pub fn render_active_view(
    state: Signal<AppState>,
    handles: RuntimeHandles,
    tokens: PlatformTokens,
) -> impl IntoElement {
    let s = state.get();
    let loc = Localizer::new(s.locale);

    let body: AnyElement = match s.route {
        Route::Display => render_display_view(state, handles, &s, &loc, tokens).into_element(),
        Route::Printer => render_printer_view(state, &s, &loc, tokens).into_element(),
        Route::Scanner => render_scanner_view(state, &s, &loc, tokens).into_element(),
        Route::Spot => render_spot_view(state, &s, &loc, tokens).into_element(),
        Route::Profiles => render_profiles_view(state, &s, &loc, tokens).into_element(),
        Route::Instruments => {
            render_instruments_view(state, handles, &s, &loc, tokens).into_element()
        }
        Route::Settings => render_settings_view(state, &s, &loc, tokens).into_element(),
    };

    let notice_banner = s
        .last_notice
        .as_ref()
        .map(|msg| banner(msg.clone(), tokens));

    scroll().flex_1().bg(tokens.window_bg).child(
        view()
            .flex_col()
            .p_5()
            .gap_4()
            .children(notice_banner)
            .child(body),
    )
}

fn render_display_view(
    state: Signal<AppState>,
    handles: RuntimeHandles,
    s: &AppState,
    loc: &Localizer,
    t: PlatformTokens,
) -> impl IntoElement {
    let mut root = view().flex_col().gap_4().child(
        text(loc.text("display-title"))
            .text_size(px(20.0))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(t.text_primary),
    );

    if s.capabilities.display_pipeline == DisplayPipelineStatus::WaylandCompositorIccOnly {
        root = root.child(banner(loc.text("display-preflight-wayland"), t));
    }
    if s.oled_panel_guard {
        root = root.child(banner(loc.text("display-preflight-oled"), t));
    }

    let primary_display = s
        .capabilities
        .displays
        .first()
        .map(|d| format!("#{} {} ({})", d.index, d.model_name, d.connector))
        .unwrap_or_else(|| "Display #1".to_owned());

    let instrument_line = match &s.connected_instrument {
        Some((model, _)) => loc.text_with_args(
            "status-instrument-ready",
            &[
                ("model", FluentValue::from(model.as_str())),
                ("transport", FluentValue::from("USB")),
            ],
        ),
        None => loc.text("status-no-instrument"),
    };

    root = root.child(
        section_card(loc.text("display-section-device"), t)
            .child(
                text(primary_display)
                    .text_size(px(13.0))
                    .text_color(t.text_primary),
            )
            .child(
                text(instrument_line)
                    .text_size(px(13.0))
                    .text_color(t.text_secondary),
            )
            .child(switch_row(
                if s.oled_panel_guard {
                    loc.text("display-oled-on")
                } else {
                    loc.text("display-oled-off")
                },
                loc.text("display-preflight-oled"),
                s.oled_panel_guard,
                t,
                move |_| state.update(|st| st.reduce(Action::ToggleOledGuard)),
            ))
            .child(
                view()
                    .flex_row()
                    .flex_wrap()
                    .gap_2()
                    .child(action_button(
                        if s.cie_use_uv_1976 {
                            "CIE 1976 u'v'"
                        } else {
                            "CIE 1931 xy"
                        },
                        false,
                        t,
                        move || state.update(|st| st.reduce(Action::ToggleCieMode)),
                    ))
                    .child(icon_action_button(
                        IconId::Terminal,
                        loc.text("display-action-terminal"),
                        s.show_terminal_drawer,
                        t,
                        move || state.update(|st| st.reduce(Action::ToggleTerminalDrawer)),
                    )),
            ),
    );

    let preset_row = view()
        .flex_row()
        .flex_wrap()
        .gap_2()
        .child(action_button(
            loc.text("display-preset-srgb"),
            s.preset == DisplayPreset::SrgbD65,
            t,
            move || {
                state.update(|st| st.reduce(Action::ApplyDisplayPreset(DisplayPreset::SrgbD65)))
            },
        ))
        .child(action_button(
            loc.text("display-preset-p3"),
            s.preset == DisplayPreset::DisplayP3,
            t,
            move || {
                state.update(|st| st.reduce(Action::ApplyDisplayPreset(DisplayPreset::DisplayP3)))
            },
        ))
        .child(action_button(
            loc.text("display-preset-softproof"),
            s.preset == DisplayPreset::PrintSoftProofD50,
            t,
            move || {
                state.update(|st| {
                    st.reduce(Action::ApplyDisplayPreset(DisplayPreset::PrintSoftProofD50))
                })
            },
        ))
        .child(action_button(
            loc.text("display-preset-native"),
            s.preset == DisplayPreset::NativeProfileOnly,
            t,
            move || {
                state.update(|st| {
                    st.reduce(Action::ApplyDisplayPreset(DisplayPreset::NativeProfileOnly))
                })
            },
        ));

    let cli_line = s.display_args.preview_command_line();
    root = root.child(
        section_card(loc.text("display-section-target"), t)
            .child(preset_row)
            .child(
                view()
                    .p_3()
                    .rounded(px(t.control_radius))
                    .bg(t.control_bg)
                    .border_1()
                    .border_color(t.border)
                    .child(
                        text(format!("{}: {}", loc.text("display-section-cli"), cli_line))
                            .text_size(px(12.0))
                            .tabular_nums()
                            .text_color(t.text_secondary),
                    ),
            ),
    );

    // Native Wayland color-management-v1 & 10-bit/8-bit SHM identity patch controls
    let wl = &s.capabilities.wayland;
    if wl.active || t.platform == PlatformKind::LinuxLibadwaita {
        let wl_status = if wl.active && wl.has_color_management_v1 {
            let depth = if wl.supports_10bit_shm {
                "10-bit XRGB2101010"
            } else {
                "8-bit XRGB8888"
            };
            loc.text_with_args(
                "wayland-status-cm",
                &[
                    (
                        "compositor",
                        FluentValue::from(wl.compositor_label.as_str()),
                    ),
                    ("ver", FluentValue::from(wl.color_management_version as i64)),
                    ("depth", FluentValue::from(depth)),
                ],
            )
        } else if wl.active {
            loc.text_with_args(
                "wayland-status-basic",
                &[(
                    "compositor",
                    FluentValue::from(wl.compositor_label.as_str()),
                )],
            )
        } else {
            loc.text("wayland-status-inactive")
        };

        let wl_output_line = wl.outputs.first().map(|o| {
            let lum = match (
                o.min_luminance_nits,
                o.max_luminance_nits,
                o.reference_luminance_nits,
            ) {
                (Some(mn), Some(mx), Some(rf)) => {
                    format!(" · {mn:.3}–{mx:.0} cd/m² (Ref {rf:.0})")
                }
                _ => String::new(),
            };
            let tf = o
                .transfer_function
                .as_deref()
                .map(|v| format!(" · TF {v}"))
                .unwrap_or_default();
            let icc = if o.has_icc_file {
                format!(" · ICC {} B", o.icc_size_bytes.unwrap_or(0))
            } else {
                String::new()
            };
            format!(
                "{} ({}x{} @{}x){tf}{lum}{icc}",
                o.connector, o.width, o.height, o.scale
            )
        });

        let wl_patch_handle = handles.wayland_patch;
        let push_wl_patch = move |r: f32, g: f32, b: f32| {
            let st_snap = state.get();
            let scale = if st_snap.oled_panel_guard { 0.10 } else { 0.35 };
            wl_patch_handle.with(|slot| {
                if let Some(win) = slot.as_ref() {
                    win.set_patch(r, g, b, scale, 0.0);
                }
            });
            state.update(|st| st.reduce(Action::SetWaylandPatchColor { r, g, b }));
        };
        let push_wl_white = push_wl_patch;
        let push_wl_gray = push_wl_patch;
        let push_wl_red = push_wl_patch;
        let wp_ui = &s.wayland_patch;

        let mut wl_card = section_card(loc.text("wayland-section-title"), t)
            .child(
                text(wl_status)
                    .text_size(px(12.0))
                    .tabular_nums()
                    .text_color(t.text_primary),
            )
            .children(wl_output_line.map(|line| {
                text(line)
                    .text_size(px(11.0))
                    .tabular_nums()
                    .text_color(t.text_secondary)
            }))
            .child(switch_row(
                loc.text("wayland-dweb-title"),
                loc.text("wayland-dweb-sub"),
                s.display_args.web_port.is_some(),
                t,
                move |_| state.update(|st| st.reduce(Action::ToggleWaylandWebBridge)),
            ));

        if !wp_ui.status_detail.is_empty() {
            wl_card = wl_card.child(
                text(wp_ui.status_detail.clone())
                    .text_size(px(11.0))
                    .tabular_nums()
                    .text_color(t.text_secondary),
            );
        }

        wl_card = wl_card.child(
            view()
                .flex_row()
                .flex_wrap()
                .gap_2()
                .child(icon_action_button(
                    IconId::Display,
                    if wp_ui.open {
                        loc.text("wayland-patch-close")
                    } else {
                        loc.text("wayland-patch-open")
                    },
                    !wp_ui.open,
                    t,
                    move || {
                        let cur = state.get();
                        if cur.wayland_patch.open {
                            wl_patch_handle.with(|slot| {
                                if let Some(mut win) = slot.take() {
                                    win.close();
                                }
                            });
                            state.update(|st| {
                                st.reduce(Action::SetWaylandPatchState {
                                    open: false,
                                    ten_bit_active: false,
                                    cm_identity_active: false,
                                    status_detail: String::new(),
                                });
                            });
                        } else {
                            let cfg = WaylandPatchConfig {
                                target_connector: cur
                                    .capabilities
                                    .displays
                                    .first()
                                    .map(|d| d.connector.clone()),
                                fullscreen: cur.wayland_patch.fullscreen,
                                window_scale: if cur.oled_panel_guard { 0.10 } else { 0.35 },
                                initial_r: cur.wayland_patch.r,
                                initial_g: cur.wayland_patch.g,
                                initial_b: cur.wayland_patch.b,
                                ..Default::default()
                            };
                            match WaylandPatchHandle::spawn(cfg) {
                                Ok(win) => {
                                    let st_info = win.status();
                                    wl_patch_handle.with(|slot| *slot = Some(win));
                                    state.update(|st| {
                                        st.reduce(Action::SetWaylandPatchState {
                                            open: true,
                                            ten_bit_active: st_info.ten_bit_active,
                                            cm_identity_active: st_info.cm_identity_active,
                                            status_detail: st_info.summary,
                                        });
                                    });
                                }
                                Err(err) => {
                                    state.update(|st| {
                                        st.reduce(Action::SetNotice(Some(err)));
                                    });
                                }
                            }
                        }
                    },
                ))
                .child(action_button(
                    if wp_ui.fullscreen {
                        loc.text("wayland-patch-fullscreen")
                    } else {
                        loc.text("wayland-patch-windowed")
                    },
                    wp_ui.fullscreen,
                    t,
                    move || state.update(|st| st.reduce(Action::ToggleWaylandPatchFullscreen)),
                ))
                .children(wp_ui.open.then(|| {
                    view()
                        .flex_row()
                        .flex_wrap()
                        .gap_2()
                        .child(action_button(
                            loc.text("wireless-patch-white"),
                            false,
                            t,
                            move || push_wl_white(1.0, 1.0, 1.0),
                        ))
                        .child(action_button(
                            loc.text("wireless-patch-gray"),
                            false,
                            t,
                            move || push_wl_gray(0.5, 0.5, 0.5),
                        ))
                        .child(action_button(
                            loc.text("wireless-patch-red"),
                            false,
                            t,
                            move || push_wl_red(1.0, 0.0, 0.0),
                        ))
                })),
        );

        root = root.child(wl_card);
    }

    let cie_mode = if s.cie_use_uv_1976 {
        CieViewMode::Cie1976Uv
    } else {
        CieViewMode::Cie1931Xy
    };
    let cie = build_cie_plot(
        280.0,
        210.0,
        cie_mode,
        Some(DISPLAY_P3_PRIMARIES),
        Some(Xy {
            x: 0.3127,
            y: 0.3290,
        }),
    );
    let trc = build_trc_plot(280.0, 210.0, &TrcCurves::identity(32));
    let gm = s.gamut_metrics;

    root = root.child(
        view()
            .flex_row()
            .flex_wrap()
            .gap_3()
            .child(
                section_card(
                    if s.cie_use_uv_1976 {
                        "CIE 1976 u'v' (sRGB / P3)"
                    } else {
                        "CIE 1931 xy (sRGB / P3)"
                    },
                    t,
                )
                .child(chart_canvas(cie))
                .child(
                    text(format!(
                        "{:.1}% sRGB  ·  {:.1}% P3  ·  {:.1}% Adobe RGB",
                        gm.srgb_coverage_pct, gm.p3_coverage_pct, gm.adobe_rgb_coverage_pct
                    ))
                    .text_size(px(12.0))
                    .tabular_nums()
                    .text_color(t.text_secondary),
                ),
            )
            .child(section_card("1D VCGT / TRC", t).child(chart_canvas(trc))),
    );

    // Verification report + HTML / CSV export
    let v = &s.verification;
    let heatmap = build_delta_e_heatmap(360.0, 110.0, &v.patches, 6);
    let status_text = if v.passed {
        loc.text("verify-pass")
    } else {
        loc.text("verify-fail")
    };
    let verify_line = loc.text_with_args(
        "display-verify-line",
        &[
            ("mean", FluentValue::from(format!("{:.2}", v.mean_de))),
            ("p95", FluentValue::from(format!("{:.2}", v.p95_de))),
            ("max", FluentValue::from(format!("{:.2}", v.max_de))),
            ("patch", FluentValue::from(v.worst_patch_id.as_str())),
            ("status", FluentValue::from(status_text.as_str())),
        ],
    );

    root = root.child(
        section_card(loc.text("display-section-verify"), t)
            .child(
                text(verify_line)
                    .text_size(px(13.0))
                    .tabular_nums()
                    .text_color(t.text_primary),
            )
            .child(chart_canvas(heatmap))
            .child(
                view()
                    .flex_row()
                    .flex_wrap()
                    .gap_2()
                    .child(action_button(
                        loc.text("display-action-record-history"),
                        false,
                        t,
                        move || state.update(|st| st.reduce(Action::RecordCalibrationSnapshot)),
                    ))
                    .child(icon_action_button(
                        IconId::Save,
                        loc.text("display-action-export-html"),
                        false,
                        t,
                        move || {
                            let html = state.get().build_html_verification_report();
                            spawn(async move {
                                let dialog = SaveDialog::new()
                                    .file_name("achroma-verification-report.html")
                                    .filter(FileFilter::new("HTML Report", ["html"]));
                                if let Ok(Some(path)) = pick_save_path(dialog).await {
                                    let msg = match std::fs::write(&path, html) {
                                        Ok(()) => {
                                            format!("Exported HTML report: {}", path.display())
                                        }
                                        Err(e) => format!("Export failed: {e}"),
                                    };
                                    state.update(|st| st.reduce(Action::SetNotice(Some(msg))));
                                }
                            });
                        },
                    ))
                    .child(action_button(
                        loc.text("display-action-export-csv"),
                        false,
                        t,
                        move || {
                            let csv = state.get().history_ledger.to_csv();
                            spawn(async move {
                                let dialog = SaveDialog::new()
                                    .file_name("achroma-history.csv")
                                    .filter(FileFilter::new("CSV Table", ["csv"]));
                                if let Ok(Some(path)) = pick_save_path(dialog).await {
                                    let msg = match std::fs::write(&path, csv) {
                                        Ok(()) => {
                                            format!("Exported history CSV: {}", path.display())
                                        }
                                        Err(e) => format!("Export failed: {e}"),
                                    };
                                    state.update(|st| st.reduce(Action::SetNotice(Some(msg))));
                                }
                            });
                        },
                    )),
            ),
    );

    // Calibration history & drift trend plot
    let d_key = s.primary_display_key();
    let hist_entries = s.history_ledger.entries_for_display(&d_key);
    let trend_pts: Vec<TrendPoint> = hist_entries
        .iter()
        .map(|e| TrendPoint {
            mean_de2000: e.mean_de2000 as f32,
            max_de2000: e.max_de2000 as f32,
            cct_kelvin: e.white_point_cct_k as f32,
        })
        .collect();
    let hist_line = if let Some(last) = hist_entries.last() {
        loc.text_with_args(
            "display-history-summary",
            &[
                ("count", FluentValue::from(hist_entries.len() as i64)),
                (
                    "cct",
                    FluentValue::from(format!("{:.0}", last.white_point_cct_k)),
                ),
                (
                    "mean",
                    FluentValue::from(format!("{:.2}", last.mean_de2000)),
                ),
            ],
        )
    } else {
        loc.text("display-history-empty")
    };
    let trend_chart = build_history_trend_plot(360.0, 110.0, &trend_pts);
    root = root.child(
        section_card(loc.text("display-section-history"), t)
            .child(
                text(hist_line)
                    .text_size(px(12.0))
                    .tabular_nums()
                    .text_color(t.text_secondary),
            )
            .child(chart_canvas(trend_chart)),
    );

    if s.show_terminal_drawer {
        let log_text = s.raw_pty_log.join("\n");
        root = root.child(
            section_card(loc.text("display-section-terminal"), t)
                .child(
                    view()
                        .p_3()
                        .rounded(px(t.control_radius))
                        .bg(t.control_bg)
                        .border_1()
                        .border_color(t.border)
                        .child(
                            text(log_text)
                                .text_size(px(11.0))
                                .tabular_nums()
                                .text_color(t.text_secondary),
                        ),
                )
                .child(
                    view()
                        .flex_row()
                        .flex_wrap()
                        .gap_2()
                        .child(action_button(
                            loc.text("pty-key-space"),
                            false,
                            t,
                            move || {
                                state.update(|st| {
                                    st.reduce(Action::SendRawTerminalKey("SPACE".into()))
                                });
                            },
                        ))
                        .child(action_button(
                            loc.text("pty-key-continue"),
                            false,
                            t,
                            move || {
                                state
                                    .update(|st| st.reduce(Action::SendRawTerminalKey("7".into())));
                            },
                        ))
                        .child(action_button(
                            loc.text("pty-key-esc"),
                            false,
                            t,
                            move || {
                                state.update(|st| {
                                    st.reduce(Action::SendRawTerminalKey("ESC".into()))
                                });
                            },
                        ))
                        .child(action_button(
                            loc.text("pty-replay-i1d"),
                            false,
                            t,
                            move || {
                                state.update(|st| {
                                    st.reduce(Action::ReplayMockInstrument(
                                        InstrumentFamily::I1Display,
                                    ))
                                });
                            },
                        )),
                ),
        );
    }

    let hud_btn = icon_action_button(
        IconId::Hud,
        loc.text("display-action-hud"),
        false,
        t,
        move || {
            state.update(|st| st.reduce(Action::SetTuningHudOpen(true)));
        },
    );
    let start_btn = action_button(loc.text("display-action-start"), true, t, move || {
        state.update(|st| st.reduce(Action::SetTuningHudOpen(true)));
    });

    let actions = match t.dialog_order {
        DialogButtonOrder::ConfirmLeft => view().flex_row().gap_2().child(start_btn).child(hud_btn),
        DialogButtonOrder::CancelLeft => view().flex_row().gap_2().child(hud_btn).child(start_btn),
    };

    root.child(actions)
}

fn render_printer_view(
    state: Signal<AppState>,
    s: &AppState,
    loc: &Localizer,
    t: PlatformTokens,
) -> impl IntoElement {
    let p = &s.printer;
    let mut root = view()
        .flex_col()
        .gap_4()
        .child(
            text(loc.text("printer-title"))
                .text_size(px(20.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(t.text_primary),
        )
        .child(banner(loc.text("printer-resume-note"), t));

    if let Some(fail_idx) = p.failed_row {
        let msg = loc.text_with_args(
            "printer-strip-error",
            &[
                ("row", FluentValue::from(p.active_row_label())),
                ("index", FluentValue::from(i64::from(fail_idx + 1))),
                (
                    "total",
                    FluentValue::from(i64::from(p.layout.rows_per_page)),
                ),
            ],
        );
        root = root.child(banner(msg, t));
    }

    let cs_row = view()
        .flex_row()
        .flex_wrap()
        .gap_2()
        .child(action_button(
            "RGB",
            p.color_space == PrinterColorSpace::Rgb,
            t,
            move || {
                state.update(|st| st.reduce(Action::SetPrinterColorSpace(PrinterColorSpace::Rgb)))
            },
        ))
        .child(action_button(
            "CMYK",
            p.color_space == PrinterColorSpace::Cmyk,
            t,
            move || {
                state.update(|st| st.reduce(Action::SetPrinterColorSpace(PrinterColorSpace::Cmyk)))
            },
        ))
        .child(action_button("288", p.total_patches == 288, t, move || {
            state.update(|st| st.reduce(Action::SetPrinterPatchCount(288)))
        }))
        .child(action_button("480", p.total_patches == 480, t, move || {
            state.update(|st| st.reduce(Action::SetPrinterPatchCount(480)))
        }))
        .child(action_button("960", p.total_patches == 960, t, move || {
            state.update(|st| st.reduce(Action::SetPrinterPatchCount(960)))
        }));

    let sheet_summary = loc.text_with_args(
        "printer-sheet-summary",
        &[
            ("name", FluentValue::from(p.project_name.as_str())),
            ("pages", FluentValue::from(i64::from(p.layout.pages))),
            ("paper", FluentValue::from(p.paper_size.as_str())),
            ("rows", FluentValue::from(i64::from(p.layout.rows_per_page))),
            ("cols", FluentValue::from(i64::from(p.layout.cols_per_row))),
            (
                "channel",
                FluentValue::from(s.capabilities.unmanaged_print_channel.as_str()),
            ),
        ],
    );

    let cols = p.layout.cols_per_row;
    let rows = p.layout.rows_per_page;
    let project_file_name = format!("{}.colproj", p.project_name);
    let chart_file_name = format!("{}_untagged_16bit.tif", p.project_name);

    root = root.child(
        section_card(loc.text("printer-section-chart"), t)
            .child(cs_row)
            .child(
                text(sheet_summary)
                    .text_size(px(12.0))
                    .tabular_nums()
                    .text_color(t.text_secondary),
            )
            .child(
                text(format!("{} && {}", p.targen_cli(), p.printtarg_cli()))
                    .text_size(px(11.0))
                    .tabular_nums()
                    .text_color(t.text_secondary),
            )
            .child(
                view()
                    .flex_row()
                    .flex_wrap()
                    .gap_2()
                    .child(icon_action_button(
                        IconId::Save,
                        loc.text("printer-action-export-tiff"),
                        false,
                        t,
                        move || {
                            let fname = chart_file_name.clone();
                            spawn(async move {
                                let dialog = SaveDialog::new()
                                    .file_name(fname)
                                    .filter(FileFilter::new("16-bit TIFF", ["tif", "tiff"]));
                                if let Ok(Some(path)) = pick_save_path(dialog).await {
                                    let res = encode_untagged_16bit_chart_tiff(cols, rows, 16)
                                        .map_err(|e| e.to_string())
                                        .and_then(|bytes| {
                                            std::fs::write(&path, bytes).map_err(|e| e.to_string())
                                        });
                                    let msg = match res {
                                        Ok(()) => format!(
                                            "Exported untagged 16-bit TIFF: {}",
                                            path.display()
                                        ),
                                        Err(e) => format!("Export failed: {e}"),
                                    };
                                    state.update(|st| st.reduce(Action::SetNotice(Some(msg))));
                                }
                            });
                        },
                    ))
                    .child(icon_action_button(
                        IconId::Save,
                        loc.text("printer-action-save-proj"),
                        false,
                        t,
                        move || {
                            let bundle = state.get().printer.to_bundle();
                            let fname = project_file_name.clone();
                            spawn(async move {
                                let dialog = SaveDialog::new()
                                    .file_name(fname)
                                    .filter(FileFilter::new("Achroma Project", ["colproj"]));
                                if let Ok(Some(path)) = pick_save_path(dialog).await {
                                    let msg = match bundle.save_zip(&path) {
                                        Ok(()) => format!("Saved .colproj: {}", path.display()),
                                        Err(e) => format!("Save failed: {e}"),
                                    };
                                    state.update(|st| st.reduce(Action::SetNotice(Some(msg))));
                                }
                            });
                        },
                    ))
                    .child(icon_action_button(
                        IconId::Folder,
                        loc.text("printer-action-open-proj"),
                        false,
                        t,
                        move || {
                            spawn(async move {
                                let dialog = OpenDialog::files()
                                    .filter(FileFilter::new("Achroma Project", ["colproj"]));
                                if let Ok(Some(paths)) = pick_paths(dialog).await
                                    && let Some(path) = paths.first()
                                {
                                    match ColProjBundle::load_zip(path) {
                                        Ok(bundle) => {
                                            state.update(|st| {
                                                st.reduce(Action::PrinterLoadBundle(Box::new(
                                                    bundle,
                                                )));
                                                st.reduce(Action::SetNotice(Some(format!(
                                                    "Loaded .colproj: {}",
                                                    path.display()
                                                ))));
                                            });
                                        }
                                        Err(e) => {
                                            state.update(|st| {
                                                st.reduce(Action::SetNotice(Some(format!(
                                                    "Load .colproj failed: {e}"
                                                ))));
                                            });
                                        }
                                    }
                                }
                            });
                        },
                    )),
            ),
    );

    let grid = build_strip_workbench_grid(
        420.0,
        200.0,
        p.layout.rows_per_page.min(12),
        p.layout.cols_per_row.min(18),
        p.completed_rows,
        p.completed_rows,
        p.failed_row,
    );
    let progress_ratio = if p.layout.rows_per_page == 0 {
        0.0
    } else {
        p.completed_rows as f32 / p.layout.rows_per_page as f32
    };

    let row_status = loc.text_with_args(
        "printer-row-status",
        &[
            ("row", FluentValue::from(p.active_row_label())),
            ("done", FluentValue::from(i64::from(p.completed_rows))),
            (
                "total",
                FluentValue::from(i64::from(p.layout.rows_per_page)),
            ),
            ("cli", FluentValue::from(p.chartread_cli())),
        ],
    );

    root.child(
        section_card(loc.text("printer-section-workbench"), t)
            .child(
                text(row_status)
                    .text_size(px(13.0))
                    .tabular_nums()
                    .text_color(t.text_primary),
            )
            .child(progress_bar(progress_ratio, t))
            .child(chart_canvas(grid))
            .child(
                view()
                    .flex_row()
                    .flex_wrap()
                    .gap_2()
                    .child(action_button(
                        loc.text("printer-action-scan-ok"),
                        true,
                        t,
                        move || {
                            haptic(Haptic::Notification(HapticNotification::Success));
                            state.update(|st| st.reduce(Action::PrinterSimulateStripPass));
                        },
                    ))
                    .child(action_button(
                        loc.text("printer-action-scan-err"),
                        false,
                        t,
                        move || {
                            haptic(Haptic::Notification(HapticNotification::Error));
                            state.update(|st| st.reduce(Action::PrinterSimulateStripSpeedError));
                        },
                    ))
                    .child(action_button(
                        loc.text("printer-action-white-tile"),
                        false,
                        t,
                        move || state.update(|st| st.reduce(Action::PrinterCalibrateWhiteTile)),
                    )),
            ),
    )
}

fn render_scanner_view(
    state: Signal<AppState>,
    s: &AppState,
    loc: &Localizer,
    t: PlatformTokens,
) -> impl IntoElement {
    const CANVAS_W: f32 = 440.0;
    const CANVAS_H: f32 = 280.0;

    let sc = &s.scanner;
    let tmpl = TargetTemplate::build(sc.target_kind, sc.inner_shrink);
    let quad = sc.corners_in_viewport(CANVAS_W, CANVAS_H);
    let overlay = build_scanner_overlay(
        CANVAS_W,
        CANVAS_H,
        quad,
        &tmpl,
        &sc.flagged_patches,
        sc.active_corner,
    );

    // Offscreen 16-bit viewport crop directly fed into NSH native ImageSrc::rgba (zero PNG round-trip)
    let (u0, v0, su, sv) = sc.viewport_norm_rect();
    let img = &sc.image;
    let use_mip = sc.zoom <= 1.25 && img.mip_width < img.width;
    let (src_buf, sw, sh) = if use_mip {
        (&img.mip_rgb16, img.mip_width, img.mip_height)
    } else {
        (&img.rgb16, img.width, img.height)
    };
    let crop = CropRect {
        x: ((u0 * sw as f32) as u32).min(sw.saturating_sub(1)),
        y: ((v0 * sh as f32) as u32).min(sh.saturating_sub(1)),
        width: ((su * sw as f32).round() as u32).clamp(1, sw),
        height: ((sv * sh as f32).round() as u32).clamp(1, sh),
    };
    let tile =
        render_16bit_viewport_rgba(src_buf, (sw, sh), crop, (CANVAS_W as u32, CANVAS_H as u32));
    let bg_img_src = ImageSrc::rgba(tile.width, tile.height, tile.rgba8);

    // Live 2.5x magnifier loupe whenever a corner handle is selected or dragged
    let loupe_widget = sc.active_corner.map(|idx| {
        let (cu, cv) = sc.corners_norm[idx];
        let cx = ((cu * img.width as f32).round() as u32).min(img.width.saturating_sub(1));
        let cy = ((cv * img.height as f32).round() as u32).min(img.height.saturating_sub(1));
        let loupe = render_loupe_rgba(&img.rgb16, img.width, img.height, cx, cy, 112);
        let corner_name = ["TL", "TR", "BR", "BL"][idx];
        let label = loc.text_with_args(
            "scanner-loupe-label",
            &[
                ("corner", FluentValue::from(corner_name)),
                ("x", FluentValue::from(i64::from(cx))),
                ("y", FluentValue::from(i64::from(cy))),
            ],
        );
        view()
            .flex_col()
            .gap_1()
            .p_2()
            .rounded(px(8.0))
            .bg(t.card_bg)
            .border_1()
            .border_color(t.border)
            .child(
                view()
                    .relative()
                    .w(px(112.0))
                    .h(px(112.0))
                    .rounded(px(56.0))
                    .overflow_hidden()
                    .border_1()
                    .border_color(t.accent)
                    .child(
                        image(ImageSrc::rgba(loupe.width, loupe.height, loupe.rgba8))
                            .w(px(112.0))
                            .h(px(112.0)),
                    )
                    // Crosshair center lines
                    .child(
                        view()
                            .absolute()
                            .top(px(55.5))
                            .left(px(0.0))
                            .w(px(112.0))
                            .h(px(1.0))
                            .bg(rgba(0xFFFFFFAA)),
                    )
                    .child(
                        view()
                            .absolute()
                            .top(px(0.0))
                            .left(px(55.5))
                            .w(px(1.0))
                            .h(px(112.0))
                            .bg(rgba(0xFFFFFFAA)),
                    ),
            )
            .child(
                text(label)
                    .text_size(px(11.0))
                    .tabular_nums()
                    .text_color(t.text_secondary),
            )
    });

    // Interactive stacked canvas: 16-bit RGBA image below, transparent draggable `.cht` overlay above
    let interactive_stage = view()
        .relative()
        .w(px(CANVAS_W))
        .h(px(CANVAS_H))
        .rounded(px(6.0))
        .overflow_hidden()
        .border_1()
        .border_color(t.border)
        .on_press_down(move |ev: &PressEvent| {
            let px_x = ev.position.x.0;
            let px_y = ev.position.y.0;
            state.update(|st| {
                let q = st.scanner.corners_in_viewport(CANVAS_W, CANVAS_H);
                let handles = [q.top_left, q.top_right, q.bottom_right, q.bottom_left];
                let mut best_idx = 0;
                let mut best_dist = f32::MAX;
                for (i, (hx, hy)) in handles.into_iter().enumerate() {
                    let d = (hx - px_x).hypot(hy - px_y);
                    if d < best_dist {
                        best_dist = d;
                        best_idx = i;
                    }
                }
                let (u, v) = st.scanner.viewport_to_norm(px_x, px_y, CANVAS_W, CANVAS_H);
                st.reduce(Action::ScannerMoveCorner {
                    index: best_idx,
                    u,
                    v,
                    dragging: true,
                });
            });
        })
        .on_mouse_move(move |ev: &MouseEvent| {
            if ev.pressed_button.is_none() {
                return;
            }
            let px_x = ev.position.x.0;
            let px_y = ev.position.y.0;
            state.update(|st| {
                if st.scanner.dragging_corner
                    && let Some(idx) = st.scanner.active_corner
                {
                    let (u, v) = st.scanner.viewport_to_norm(px_x, px_y, CANVAS_W, CANVAS_H);
                    st.reduce(Action::ScannerMoveCorner {
                        index: idx,
                        u,
                        v,
                        dragging: true,
                    });
                }
            });
        })
        .on_mouse_up(move |_: &MouseEvent| {
            state.update(|st| st.reduce(Action::ScannerEndDrag));
        })
        .on_wheel(move |ev: &WheelEvent| {
            let dy = match ev.delta {
                WheelDelta::Points(pt) => pt.y.0,
                WheelDelta::Lines(pt) => pt.y,
            };
            let factor = if dy < 0.0 { 1.15 } else { 0.87 };
            state.update(|st| st.reduce(Action::ScannerZoomBy(factor)));
        })
        .child(image(bg_img_src).w(px(CANVAS_W)).h(px(CANVAS_H)))
        .child(
            view()
                .absolute()
                .top(px(0.0))
                .left(px(0.0))
                .w(px(CANVAS_W))
                .h(px(CANVAS_H))
                .child(chart_canvas(overlay)),
        );

    let target_row = view()
        .flex_row()
        .flex_wrap()
        .gap_2()
        .child(icon_action_button(
            IconId::Folder,
            loc.text("scanner-action-import-tiff"),
            true,
            t,
            move || {
                spawn(async move {
                    let dialog = OpenDialog::files()
                        .filter(FileFilter::new("16-bit TIFF Scan", ["tif", "tiff"]));
                    if let Ok(Some(paths)) = pick_paths(dialog).await
                        && let Some(path) = paths.first()
                    {
                        let label = path
                            .file_name()
                            .map(|n| n.to_string_lossy().into_owned())
                            .unwrap_or_else(|| path.display().to_string());
                        match std::fs::read(path) {
                            Ok(bytes) => {
                                state.update(|st| {
                                    st.reduce(Action::ScannerLoadTiffBytes { label, bytes });
                                });
                            }
                            Err(e) => {
                                state.update(|st| {
                                    st.reduce(Action::SetNotice(Some(format!(
                                        "Failed to read TIFF: {e}"
                                    ))));
                                });
                            }
                        }
                    }
                });
            },
        ))
        .child(action_button(
            "IT8.7/2",
            sc.target_kind == TargetKind::It872Reflective,
            t,
            move || {
                state.update(|st| st.reduce(Action::SetScannerTarget(TargetKind::It872Reflective)))
            },
        ))
        .child(action_button(
            "IT8.7/1",
            sc.target_kind == TargetKind::It871Transmissive,
            t,
            move || {
                state
                    .update(|st| st.reduce(Action::SetScannerTarget(TargetKind::It871Transmissive)))
            },
        ))
        .child(action_button(
            "ColorChecker 24",
            sc.target_kind == TargetKind::ColorChecker24,
            t,
            move || {
                state.update(|st| st.reduce(Action::SetScannerTarget(TargetKind::ColorChecker24)))
            },
        ))
        .child(action_button(
            loc.text("scanner-zoom-in"),
            false,
            t,
            move || {
                state.update(|st| st.reduce(Action::ScannerZoomBy(1.25)));
            },
        ))
        .child(action_button(
            loc.text("scanner-zoom-out"),
            false,
            t,
            move || {
                state.update(|st| st.reduce(Action::ScannerZoomBy(0.8)));
            },
        ))
        .child(action_button(
            loc.text("scanner-margin-down"),
            false,
            t,
            move || {
                state.update(|st| st.reduce(Action::AdjustScannerShrink(-0.05)));
            },
        ))
        .child(action_button(
            loc.text("scanner-margin-up"),
            false,
            t,
            move || {
                state.update(|st| st.reduce(Action::AdjustScannerShrink(0.05)));
            },
        ))
        .child(action_button(
            loc.text("scanner-action-reset-view"),
            false,
            t,
            move || state.update(|st| st.reduce(Action::ScannerResetView)),
        ));

    let audit_banner = if img.audit.clipped_highlight_pixels > 0 {
        Some(banner(
            loc.text_with_args(
                "scanner-clip-warning",
                &[(
                    "count",
                    FluentValue::from(img.audit.clipped_highlight_pixels as i64),
                )],
            ),
            t,
        ))
    } else {
        None
    };

    let target_summary = loc.text_with_args(
        "scanner-target-summary",
        &[
            ("label", FluentValue::from(sc.target_kind.label())),
            ("cht", FluentValue::from(sc.target_kind.cht_filename())),
            (
                "shrink",
                FluentValue::from((sc.inner_shrink * 100.0).round() as i64),
            ),
            ("zoom", FluentValue::from((sc.zoom * 100.0).round() as i64)),
            ("file", FluentValue::from(img.label.as_str())),
            ("w", FluentValue::from(i64::from(img.width))),
            ("h", FluentValue::from(i64::from(img.height))),
            (
                "bits",
                FluentValue::from(i64::from(img.audit.bits_per_sample)),
            ),
        ],
    );
    let outliers_line = loc.text_with_args(
        "scanner-outliers-line",
        &[(
            "list",
            FluentValue::from(if sc.flagged_patches.is_empty() {
                "0".to_owned()
            } else {
                sc.flagged_patches.join(", ")
            }),
        )],
    );

    let corner_select_row = view()
        .flex_row()
        .flex_wrap()
        .gap_2()
        .child(action_button(
            "TL",
            sc.active_corner == Some(0),
            t,
            move || {
                state.update(|st| st.reduce(Action::ScannerSelectCorner(Some(0))));
            },
        ))
        .child(action_button(
            "TR",
            sc.active_corner == Some(1),
            t,
            move || {
                state.update(|st| st.reduce(Action::ScannerSelectCorner(Some(1))));
            },
        ))
        .child(action_button(
            "BR",
            sc.active_corner == Some(2),
            t,
            move || {
                state.update(|st| st.reduce(Action::ScannerSelectCorner(Some(2))));
            },
        ))
        .child(action_button(
            "BL",
            sc.active_corner == Some(3),
            t,
            move || {
                state.update(|st| st.reduce(Action::ScannerSelectCorner(Some(3))));
            },
        ));

    view()
        .flex_col()
        .gap_4()
        .child(
            text(loc.text("scanner-title"))
                .text_size(px(20.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(t.text_primary),
        )
        .children(audit_banner)
        .child(
            section_card(loc.text("scanner-section-target"), t)
                .child(target_row)
                .child(
                    text(target_summary)
                        .text_size(px(12.0))
                        .tabular_nums()
                        .text_color(t.text_secondary),
                ),
        )
        .child(
            section_card(loc.text("scanner-section-canvas"), t)
                .child(
                    view()
                        .flex_row()
                        .flex_wrap()
                        .items_start()
                        .gap_4()
                        .child(interactive_stage)
                        .children(loupe_widget),
                )
                .child(corner_select_row)
                .child(
                    text(outliers_line)
                        .text_size(px(12.0))
                        .text_color(t.text_secondary),
                ),
        )
}

fn render_spot_view(
    state: Signal<AppState>,
    s: &AppState,
    loc: &Localizer,
    t: PlatformTokens,
) -> impl IntoElement {
    let samples = [
        SpdSample {
            wavelength_nm: 380.0,
            relative_power: 0.04,
        },
        SpdSample {
            wavelength_nm: 450.0,
            relative_power: 0.96,
        },
        SpdSample {
            wavelength_nm: 525.0,
            relative_power: 0.58,
        },
        SpdSample {
            wavelength_nm: 615.0,
            relative_power: 0.84,
        },
        SpdSample {
            wavelength_nm: 632.0,
            relative_power: 1.00,
        },
        SpdSample {
            wavelength_nm: 700.0,
            relative_power: 0.08,
        },
    ];
    let spd = build_spd_plot(380.0, 160.0, &samples);
    let sp = &s.spot.current;
    let de_line = match s.spot.delta_e_to_ref {
        Some(de) => loc.text_with_args(
            "spot-de-ref",
            &[("de", FluentValue::from(format!("{de:.2}")))],
        ),
        None => loc.text("spot-no-ref"),
    };

    view()
        .flex_col()
        .gap_4()
        .child(
            text(loc.text("spot-title"))
                .text_size(px(20.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(t.text_primary),
        )
        .child(
            section_card(loc.text("spot-section-live"), t)
                .child(
                    view()
                        .flex_row()
                        .flex_wrap()
                        .gap_3()
                        .child(metric_tile(
                            "Luminance",
                            format!("{:.1} cd/m²", sp.xyz[1]),
                            t,
                        ))
                        .child(metric_tile(
                            "CCT",
                            format!("{:.0} K", sp.cct_kelvin.unwrap_or(6500.0)),
                            t,
                        ))
                        .child(metric_tile("ΔE2000", de_line, t)),
                )
                .child(
                    text(format!(
                        "XYZ ({:.2}, {:.2}, {:.2})   ·   Lab ({:.2}, {:.2}, {:.2})   ·   {}",
                        sp.xyz[0],
                        sp.xyz[1],
                        sp.xyz[2],
                        sp.lab[0],
                        sp.lab[1],
                        sp.lab[2],
                        s.spot.cli_preview()
                    ))
                    .text_size(px(12.0))
                    .tabular_nums()
                    .text_color(t.text_secondary),
                )
                .child(chart_canvas(spd))
                .child(
                    view()
                        .flex_row()
                        .flex_wrap()
                        .gap_2()
                        .child(action_button(
                            loc.text("spot-action-measure"),
                            true,
                            t,
                            move || {
                                haptic(Haptic::Selection);
                                state.update(|st| st.reduce(Action::SpotSimulateReading));
                            },
                        ))
                        .child(action_button(
                            loc.text("spot-action-set-ref"),
                            false,
                            t,
                            move || state.update(|st| st.reduce(Action::SpotSetReference)),
                        ))
                        .child(action_button(
                            if s.spot.ambient_mode {
                                loc.text("spot-mode-ambient")
                            } else {
                                loc.text("spot-mode-emissive")
                            },
                            false,
                            t,
                            move || state.update(|st| st.reduce(Action::SpotToggleAmbient)),
                        )),
                ),
        )
}

fn render_profiles_view(
    state: Signal<AppState>,
    s: &AppState,
    loc: &Localizer,
    t: PlatformTokens,
) -> impl IntoElement {
    let pi = &s.profile_inspector;
    let sel = &pi.selected;
    let cmp_primaries = pi.compare.as_ref().and_then(|c| c.primaries_xy);

    let cie = build_cie_comparison_plot(
        340.0,
        230.0,
        if s.cie_use_uv_1976 {
            CieViewMode::Cie1976Uv
        } else {
            CieViewMode::Cie1931Xy
        },
        sel.primaries_xy,
        cmp_primaries,
        sel.white_point_xy,
    );

    let trc_curves = match &sel.trc_curves {
        Some([r, g, b]) => TrcCurves {
            red: r.clone(),
            green: g.clone(),
            blue: b.clone(),
        },
        None => TrcCurves::identity(32),
    };
    let trc = build_trc_plot(280.0, 230.0, &trc_curves);

    let profile_summary = if s.installed_profiles.is_empty() {
        let dir = s.capabilities.profile_install_dir.display().to_string();
        loc.text_with_args("profiles-empty", &[("dir", FluentValue::from(dir))])
    } else {
        loc.text_with_args(
            "profiles-found",
            &[(
                "count",
                FluentValue::from(s.installed_profiles.len() as i64),
            )],
        )
    };

    let mut sys_buttons = view().flex_row().flex_wrap().gap_2();
    for path in s.installed_profiles.iter().take(8) {
        let name = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| path.display().to_string());
        let p_clone = path.clone();
        let active = pi.selected_label == name;
        sys_buttons = sys_buttons.child(action_button(name, active, t, move || {
            state.update(|st| st.reduce(Action::SelectSystemProfile(p_clone.clone())));
        }));
    }

    let meta_line = loc.text_with_args(
        "profiles-meta-line",
        &[
            ("class", FluentValue::from(sel.profile_class.as_str())),
            ("space", FluentValue::from(sel.color_space.as_str())),
            ("size", FluentValue::from(sel.file_size_bytes as i64)),
            (
                "vcgt",
                FluentValue::from(if sel.has_vcgt { "Yes" } else { "No" }),
            ),
            (
                "mhc2",
                FluentValue::from(if sel.has_mhc2 { "Yes" } else { "No" }),
            ),
        ],
    );

    let gamut_line = sel
        .gamut
        .map(|g| {
            format!(
                "{} · CCT {:.0} K · {:.1}% sRGB · {:.1}% P3 · {:.1}% Adobe RGB",
                pi.selected_label,
                sel.cct_kelvin.unwrap_or(6504.0),
                g.srgb_coverage_pct,
                g.p3_coverage_pct,
                g.adobe_rgb_coverage_pct
            )
        })
        .unwrap_or_else(|| pi.selected_label.clone());

    let compare_caption = match &pi.compare_label {
        Some(lbl) => format!("Overlay: {lbl}"),
        None => "Overlay: None".to_owned(),
    };

    view()
        .flex_col()
        .gap_4()
        .child(
            text(loc.text("profiles-title"))
                .text_size(px(20.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(t.text_primary),
        )
        .child(
            section_card(loc.text("profiles-section-dirs"), t)
                .child(
                    text(profile_summary)
                        .text_size(px(12.0))
                        .text_color(t.text_secondary),
                )
                .child(sys_buttons)
                .child(
                    view()
                        .flex_row()
                        .flex_wrap()
                        .gap_2()
                        .child(icon_action_button(
                            IconId::Folder,
                            loc.text("profiles-action-import"),
                            true,
                            t,
                            move || {
                                spawn(async move {
                                    let dialog = OpenDialog::files().filter(FileFilter::new(
                                        "ICC Color Profile",
                                        ["icc", "icm"],
                                    ));
                                    if let Ok(Some(paths)) = pick_paths(dialog).await
                                        && let Some(path) = paths.first()
                                    {
                                        let label = path
                                            .file_name()
                                            .map(|n| n.to_string_lossy().into_owned())
                                            .unwrap_or_else(|| path.display().to_string());
                                        if let Ok(bytes) = std::fs::read(path) {
                                            let path_owned = path.clone();
                                            state.update(|st| {
                                                st.reduce(Action::InspectProfileBytes {
                                                    path: Some(path_owned),
                                                    label,
                                                    bytes,
                                                    as_compare: false,
                                                });
                                            });
                                        }
                                    }
                                });
                            },
                        ))
                        .child(action_button(
                            loc.text("profiles-action-compare-p3"),
                            pi.compare_label.as_deref() == Some("Built-in Display P3"),
                            t,
                            move || state.update(|st| st.reduce(Action::SetCompareBuiltinP3)),
                        ))
                        .child(action_button(
                            loc.text("profiles-action-compare-srgb"),
                            pi.compare_label.as_deref() == Some("Built-in sRGB"),
                            t,
                            move || state.update(|st| st.reduce(Action::SetCompareBuiltinSrgb)),
                        ))
                        .child(action_button(
                            loc.text("profiles-action-clear-compare"),
                            false,
                            t,
                            move || state.update(|st| st.reduce(Action::ClearCompareProfile)),
                        ))
                        .child(action_button(
                            loc.text("action-rescan"),
                            false,
                            t,
                            move || {
                                state.update(|st| st.reduce(Action::RescanEnvironment));
                            },
                        )),
                ),
        )
        .child(
            section_card(loc.text("profiles-section-inspector"), t)
                .child(
                    text(gamut_line)
                        .text_size(px(13.0))
                        .tabular_nums()
                        .text_color(t.text_primary),
                )
                .child(
                    text(meta_line)
                        .text_size(px(12.0))
                        .tabular_nums()
                        .text_color(t.text_secondary),
                )
                .child(
                    text(format!(
                        "{} · Tags: {}",
                        compare_caption,
                        sel.tag_signatures.join(" ")
                    ))
                    .text_size(px(11.0))
                    .tabular_nums()
                    .text_color(t.text_secondary),
                ),
        )
        .child(
            view()
                .flex_row()
                .flex_wrap()
                .gap_3()
                .child(section_card(loc.text("profiles-section-gamut"), t).child(chart_canvas(cie)))
                .child(section_card("1D TRC / VCGT", t).child(chart_canvas(trc))),
        )
        .child({
            let plan = s.current_deploy_plan();
            section_card(loc.text("profiles-section-deploy"), t)
                .child(
                    text(format!("{} · {}", plan.backend_label, plan.notes))
                        .text_size(px(12.0))
                        .text_color(t.text_primary),
                )
                .child(
                    text(format!("Apply: {}", plan.apply_command_preview))
                        .text_size(px(11.0))
                        .tabular_nums()
                        .text_color(t.text_secondary),
                )
                .child(
                    text(format!(
                        "{}: {}",
                        loc.text("profiles-deploy-bypass"),
                        plan.bypass_command_preview
                    ))
                    .text_size(px(11.0))
                    .tabular_nums()
                    .text_color(t.text_secondary),
                )
                .child(action_button(
                    loc.text("profiles-deploy-action"),
                    true,
                    t,
                    move || state.update(|st| st.reduce(Action::DeploySelectedProfile)),
                ))
        })
}

fn render_instruments_view(
    state: Signal<AppState>,
    handles: RuntimeHandles,
    s: &AppState,
    loc: &Localizer,
    t: PlatformTokens,
) -> impl IntoElement {
    let wireless = handles.wireless;
    let argyll_line = match &s.argyll_status {
        BinaryAvailability::Ready { version, bin_dir } => {
            format!("ArgyllCMS {version} ({})", bin_dir.display())
        }
        BinaryAvailability::LegacySystemPackage { version, .. } => loc.text_with_args(
            "status-argyll-legacy",
            &[("version", FluentValue::from(version.to_string()))],
        ),
        BinaryAvailability::Missing => loc.text("status-argyll-missing"),
    };

    let manifest_line = manifest_for_current_target()
        .map(|m| {
            loc.text_with_args(
                "instruments-manifest-line",
                &[
                    ("version", FluentValue::from(m.version)),
                    ("url", FluentValue::from(m.url)),
                ],
            )
        })
        .unwrap_or_else(|| loc.text("instruments-manifest-none"));

    let usb_summary = if s.capabilities.usb_instruments.is_empty() {
        loc.text("instruments-usb-empty")
    } else {
        s.capabilities
            .usb_instruments
            .iter()
            .map(|u| {
                let perm = match u.access {
                    UsbAccessState::Accessible => "RW OK",
                    UsbAccessState::PermissionDenied => "EACCES (55-Argyll.rules)",
                    UsbAccessState::DriverSwitchNeeded => "WinUSB",
                    UsbAccessState::Unknown => "Unknown",
                };
                format!(
                    "{:04x}:{:04x} {} ({}) [{}]",
                    u.vid, u.pid, u.vendor_name, u.device_path, perm
                )
            })
            .collect::<Vec<_>>()
            .join("\n")
    };

    // Real WirelessPatchServer lifecycle + inline QR code pairing card
    let w_state = &s.wireless;
    let wireless_status_line = if w_state.running {
        loc.text_with_args(
            "wireless-running",
            &[
                ("url", FluentValue::from(w_state.lan_url.as_str())),
                (
                    "scale",
                    FluentValue::from((w_state.window_scale * 100.0).round() as i64),
                ),
                ("seq", FluentValue::from(w_state.sequence as i64)),
            ],
        )
    } else {
        loc.text("wireless-stopped")
    };

    let qr_block = w_state.running.then(|| qr_code_view(&w_state.lan_url, 132));

    let push_patch = move |r: f32, g: f32, b: f32| {
        let scale = state.get().wireless.window_scale;
        let seq = wireless.with(|slot| {
            if let Some(srv) = slot.as_ref() {
                srv.set_patch(PatchPayload {
                    r,
                    g,
                    b,
                    window_scale: scale,
                    bg_gray: 0.0,
                    sequence: 0,
                });
                Some(srv.current_patch().sequence)
            } else {
                None
            }
        });
        if let Some(sequence) = seq {
            state.update(|st| st.reduce(Action::SetWirelessPatchColor { r, g, b, sequence }));
        }
    };

    let push_white = push_patch;
    let push_gray = push_patch;
    let push_red = push_patch;

    view()
        .flex_col()
        .gap_4()
        .child(
            text(loc.text("instruments-title"))
                .text_size(px(20.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(t.text_primary),
        )
        .child(
            section_card(loc.text("instruments-section-runtime"), t)
                .child(text(argyll_line).text_size(px(13.0)).text_color(t.text_primary))
                .child(
                    text(manifest_line)
                        .text_size(px(11.0))
                        .text_color(t.text_secondary),
                )
                .child(action_button(loc.text("action-rescan"), false, t, move || {
                    state.update(|st| st.reduce(Action::RescanEnvironment));
                })),
        )
        .child(
            section_card(loc.text("instruments-section-wireless"), t)
                .child(
                    view()
                        .flex_row()
                        .flex_wrap()
                        .items_center()
                        .gap_4()
                        .child(
                            view()
                                .flex_col()
                                .gap_2()
                                .child(
                                    text(wireless_status_line)
                                        .text_size(px(12.0))
                                        .tabular_nums()
                                        .text_color(t.text_primary),
                                )
                                .child(
                                    view()
                                        .flex_row()
                                        .flex_wrap()
                                        .gap_2()
                                        .child(icon_action_button(
                                            IconId::Wifi,
                                            if w_state.running {
                                                loc.text("wireless-stop")
                                            } else {
                                                loc.text("wireless-start")
                                            },
                                            !w_state.running,
                                            t,
                                            move || {
                                                let currently_running = state.get().wireless.running;
                                                if currently_running {
                                                    wireless.with(|slot| {
                                                        *slot = None;
                                                    });
                                                    state.update(|st| {
                                                        st.reduce(Action::SetWirelessServerState {
                                                            running: false,
                                                            lan_url: String::new(),
                                                        });
                                                    });
                                                } else {
                                                    match WirelessPatchServer::start("0.0.0.0:0") {
                                                        Ok(srv) => {
                                                            let url = srv.lan_url();
                                                            wireless.with(|slot| {
                                                                *slot = Some(srv);
                                                            });
                                                            state.update(|st| {
                                                                st.reduce(
                                                                    Action::SetWirelessServerState {
                                                                        running: true,
                                                                        lan_url: url,
                                                                    },
                                                                );
                                                            });
                                                        }
                                                        Err(e) => {
                                                            state.update(|st| {
                                                                st.reduce(Action::SetNotice(Some(
                                                                    format!(
                                                                        "Wireless patch server error: {e}"
                                                                    ),
                                                                )));
                                                            });
                                                        }
                                                    }
                                                }
                                            },
                                        ))
                                        .children(w_state.running.then(|| {
                                            view()
                                                .flex_row()
                                                .flex_wrap()
                                                .gap_2()
                                                .child(action_button(
                                                    loc.text("wireless-patch-white"),
                                                    false,
                                                    t,
                                                    move || push_white(1.0, 1.0, 1.0),
                                                ))
                                                .child(action_button(
                                                    loc.text("wireless-patch-gray"),
                                                    false,
                                                    t,
                                                    move || push_gray(0.5, 0.5, 0.5),
                                                ))
                                                .child(action_button(
                                                    loc.text("wireless-patch-red"),
                                                    false,
                                                    t,
                                                    move || push_red(1.0, 0.0, 0.0),
                                                ))
                                        })),
                                ),
                        )
                        .children(qr_block),
                ),
        )
        .child(
            section_card(loc.text("instruments-section-usb"), t)
                .child(
                    text(usb_summary)
                        .text_size(px(12.0))
                        .tabular_nums()
                        .text_color(t.text_secondary),
                )
                .child(
                    view()
                        .flex_row()
                        .flex_wrap()
                        .gap_2()
                        .child(action_button("i1Display", false, t, move || {
                            state.update(|st| {
                                st.reduce(Action::ReplayMockInstrument(InstrumentFamily::I1Display))
                            });
                        }))
                        .child(action_button("i1Pro 3", false, t, move || {
                            state.update(|st| {
                                st.reduce(Action::ReplayMockInstrument(InstrumentFamily::I1Pro))
                            });
                        }))
                        .child(action_button("SpyderX", false, t, move || {
                            state.update(|st| {
                                st.reduce(Action::ReplayMockInstrument(InstrumentFamily::Spyder))
                            });
                        }))
                        .child(action_button("ColorMunki", false, t, move || {
                            state.update(|st| {
                                st.reduce(Action::ReplayMockInstrument(
                                    InstrumentFamily::ColorMunki,
                                ))
                            });
                        })),
                ),
        )
}

pub fn render_settings_view(
    state: Signal<AppState>,
    s: &AppState,
    loc: &Localizer,
    t: PlatformTokens,
) -> impl IntoElement {
    let tab_bar = view()
        .flex_row()
        .flex_wrap()
        .gap_2()
        .child(action_button(
            loc.text("settings-tab-general"),
            s.settings_tab == SettingsTab::General,
            t,
            move || state.update(|st| st.reduce(Action::SetSettingsTab(SettingsTab::General))),
        ))
        .child(action_button(
            loc.text("settings-tab-runtime"),
            s.settings_tab == SettingsTab::Runtime,
            t,
            move || state.update(|st| st.reduce(Action::SetSettingsTab(SettingsTab::Runtime))),
        ))
        .child(action_button(
            loc.text("settings-tab-preview"),
            s.settings_tab == SettingsTab::Preview,
            t,
            move || state.update(|st| st.reduce(Action::SetSettingsTab(SettingsTab::Preview))),
        ));

    let body: View = match s.settings_tab {
        SettingsTab::General => section_card(loc.text("settings-section-general"), t)
            .child(switch_row(
                loc.text("mode-neutral-gray"),
                loc.text("mode-neutral-auto-active"),
                s.neutral_gray_locked,
                t,
                move |_| state.update(|st| st.reduce(Action::ToggleNeutralGrayLock)),
            ))
            .child(switch_row(
                if s.vcgt_tray_guard_active {
                    loc.text("tray-vcgt-active")
                } else {
                    loc.text("tray-vcgt-paused")
                },
                "WCS / ColorSync / colord",
                s.vcgt_tray_guard_active,
                t,
                move |_| state.update(|st| st.reduce(Action::ToggleVcgtGuard)),
            ))
            .child(action_button(
                loc.text("locale-switch"),
                false,
                t,
                move || {
                    state.update(|st| st.reduce(Action::ToggleLocale));
                },
            )),
        SettingsTab::Runtime => section_card(loc.text("instruments-section-runtime"), t)
            .child(
                text(format!(
                    "Profile dir: {}",
                    s.capabilities.profile_install_dir.display()
                ))
                .text_size(px(12.0))
                .text_color(t.text_secondary),
            )
            .child(
                text(format!(
                    "Print bridge: {}",
                    s.capabilities.unmanaged_print_channel
                ))
                .text_size(px(12.0))
                .text_color(t.text_secondary),
            )
            .child(action_button(
                loc.text("action-rescan"),
                false,
                t,
                move || {
                    state.update(|st| st.reduce(Action::RescanEnvironment));
                },
            )),
        SettingsTab::Preview => section_card(loc.text("settings-section-shell-preview"), t).child(
            view()
                .flex_row()
                .flex_wrap()
                .gap_2()
                .child(action_button(
                    loc.text("settings-shell-auto"),
                    s.shell_override == ShellOverride::Auto,
                    t,
                    move || {
                        state.update(|st| st.reduce(Action::SetShellOverride(ShellOverride::Auto)))
                    },
                ))
                .child(action_button(
                    loc.text("settings-shell-win"),
                    s.shell_override == ShellOverride::WindowsFluent2,
                    t,
                    move || {
                        state.update(|st| {
                            st.reduce(Action::SetShellOverride(ShellOverride::WindowsFluent2))
                        })
                    },
                ))
                .child(action_button(
                    loc.text("settings-shell-mac"),
                    s.shell_override == ShellOverride::MacOsHig,
                    t,
                    move || {
                        state.update(|st| {
                            st.reduce(Action::SetShellOverride(ShellOverride::MacOsHig))
                        })
                    },
                ))
                .child(action_button(
                    loc.text("settings-shell-linux"),
                    s.shell_override == ShellOverride::LinuxLibadwaita,
                    t,
                    move || {
                        state.update(|st| {
                            st.reduce(Action::SetShellOverride(ShellOverride::LinuxLibadwaita))
                        })
                    },
                ))
                .child(action_button(
                    loc.text("settings-shell-android-phone"),
                    s.shell_override == ShellOverride::AndroidPhone,
                    t,
                    move || {
                        state.update(|st| {
                            st.reduce(Action::SetShellOverride(ShellOverride::AndroidPhone))
                        })
                    },
                ))
                .child(action_button(
                    loc.text("settings-shell-android-tablet"),
                    s.shell_override == ShellOverride::AndroidTablet,
                    t,
                    move || {
                        state.update(|st| {
                            st.reduce(Action::SetShellOverride(ShellOverride::AndroidTablet))
                        })
                    },
                )),
        ),
    };

    view()
        .flex_col()
        .gap_4()
        .child(
            text(loc.text("settings-title"))
                .text_size(px(20.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(t.text_primary),
        )
        .child(tab_bar)
        .child(body)
}
