//! Shared responsive business views written ONCE and mounted inside every platform shell.
//! All user-visible copy is resolved through Mozilla Fluent (`.ftl`) bundles owned by `achroma-core`.

use crate::charts::chart_canvas;
use crate::tokens::{DialogButtonOrder, PlatformTokens};
use achroma_argyll::{BinaryAvailability, InstrumentFamily, manifest_for_current_target};
use achroma_charts::cie_plot::{DISPLAY_P3_PRIMARIES, SRGB_PRIMARIES};
use achroma_charts::{
    CieViewMode, CornerQuad, SpdSample, TrcCurves, build_cie_plot, build_delta_e_heatmap,
    build_scanner_overlay, build_spd_plot, build_strip_workbench_grid, build_trc_plot,
};
use achroma_color::{TargetKind, TargetTemplate, Xy};
use achroma_core::{Action, AppState, DisplayPreset, Localizer, Route};
use achroma_hal::{DisplayPipelineStatus, UsbAccessState};
use achroma_session::PrinterColorSpace;
use fluent_bundle::FluentValue;
use nsh_core::prelude::*;

pub fn render_active_view(state: Signal<AppState>, tokens: PlatformTokens) -> impl IntoElement {
    let s = state.get();
    let loc = Localizer::new(s.locale);

    let body: AnyElement = match s.route {
        Route::Display => render_display_view(state, &s, &loc, tokens).into_element(),
        Route::Printer => render_printer_view(state, &s, &loc, tokens).into_element(),
        Route::Scanner => render_scanner_view(state, &s, &loc, tokens).into_element(),
        Route::Spot => render_spot_view(state, &s, &loc, tokens).into_element(),
        Route::Profiles => render_profiles_view(state, &s, &loc, tokens).into_element(),
        Route::Instruments => render_instruments_view(state, &s, &loc, tokens).into_element(),
        Route::Settings => render_settings_view(state, &s, &loc, tokens).into_element(),
    };

    scroll()
        .flex_1()
        .bg(tokens.window_bg)
        .child(view().flex_col().p_5().gap_4().child(body))
}

fn render_display_view(
    state: Signal<AppState>,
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
            .child(
                view()
                    .flex_row()
                    .flex_wrap()
                    .gap_2()
                    .child(action_button(
                        if s.oled_panel_guard {
                            loc.text("display-oled-on")
                        } else {
                            loc.text("display-oled-off")
                        },
                        s.oled_panel_guard,
                        t,
                        move || state.update(|st| st.reduce(Action::ToggleOledGuard)),
                    ))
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
                    .child(action_button(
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
                    .bg(t.sidebar_bg)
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
            .child(chart_canvas(heatmap)),
    );

    if s.show_terminal_drawer {
        let log_text = s.raw_pty_log.join("\n");
        root = root.child(
            section_card(loc.text("display-section-terminal"), t)
                .child(
                    view()
                        .p_3()
                        .rounded(px(t.control_radius))
                        .bg(t.sidebar_bg)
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

    let hud_btn = action_button(loc.text("display-action-hud"), false, t, move || {
        state.update(|st| st.reduce(Action::SetTuningHudOpen(true)));
    });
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
                        move || state.update(|st| st.reduce(Action::PrinterSimulateStripPass)),
                    ))
                    .child(action_button(
                        loc.text("printer-action-scan-err"),
                        false,
                        t,
                        move || {
                            state.update(|st| st.reduce(Action::PrinterSimulateStripSpeedError))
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
    let sc = &s.scanner;
    let tmpl = TargetTemplate::build(sc.target_kind, sc.inner_shrink);
    let quad = CornerQuad {
        top_left: (22.0, 18.0),
        top_right: (396.0, 22.0),
        bottom_right: (392.0, 222.0),
        bottom_left: (18.0, 218.0),
    };
    let overlay = build_scanner_overlay(420.0, 240.0, quad, &tmpl, &sc.flagged_patches);

    let target_row = view()
        .flex_row()
        .flex_wrap()
        .gap_2()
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
        ));

    let audit_text = loc.text("scanner-input-ok");
    let target_summary = loc.text_with_args(
        "scanner-target-summary",
        &[
            ("label", FluentValue::from(sc.target_kind.label())),
            ("cht", FluentValue::from(sc.target_kind.cht_filename())),
            (
                "shrink",
                FluentValue::from((sc.inner_shrink * 100.0).round() as i64),
            ),
            ("audit", FluentValue::from(audit_text.as_str())),
        ],
    );
    let outliers_line = loc.text_with_args(
        "scanner-outliers-line",
        &[("list", FluentValue::from(sc.flagged_patches.join(", ")))],
    );

    view()
        .flex_col()
        .gap_4()
        .child(
            text(loc.text("scanner-title"))
                .text_size(px(20.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(t.text_primary),
        )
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
                .child(chart_canvas(overlay))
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
                    text(format!(
                        "{:.1} cd/m²   ·   {:.0} K   ·   {}",
                        sp.xyz[1],
                        sp.cct_kelvin.unwrap_or(6500.0),
                        de_line
                    ))
                    .text_size(px(18.0))
                    .tabular_nums()
                    .text_color(t.text_primary),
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
                            move || state.update(|st| st.reduce(Action::SpotSimulateReading)),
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
    let cie = build_cie_plot(
        340.0,
        230.0,
        CieViewMode::Cie1976Uv,
        Some(SRGB_PRIMARIES),
        None,
    );
    let profile_summary = if s.installed_profiles.is_empty() {
        let dir = s.capabilities.profile_install_dir.display().to_string();
        loc.text_with_args("profiles-empty", &[("dir", FluentValue::from(dir))])
    } else {
        let preview: Vec<String> = s
            .installed_profiles
            .iter()
            .take(6)
            .map(|p| {
                p.file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_else(|| p.display().to_string())
            })
            .collect();
        loc.text_with_args(
            "profiles-found",
            &[
                (
                    "count",
                    FluentValue::from(s.installed_profiles.len() as i64),
                ),
                ("list", FluentValue::from(preview.join(", "))),
            ],
        )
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
                .child(action_button(
                    loc.text("action-rescan"),
                    false,
                    t,
                    move || {
                        state.update(|st| st.reduce(Action::RescanEnvironment));
                    },
                )),
        )
        .child(section_card(loc.text("profiles-section-gamut"), t).child(chart_canvas(cie)))
}

fn render_instruments_view(
    state: Signal<AppState>,
    s: &AppState,
    loc: &Localizer,
    t: PlatformTokens,
) -> impl IntoElement {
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
                .child(
                    text(argyll_line)
                        .text_size(px(13.0))
                        .text_color(t.text_primary),
                )
                .child(
                    text(manifest_line)
                        .text_size(px(11.0))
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
    view()
        .flex_col()
        .gap_4()
        .child(
            text(loc.text("settings-title"))
                .text_size(px(20.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(t.text_primary),
        )
        .child(
            section_card(loc.text("settings-section-general"), t).child(
                view()
                    .flex_row()
                    .flex_wrap()
                    .gap_2()
                    .child(action_button(
                        if s.neutral_gray_mode {
                            loc.text("mode-neutral-gray")
                        } else {
                            loc.text("mode-system-theme")
                        },
                        s.neutral_gray_mode,
                        t,
                        move || state.update(|st| st.reduce(Action::ToggleNeutralGray)),
                    ))
                    .child(action_button(
                        loc.text("locale-switch"),
                        false,
                        t,
                        move || {
                            state.update(|st| st.reduce(Action::ToggleLocale));
                        },
                    ))
                    .child(action_button(
                        if s.vcgt_tray_guard_active {
                            loc.text("tray-vcgt-active")
                        } else {
                            loc.text("tray-vcgt-paused")
                        },
                        s.vcgt_tray_guard_active,
                        t,
                        move || state.update(|st| st.reduce(Action::ToggleVcgtGuard)),
                    )),
            ),
        )
}

fn section_card(title: impl Into<String>, t: PlatformTokens) -> View {
    view()
        .flex_col()
        .gap_2()
        .p_4()
        .rounded(px(t.card_radius))
        .bg(t.card_bg)
        .border_1()
        .border_color(t.border)
        .child(
            text(title.into())
                .text_size(px(13.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(t.text_primary),
        )
}

fn banner(msg: String, t: PlatformTokens) -> View {
    view()
        .p_3()
        .rounded(px(t.control_radius))
        .bg(t.warn_bg)
        .border_1()
        .border_color(t.border)
        .child(text(msg).text_size(px(12.0)).text_color(t.warn_fg))
}

pub fn action_button(
    label: impl Into<String>,
    primary: bool,
    t: PlatformTokens,
    on_click: impl Fn() + 'static,
) -> View {
    let bg = if primary { t.accent } else { t.sidebar_bg };
    let fg = if primary { t.accent_fg } else { t.text_primary };
    view()
        .px_3()
        .py_2()
        .rounded(px(t.control_radius))
        .bg(bg)
        .border_1()
        .border_color(t.border)
        .active(|s| s.opacity(0.75))
        .on_press(on_click)
        .child(text(label.into()).text_size(px(13.0)).text_color(fg))
}
