//! Genuine GNOME HIG / Libadwaita 1.5 views (`AdwPreferencesGroup`, `AdwActionRow`,
//! `AdwSwitchRow`, `AdwEntryRow`, `AdwClamp`, `gtk::FileDialog`, `gtk::GestureDrag`)
//! backed directly by `AchromaController` with full closed-loop ArgyllCMS 3.5+ pipelines.

use crate::canvas::{chart_widget, draw_list_on_cairo, rgba_to_texture};
use achroma_ffi::{AchromaController, ChartKind, UiCommand, UiSnapshot};
use adw::prelude::*;
use gtk::gio;
use std::cell::RefCell;
use std::rc::Rc;

pub type SharedCtrl = Rc<RefCell<AchromaController>>;
pub type RefreshFn = Rc<dyn Fn()>;

fn s<'a>(snap: &'a UiSnapshot, key: &'a str) -> &'a str {
    snap.strings.get(key).map(|v| v.as_str()).unwrap_or(key)
}

fn dispatch_and_refresh(ctrl: &SharedCtrl, refresh: &RefreshFn, cmd: UiCommand) {
    ctrl.borrow_mut().dispatch(cmd);
    refresh();
}

fn action_btn(
    label: &str,
    suggested: bool,
    ctrl: &SharedCtrl,
    refresh: &RefreshFn,
    cmd: UiCommand,
) -> gtk::Button {
    let btn = gtk::Button::with_label(label);
    if suggested {
        btn.add_css_class("suggested-action");
    }
    btn.set_valign(gtk::Align::Center);
    let c = Rc::clone(ctrl);
    let r = Rc::clone(refresh);
    btn.connect_clicked(move |_| {
        dispatch_and_refresh(&c, &r, cmd.clone());
    });
    btn
}

fn wrap_row() -> gtk::FlowBox {
    let fb = gtk::FlowBox::new();
    fb.set_selection_mode(gtk::SelectionMode::None);
    fb.set_row_spacing(8);
    fb.set_column_spacing(8);
    fb.set_homogeneous(false);
    fb
}

fn open_file_button(
    label: &str,
    suggested: bool,
    title: &str,
    win: &adw::ApplicationWindow,
    on_path: impl Fn(String) + 'static,
) -> gtk::Button {
    let btn = gtk::Button::with_label(label);
    if suggested {
        btn.add_css_class("suggested-action");
    }
    btn.set_valign(gtk::Align::Center);
    let win_c = win.clone();
    let title_s = title.to_owned();
    let cb = Rc::new(on_path);
    btn.connect_clicked(move |_| {
        let dialog = gtk::FileDialog::builder().title(&title_s).build();
        let cb2 = Rc::clone(&cb);
        dialog.open(Some(&win_c), gio::Cancellable::NONE, move |res| {
            if let Ok(file) = res
                && let Some(path) = file.path()
            {
                cb2(path.display().to_string());
            }
        });
    });
    btn
}

fn save_file_button(
    label: &str,
    suggested: bool,
    title: &str,
    initial_name: &str,
    win: &adw::ApplicationWindow,
    on_path: impl Fn(String) + 'static,
) -> gtk::Button {
    let btn = gtk::Button::with_label(label);
    if suggested {
        btn.add_css_class("suggested-action");
    }
    btn.set_valign(gtk::Align::Center);
    let win_c = win.clone();
    let title_s = title.to_owned();
    let init_s = initial_name.to_owned();
    let cb = Rc::new(on_path);
    btn.connect_clicked(move |_| {
        let dialog = gtk::FileDialog::builder()
            .title(&title_s)
            .initial_name(&init_s)
            .build();
        let cb2 = Rc::clone(&cb);
        dialog.save(Some(&win_c), gio::Cancellable::NONE, move |res| {
            if let Ok(file) = res
                && let Some(path) = file.path()
            {
                cb2(path.display().to_string());
            }
        });
    });
    btn
}

pub fn show_tuning_hud_dialog(
    win: &adw::ApplicationWindow,
    ctrl: &SharedCtrl,
    refresh: &RefreshFn,
) {
    let snap = ctrl.borrow().snapshot();
    let dialog = adw::Dialog::builder()
        .title(s(&snap, "hud-title"))
        .content_width(480)
        .content_height(360)
        .build();

    let body = gtk::Box::new(gtk::Orientation::Vertical, 14);
    body.set_margin_top(16);
    body.set_margin_bottom(16);
    body.set_margin_start(18);
    body.set_margin_end(18);

    let metrics_group = adw::PreferencesGroup::builder()
        .title(s(&snap, "hud-rgb-gain"))
        .description(format!(
            "{}: {:.1} cd/m² · {}: {:.0} K · {}: {:.2}",
            s(&snap, "hud-luminance"),
            snap.tuning_luminance_nits,
            s(&snap, "hud-cct"),
            snap.tuning_cct_k,
            s(&snap, "hud-de"),
            snap.tuning_delta_e,
        ))
        .build();

    for (ch, offset) in [
        ("R", snap.tuning_r_pct),
        ("G", snap.tuning_g_pct),
        ("B", snap.tuning_b_pct),
    ] {
        let bar = gtk::ProgressBar::new();
        bar.set_fraction(((offset + 5.0) / 10.0).clamp(0.0, 1.0));
        bar.set_valign(gtk::Align::Center);
        bar.set_width_request(160);
        let row = adw::ActionRow::builder()
            .title(format!("{ch}: {:+.1}%", offset))
            .build();
        row.add_suffix(&bar);
        metrics_group.add(&row);
    }
    body.append(&metrics_group);

    let pty_row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    pty_row.append(&action_btn(
        s(&snap, "pty-key-space"),
        true,
        ctrl,
        refresh,
        UiCommand::SendPtyKey {
            key: "Space".into(),
        },
    ));
    pty_row.append(&action_btn(
        s(&snap, "pty-key-continue"),
        false,
        ctrl,
        refresh,
        UiCommand::SendPtyKey { key: "7".into() },
    ));
    pty_row.append(&action_btn(
        s(&snap, "pty-key-esc"),
        false,
        ctrl,
        refresh,
        UiCommand::SendPtyKey { key: "Esc".into() },
    ));
    body.append(&pty_row);

    let tv = adw::ToolbarView::new();
    tv.add_top_bar(&adw::HeaderBar::new());
    tv.set_content(Some(&body));
    dialog.set_child(Some(&tv));
    dialog.present(Some(win));
}

pub fn build_active_page_content(
    win: &adw::ApplicationWindow,
    ctrl: &SharedCtrl,
    refresh: &RefreshFn,
    snap: &UiSnapshot,
) -> adw::Clamp {
    let container = gtk::Box::new(gtk::Orientation::Vertical, 20);
    container.set_margin_top(20);
    container.set_margin_bottom(28);
    container.set_margin_start(16);
    container.set_margin_end(16);

    match snap.route.as_str() {
        "printer" => build_printer_view(&container, win, ctrl, refresh, snap),
        "scanner" => build_scanner_view(&container, win, ctrl, refresh, snap),
        "spot" => build_spot_view(&container, ctrl, refresh, snap),
        "profiles" => build_profiles_view(&container, win, ctrl, refresh, snap),
        "instruments" => build_instruments_view(&container, win, ctrl, refresh, snap),
        _ => build_display_view(&container, win, ctrl, refresh, snap),
    }

    adw::Clamp::builder()
        .maximum_size(980)
        .tightening_threshold(640)
        .child(&container)
        .build()
}

fn build_display_view(
    root: &gtk::Box,
    win: &adw::ApplicationWindow,
    ctrl: &SharedCtrl,
    refresh: &RefreshFn,
    snap: &UiSnapshot,
) {
    // 1. Device, Multi-Display Selector, Instrument & OLED Guard
    let dev_group = adw::PreferencesGroup::builder()
        .title(s(snap, "display-section-device"))
        .description(s(snap, "display-breadcrumb"))
        .build();

    let inst_sub = snap
        .connected_instrument
        .as_deref()
        .unwrap_or(s(snap, "status-no-instrument"));
    let display_row = adw::ActionRow::builder()
        .title(&snap.primary_display)
        .subtitle(inst_sub)
        .build();

    let hud_btn = gtk::Button::with_label(s(snap, "display-action-hud"));
    hud_btn.set_valign(gtk::Align::Center);
    {
        let win_h = win.clone();
        let c = Rc::clone(ctrl);
        let r = Rc::clone(refresh);
        hud_btn.connect_clicked(move |_| show_tuning_hud_dialog(&win_h, &c, &r));
    }
    display_row.add_suffix(&hud_btn);
    dev_group.add(&display_row);

    if snap.displays.len() > 1 {
        let mon_row = adw::ActionRow::builder()
            .title(s(snap, "display-select-monitor"))
            .build();
        let mon_box = gtk::Box::new(gtk::Orientation::Horizontal, 6);
        for (i, d) in snap.displays.iter().enumerate() {
            mon_box.append(&action_btn(
                &format!("{} ({})", d.model_name, d.connector),
                i == snap.selected_display_index,
                ctrl,
                refresh,
                UiCommand::SelectDisplay { index: i },
            ));
        }
        mon_row.add_suffix(&mon_box);
        dev_group.add(&mon_row);
    }

    let oled_row = adw::SwitchRow::builder()
        .title(if snap.oled_panel_guard {
            s(snap, "display-oled-on")
        } else {
            s(snap, "display-oled-off")
        })
        .subtitle(s(snap, "display-oled-sub"))
        .active(snap.oled_panel_guard)
        .build();
    {
        let c = Rc::clone(ctrl);
        let r = Rc::clone(refresh);
        oled_row.connect_active_notify(move |sw| {
            let live = c.borrow().state().oled_panel_guard;
            if sw.is_active() != live {
                dispatch_and_refresh(&c, &r, UiCommand::ToggleOledGuard);
            }
        });
    }
    dev_group.add(&oled_row);
    root.append(&dev_group);

    // 2. Closed-Loop Display Pipeline (dispcal -> dispread -> colprof -> profcheck)
    let pipe_desc = if let Some(ref prompt) = snap.active_prompt {
        prompt.clone()
    } else if let (Some(cur), Some(tot)) = (snap.patch_progress_current, snap.patch_progress_total)
    {
        format!("Patch {cur} / {tot}")
    } else if let Some(ref dir) = snap.active_job_dir {
        dir.clone()
    } else {
        snap.dispcal_cli.clone()
    };

    let pipe_group = adw::PreferencesGroup::builder()
        .title(s(snap, "display-section-pipeline"))
        .description(&pipe_desc)
        .build();

    let pipe_bar = wrap_row();
    pipe_bar.insert(
        &action_btn(
            s(snap, "display-step-dispcal"),
            !snap.live_job_running,
            ctrl,
            refresh,
            UiCommand::StartLiveDispcal,
        ),
        -1,
    );
    pipe_bar.insert(
        &action_btn(
            s(snap, "display-step-dispread"),
            false,
            ctrl,
            refresh,
            UiCommand::StartLiveDispread,
        ),
        -1,
    );
    pipe_bar.insert(
        &action_btn(
            s(snap, "display-step-colprof"),
            false,
            ctrl,
            refresh,
            UiCommand::StartLiveDisplayColprof,
        ),
        -1,
    );
    pipe_bar.insert(
        &action_btn(
            s(snap, "display-step-profcheck"),
            false,
            ctrl,
            refresh,
            UiCommand::StartLiveDisplayProfcheck,
        ),
        -1,
    );
    if snap.live_job_running {
        let stop_btn = action_btn(
            s(snap, "display-step-stop"),
            false,
            ctrl,
            refresh,
            UiCommand::StopLiveJob,
        );
        stop_btn.add_css_class("destructive-action");
        pipe_bar.insert(&stop_btn, -1);
    }
    pipe_group.add(&pipe_bar);
    root.append(&pipe_group);

    // 3. Calibration Targets, Custom White Point/Luminance/TRC/Quality & CCSS/CCMX
    let target_group = adw::PreferencesGroup::builder()
        .title(s(snap, "display-section-target"))
        .description(&snap.dispcal_cli)
        .build();

    let preset_bar = wrap_row();
    for (id, key) in [
        ("srgb_d65", "display-preset-srgb"),
        ("display_p3", "display-preset-p3"),
        ("soft_proof_d50", "display-preset-softproof"),
        ("native", "display-preset-native"),
    ] {
        preset_bar.insert(
            &action_btn(
                s(snap, key),
                snap.preset == id,
                ctrl,
                refresh,
                UiCommand::ApplyDisplayPreset {
                    preset: id.to_owned(),
                },
            ),
            -1,
        );
    }
    target_group.add(&preset_bar);

    let wp_row = adw::ActionRow::builder()
        .title(s(snap, "display-target-wp"))
        .subtitle(
            snap.display_white_point_k
                .map(|k| format!("{k} K"))
                .unwrap_or_else(|| "Native".to_owned()),
        )
        .build();
    let wp_box = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    for (lbl, k) in [
        ("5000K", Some(5000)),
        ("5800K", Some(5800)),
        ("6500K", Some(6500)),
        ("Native", None),
    ] {
        wp_box.append(&action_btn(
            lbl,
            snap.display_white_point_k == k,
            ctrl,
            refresh,
            UiCommand::SetDisplayWhitePoint { kelvin: k },
        ));
    }
    wp_row.add_suffix(&wp_box);
    target_group.add(&wp_row);

    let lum_row = adw::ActionRow::builder()
        .title(s(snap, "display-target-lum"))
        .subtitle(
            snap.display_luminance_nits
                .map(|n| format!("{n:.0} cd/m²"))
                .unwrap_or_else(|| "Native".to_owned()),
        )
        .build();
    let lum_box = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    for (lbl, nits) in [
        ("90", Some(90.0_f32)),
        ("120", Some(120.0)),
        ("160", Some(160.0)),
        ("Native", None),
    ] {
        let active = match (snap.display_luminance_nits, nits) {
            (Some(a), Some(b)) => (a - b).abs() < 1.0,
            (None, None) => true,
            _ => false,
        };
        lum_box.append(&action_btn(
            lbl,
            active,
            ctrl,
            refresh,
            UiCommand::SetDisplayLuminance { nits },
        ));
    }
    lum_row.add_suffix(&lum_box);
    target_group.add(&lum_row);

    let curve_row = adw::ActionRow::builder()
        .title(s(snap, "display-target-curve"))
        .subtitle(&snap.display_tone_curve)
        .build();
    let curve_box = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    for (lbl, code) in [
        ("2.2", "gamma22"),
        ("sRGB", "srgb"),
        ("L*", "lstar"),
        ("BT.1886", "bt1886"),
        ("Native", "native"),
    ] {
        curve_box.append(&action_btn(
            lbl,
            snap.display_tone_curve == code,
            ctrl,
            refresh,
            UiCommand::SetDisplayToneCurve {
                curve: code.to_owned(),
            },
        ));
    }
    curve_row.add_suffix(&curve_box);
    target_group.add(&curve_row);

    let qual_row = adw::ActionRow::builder()
        .title(s(snap, "display-target-quality"))
        .subtitle(&snap.display_quality)
        .build();
    let qual_box = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    for (key, code) in [
        ("display-quality-low", "low"),
        ("display-quality-medium", "medium"),
        ("display-quality-high", "high"),
    ] {
        qual_box.append(&action_btn(
            s(snap, key),
            snap.display_quality == code,
            ctrl,
            refresh,
            UiCommand::SetDisplayQuality {
                quality: code.to_owned(),
            },
        ));
    }
    qual_row.add_suffix(&qual_box);
    target_group.add(&qual_row);

    let ccss_sub = snap
        .display_ccmx_summary
        .as_deref()
        .or(snap.display_ccss_path.as_deref())
        .unwrap_or("—");
    let ccss_row = adw::ActionRow::builder()
        .title(s(snap, "display-ccss-import"))
        .subtitle(ccss_sub)
        .build();
    {
        let c = Rc::clone(ctrl);
        let r = Rc::clone(refresh);
        ccss_row.add_suffix(&open_file_button(
            s(snap, "display-ccss-import"),
            false,
            s(snap, "display-ccss-import"),
            win,
            move |path| dispatch_and_refresh(&c, &r, UiCommand::ImportDisplayCcss { path }),
        ));
    }
    ccss_row.add_suffix(&action_btn(
        s(snap, "display-ccmx-wizard"),
        false,
        ctrl,
        refresh,
        UiCommand::GenerateCcmxWizard,
    ));
    if snap.display_ccss_path.is_some() {
        ccss_row.add_suffix(&action_btn(
            s(snap, "display-ccss-clear"),
            false,
            ctrl,
            refresh,
            UiCommand::ClearDisplayCcss,
        ));
    }
    target_group.add(&ccss_row);
    root.append(&target_group);

    // 4. Native Wayland Color Pipeline (`wp_color_manager_v1`)
    let wl = &snap.wayland;
    let wl_desc = if wl.active && wl.has_color_management_v1 {
        format!(
            "{} · wp_color_manager_v1 v{} · {}",
            wl.compositor_label,
            wl.color_management_version,
            if wl.supports_10bit_shm {
                "10-bit XRGB2101010 SHM"
            } else {
                "8-bit XRGB8888 SHM"
            }
        )
    } else if wl.active {
        format!("{} · Compositor / colord ICC", wl.compositor_label)
    } else {
        s(snap, "wayland-status-inactive").to_owned()
    };

    let wl_group = adw::PreferencesGroup::builder()
        .title(s(snap, "wayland-section-title"))
        .description(&wl_desc)
        .build();

    let dweb_row = adw::SwitchRow::builder()
        .title(s(snap, "wayland-dweb-title"))
        .subtitle(s(snap, "wayland-dweb-sub"))
        .active(snap.wayland_dweb_enabled)
        .build();
    {
        let c = Rc::clone(ctrl);
        let r = Rc::clone(refresh);
        dweb_row.connect_active_notify(move |sw| {
            let live = c.borrow().state().display_args.web_port.is_some();
            if sw.is_active() != live {
                dispatch_and_refresh(&c, &r, UiCommand::ToggleWaylandWebBridge);
            }
        });
    }
    wl_group.add(&dweb_row);

    let patch_row = adw::ActionRow::builder()
        .title(if snap.wayland_patch_open {
            s(snap, "wayland-patch-close")
        } else {
            s(snap, "wayland-patch-open")
        })
        .subtitle(if snap.wayland_patch_status.is_empty() {
            "wl_surface + wp_color_management_surface_v1"
        } else {
            &snap.wayland_patch_status
        })
        .build();
    patch_row.add_suffix(&action_btn(
        if snap.wayland_patch_fullscreen {
            s(snap, "wayland-patch-fullscreen")
        } else {
            s(snap, "wayland-patch-windowed")
        },
        false,
        ctrl,
        refresh,
        UiCommand::ToggleWaylandPatchFullscreen,
    ));
    patch_row.add_suffix(&action_btn(
        if snap.wayland_patch_open {
            s(snap, "wayland-patch-close")
        } else {
            s(snap, "wayland-patch-open")
        },
        !snap.wayland_patch_open,
        ctrl,
        refresh,
        if snap.wayland_patch_open {
            UiCommand::CloseWaylandPatch
        } else {
            UiCommand::OpenWaylandPatch
        },
    ));
    wl_group.add(&patch_row);

    if snap.wayland_patch_open {
        let color_box = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        color_box.set_margin_top(8);
        for (key, r, g, b) in [
            ("wireless-patch-white", 1.0, 1.0, 1.0),
            ("wireless-patch-gray", 0.5, 0.5, 0.5),
            ("wireless-patch-red", 1.0, 0.0, 0.0),
        ] {
            color_box.append(&action_btn(
                s(snap, key),
                false,
                ctrl,
                refresh,
                UiCommand::SetWaylandPatchColor { r, g, b },
            ));
        }
        wl_group.add(&color_box);
    }
    root.append(&wl_group);

    // 5. CIE Gamut & TRC Charts
    let charts_row = gtk::Box::new(gtk::Orientation::Horizontal, 16);
    charts_row.set_homogeneous(true);
    let cie_dl = ctrl
        .borrow()
        .build_chart(ChartKind::DisplayCie, 360.0, 220.0);
    let trc_dl = ctrl
        .borrow()
        .build_chart(ChartKind::DisplayTrc, 360.0, 220.0);
    charts_row.append(&chart_widget(cie_dl, 300, 210));
    charts_row.append(&chart_widget(trc_dl, 300, 210));
    root.append(&charts_row);

    // 6. Verification, History & Reports
    let ver_group = adw::PreferencesGroup::builder()
        .title(s(snap, "display-section-verify"))
        .description(format!(
            "ΔE2000 {:.2} · P95 {:.2} · Max {:.2} ({}) · {}",
            snap.verify_mean_de,
            snap.verify_p95_de,
            snap.verify_max_de,
            snap.verify_worst_patch,
            if snap.verify_passed {
                s(snap, "verify-pass")
            } else {
                s(snap, "verify-fail")
            }
        ))
        .build();

    let heat_dl = ctrl
        .borrow()
        .build_chart(ChartKind::DeltaEHeatmap, 680.0, 110.0);
    let trend_dl = ctrl
        .borrow()
        .build_chart(ChartKind::HistoryTrend, 680.0, 130.0);
    ver_group.add(&chart_widget(heat_dl, 500, 100));
    ver_group.add(&chart_widget(trend_dl, 500, 120));

    let export_row = wrap_row();
    export_row.set_margin_top(10);
    export_row.insert(
        &action_btn(
            s(snap, "display-action-record-history"),
            false,
            ctrl,
            refresh,
            UiCommand::RecordCalibrationSnapshot,
        ),
        -1,
    );
    {
        let c = Rc::clone(ctrl);
        let r = Rc::clone(refresh);
        export_row.insert(
            &save_file_button(
                s(snap, "display-action-export-html"),
                false,
                s(snap, "display-action-export-html"),
                "achroma-verification-report.html",
                win,
                move |path| dispatch_and_refresh(&c, &r, UiCommand::ExportHtmlReport { path }),
            ),
            -1,
        );
    }
    {
        let c = Rc::clone(ctrl);
        let r = Rc::clone(refresh);
        export_row.insert(
            &save_file_button(
                s(snap, "display-action-export-csv"),
                false,
                s(snap, "display-action-export-csv"),
                "achroma-history.csv",
                win,
                move |path| dispatch_and_refresh(&c, &r, UiCommand::ExportHistoryCsv { path }),
            ),
            -1,
        );
    }
    export_row.insert(
        &action_btn(
            if snap.cie_use_uv_1976 {
                "CIE 1976 u'v'"
            } else {
                "CIE 1931 xy"
            },
            false,
            ctrl,
            refresh,
            UiCommand::ToggleCieMode,
        ),
        -1,
    );
    export_row.insert(
        &action_btn(
            s(snap, "display-action-terminal"),
            snap.show_terminal_drawer,
            ctrl,
            refresh,
            UiCommand::ToggleTerminalDrawer,
        ),
        -1,
    );
    ver_group.add(&export_row);

    // Recent History Ledger Entries
    let hist_group = adw::PreferencesGroup::builder()
        .title(s(snap, "display-section-history"))
        .build();
    if snap.history_entries.is_empty() {
        hist_group.add(
            &adw::ActionRow::builder()
                .title(s(snap, "display-history-empty"))
                .build(),
        );
    } else {
        for entry in snap.history_entries.iter().rev().take(6) {
            hist_group.add(
                &adw::ActionRow::builder()
                    .title(format!(
                        "{} · {:.0} K · {:.1} cd/m²",
                        entry.timestamp_utc, entry.white_point_cct_k, entry.luminance_nits
                    ))
                    .subtitle(format!(
                        "Mean ΔE {:.2} · P95 {:.2} · Max {:.2} · {}",
                        entry.mean_de2000,
                        entry.p95_de2000,
                        entry.max_de2000,
                        if entry.passed {
                            s(snap, "verify-pass")
                        } else {
                            s(snap, "verify-fail")
                        }
                    ))
                    .build(),
            );
        }
    }
    root.append(&ver_group);
    root.append(&hist_group);

    if snap.show_terminal_drawer {
        let pty_group = adw::PreferencesGroup::builder()
            .title(s(snap, "display-section-terminal"))
            .description(snap.raw_pty_log.join("\n"))
            .build();
        let keys = wrap_row();
        for (key_ftl, cmd) in [
            (
                "pty-key-space",
                UiCommand::SendPtyKey {
                    key: "Space".into(),
                },
            ),
            (
                "pty-key-continue",
                UiCommand::SendPtyKey { key: "7".into() },
            ),
            ("pty-key-esc", UiCommand::SendPtyKey { key: "Esc".into() }),
            (
                "pty-replay-i1d",
                UiCommand::ReplayMock {
                    family: "i1display".into(),
                },
            ),
            (
                "pty-replay-i1p",
                UiCommand::ReplayMock {
                    family: "i1pro".into(),
                },
            ),
            (
                "pty-replay-spyder",
                UiCommand::ReplayMock {
                    family: "spyder".into(),
                },
            ),
            (
                "pty-replay-munki",
                UiCommand::ReplayMock {
                    family: "colormunki".into(),
                },
            ),
        ] {
            keys.insert(&action_btn(s(snap, key_ftl), false, ctrl, refresh, cmd), -1);
        }
        pty_group.add(&keys);
        root.append(&pty_group);
    }
}

fn build_printer_view(
    root: &gtk::Box,
    win: &adw::ApplicationWindow,
    ctrl: &SharedCtrl,
    refresh: &RefreshFn,
    snap: &UiSnapshot,
) {
    let chart_group = adw::PreferencesGroup::builder()
        .title(s(snap, "printer-section-chart"))
        .description(format!(
            "{} · {} · {} · {} patches · {}p ({}×{})",
            snap.printer_project_name,
            snap.printer_paper_size,
            snap.printer_color_space,
            snap.printer_total_patches,
            snap.printer_pages,
            snap.printer_rows_per_page,
            snap.printer_cols_per_row
        ))
        .build();

    let name_entry = adw::EntryRow::builder()
        .title(s(snap, "printer-title"))
        .text(&snap.printer_project_name)
        .show_apply_button(true)
        .build();
    {
        let c = Rc::clone(ctrl);
        let r = Rc::clone(refresh);
        name_entry.connect_apply(move |e| {
            dispatch_and_refresh(
                &c,
                &r,
                UiCommand::SetPrinterProjectName {
                    name: e.text().to_string(),
                },
            );
        });
    }
    chart_group.add(&name_entry);

    let fwa_row = adw::SwitchRow::builder()
        .title(s(snap, "printer-fwa-toggle"))
        .subtitle(&snap.printer_illuminant)
        .active(snap.printer_fwa)
        .build();
    {
        let c = Rc::clone(ctrl);
        let r = Rc::clone(refresh);
        fwa_row.connect_active_notify(move |sw| {
            let live = c.borrow().state().printer.fwa_compensation;
            if sw.is_active() != live {
                dispatch_and_refresh(
                    &c,
                    &r,
                    UiCommand::SetPrinterFwa {
                        enabled: sw.is_active(),
                    },
                );
            }
        });
    }
    chart_group.add(&fwa_row);

    let opts = wrap_row();
    opts.set_margin_top(8);
    for (lbl, sp) in [("RGB", "rgb"), ("CMYK", "cmyk"), ("Grayscale", "gray")] {
        opts.insert(
            &action_btn(
                lbl,
                snap.printer_color_space.eq_ignore_ascii_case(sp),
                ctrl,
                refresh,
                UiCommand::SetPrinterColorSpace {
                    space: sp.to_owned(),
                },
            ),
            -1,
        );
    }
    for paper in ["A4", "Letter", "A3"] {
        opts.insert(
            &action_btn(
                paper,
                snap.printer_paper_size == paper,
                ctrl,
                refresh,
                UiCommand::SetPrinterPaperSize {
                    paper: paper.to_owned(),
                },
            ),
            -1,
        );
    }
    for (lbl, code) in [("i1Pro", "i1"), ("ColorMunki", "CM"), ("SpyderPrint", "SP")] {
        opts.insert(
            &action_btn(
                lbl,
                snap.printer_instrument_code == code,
                ctrl,
                refresh,
                UiCommand::SetPrinterInstrument {
                    instrument: code.to_owned(),
                },
            ),
            -1,
        );
    }
    for n in [210_u32, 480, 960] {
        opts.insert(
            &action_btn(
                &format!("{n}"),
                snap.printer_total_patches == n,
                ctrl,
                refresh,
                UiCommand::SetPrinterPatchCount { count: n },
            ),
            -1,
        );
    }
    for illum in ["D50", "D65"] {
        opts.insert(
            &action_btn(
                illum,
                snap.printer_illuminant == illum,
                ctrl,
                refresh,
                UiCommand::SetPrinterIlluminant {
                    illuminant: illum.to_owned(),
                },
            ),
            -1,
        );
    }
    if snap.printer_color_space.eq_ignore_ascii_case("cmyk") {
        for lim in [240_u32, 280, 320] {
            opts.insert(
                &action_btn(
                    &format!("TIL {lim}%"),
                    snap.printer_ink_limit == lim,
                    ctrl,
                    refresh,
                    UiCommand::SetPrinterInkLimit { limit: lim },
                ),
                -1,
            );
        }
    }
    chart_group.add(&opts);

    let io_row = wrap_row();
    io_row.set_margin_top(8);
    {
        let c = Rc::clone(ctrl);
        let r = Rc::clone(refresh);
        io_row.insert(
            &save_file_button(
                s(snap, "printer-action-save-proj"),
                false,
                s(snap, "printer-action-save-proj"),
                &format!("{}.colproj", snap.printer_project_name),
                win,
                move |path| dispatch_and_refresh(&c, &r, UiCommand::ExportColProj { path }),
            ),
            -1,
        );
    }
    {
        let c = Rc::clone(ctrl);
        let r = Rc::clone(refresh);
        io_row.insert(
            &open_file_button(
                s(snap, "printer-action-open-proj"),
                false,
                s(snap, "printer-action-open-proj"),
                win,
                move |path| dispatch_and_refresh(&c, &r, UiCommand::ImportColProj { path }),
            ),
            -1,
        );
    }
    {
        let c = Rc::clone(ctrl);
        let r = Rc::clone(refresh);
        io_row.insert(
            &save_file_button(
                s(snap, "printer-action-export-tiff"),
                true,
                s(snap, "printer-action-export-tiff"),
                "printer_chart_untagged16.tif",
                win,
                move |path| {
                    dispatch_and_refresh(&c, &r, UiCommand::ExportUntaggedChartTiff { path })
                },
            ),
            -1,
        );
    }
    chart_group.add(&io_row);
    root.append(&chart_group);

    // Closed-loop Printer Pipeline
    let pipe_group = adw::PreferencesGroup::builder()
        .title(s(snap, "printer-section-pipeline"))
        .description(format!(
            "{}\n{}\n{}\n{}",
            snap.printer_targen_cli,
            snap.printer_printtarg_cli,
            snap.printer_chartread_cli,
            snap.printer_colprof_cli
        ))
        .build();
    let p_bar = wrap_row();
    p_bar.insert(
        &action_btn(
            s(snap, "printer-step-targen"),
            false,
            ctrl,
            refresh,
            UiCommand::StartLivePrinterTargen,
        ),
        -1,
    );
    p_bar.insert(
        &action_btn(
            s(snap, "printer-step-printtarg"),
            false,
            ctrl,
            refresh,
            UiCommand::StartLivePrinterPrinttarg,
        ),
        -1,
    );
    p_bar.insert(
        &action_btn(
            s(snap, "printer-step-chartread"),
            false,
            ctrl,
            refresh,
            UiCommand::StartLiveChartread,
        ),
        -1,
    );
    p_bar.insert(
        &action_btn(
            s(snap, "printer-step-colprof"),
            false,
            ctrl,
            refresh,
            UiCommand::StartLivePrinterColprof,
        ),
        -1,
    );
    pipe_group.add(&p_bar);
    root.append(&pipe_group);

    // Strip Workbench
    let strip_group = adw::PreferencesGroup::builder()
        .title(s(snap, "printer-section-workbench"))
        .description(format!(
            "Row {} ({}/{}) · {}",
            snap.printer_active_row_label,
            snap.printer_completed_rows,
            snap.printer_rows_per_page,
            snap.printer_status_note
                .as_deref()
                .unwrap_or(s(snap, "printer-resume-note"))
        ))
        .build();

    let strip_dl = ctrl
        .borrow()
        .build_chart(ChartKind::PrinterStrips, 680.0, 210.0);
    strip_group.add(&chart_widget(strip_dl, 500, 190));

    let act_row = wrap_row();
    act_row.set_margin_top(8);
    act_row.insert(
        &action_btn(
            s(snap, "printer-action-scan-ok"),
            true,
            ctrl,
            refresh,
            UiCommand::PrinterSimulateStripPass,
        ),
        -1,
    );
    act_row.insert(
        &action_btn(
            s(snap, "printer-action-scan-err"),
            false,
            ctrl,
            refresh,
            UiCommand::PrinterSimulateStripSpeedError,
        ),
        -1,
    );
    act_row.insert(
        &action_btn(
            s(snap, "printer-action-white-tile"),
            false,
            ctrl,
            refresh,
            UiCommand::PrinterCalibrateWhiteTile,
        ),
        -1,
    );
    strip_group.add(&act_row);
    root.append(&strip_group);
}

fn build_scanner_view(
    root: &gtk::Box,
    win: &adw::ApplicationWindow,
    ctrl: &SharedCtrl,
    refresh: &RefreshFn,
    snap: &UiSnapshot,
) {
    let outliers = if snap.scanner_flagged_patches.is_empty() {
        "0".to_owned()
    } else {
        snap.scanner_flagged_patches.join(", ")
    };
    let target_group = adw::PreferencesGroup::builder()
        .title(s(snap, "scanner-section-target"))
        .description(format!(
            "{} ({}×{} {}b · clip {:.2}%) · {} · Margin {:.0}% · Zoom {:.0}% · Outliers: {}",
            snap.scanner_image_label,
            snap.scanner_image_width,
            snap.scanner_image_height,
            snap.scanner_image_bpp,
            snap.scanner_clip_pct,
            snap.scanner_target_cht,
            snap.scanner_inner_shrink * 100.0,
            snap.scanner_zoom * 100.0,
            outliers
        ))
        .build();

    let ctrl_row = wrap_row();
    {
        let c = Rc::clone(ctrl);
        let r = Rc::clone(refresh);
        ctrl_row.insert(
            &open_file_button(
                s(snap, "scanner-action-import-tiff"),
                true,
                s(snap, "scanner-action-import-tiff"),
                win,
                move |path| dispatch_and_refresh(&c, &r, UiCommand::ImportScannerTiff { path }),
            ),
            -1,
        );
    }
    {
        let c = Rc::clone(ctrl);
        let r = Rc::clone(refresh);
        ctrl_row.insert(
            &open_file_button(
                s(snap, "scanner-action-import-ref"),
                false,
                s(snap, "scanner-action-import-ref"),
                win,
                move |path| dispatch_and_refresh(&c, &r, UiCommand::SetScannerRefPath { path }),
            ),
            -1,
        );
    }
    for (lbl, k) in [
        ("IT8.7/2", "it8_7_2"),
        ("IT8.7/1", "it8_7_1"),
        ("ColorChecker 24", "cc24"),
        ("ColorChecker SG", "ccsg"),
    ] {
        ctrl_row.insert(
            &action_btn(
                lbl,
                false,
                ctrl,
                refresh,
                UiCommand::SetScannerTarget { kind: k.to_owned() },
            ),
            -1,
        );
    }
    ctrl_row.insert(
        &action_btn(
            s(snap, "scanner-zoom-in"),
            false,
            ctrl,
            refresh,
            UiCommand::ScannerZoomBy { factor: 1.25 },
        ),
        -1,
    );
    ctrl_row.insert(
        &action_btn(
            s(snap, "scanner-zoom-out"),
            false,
            ctrl,
            refresh,
            UiCommand::ScannerZoomBy { factor: 0.8 },
        ),
        -1,
    );
    ctrl_row.insert(
        &action_btn(
            s(snap, "scanner-margin-down"),
            false,
            ctrl,
            refresh,
            UiCommand::AdjustScannerShrink { delta: -0.05 },
        ),
        -1,
    );
    ctrl_row.insert(
        &action_btn(
            s(snap, "scanner-margin-up"),
            false,
            ctrl,
            refresh,
            UiCommand::AdjustScannerShrink { delta: 0.05 },
        ),
        -1,
    );
    ctrl_row.insert(
        &action_btn(
            s(snap, "scanner-action-reset-view"),
            false,
            ctrl,
            refresh,
            UiCommand::ScannerResetView,
        ),
        -1,
    );
    ctrl_row.insert(
        &action_btn(
            s(snap, "scanner-step-scanin"),
            false,
            ctrl,
            refresh,
            UiCommand::StartLiveScannerScanin,
        ),
        -1,
    );
    ctrl_row.insert(
        &action_btn(
            s(snap, "scanner-step-colprof"),
            false,
            ctrl,
            refresh,
            UiCommand::StartLiveScannerColprof,
        ),
        -1,
    );
    target_group.add(&ctrl_row);
    root.append(&target_group);

    // Interactive 16-bit RGBA viewport + transparent `.cht` vector overlay + GestureDrag + 2.5x Loupe
    let stage_w: i32 = 580;
    let stage_h: i32 = 360;
    let rgba = ctrl
        .borrow()
        .render_scanner_rgba(stage_w as u32, stage_h as u32);
    let bg_tex = rgba_to_texture(rgba, stage_w, stage_h);
    let pic = gtk::Picture::for_paintable(&bg_tex);
    pic.set_size_request(stage_w, stage_h);

    let overlay_dl =
        ctrl.borrow()
            .build_chart(ChartKind::ScannerOverlay, stage_w as f32, stage_h as f32);
    let draw_area = gtk::DrawingArea::builder()
        .content_width(stage_w)
        .content_height(stage_h)
        .build();
    draw_area.set_draw_func(move |_area, cr, _, _| {
        draw_list_on_cairo(cr, &overlay_dl);
    });

    // Continuous GestureDrag locking the nearest corner on drag_begin
    let drag = gtk::GestureDrag::new();
    let drag_state: Rc<RefCell<Option<(usize, f64, f64)>>> = Rc::new(RefCell::new(None));
    {
        let c = Rc::clone(ctrl);
        let ds = Rc::clone(&drag_state);
        drag.connect_drag_begin(move |_, start_x, start_y| {
            let (u, v) = c.borrow().state().scanner.viewport_to_norm(
                start_x as f32,
                start_y as f32,
                stage_w as f32,
                stage_h as f32,
            );
            let best_idx = {
                let st = c.borrow();
                let corners = st.state().scanner.corners_norm;
                corners
                    .iter()
                    .enumerate()
                    .min_by(|(_, a), (_, b)| {
                        let da = (a.0 - u).hypot(a.1 - v);
                        let db = (b.0 - u).hypot(b.1 - v);
                        da.total_cmp(&db)
                    })
                    .map(|(i, _)| i)
                    .unwrap_or(0)
            };
            *ds.borrow_mut() = Some((best_idx, start_x, start_y));
            c.borrow_mut().dispatch(UiCommand::ScannerMoveCorner {
                index: best_idx,
                u,
                v,
                dragging: true,
            });
        });
    }
    {
        let c = Rc::clone(ctrl);
        let r = Rc::clone(refresh);
        let ds = Rc::clone(&drag_state);
        drag.connect_drag_update(move |_, ox, oy| {
            if let Some((idx, sx, sy)) = *ds.borrow() {
                let (u, v) = c.borrow().state().scanner.viewport_to_norm(
                    (sx + ox) as f32,
                    (sy + oy) as f32,
                    stage_w as f32,
                    stage_h as f32,
                );
                dispatch_and_refresh(
                    &c,
                    &r,
                    UiCommand::ScannerMoveCorner {
                        index: idx,
                        u,
                        v,
                        dragging: true,
                    },
                );
            }
        });
    }
    {
        let c = Rc::clone(ctrl);
        let r = Rc::clone(refresh);
        let ds = Rc::clone(&drag_state);
        drag.connect_drag_end(move |_, _, _| {
            *ds.borrow_mut() = None;
            dispatch_and_refresh(&c, &r, UiCommand::ScannerEndDrag);
        });
    }
    draw_area.add_controller(drag);

    let overlay = gtk::Overlay::new();
    overlay.set_child(Some(&pic));
    overlay.add_overlay(&draw_area);

    let canvas_box = gtk::Box::new(gtk::Orientation::Horizontal, 16);
    canvas_box.append(&overlay);

    // 2.5x Loupe side panel
    let loupe_col = gtk::Box::new(gtk::Orientation::Vertical, 8);
    let corner_btns = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    for (idx, lbl) in ["TL", "TR", "BR", "BL"].into_iter().enumerate() {
        corner_btns.append(&action_btn(
            lbl,
            snap.scanner_active_corner == Some(idx),
            ctrl,
            refresh,
            UiCommand::ScannerSelectCorner { index: Some(idx) },
        ));
    }
    loupe_col.append(&corner_btns);
    if let Some(loupe_rgba) = ctrl.borrow().render_scanner_loupe_rgba(148) {
        let tex = rgba_to_texture(loupe_rgba, 148, 148);
        let lp = gtk::Picture::for_paintable(&tex);
        lp.set_size_request(148, 148);
        loupe_col.append(&gtk::Label::new(Some(s(snap, "scanner-loupe-label"))));
        loupe_col.append(&lp);
    }
    canvas_box.append(&loupe_col);
    root.append(&canvas_box);
}

fn build_spot_view(root: &gtk::Box, ctrl: &SharedCtrl, refresh: &RefreshFn, snap: &UiSnapshot) {
    let de_str = snap
        .spot_delta_e_ref
        .map(|d| format!("ΔE2000 {d:.2}"))
        .unwrap_or_else(|| s(snap, "spot-no-ref").to_owned());

    let group = adw::PreferencesGroup::builder()
        .title(s(snap, "spot-section-live"))
        .description(format!(
            "{:.1} cd/m² · {:.0} K · {:.0} Lux · {de_str} · XYZ ({:.2}, {:.2}, {:.2}) · Lab ({:.2}, {:.2}, {:.2})",
            snap.spot_xyz[1],
            snap.spot_cct_k,
            snap.spot_lux,
            snap.spot_xyz[0],
            snap.spot_xyz[1],
            snap.spot_xyz[2],
            snap.spot_lab[0],
            snap.spot_lab[1],
            snap.spot_lab[2]
        ))
        .build();

    let spd_dl = ctrl.borrow().build_chart(ChartKind::SpotSpd, 680.0, 180.0);
    group.add(&chart_widget(spd_dl, 500, 170));

    let row = wrap_row();
    row.set_margin_top(10);
    row.insert(
        &action_btn(
            s(snap, "spot-action-measure"),
            true,
            ctrl,
            refresh,
            UiCommand::SpotSimulateReading,
        ),
        -1,
    );
    row.insert(
        &action_btn(
            s(snap, "spot-action-set-ref"),
            false,
            ctrl,
            refresh,
            UiCommand::SpotSetReference,
        ),
        -1,
    );
    row.insert(
        &action_btn(
            if snap.spot_ambient_mode {
                s(snap, "spot-mode-ambient")
            } else {
                s(snap, "spot-mode-emissive")
            },
            false,
            ctrl,
            refresh,
            UiCommand::SpotToggleAmbient,
        ),
        -1,
    );
    row.insert(
        &action_btn(
            s(snap, "spot-action-run-live"),
            false,
            ctrl,
            refresh,
            UiCommand::StartLiveSpotread,
        ),
        -1,
    );
    group.add(&row);
    root.append(&group);
}

fn build_profiles_view(
    root: &gtk::Box,
    win: &adw::ApplicationWindow,
    ctrl: &SharedCtrl,
    refresh: &RefreshFn,
    snap: &UiSnapshot,
) {
    let dir_group = adw::PreferencesGroup::builder()
        .title(s(snap, "profiles-section-inspector"))
        .description(format!(
            "{} · {} / {} · {} B · VCGT {} · MHC2 {} · {:.1}% sRGB / {:.1}% P3",
            snap.profile_selected_label,
            snap.profile_class,
            snap.profile_color_space,
            snap.profile_size_bytes,
            if snap.profile_has_vcgt { "Yes" } else { "No" },
            if snap.profile_has_mhc2 { "Yes" } else { "No" },
            snap.profile_srgb_pct.unwrap_or(0.0),
            snap.profile_p3_pct.unwrap_or(0.0),
        ))
        .build();

    let btn_row = wrap_row();
    {
        let c = Rc::clone(ctrl);
        let r = Rc::clone(refresh);
        btn_row.insert(
            &open_file_button(
                s(snap, "profiles-action-import"),
                true,
                s(snap, "profiles-action-import"),
                win,
                move |path| dispatch_and_refresh(&c, &r, UiCommand::ImportProfile { path }),
            ),
            -1,
        );
    }
    {
        let c = Rc::clone(ctrl);
        let r = Rc::clone(refresh);
        btn_row.insert(
            &open_file_button(
                s(snap, "profiles-action-import-compare"),
                false,
                s(snap, "profiles-action-import-compare"),
                win,
                move |path| dispatch_and_refresh(&c, &r, UiCommand::ImportCompareProfile { path }),
            ),
            -1,
        );
    }
    btn_row.insert(
        &action_btn(
            s(snap, "profiles-action-compare-p3"),
            false,
            ctrl,
            refresh,
            UiCommand::SetCompareBuiltinP3,
        ),
        -1,
    );
    btn_row.insert(
        &action_btn(
            s(snap, "profiles-action-compare-srgb"),
            false,
            ctrl,
            refresh,
            UiCommand::SetCompareBuiltinSrgb,
        ),
        -1,
    );
    btn_row.insert(
        &action_btn(
            s(snap, "profiles-action-clear-compare"),
            false,
            ctrl,
            refresh,
            UiCommand::ClearCompareProfile,
        ),
        -1,
    );
    dir_group.add(&btn_row);
    root.append(&dir_group);

    let charts = gtk::Box::new(gtk::Orientation::Horizontal, 16);
    charts.set_homogeneous(true);
    charts.append(&chart_widget(
        ctrl.borrow()
            .build_chart(ChartKind::ProfileDualCie, 360.0, 230.0),
        300,
        220,
    ));
    charts.append(&chart_widget(
        ctrl.borrow()
            .build_chart(ChartKind::ProfileTrc, 360.0, 230.0),
        300,
        220,
    ));
    root.append(&charts);

    // Clickable System ICC Profiles
    if !snap.installed_profiles.is_empty() {
        let sys_group = adw::PreferencesGroup::builder()
            .title(s(snap, "profiles-section-dirs"))
            .build();
        for p in snap.installed_profiles.iter().take(12) {
            let name = std::path::Path::new(p)
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| p.clone());
            let row = adw::ActionRow::builder().title(&name).subtitle(p).build();
            row.add_suffix(&action_btn(
                s(snap, "profiles-section-inspector"),
                name == snap.profile_selected_label,
                ctrl,
                refresh,
                UiCommand::SelectSystemProfile { path: p.clone() },
            ));
            sys_group.add(&row);
        }
        root.append(&sys_group);
    }

    // Native OS / Wayland Compositor Deployment Group
    let plan = &snap.deploy_plan;
    let dep_group = adw::PreferencesGroup::builder()
        .title(s(snap, "profiles-section-deploy"))
        .description(format!("{} · {}", plan.backend_label, plan.notes))
        .build();
    let apply_row = adw::ActionRow::builder()
        .title(s(snap, "profiles-deploy-apply-cmd"))
        .subtitle(&plan.apply_command_preview)
        .build();
    apply_row.add_suffix(&action_btn(
        s(snap, "profiles-deploy-action"),
        true,
        ctrl,
        refresh,
        UiCommand::DeploySelectedProfile,
    ));
    dep_group.add(&apply_row);
    dep_group.add(
        &adw::ActionRow::builder()
            .title(s(snap, "profiles-deploy-bypass"))
            .subtitle(&plan.bypass_command_preview)
            .build(),
    );
    root.append(&dep_group);
}

fn build_instruments_view(
    root: &gtk::Box,
    win: &adw::ApplicationWindow,
    ctrl: &SharedCtrl,
    refresh: &RefreshFn,
    snap: &UiSnapshot,
) {
    let rt_group = adw::PreferencesGroup::builder()
        .title(s(snap, "instruments-section-runtime"))
        .description(&snap.argyll_manifest_summary)
        .build();

    let status_sub = if snap.installing_argyll {
        s(snap, "status-downloading")
    } else {
        s(snap, "settings-about-body")
    };
    let status_row = adw::ActionRow::builder()
        .title(&snap.argyll_status)
        .subtitle(status_sub)
        .build();
    status_row.add_suffix(&action_btn(
        s(snap, "instruments-action-download"),
        !snap.argyll_ready,
        ctrl,
        refresh,
        UiCommand::DownloadOfficialArgyll,
    ));
    {
        let c = Rc::clone(ctrl);
        let r = Rc::clone(refresh);
        status_row.add_suffix(&open_file_button(
            s(snap, "instruments-action-import-archive"),
            false,
            s(snap, "instruments-action-import-archive"),
            win,
            move |path| dispatch_and_refresh(&c, &r, UiCommand::ImportArgyllArchive { path }),
        ));
    }
    status_row.add_suffix(&action_btn(
        s(snap, "action-rescan"),
        false,
        ctrl,
        refresh,
        UiCommand::RescanEnvironment,
    ));
    rt_group.add(&status_row);
    root.append(&rt_group);

    // Wireless LAN patch server + native Cairo QR Canvas (no librsvg dependency!)
    let w_group = adw::PreferencesGroup::builder()
        .title(s(snap, "instruments-section-wireless"))
        .description(if snap.wireless_running {
            format!(
                "{} · {:.0}% · Seq #{}",
                snap.wireless_lan_url,
                snap.wireless_window_scale * 100.0,
                snap.wireless_sequence
            )
        } else {
            s(snap, "wireless-stopped").to_owned()
        })
        .build();

    let w_row = wrap_row();
    w_row.insert(
        &action_btn(
            if snap.wireless_running {
                s(snap, "wireless-stop")
            } else {
                s(snap, "wireless-start")
            },
            !snap.wireless_running,
            ctrl,
            refresh,
            if snap.wireless_running {
                UiCommand::StopWirelessServer
            } else {
                UiCommand::StartWirelessServer
            },
        ),
        -1,
    );
    if snap.wireless_running {
        for (key, r, g, b) in [
            ("wireless-patch-white", 1.0, 1.0, 1.0),
            ("wireless-patch-gray", 0.5, 0.5, 0.5),
            ("wireless-patch-red", 1.0, 0.0, 0.0),
        ] {
            w_row.insert(
                &action_btn(
                    s(snap, key),
                    false,
                    ctrl,
                    refresh,
                    UiCommand::SetWirelessPatchColor { r, g, b },
                ),
                -1,
            );
        }
    }
    w_group.add(&w_row);
    if snap.wireless_running {
        let qr_dl = ctrl
            .borrow()
            .build_chart(ChartKind::WirelessQr, 168.0, 168.0);
        let qr_widget = chart_widget(qr_dl, 168, 168);
        qr_widget.set_hexpand(false);
        qr_widget.set_halign(gtk::Align::Start);
        qr_widget.set_margin_top(10);
        w_group.add(&qr_widget);
    }
    root.append(&w_group);

    // USB Instruments & udev permissions
    let usb_group = adw::PreferencesGroup::builder()
        .title(s(snap, "instruments-section-usb"))
        .build();
    if snap.usb_instruments.is_empty() {
        usb_group.add(
            &adw::ActionRow::builder()
                .title(s(snap, "instruments-usb-empty"))
                .build(),
        );
    } else {
        for dev in &snap.usb_instruments {
            let sub = dev.remediation_hint.as_deref().unwrap_or(&dev.device_path);
            usb_group.add(
                &adw::ActionRow::builder()
                    .title(format!(
                        "{} ({:04x}:{:04x}) · {}",
                        dev.vendor_name, dev.vid, dev.pid, dev.access
                    ))
                    .subtitle(sub)
                    .build(),
            );
        }
    }
    root.append(&usb_group);
}
