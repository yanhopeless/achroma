//! Genuine GNOME HIG / Libadwaita 1.5 views featuring:
//! - Top KPI Summary Strips & native `AdwComboRow` / `AdwSpinRow` / `AdwSwitchRow` form controls
//! - Display segmented sub-tabs (`Calibrate & Verify` | `Uniformity 9/25-pt`) + 1-Click Auto Wizard
//! - Profiles segmented sub-tabs (`ICC Inspector & Compare` | `3D LUT .cube Export`)
//! - Spot Measured|Reference split color swatch, xy/u'v', CRI Ra/R9, ambient lux advice
//! - Scanner Drag-Corners vs Pan-Canvas toggle inside a localized neutral surround
//! - Printer click-any-row-to-rescan strip workbench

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

fn kpi_strip(items: &[(&str, String)]) -> gtk::Box {
    let row = gtk::Box::new(gtk::Orientation::Horizontal, 10);
    row.set_homogeneous(true);
    for (title, value) in items {
        let card = gtk::Box::new(gtk::Orientation::Vertical, 4);
        card.add_css_class("card");
        card.add_css_class("kpi-card");
        let lbl_t = gtk::Label::new(Some(title));
        lbl_t.set_halign(gtk::Align::Start);
        lbl_t.add_css_class("caption");
        lbl_t.add_css_class("dim-label");
        let lbl_v = gtk::Label::new(Some(value));
        lbl_v.set_halign(gtk::Align::Start);
        lbl_v.add_css_class("title-3");
        card.append(&lbl_t);
        card.append(&lbl_v);
        row.append(&card);
    }
    row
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
    body.add_css_class("neutral-stage");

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
    let container = gtk::Box::new(gtk::Orientation::Vertical, 18);
    container.set_margin_top(18);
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
        .maximum_size(1020)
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
    // Segmented Sub-Tab Bar: [Calibrate & Verify | Uniformity Test]
    let sub_bar = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    sub_bar.add_css_class("linked");
    sub_bar.set_halign(gtk::Align::Start);
    sub_bar.append(&action_btn(
        s(snap, "display-subtab-calibrate"),
        snap.display_subtab != "uniformity",
        ctrl,
        refresh,
        UiCommand::SetDisplaySubtab {
            tab: "calibrate".into(),
        },
    ));
    sub_bar.append(&action_btn(
        s(snap, "display-subtab-uniformity"),
        snap.display_subtab == "uniformity",
        ctrl,
        refresh,
        UiCommand::SetDisplaySubtab {
            tab: "uniformity".into(),
        },
    ));
    root.append(&sub_bar);

    // Top KPI Summary Strip
    root.append(&kpi_strip(&[
        (
            s(snap, "display-select-monitor"),
            snap.primary_display.clone(),
        ),
        (
            s(snap, "hud-luminance"),
            format!("{:.1} cd/m²", snap.tuning_luminance_nits),
        ),
        (s(snap, "hud-cct"), format!("{:.0} K", snap.tuning_cct_k)),
        (
            "ΔE2000",
            format!(
                "{:.2} ({})",
                snap.verify_mean_de,
                if snap.verify_passed {
                    s(snap, "verify-pass")
                } else {
                    s(snap, "verify-fail")
                }
            ),
        ),
        (
            "Gamut",
            format!(
                "{:.1}% sRGB / {:.1}% P3",
                snap.srgb_coverage_pct, snap.p3_coverage_pct
            ),
        ),
    ]));

    if snap.display_subtab == "uniformity" {
        build_uniformity_subview(root, ctrl, refresh, snap);
        return;
    }

    // 1. One-Click Auto Closed-Loop Calibration Wizard
    let wiz_group = adw::PreferencesGroup::builder()
        .title(s(snap, "display-section-wizard"))
        .description(
            snap.active_prompt
                .as_deref()
                .or(snap.active_job_dir.as_deref())
                .unwrap_or(s(snap, "display-breadcrumb")),
        )
        .build();

    let prog = gtk::ProgressBar::new();
    prog.set_fraction(f64::from(snap.auto_cal_step_index) / 5.0);
    prog.set_show_text(true);
    prog.set_text(Some(&format!(
        "Step {} / 5 · {}",
        snap.auto_cal_step_index, snap.auto_cal_stage
    )));
    wiz_group.add(&prog);

    let skip_osd_row = adw::SwitchRow::builder()
        .title(s(snap, "display-wizard-skip-osd"))
        .active(snap.skip_osd_tuning)
        .build();
    {
        let c = Rc::clone(ctrl);
        let r = Rc::clone(refresh);
        skip_osd_row.connect_active_notify(move |sw| {
            let live = c.borrow().state().skip_osd_tuning;
            if sw.is_active() != live {
                dispatch_and_refresh(
                    &c,
                    &r,
                    UiCommand::SetSkipOsdTuning {
                        skip: sw.is_active(),
                    },
                );
            }
        });
    }
    wiz_group.add(&skip_osd_row);

    let auto_dep_row = adw::SwitchRow::builder()
        .title(s(snap, "display-wizard-auto-deploy"))
        .active(snap.auto_deploy_on_pass)
        .build();
    {
        let c = Rc::clone(ctrl);
        let r = Rc::clone(refresh);
        auto_dep_row.connect_active_notify(move |sw| {
            let live = c.borrow().state().auto_deploy_on_pass;
            if sw.is_active() != live {
                dispatch_and_refresh(
                    &c,
                    &r,
                    UiCommand::SetAutoDeployOnPass {
                        enabled: sw.is_active(),
                    },
                );
            }
        });
    }
    wiz_group.add(&auto_dep_row);

    let wiz_btns = wrap_row();
    wiz_btns.set_margin_top(8);
    wiz_btns.insert(
        &action_btn(
            s(snap, "display-wizard-start"),
            !snap.live_job_running,
            ctrl,
            refresh,
            UiCommand::StartAutoCalibration,
        ),
        -1,
    );
    if snap.auto_cal_stage == "osd_confirm" {
        wiz_btns.insert(
            &action_btn(
                s(snap, "display-wizard-osd-done"),
                true,
                ctrl,
                refresh,
                UiCommand::ConfirmOsdTuningDone,
            ),
            -1,
        );
    }
    let hud_btn = gtk::Button::with_label(s(snap, "display-action-hud"));
    {
        let win_h = win.clone();
        let c = Rc::clone(ctrl);
        let r = Rc::clone(refresh);
        hud_btn.connect_clicked(move |_| show_tuning_hud_dialog(&win_h, &c, &r));
    }
    wiz_btns.insert(&hud_btn, -1);
    if snap.live_job_running {
        let cancel_btn = action_btn(
            s(snap, "display-wizard-cancel"),
            false,
            ctrl,
            refresh,
            UiCommand::CancelAutoCalibration,
        );
        cancel_btn.add_css_class("destructive-action");
        wiz_btns.insert(&cancel_btn, -1);
    }
    wiz_group.add(&wiz_btns);
    root.append(&wiz_group);

    // 2. Native Libadwaita Form Controls for Display & Exact Targets (`AdwComboRow`, `AdwSpinRow`)
    let target_group = adw::PreferencesGroup::builder()
        .title(s(snap, "display-section-target"))
        .description(&snap.dispcal_cli)
        .build();

    if snap.displays.len() > 1 {
        let mon_labels: Vec<String> = snap
            .displays
            .iter()
            .map(|d| format!("{} ({})", d.model_name, d.connector))
            .collect();
        let mon_refs: Vec<&str> = mon_labels.iter().map(String::as_str).collect();
        let mon_model = gtk::StringList::new(&mon_refs);
        let mon_row = adw::ComboRow::builder()
            .title(s(snap, "display-select-monitor"))
            .model(&mon_model)
            .selected(snap.selected_display_index as u32)
            .build();
        let c = Rc::clone(ctrl);
        let r = Rc::clone(refresh);
        mon_row.connect_selected_notify(move |row| {
            let idx = row.selected() as usize;
            if idx != c.borrow().state().selected_display_index {
                dispatch_and_refresh(&c, &r, UiCommand::SelectDisplay { index: idx });
            }
        });
        target_group.add(&mon_row);
    }

    let preset_model = gtk::StringList::new(&[
        s(snap, "display-preset-srgb"),
        s(snap, "display-preset-p3"),
        s(snap, "display-preset-softproof"),
        s(snap, "display-preset-native"),
    ]);
    let preset_row = adw::ComboRow::builder()
        .title(s(snap, "display-section-target"))
        .model(&preset_model)
        .selected(match snap.preset.as_str() {
            "display_p3" => 1,
            "soft_proof_d50" => 2,
            "native" => 3,
            _ => 0,
        })
        .build();
    {
        let c = Rc::clone(ctrl);
        let r = Rc::clone(refresh);
        preset_row.connect_selected_notify(move |row| {
            let p = match row.selected() {
                1 => "display_p3",
                2 => "soft_proof_d50",
                3 => "native",
                _ => "srgb_d65",
            };
            if c.borrow().snapshot().preset != p {
                dispatch_and_refresh(
                    &c,
                    &r,
                    UiCommand::ApplyDisplayPreset {
                        preset: p.to_owned(),
                    },
                );
            }
        });
    }
    target_group.add(&preset_row);

    // Exact White Point Kelvin SpinRow
    let wp_adj = gtk::Adjustment::new(
        f64::from(snap.display_white_point_k.unwrap_or(6500)),
        3000.0,
        10000.0,
        100.0,
        500.0,
        0.0,
    );
    let wp_spin = adw::SpinRow::builder()
        .title(s(snap, "display-target-wp"))
        .adjustment(&wp_adj)
        .digits(0)
        .build();
    {
        let c = Rc::clone(ctrl);
        let r = Rc::clone(refresh);
        wp_spin.connect_value_notify(move |sp| {
            let k = sp.value().round() as u32;
            if c.borrow().state().display_args.white_point_kelvin != Some(k) {
                dispatch_and_refresh(&c, &r, UiCommand::SetDisplayWhitePoint { kelvin: Some(k) });
            }
        });
    }
    target_group.add(&wp_spin);

    // Exact Luminance SpinRow
    let lum_adj = gtk::Adjustment::new(
        f64::from(snap.display_luminance_nits.unwrap_or(120.0)),
        40.0,
        1000.0,
        5.0,
        20.0,
        0.0,
    );
    let lum_spin = adw::SpinRow::builder()
        .title(s(snap, "display-target-lum"))
        .adjustment(&lum_adj)
        .digits(0)
        .build();
    {
        let c = Rc::clone(ctrl);
        let r = Rc::clone(refresh);
        lum_spin.connect_value_notify(move |sp| {
            let n = sp.value() as f32;
            let live = c
                .borrow()
                .state()
                .display_args
                .white_level_nits
                .unwrap_or(0.0);
            if (live - n).abs() >= 1.0 {
                dispatch_and_refresh(&c, &r, UiCommand::SetDisplayLuminance { nits: Some(n) });
            }
        });
    }
    target_group.add(&lum_spin);

    // Tone Curve ComboRow
    let curve_model = gtk::StringList::new(&["Gamma 2.2", "sRGB", "L*", "BT.1886 (2.4)", "Native"]);
    let curve_row = adw::ComboRow::builder()
        .title(s(snap, "display-target-curve"))
        .model(&curve_model)
        .selected(match snap.display_tone_curve.as_str() {
            "srgb" => 1,
            "lstar" => 2,
            "bt1886" => 3,
            "native" => 4,
            _ => 0,
        })
        .build();
    {
        let c = Rc::clone(ctrl);
        let r = Rc::clone(refresh);
        curve_row.connect_selected_notify(move |row| {
            let code = match row.selected() {
                1 => "srgb",
                2 => "lstar",
                3 => "bt1886",
                4 => "native",
                _ => "gamma22",
            };
            if c.borrow().snapshot().display_tone_curve != code {
                dispatch_and_refresh(
                    &c,
                    &r,
                    UiCommand::SetDisplayToneCurve {
                        curve: code.to_owned(),
                    },
                );
            }
        });
    }
    target_group.add(&curve_row);

    // Quality ComboRow
    let qual_model = gtk::StringList::new(&[
        s(snap, "display-quality-low"),
        s(snap, "display-quality-medium"),
        s(snap, "display-quality-high"),
    ]);
    let qual_row = adw::ComboRow::builder()
        .title(s(snap, "display-target-quality"))
        .model(&qual_model)
        .selected(match snap.display_quality.as_str() {
            "low" => 0,
            "high" => 2,
            _ => 1,
        })
        .build();
    {
        let c = Rc::clone(ctrl);
        let r = Rc::clone(refresh);
        qual_row.connect_selected_notify(move |row| {
            let code = match row.selected() {
                0 => "low",
                2 => "high",
                _ => "medium",
            };
            if c.borrow().snapshot().display_quality != code {
                dispatch_and_refresh(
                    &c,
                    &r,
                    UiCommand::SetDisplayQuality {
                        quality: code.to_owned(),
                    },
                );
            }
        });
    }
    target_group.add(&qual_row);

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
    target_group.add(&oled_row);

    let ccss_row = adw::ActionRow::builder()
        .title(s(snap, "display-ccss-import"))
        .subtitle(
            snap.display_ccmx_summary
                .as_deref()
                .or(snap.display_ccss_path.as_deref())
                .unwrap_or("—"),
        )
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

    // Manual steps & Wayland native patch bridge
    let pipe_group = adw::PreferencesGroup::builder()
        .title(s(snap, "display-section-pipeline"))
        .build();
    let pipe_bar = wrap_row();
    for (key, cmd) in [
        ("display-step-dispcal", UiCommand::StartLiveDispcal),
        ("display-step-dispread", UiCommand::StartLiveDispread),
        ("display-step-colprof", UiCommand::StartLiveDisplayColprof),
        (
            "display-step-profcheck",
            UiCommand::StartLiveDisplayProfcheck,
        ),
    ] {
        pipe_bar.insert(&action_btn(s(snap, key), false, ctrl, refresh, cmd), -1);
    }
    pipe_group.add(&pipe_bar);
    root.append(&pipe_group);

    // Native Wayland Color Management Group
    let wl = &snap.wayland;
    let wl_desc = if wl.active && wl.has_color_management_v1 {
        format!(
            "{} · wp_color_manager_v1 v{} · {}",
            wl.compositor_label,
            wl.color_management_version,
            if wl.supports_10bit_shm {
                "10-bit SHM"
            } else {
                "8-bit SHM"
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
    root.append(&wl_group);

    // Adaptive Light/Dark CIE & TRC Charts
    let charts_row = gtk::Box::new(gtk::Orientation::Horizontal, 16);
    charts_row.set_homogeneous(true);
    charts_row.append(&chart_widget(
        ctrl.borrow()
            .build_chart(ChartKind::DisplayCie, 380.0, 240.0),
        320,
        230,
    ));
    charts_row.append(&chart_widget(
        ctrl.borrow()
            .build_chart(ChartKind::DisplayTrc, 380.0, 240.0),
        320,
        230,
    ));
    root.append(&charts_row);

    // Verification & History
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
    ver_group.add(&chart_widget(
        ctrl.borrow()
            .build_chart(ChartKind::DeltaEHeatmap, 720.0, 118.0),
        500,
        112,
    ));
    ver_group.add(&chart_widget(
        ctrl.borrow()
            .build_chart(ChartKind::HistoryTrend, 720.0, 140.0),
        500,
        132,
    ));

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
    root.append(&ver_group);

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
        ] {
            keys.insert(&action_btn(s(snap, key_ftl), false, ctrl, refresh, cmd), -1);
        }
        pty_group.add(&keys);
        root.append(&pty_group);
    }
}

fn build_uniformity_subview(
    root: &gtk::Box,
    ctrl: &SharedCtrl,
    refresh: &RefreshFn,
    snap: &UiSnapshot,
) {
    let group = adw::PreferencesGroup::builder()
        .title(s(snap, "uniformity-title"))
        .description(format!(
            "{} · Max Lum Δ {:.1}% · Max ΔE {:.2} · {}",
            s(snap, "uniformity-criterion"),
            snap.uniformity_max_lum_delta_pct,
            snap.uniformity_max_de,
            if snap.uniformity_passed {
                s(snap, "verify-pass")
            } else {
                s(snap, "verify-fail")
            }
        ))
        .build();

    let bar = wrap_row();
    bar.insert(
        &action_btn(
            s(snap, "uniformity-grid-9"),
            snap.uniformity_side == 3,
            ctrl,
            refresh,
            UiCommand::SetUniformityGridSize { side: 3 },
        ),
        -1,
    );
    bar.insert(
        &action_btn(
            s(snap, "uniformity-grid-25"),
            snap.uniformity_side == 5,
            ctrl,
            refresh,
            UiCommand::SetUniformityGridSize { side: 5 },
        ),
        -1,
    );
    bar.insert(
        &action_btn(
            s(snap, "uniformity-measure-cell"),
            true,
            ctrl,
            refresh,
            UiCommand::UniformityMeasureCell,
        ),
        -1,
    );
    bar.insert(
        &action_btn(
            s(snap, "uniformity-measure-demo"),
            false,
            ctrl,
            refresh,
            UiCommand::UniformityPopulateDemo,
        ),
        -1,
    );
    bar.insert(
        &action_btn(
            s(snap, "uniformity-reset"),
            false,
            ctrl,
            refresh,
            UiCommand::UniformityReset,
        ),
        -1,
    );
    group.add(&bar);

    let area = chart_widget(
        ctrl.borrow()
            .build_chart(ChartKind::DisplayUniformity, 680.0, 320.0),
        520,
        300,
    );
    let side = snap.uniformity_side.max(3);
    let click = gtk::GestureClick::new();
    {
        let c = Rc::clone(ctrl);
        let r = Rc::clone(refresh);
        let area_c = area.clone();
        click.connect_pressed(move |_, _, x, y| {
            let w = f64::from(area_c.width().max(1));
            let h = f64::from(area_c.height().max(1));
            let col = ((x / w) * f64::from(side))
                .floor()
                .clamp(0.0, f64::from(side - 1)) as u8;
            let row = ((y / h) * f64::from(side))
                .floor()
                .clamp(0.0, f64::from(side - 1)) as u8;
            dispatch_and_refresh(&c, &r, UiCommand::UniformitySelectCell { row, col });
        });
    }
    area.add_controller(click);
    group.add(&area);
    root.append(&group);
}

fn build_printer_view(
    root: &gtk::Box,
    win: &adw::ApplicationWindow,
    ctrl: &SharedCtrl,
    refresh: &RefreshFn,
    snap: &UiSnapshot,
) {
    root.append(&kpi_strip(&[
        (
            s(snap, "printer-paper-size"),
            snap.printer_paper_size.clone(),
        ),
        ("Space", snap.printer_color_space.clone()),
        (
            "Patches",
            format!("{} ({}p)", snap.printer_total_patches, snap.printer_pages),
        ),
        (
            "Progress",
            format!(
                "Row {} ({}/{})",
                snap.printer_active_row_label,
                snap.printer_completed_rows,
                snap.printer_rows_per_page
            ),
        ),
    ]));

    let chart_group = adw::PreferencesGroup::builder()
        .title(s(snap, "printer-section-chart"))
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

    let paper_model = gtk::StringList::new(&["A4", "Letter", "A3"]);
    let paper_row = adw::ComboRow::builder()
        .title(s(snap, "printer-paper-size"))
        .model(&paper_model)
        .selected(match snap.printer_paper_size.as_str() {
            "Letter" => 1,
            "A3" => 2,
            _ => 0,
        })
        .build();
    {
        let c = Rc::clone(ctrl);
        let r = Rc::clone(refresh);
        paper_row.connect_selected_notify(move |row| {
            let p = match row.selected() {
                1 => "Letter",
                2 => "A3",
                _ => "A4",
            };
            if c.borrow().state().printer.paper_size != p {
                dispatch_and_refresh(&c, &r, UiCommand::SetPrinterPaperSize { paper: p.into() });
            }
        });
    }
    chart_group.add(&paper_row);

    let cs_model = gtk::StringList::new(&["RGB", "CMYK", "Grayscale"]);
    let cs_row = adw::ComboRow::builder()
        .title("Color Space")
        .model(&cs_model)
        .selected(
            match snap.printer_color_space.to_ascii_lowercase().as_str() {
                "cmyk" => 1,
                "grayscale" => 2,
                _ => 0,
            },
        )
        .build();
    {
        let c = Rc::clone(ctrl);
        let r = Rc::clone(refresh);
        cs_row.connect_selected_notify(move |row| {
            let sp = match row.selected() {
                1 => "cmyk",
                2 => "gray",
                _ => "rgb",
            };
            if !c
                .borrow()
                .snapshot()
                .printer_color_space
                .eq_ignore_ascii_case(sp)
            {
                dispatch_and_refresh(&c, &r, UiCommand::SetPrinterColorSpace { space: sp.into() });
            }
        });
    }
    chart_group.add(&cs_row);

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

    // Strip Workbench with click-any-row-to-rescan!
    let strip_group = adw::PreferencesGroup::builder()
        .title(s(snap, "printer-section-workbench"))
        .description(
            snap.printer_status_note
                .as_deref()
                .unwrap_or(s(snap, "printer-rescan-row-hint")),
        )
        .build();

    let strip_area = chart_widget(
        ctrl.borrow()
            .build_chart(ChartKind::PrinterStrips, 700.0, 220.0),
        520,
        210,
    );
    let total_rows = snap.printer_rows_per_page.clamp(1, 24);
    let click = gtk::GestureClick::new();
    {
        let c = Rc::clone(ctrl);
        let r = Rc::clone(refresh);
        let area_c = strip_area.clone();
        click.connect_pressed(move |_, _, _, y| {
            let h = f64::from(area_c.height().max(1));
            let row = ((y / h) * f64::from(total_rows))
                .floor()
                .clamp(0.0, f64::from(total_rows - 1)) as u32;
            dispatch_and_refresh(&c, &r, UiCommand::PrinterSelectRowForRescan { row });
        });
    }
    strip_area.add_controller(click);
    strip_group.add(&strip_area);

    let act_row = wrap_row();
    act_row.set_margin_top(8);
    for (key, suggested, cmd) in [
        (
            "printer-action-scan-ok",
            true,
            UiCommand::PrinterSimulateStripPass,
        ),
        (
            "printer-action-scan-err",
            false,
            UiCommand::PrinterSimulateStripSpeedError,
        ),
        (
            "printer-action-white-tile",
            false,
            UiCommand::PrinterCalibrateWhiteTile,
        ),
        (
            "printer-step-targen",
            false,
            UiCommand::StartLivePrinterTargen,
        ),
        (
            "printer-step-printtarg",
            false,
            UiCommand::StartLivePrinterPrinttarg,
        ),
        (
            "printer-step-chartread",
            false,
            UiCommand::StartLiveChartread,
        ),
        (
            "printer-step-colprof",
            false,
            UiCommand::StartLivePrinterColprof,
        ),
    ] {
        act_row.insert(&action_btn(s(snap, key), suggested, ctrl, refresh, cmd), -1);
    }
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
    root.append(&kpi_strip(&[
        ("File", snap.scanner_image_label.clone()),
        (
            "Resolution",
            format!(
                "{}×{} ({}-bit)",
                snap.scanner_image_width, snap.scanner_image_height, snap.scanner_image_bpp
            ),
        ),
        (
            "Zoom / Margin",
            format!(
                "{:.0}% / {:.0}%",
                snap.scanner_zoom * 100.0,
                snap.scanner_inner_shrink * 100.0
            ),
        ),
        ("Outliers", outliers),
    ]));

    let target_group = adw::PreferencesGroup::builder()
        .title(s(snap, "scanner-section-target"))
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
    ctrl_row.insert(
        &action_btn(
            s(snap, "scanner-mode-corners"),
            !snap.scanner_pan_mode,
            ctrl,
            refresh,
            UiCommand::ScannerSetPanMode { pan_mode: false },
        ),
        -1,
    );
    ctrl_row.insert(
        &action_btn(
            s(snap, "scanner-mode-pan"),
            snap.scanner_pan_mode,
            ctrl,
            refresh,
            UiCommand::ScannerSetPanMode { pan_mode: true },
        ),
        -1,
    );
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

    // Localized neutral-gray viewport stage (never forces global window dark!)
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

    type ScannerDragTuple = (usize, f64, f64, f64, f64);
    let drag = gtk::GestureDrag::new();
    let drag_state: Rc<RefCell<Option<ScannerDragTuple>>> = Rc::new(RefCell::new(None));
    let pan_mode = snap.scanner_pan_mode;
    {
        let c = Rc::clone(ctrl);
        let ds = Rc::clone(&drag_state);
        drag.connect_drag_begin(move |_, start_x, start_y| {
            if pan_mode {
                *ds.borrow_mut() = Some((0, start_x, start_y, 0.0, 0.0));
                return;
            }
            let (u, v) = c.borrow().state().scanner.viewport_to_norm(
                start_x as f32,
                start_y as f32,
                stage_w as f32,
                stage_h as f32,
            );
            let best_idx = {
                let st = c.borrow();
                st.state()
                    .scanner
                    .corners_norm
                    .iter()
                    .enumerate()
                    .min_by(|(_, a), (_, b)| {
                        (a.0 - u)
                            .hypot(a.1 - v)
                            .total_cmp(&(b.0 - u).hypot(b.1 - v))
                    })
                    .map(|(i, _)| i)
                    .unwrap_or(0)
            };
            *ds.borrow_mut() = Some((best_idx, start_x, start_y, 0.0, 0.0));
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
            let mut slot = ds.borrow_mut();
            if let Some((idx, sx, sy, last_ox, last_oy)) = *slot {
                if pan_mode {
                    let zoom = c.borrow().state().scanner.zoom.max(1.0);
                    let du = -((ox - last_ox) as f32 / stage_w as f32) / zoom;
                    let dv = -((oy - last_oy) as f32 / stage_h as f32) / zoom;
                    *slot = Some((idx, sx, sy, ox, oy));
                    drop(slot);
                    dispatch_and_refresh(&c, &r, UiCommand::ScannerPanBy { du, dv });
                } else {
                    let (u, v) = c.borrow().state().scanner.viewport_to_norm(
                        (sx + ox) as f32,
                        (sy + oy) as f32,
                        stage_w as f32,
                        stage_h as f32,
                    );
                    drop(slot);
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
            }
        });
    }
    {
        let c = Rc::clone(ctrl);
        let r = Rc::clone(refresh);
        let ds = Rc::clone(&drag_state);
        drag.connect_drag_end(move |_, _, _| {
            *ds.borrow_mut() = None;
            if !pan_mode {
                dispatch_and_refresh(&c, &r, UiCommand::ScannerEndDrag);
            }
        });
    }
    draw_area.add_controller(drag);

    let overlay = gtk::Overlay::new();
    overlay.set_child(Some(&pic));
    overlay.add_overlay(&draw_area);

    let canvas_box = gtk::Box::new(gtk::Orientation::Horizontal, 16);
    canvas_box.add_css_class("neutral-stage");
    canvas_box.append(&overlay);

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
        .map(|d| format!("{d:.2}"))
        .unwrap_or_else(|| "—".to_owned());

    // Top KPI Strip
    root.append(&kpi_strip(&[
        (
            s(snap, "spot-luminance"),
            format!("{:.1} cd/m²", snap.spot_xyz[1]),
        ),
        (s(snap, "spot-cct"), format!("{:.0} K", snap.spot_cct_k)),
        ("Lux", format!("{:.0} lx", snap.spot_lux)),
        (s(snap, "spot-de"), de_str),
        (
            s(snap, "spot-cri"),
            format!("Ra {:.0} · R9 {:.0}", snap.spot_cri_ra, snap.spot_cri_r9),
        ),
    ]));

    // Measured | Reference Split Color Swatch inside localized neutral surround
    let swatch_area = gtk::DrawingArea::builder()
        .content_width(680)
        .content_height(64)
        .hexpand(true)
        .build();
    let m_rgb = snap.spot_swatch_rgb;
    let r_rgb = snap.spot_ref_swatch_rgb.unwrap_or(m_rgb);
    let m_lbl = s(snap, "spot-swatch-measured").to_owned();
    let r_lbl = s(snap, "spot-swatch-reference").to_owned();
    swatch_area.set_draw_func(move |_, cr, w, h| {
        let wf = f64::from(w);
        let hf = f64::from(h);
        cr.set_source_rgb(
            f64::from(m_rgb[0]) / 255.0,
            f64::from(m_rgb[1]) / 255.0,
            f64::from(m_rgb[2]) / 255.0,
        );
        cr.rectangle(0.0, 0.0, wf * 0.5, hf);
        let _ = cr.fill();
        cr.set_source_rgb(
            f64::from(r_rgb[0]) / 255.0,
            f64::from(r_rgb[1]) / 255.0,
            f64::from(r_rgb[2]) / 255.0,
        );
        cr.rectangle(wf * 0.5, 0.0, wf * 0.5, hf);
        let _ = cr.fill();
        cr.set_source_rgb(0.12, 0.12, 0.12);
        cr.set_font_size(12.0);
        cr.move_to(12.0, hf * 0.55);
        let _ = cr.show_text(&m_lbl);
        cr.move_to(wf * 0.5 + 12.0, hf * 0.55);
        let _ = cr.show_text(&r_lbl);
    });
    let swatch_frame = gtk::Box::new(gtk::Orientation::Vertical, 0);
    swatch_frame.add_css_class("neutral-stage");
    swatch_frame.append(&swatch_area);
    root.append(&swatch_frame);

    let group = adw::PreferencesGroup::builder()
        .title(s(snap, "spot-section-live"))
        .description(format!(
            "xy ({:.4}, {:.4}) · u'v' ({:.4}, {:.4}) · XYZ ({:.1}, {:.1}, {:.1}) · Lab ({:.1}, {:.1}, {:.1})",
            snap.spot_xy[0],
            snap.spot_xy[1],
            snap.spot_uv[0],
            snap.spot_uv[1],
            snap.spot_xyz[0],
            snap.spot_xyz[1],
            snap.spot_xyz[2],
            snap.spot_lab[0],
            snap.spot_lab[1],
            snap.spot_lab[2]
        ))
        .build();

    group.add(&chart_widget(
        ctrl.borrow().build_chart(ChartKind::SpotSpd, 720.0, 210.0),
        520,
        200,
    ));

    let advice_row = adw::ActionRow::builder()
        .title(s(snap, "spot-ambient-advice"))
        .subtitle(format!("{:.0} cd/m²", snap.spot_recommended_nits))
        .build();
    advice_row.add_suffix(&action_btn(
        s(snap, "spot-apply-recommended"),
        false,
        ctrl,
        refresh,
        UiCommand::ApplyRecommendedLuminance,
    ));
    group.add(&advice_row);

    let cont_row = adw::SwitchRow::builder()
        .title(s(snap, "spot-continuous"))
        .active(snap.spot_continuous_mode)
        .build();
    {
        let c = Rc::clone(ctrl);
        let r = Rc::clone(refresh);
        cont_row.connect_active_notify(move |sw| {
            let live = c.borrow().state().spot.continuous_mode;
            if sw.is_active() != live {
                dispatch_and_refresh(&c, &r, UiCommand::SpotToggleContinuous);
            }
        });
    }
    group.add(&cont_row);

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
    // Segmented Sub-Tab Bar: [ICC Inspector & Compare | 3D LUT (.cube) Export]
    let sub_bar = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    sub_bar.add_css_class("linked");
    sub_bar.set_halign(gtk::Align::Start);
    sub_bar.append(&action_btn(
        s(snap, "profiles-subtab-inspector"),
        snap.profiles_subtab != "lut3d",
        ctrl,
        refresh,
        UiCommand::SetProfilesSubtab {
            tab: "inspector".into(),
        },
    ));
    sub_bar.append(&action_btn(
        s(snap, "profiles-subtab-lut3d"),
        snap.profiles_subtab == "lut3d",
        ctrl,
        refresh,
        UiCommand::SetProfilesSubtab {
            tab: "lut3d".into(),
        },
    ));
    root.append(&sub_bar);

    if snap.profiles_subtab == "lut3d" {
        let lut_group = adw::PreferencesGroup::builder()
            .title(s(snap, "profiles-section-lut3d"))
            .description(s(snap, "profiles-lut-note"))
            .build();

        let src_model =
            gtk::StringList::new(&["Rec.709 (BT.1886)", "sRGB", "Display P3", "Rec.2020"]);
        let src_row = adw::ComboRow::builder()
            .title(s(snap, "profiles-lut-source"))
            .model(&src_model)
            .selected(match snap.lut_source_space.as_str() {
                "srgb" => 1,
                "display_p3" => 2,
                "rec2020" => 3,
                _ => 0,
            })
            .build();
        {
            let c = Rc::clone(ctrl);
            let r = Rc::clone(refresh);
            src_row.connect_selected_notify(move |row| {
                let sp = match row.selected() {
                    1 => "srgb",
                    2 => "display_p3",
                    3 => "rec2020",
                    _ => "rec709",
                };
                if c.borrow().snapshot().lut_source_space != sp {
                    dispatch_and_refresh(&c, &r, UiCommand::SetLutSourceSpace { space: sp.into() });
                }
            });
        }
        lut_group.add(&src_row);

        let grid_model = gtk::StringList::new(&["17×17×17", "33×33×33", "65×65×65"]);
        let grid_row = adw::ComboRow::builder()
            .title(s(snap, "profiles-lut-grid"))
            .model(&grid_model)
            .selected(match snap.lut_grid_size {
                17 => 0,
                65 => 2,
                _ => 1,
            })
            .build();
        {
            let c = Rc::clone(ctrl);
            let r = Rc::clone(refresh);
            grid_row.connect_selected_notify(move |row| {
                let sz = match row.selected() {
                    0 => 17,
                    2 => 65,
                    _ => 33,
                };
                if c.borrow().state().lut3d.grid_size != sz {
                    dispatch_and_refresh(&c, &r, UiCommand::SetLutGridSize { size: sz });
                }
            });
        }
        lut_group.add(&grid_row);

        let intent_model = gtk::StringList::new(&[
            "Perceptual",
            "Relative Colorimetric",
            "Absolute Colorimetric",
        ]);
        let intent_row = adw::ComboRow::builder()
            .title(s(snap, "profiles-lut-intent"))
            .model(&intent_model)
            .selected(match snap.lut_intent.as_str() {
                "perceptual" => 0,
                "absolute" => 2,
                _ => 1,
            })
            .build();
        {
            let c = Rc::clone(ctrl);
            let r = Rc::clone(refresh);
            intent_row.connect_selected_notify(move |row| {
                let intent = match row.selected() {
                    0 => "perceptual",
                    2 => "absolute",
                    _ => "relative",
                };
                if c.borrow().snapshot().lut_intent != intent {
                    dispatch_and_refresh(
                        &c,
                        &r,
                        UiCommand::SetLutIntent {
                            intent: intent.into(),
                        },
                    );
                }
            });
        }
        lut_group.add(&intent_row);

        let exp_row = adw::ActionRow::builder()
            .title(&snap.profile_selected_label)
            .subtitle(format!("{}³ .cube", snap.lut_grid_size))
            .build();
        {
            let c = Rc::clone(ctrl);
            let r = Rc::clone(refresh);
            exp_row.add_suffix(&save_file_button(
                s(snap, "profiles-lut-export"),
                true,
                s(snap, "profiles-lut-export"),
                &format!(
                    "achroma_{}_{}.cube",
                    snap.lut_source_space, snap.lut_grid_size
                ),
                win,
                move |path| dispatch_and_refresh(&c, &r, UiCommand::ExportCubeLut { path }),
            ));
        }
        lut_group.add(&exp_row);
        root.append(&lut_group);
        return;
    }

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
            .build_chart(ChartKind::ProfileDualCie, 380.0, 240.0),
        320,
        230,
    ));
    charts.append(&chart_widget(
        ctrl.borrow()
            .build_chart(ChartKind::ProfileTrc, 380.0, 240.0),
        320,
        230,
    ));
    root.append(&charts);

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
