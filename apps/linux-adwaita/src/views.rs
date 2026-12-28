//! Genuine GNOME HIG / Libadwaita 1.5 views redesigned for instrument-grade visual clarity
//! and rock-solid GTK4 event handling:
//! - Compact 4-column ellipsizing KPI Grid (zero horizontal overflow at any window width)
//! - Deferred idle UI rebuilds for ComboRow/SwitchRow/EntryRow (never tears down popovers mid-click)
//! - Non-destructive SpinRow live updates (type or hold +/- freely without losing focus)
//! - 60fps in-place Scanner corner drag & canvas pan (never destroys GestureDrag on move)
//! - 1:1 pixel-native live Cairo DrawList charts (zero stretched fonts or circles)

use crate::canvas::{draw_list_on_cairo, live_chart_widget, rgba_to_texture};
use achroma_charts::DrawList;
use achroma_ffi::{AchromaController, ChartKind, UiCommand, UiSnapshot};
use adw::prelude::*;
use gtk::{cairo, gio, glib, pango};
use std::cell::RefCell;
use std::rc::Rc;

pub type SharedCtrl = Rc<RefCell<AchromaController>>;
pub type RefreshFn = Rc<dyn Fn()>;

fn s<'a>(snap: &'a UiSnapshot, key: &'a str) -> &'a str {
    snap.strings.get(key).map(|v| v.as_str()).unwrap_or(key)
}

/// Escapes `&`, `<`, `>` for Libadwaita rows & groups whose title/subtitle/description parse Pango markup.
fn esc(text: &str) -> glib::GString {
    glib::markup_escape_text(text)
}

/// Dispatches a command and schedules page rebuild on the next GLib idle tick so GTK4
/// always finishes closing popovers, switch animations, and pointer grabs cleanly first.
fn dispatch_deferred(ctrl: &SharedCtrl, refresh: &RefreshFn, cmd: UiCommand) {
    ctrl.borrow_mut().dispatch(cmd);
    let r = Rc::clone(refresh);
    glib::idle_add_local_once(move || r());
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
        dispatch_deferred(&c, &r, cmd.clone());
    });
    btn
}

/// Clean natural-width horizontal button bar (replaces stretched GtkFlowBox bricks).
fn button_bar() -> gtk::Box {
    let bx = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    bx.set_halign(gtk::Align::Start);
    bx
}

/// Sleek segmented pill bar (elevated surface active state, never harsh orange bricks).
fn segmented_bar(
    items: &[(&str, bool, UiCommand)],
    ctrl: &SharedCtrl,
    refresh: &RefreshFn,
) -> gtk::Box {
    let bar = gtk::Box::new(gtk::Orientation::Horizontal, 2);
    bar.add_css_class("achroma-segbar");
    bar.set_halign(gtk::Align::Start);
    for (label, active, cmd) in items {
        let btn = gtk::Button::with_label(label);
        if *active {
            btn.add_css_class("seg-active");
        }
        let c = Rc::clone(ctrl);
        let r = Rc::clone(refresh);
        let cmd_c = cmd.clone();
        btn.connect_clicked(move |_| {
            dispatch_deferred(&c, &r, cmd_c.clone());
        });
        bar.append(&btn);
    }
    bar
}

/// Compact 4-column responsive KPI grid with guaranteed ellipsizing so long text NEVER
/// forces the window minimum width wider than the screen.
fn kpi_grid(items: &[(&str, String, Option<bool>)]) -> gtk::Grid {
    let grid = gtk::Grid::new();
    grid.set_column_homogeneous(true);
    grid.set_column_spacing(10);
    grid.set_row_spacing(10);
    grid.set_hexpand(true);

    for (idx, (title, value, status)) in items.iter().enumerate() {
        let card = gtk::Box::new(gtk::Orientation::Vertical, 4);
        card.add_css_class("achroma-kpi");
        card.set_hexpand(true);

        let lbl_t = gtk::Label::new(Some(title));
        lbl_t.set_halign(gtk::Align::Start);
        lbl_t.set_ellipsize(pango::EllipsizeMode::End);
        lbl_t.set_max_width_chars(18);
        lbl_t.add_css_class("caption");
        lbl_t.add_css_class("dim-label");

        let lbl_v = gtk::Label::new(Some(value));
        lbl_v.set_halign(gtk::Align::Start);
        lbl_v.set_ellipsize(pango::EllipsizeMode::End);
        lbl_v.set_max_width_chars(20);
        lbl_v.set_tooltip_text(Some(value));
        lbl_v.add_css_class("achroma-kpi-value");
        if let Some(passed) = status {
            lbl_v.add_css_class(if *passed {
                "status-pass"
            } else {
                "status-fail"
            });
        }

        card.append(&lbl_t);
        card.append(&lbl_v);
        grid.attach(&card, idx as i32, 0, 1, 1);
    }
    grid
}

/// Framed visual card for charts, heatmaps, and workflows (never stuffed inside ListBoxRows).
fn visual_card(title: &str, subtitle: Option<&str>) -> gtk::Box {
    let card = gtk::Box::new(gtk::Orientation::Vertical, 10);
    card.add_css_class("achroma-card");
    card.set_hexpand(true);

    let head = gtk::Box::new(gtk::Orientation::Vertical, 2);
    let lbl_t = gtk::Label::new(Some(title));
    lbl_t.set_halign(gtk::Align::Start);
    lbl_t.set_ellipsize(pango::EllipsizeMode::End);
    lbl_t.add_css_class("heading");
    head.append(&lbl_t);

    if let Some(sub) = subtitle
        && !sub.is_empty()
    {
        let lbl_s = gtk::Label::new(Some(sub));
        lbl_s.set_halign(gtk::Align::Start);
        lbl_s.set_ellipsize(pango::EllipsizeMode::End);
        lbl_s.set_tooltip_text(Some(sub));
        lbl_s.add_css_class("caption");
        lbl_s.add_css_class("dim-label");
        head.append(&lbl_s);
    }
    card.append(&head);
    card
}

fn wizard_stage_label(snap: &UiSnapshot) -> &str {
    let key = match snap.auto_cal_stage.as_str() {
        "dispcal" => "wizard-stage-dispcal",
        "osd_confirm" => "wizard-stage-osd-confirm",
        "dispread" => "wizard-stage-dispread",
        "colprof" => "wizard-stage-colprof",
        "profcheck" => "wizard-stage-profcheck",
        "deploying" => "wizard-stage-deploying",
        "completed" => "wizard-stage-completed",
        "failed" => "wizard-stage-failed",
        _ => "wizard-stage-idle",
    };
    s(snap, key)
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
    body.add_css_class("achroma-stage-dark");

    let summary = gtk::Label::new(Some(&format!(
        "{}: {:.1} cd/m²  ·  {}: {:.0} K  ·  {}: {:.2}",
        s(&snap, "hud-luminance"),
        snap.tuning_luminance_nits,
        s(&snap, "hud-cct"),
        snap.tuning_cct_k,
        s(&snap, "hud-de"),
        snap.tuning_delta_e,
    )));
    summary.set_halign(gtk::Align::Start);
    summary.add_css_class("heading");
    body.append(&summary);

    for (ch, offset) in [
        ("R", snap.tuning_r_pct),
        ("G", snap.tuning_g_pct),
        ("B", snap.tuning_b_pct),
    ] {
        let rbox = gtk::Box::new(gtk::Orientation::Horizontal, 12);
        let lbl = gtk::Label::new(Some(&format!("{ch}  {:+.1}%", offset)));
        lbl.set_width_chars(9);
        lbl.set_halign(gtk::Align::Start);
        let bar = gtk::ProgressBar::new();
        bar.set_fraction(((offset + 5.0) / 10.0).clamp(0.0, 1.0));
        bar.set_valign(gtk::Align::Center);
        bar.set_hexpand(true);
        rbox.append(&lbl);
        rbox.append(&bar);
        body.append(&rbox);
    }

    let pty_row = button_bar();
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
    container.set_margin_top(16);
    container.set_margin_bottom(28);
    container.set_margin_start(20);
    container.set_margin_end(20);

    match snap.route.as_str() {
        "printer" => build_printer_view(&container, win, ctrl, refresh, snap),
        "scanner" => build_scanner_view(&container, win, ctrl, refresh, snap),
        "spot" => build_spot_view(&container, ctrl, refresh, snap),
        "profiles" => build_profiles_view(&container, win, ctrl, refresh, snap),
        "instruments" => build_instruments_view(&container, win, ctrl, refresh, snap),
        _ => build_display_view(&container, win, ctrl, refresh, snap),
    }

    adw::Clamp::builder()
        .maximum_size(940)
        .tightening_threshold(620)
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
    // Top row: sleek segmented sub-tabs on left, active monitor pill on right
    let header_bar = gtk::Box::new(gtk::Orientation::Horizontal, 12);
    header_bar.append(&segmented_bar(
        &[
            (
                s(snap, "display-subtab-calibrate"),
                snap.display_subtab != "uniformity",
                UiCommand::SetDisplaySubtab {
                    tab: "calibrate".into(),
                },
            ),
            (
                s(snap, "display-subtab-uniformity"),
                snap.display_subtab == "uniformity",
                UiCommand::SetDisplaySubtab {
                    tab: "uniformity".into(),
                },
            ),
        ],
        ctrl,
        refresh,
    ));

    let mon_lbl = gtk::Label::new(Some(&format!(
        "{} · {}",
        snap.primary_display,
        snap.connected_instrument
            .as_deref()
            .unwrap_or(s(snap, "wizard-stage-idle"))
    )));
    mon_lbl.set_hexpand(true);
    mon_lbl.set_halign(gtk::Align::End);
    mon_lbl.set_ellipsize(pango::EllipsizeMode::End);
    mon_lbl.add_css_class("caption");
    mon_lbl.add_css_class("dim-label");
    header_bar.append(&mon_lbl);
    root.append(&header_bar);

    // Compact 4-Column KPI Summary Strip
    root.append(&kpi_grid(&[
        (
            s(snap, "hud-luminance"),
            format!("{:.1} cd/m²", snap.tuning_luminance_nits),
            None,
        ),
        (
            s(snap, "hud-cct"),
            format!("{:.0} K", snap.tuning_cct_k),
            None,
        ),
        (
            "ΔE2000",
            format!(
                "{:.2} · {}",
                snap.verify_mean_de,
                if snap.verify_passed {
                    s(snap, "verify-pass")
                } else {
                    s(snap, "verify-fail")
                }
            ),
            Some(snap.verify_passed),
        ),
        (
            s(snap, "kpi-gamut"),
            format!(
                "{:.0}% sRGB · {:.0}% P3",
                snap.srgb_coverage_pct, snap.p3_coverage_pct
            ),
            None,
        ),
    ]));

    if snap.display_subtab == "uniformity" {
        build_uniformity_subview(root, ctrl, refresh, snap);
        return;
    }

    // 1. One-Click Auto Closed-Loop Calibration Card
    let wiz_card = visual_card(
        s(snap, "display-section-wizard"),
        Some(
            snap.active_prompt
                .as_deref()
                .or(snap.active_job_dir.as_deref())
                .unwrap_or(s(snap, "display-breadcrumb")),
        ),
    );

    let prog_row = gtk::Box::new(gtk::Orientation::Horizontal, 12);
    let prog = gtk::ProgressBar::new();
    prog.set_fraction(f64::from(snap.auto_cal_step_index) / 5.0);
    prog.set_hexpand(true);
    prog.set_valign(gtk::Align::Center);
    let stage_lbl = gtk::Label::new(Some(&format!(
        "{}/5 · {}",
        snap.auto_cal_step_index,
        wizard_stage_label(snap)
    )));
    stage_lbl.add_css_class("caption");
    stage_lbl.add_css_class("dim-label");
    prog_row.append(&prog);
    prog_row.append(&stage_lbl);
    wiz_card.append(&prog_row);

    let wiz_btns = button_bar();
    wiz_btns.append(&action_btn(
        s(snap, "display-wizard-start"),
        !snap.live_job_running,
        ctrl,
        refresh,
        UiCommand::StartAutoCalibration,
    ));
    if snap.auto_cal_stage == "osd_confirm" {
        wiz_btns.append(&action_btn(
            s(snap, "display-wizard-osd-done"),
            true,
            ctrl,
            refresh,
            UiCommand::ConfirmOsdTuningDone,
        ));
    }
    let hud_btn = gtk::Button::with_label(s(snap, "display-action-hud"));
    {
        let win_h = win.clone();
        let c = Rc::clone(ctrl);
        let r = Rc::clone(refresh);
        hud_btn.connect_clicked(move |_| show_tuning_hud_dialog(&win_h, &c, &r));
    }
    wiz_btns.append(&hud_btn);
    if snap.live_job_running {
        let cancel_btn = action_btn(
            s(snap, "display-wizard-cancel"),
            false,
            ctrl,
            refresh,
            UiCommand::CancelAutoCalibration,
        );
        cancel_btn.add_css_class("destructive-action");
        wiz_btns.append(&cancel_btn);
    }
    wiz_card.append(&wiz_btns);
    root.append(&wiz_card);

    let wiz_opts = adw::PreferencesGroup::new();
    let skip_osd_row = adw::SwitchRow::builder()
        .title(esc(s(snap, "display-wizard-skip-osd")))
        .active(snap.skip_osd_tuning)
        .build();
    {
        let c = Rc::clone(ctrl);
        let r = Rc::clone(refresh);
        skip_osd_row.connect_active_notify(move |sw| {
            let live = c.borrow().state().skip_osd_tuning;
            if sw.is_active() != live {
                dispatch_deferred(
                    &c,
                    &r,
                    UiCommand::SetSkipOsdTuning {
                        skip: sw.is_active(),
                    },
                );
            }
        });
    }
    wiz_opts.add(&skip_osd_row);

    let auto_dep_row = adw::SwitchRow::builder()
        .title(esc(s(snap, "display-wizard-auto-deploy")))
        .active(snap.auto_deploy_on_pass)
        .build();
    {
        let c = Rc::clone(ctrl);
        let r = Rc::clone(refresh);
        auto_dep_row.connect_active_notify(move |sw| {
            let live = c.borrow().state().auto_deploy_on_pass;
            if sw.is_active() != live {
                dispatch_deferred(
                    &c,
                    &r,
                    UiCommand::SetAutoDeployOnPass {
                        enabled: sw.is_active(),
                    },
                );
            }
        });
    }
    wiz_opts.add(&auto_dep_row);
    root.append(&wiz_opts);

    // 2. Calibration Targets & Exact Numeric Parameters (live non-destructive SpinRows!)
    let target_group = adw::PreferencesGroup::builder()
        .title(esc(s(snap, "display-section-target")))
        .build();

    let cli_preview = gtk::Label::new(Some(&snap.dispcal_cli));
    cli_preview.set_halign(gtk::Align::Start);
    cli_preview.set_selectable(true);
    cli_preview.set_ellipsize(pango::EllipsizeMode::End);
    cli_preview.set_tooltip_text(Some(&snap.dispcal_cli));
    cli_preview.add_css_class("achroma-mono");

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
                dispatch_deferred(&c, &r, UiCommand::SelectDisplay { index: idx });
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
        .title(s(snap, "display-target-preset"))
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
                dispatch_deferred(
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

    // Non-destructive White Point Kelvin SpinRow (updates Rust & CLI preview in-place!)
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
        let cli_lbl = cli_preview.clone();
        wp_spin.connect_value_notify(move |sp| {
            let k = sp.value().round() as u32;
            if c.borrow().state().display_args.white_point_kelvin != Some(k) {
                let next = c
                    .borrow_mut()
                    .dispatch(UiCommand::SetDisplayWhitePoint { kelvin: Some(k) });
                cli_lbl.set_label(&next.dispcal_cli);
            }
        });
    }
    target_group.add(&wp_spin);

    // Non-destructive Luminance SpinRow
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
        let cli_lbl = cli_preview.clone();
        lum_spin.connect_value_notify(move |sp| {
            let n = sp.value() as f32;
            let live = c
                .borrow()
                .state()
                .display_args
                .white_level_nits
                .unwrap_or(0.0);
            if (live - n).abs() >= 1.0 {
                let next = c
                    .borrow_mut()
                    .dispatch(UiCommand::SetDisplayLuminance { nits: Some(n) });
                cli_lbl.set_label(&next.dispcal_cli);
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
        let cli_lbl = cli_preview.clone();
        curve_row.connect_selected_notify(move |row| {
            let code = match row.selected() {
                1 => "srgb",
                2 => "lstar",
                3 => "bt1886",
                4 => "native",
                _ => "gamma22",
            };
            if c.borrow().snapshot().display_tone_curve != code {
                let next = c.borrow_mut().dispatch(UiCommand::SetDisplayToneCurve {
                    curve: code.to_owned(),
                });
                cli_lbl.set_label(&next.dispcal_cli);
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
        let cli_lbl = cli_preview.clone();
        qual_row.connect_selected_notify(move |row| {
            let code = match row.selected() {
                0 => "low",
                2 => "high",
                _ => "medium",
            };
            if c.borrow().snapshot().display_quality != code {
                let next = c.borrow_mut().dispatch(UiCommand::SetDisplayQuality {
                    quality: code.to_owned(),
                });
                cli_lbl.set_label(&next.dispcal_cli);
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
                dispatch_deferred(&c, &r, UiCommand::ToggleOledGuard);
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
            s(snap, "action-browse"),
            false,
            s(snap, "display-ccss-import"),
            win,
            move |path| dispatch_deferred(&c, &r, UiCommand::ImportDisplayCcss { path }),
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

    // 3. Manual Step Commands + Live CLI Card
    let pipe_card = visual_card(s(snap, "display-section-pipeline"), None);
    pipe_card.append(&cli_preview);
    let pipe_bar = button_bar();
    for (key, cmd) in [
        ("display-step-dispcal", UiCommand::StartLiveDispcal),
        ("display-step-dispread", UiCommand::StartLiveDispread),
        ("display-step-colprof", UiCommand::StartLiveDisplayColprof),
        (
            "display-step-profcheck",
            UiCommand::StartLiveDisplayProfcheck,
        ),
    ] {
        pipe_bar.append(&action_btn(s(snap, key), false, ctrl, refresh, cmd));
    }
    pipe_card.append(&pipe_bar);
    root.append(&pipe_card);

    // 4. Native Wayland Color Management Group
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
        .title(esc(s(snap, "wayland-section-title")))
        .description(esc(&wl_desc))
        .build();
    let dweb_row = adw::SwitchRow::builder()
        .title(esc(s(snap, "wayland-dweb-title")))
        .subtitle(esc(s(snap, "wayland-dweb-sub")))
        .active(snap.wayland_dweb_enabled)
        .build();
    {
        let c = Rc::clone(ctrl);
        let r = Rc::clone(refresh);
        dweb_row.connect_active_notify(move |sw| {
            let live = c.borrow().state().display_args.web_port.is_some();
            if sw.is_active() != live {
                dispatch_deferred(&c, &r, UiCommand::ToggleWaylandWebBridge);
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
        false,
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

    // 5. Side-by-side 1:1 pixel-native CIE & TRC Chart Cards
    let charts_grid = gtk::Grid::new();
    charts_grid.set_column_homogeneous(true);
    charts_grid.set_column_spacing(14);
    charts_grid.set_hexpand(true);

    let cie_card = visual_card(
        if snap.cie_use_uv_1976 {
            "CIE 1976 u'v'"
        } else {
            "CIE 1931 xy"
        },
        Some(&format!(
            "{:.1}% sRGB · {:.1}% P3 · {:.1}% Adobe RGB",
            snap.srgb_coverage_pct, snap.p3_coverage_pct, snap.adobe_rgb_coverage_pct
        )),
    );
    cie_card.append(&live_chart_widget(ctrl, ChartKind::DisplayCie, 300, 230));
    charts_grid.attach(&cie_card, 0, 0, 1, 1);

    let trc_card = visual_card("1D VCGT / TRC", Some("R / G / B Tone Response"));
    trc_card.append(&live_chart_widget(ctrl, ChartKind::DisplayTrc, 300, 230));
    charts_grid.attach(&trc_card, 1, 0, 1, 1);
    root.append(&charts_grid);

    // 6. Verification & History Drift Card (clean breathing room between charts!)
    let ver_card = visual_card(
        s(snap, "display-section-verify"),
        Some(&format!(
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
        )),
    );
    ver_card.append(&live_chart_widget(ctrl, ChartKind::DeltaEHeatmap, 400, 118));
    ver_card.append(&live_chart_widget(ctrl, ChartKind::HistoryTrend, 400, 136));

    let export_row = button_bar();
    export_row.append(&action_btn(
        s(snap, "display-action-record-history"),
        false,
        ctrl,
        refresh,
        UiCommand::RecordCalibrationSnapshot,
    ));
    {
        let c = Rc::clone(ctrl);
        let r = Rc::clone(refresh);
        export_row.append(&save_file_button(
            s(snap, "display-action-export-html"),
            false,
            s(snap, "display-action-export-html"),
            "achroma-verification-report.html",
            win,
            move |path| dispatch_deferred(&c, &r, UiCommand::ExportHtmlReport { path }),
        ));
    }
    {
        let c = Rc::clone(ctrl);
        let r = Rc::clone(refresh);
        export_row.append(&save_file_button(
            s(snap, "display-action-export-csv"),
            false,
            s(snap, "display-action-export-csv"),
            "achroma-history.csv",
            win,
            move |path| dispatch_deferred(&c, &r, UiCommand::ExportHistoryCsv { path }),
        ));
    }
    export_row.append(&action_btn(
        if snap.cie_use_uv_1976 {
            "CIE 1976 u'v'"
        } else {
            "CIE 1931 xy"
        },
        false,
        ctrl,
        refresh,
        UiCommand::ToggleCieMode,
    ));
    export_row.append(&action_btn(
        s(snap, "display-action-terminal"),
        false,
        ctrl,
        refresh,
        UiCommand::ToggleTerminalDrawer,
    ));
    ver_card.append(&export_row);
    root.append(&ver_card);

    if snap.show_terminal_drawer {
        let pty_card = visual_card(s(snap, "display-section-terminal"), None);
        let log_lbl = gtk::Label::new(Some(&snap.raw_pty_log.join("\n")));
        log_lbl.set_halign(gtk::Align::Start);
        log_lbl.set_wrap(true);
        log_lbl.set_selectable(true);
        log_lbl.add_css_class("achroma-mono");
        pty_card.append(&log_lbl);

        let keys = button_bar();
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
            keys.append(&action_btn(s(snap, key_ftl), false, ctrl, refresh, cmd));
        }
        pty_card.append(&keys);
        root.append(&pty_card);
    }
}

fn build_uniformity_subview(
    root: &gtk::Box,
    ctrl: &SharedCtrl,
    refresh: &RefreshFn,
    snap: &UiSnapshot,
) {
    let card = visual_card(
        s(snap, "uniformity-title"),
        Some(&format!(
            "{} · Max ΔLum {:.1}% · Max ΔE {:.2} · {}",
            s(snap, "uniformity-criterion"),
            snap.uniformity_max_lum_delta_pct,
            snap.uniformity_max_de,
            if snap.uniformity_passed {
                s(snap, "verify-pass")
            } else {
                s(snap, "verify-fail")
            }
        )),
    );

    let toolbar = gtk::Box::new(gtk::Orientation::Horizontal, 12);
    toolbar.append(&segmented_bar(
        &[
            (
                s(snap, "uniformity-grid-9"),
                snap.uniformity_side == 3,
                UiCommand::SetUniformityGridSize { side: 3 },
            ),
            (
                s(snap, "uniformity-grid-25"),
                snap.uniformity_side == 5,
                UiCommand::SetUniformityGridSize { side: 5 },
            ),
        ],
        ctrl,
        refresh,
    ));

    let act_bar = button_bar();
    act_bar.append(&action_btn(
        &format!(
            "{} ({},{})",
            s(snap, "uniformity-measure-cell"),
            snap.uniformity_selected_row + 1,
            snap.uniformity_selected_col + 1
        ),
        true,
        ctrl,
        refresh,
        UiCommand::UniformityMeasureCell,
    ));
    act_bar.append(&action_btn(
        s(snap, "uniformity-measure-demo"),
        false,
        ctrl,
        refresh,
        UiCommand::UniformityPopulateDemo,
    ));
    act_bar.append(&action_btn(
        s(snap, "uniformity-reset"),
        false,
        ctrl,
        refresh,
        UiCommand::UniformityReset,
    ));
    toolbar.append(&act_bar);
    card.append(&toolbar);

    let area = live_chart_widget(ctrl, ChartKind::DisplayUniformity, 480, 320);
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
            dispatch_deferred(&c, &r, UiCommand::UniformitySelectCell { row, col });
        });
    }
    area.add_controller(click);
    card.append(&area);
    root.append(&card);
}

fn build_printer_view(
    root: &gtk::Box,
    win: &adw::ApplicationWindow,
    ctrl: &SharedCtrl,
    refresh: &RefreshFn,
    snap: &UiSnapshot,
) {
    root.append(&kpi_grid(&[
        (
            s(snap, "printer-paper-size"),
            format!("{} · {}p", snap.printer_paper_size, snap.printer_pages),
            None,
        ),
        (
            s(snap, "kpi-space"),
            snap.printer_color_space.to_uppercase(),
            None,
        ),
        (
            s(snap, "kpi-patches"),
            format!(
                "{} ({}×{})",
                snap.printer_total_patches, snap.printer_rows_per_page, snap.printer_cols_per_row
            ),
            None,
        ),
        (
            s(snap, "kpi-progress"),
            format!(
                "{} ({}/{})",
                snap.printer_active_row_label,
                snap.printer_completed_rows,
                snap.printer_rows_per_page
            ),
            None,
        ),
    ]));

    let chart_group = adw::PreferencesGroup::builder()
        .title(esc(s(snap, "printer-section-chart")))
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
            dispatch_deferred(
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
                dispatch_deferred(&c, &r, UiCommand::SetPrinterPaperSize { paper: p.into() });
            }
        });
    }
    chart_group.add(&paper_row);

    let cs_model = gtk::StringList::new(&["RGB", "CMYK", "Grayscale"]);
    let cs_row = adw::ComboRow::builder()
        .title(s(snap, "printer-color-space"))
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
                2 => "grayscale",
                _ => "rgb",
            };
            if !c
                .borrow()
                .snapshot()
                .printer_color_space
                .eq_ignore_ascii_case(sp)
            {
                dispatch_deferred(&c, &r, UiCommand::SetPrinterColorSpace { space: sp.into() });
            }
        });
    }
    chart_group.add(&cs_row);

    let inst_model = gtk::StringList::new(&["i1Pro", "ColorMunki", "SpyderPrint"]);
    let inst_row = adw::ComboRow::builder()
        .title(s(snap, "printer-instrument"))
        .model(&inst_model)
        .selected(match snap.printer_instrument_code.as_str() {
            "CM" => 1,
            "SP" => 2,
            _ => 0,
        })
        .build();
    {
        let c = Rc::clone(ctrl);
        let r = Rc::clone(refresh);
        inst_row.connect_selected_notify(move |row| {
            let inst = match row.selected() {
                1 => "CM",
                2 => "SP",
                _ => "i1",
            };
            if c.borrow().state().printer.instrument_code != inst {
                dispatch_deferred(
                    &c,
                    &r,
                    UiCommand::SetPrinterInstrument {
                        instrument: inst.into(),
                    },
                );
            }
        });
    }
    chart_group.add(&inst_row);

    let patch_model = gtk::StringList::new(&["210", "480", "960"]);
    let patch_row = adw::ComboRow::builder()
        .title(s(snap, "printer-patches"))
        .model(&patch_model)
        .selected(match snap.printer_total_patches {
            210 => 0,
            960 => 2,
            _ => 1,
        })
        .build();
    {
        let c = Rc::clone(ctrl);
        let r = Rc::clone(refresh);
        patch_row.connect_selected_notify(move |row| {
            let count = match row.selected() {
                0 => 210,
                2 => 960,
                _ => 480,
            };
            if c.borrow().state().printer.total_patches != count {
                dispatch_deferred(&c, &r, UiCommand::SetPrinterPatchCount { count });
            }
        });
    }
    chart_group.add(&patch_row);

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
                dispatch_deferred(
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
    root.append(&chart_group);

    let io_bar = button_bar();
    {
        let c = Rc::clone(ctrl);
        let r = Rc::clone(refresh);
        io_bar.append(&save_file_button(
            s(snap, "printer-action-export-tiff"),
            true,
            s(snap, "printer-action-export-tiff"),
            "printer_chart_untagged16.tif",
            win,
            move |path| dispatch_deferred(&c, &r, UiCommand::ExportUntaggedChartTiff { path }),
        ));
    }
    {
        let c = Rc::clone(ctrl);
        let r = Rc::clone(refresh);
        io_bar.append(&save_file_button(
            s(snap, "printer-action-save-proj"),
            false,
            s(snap, "printer-action-save-proj"),
            &format!("{}.colproj", snap.printer_project_name),
            win,
            move |path| dispatch_deferred(&c, &r, UiCommand::ExportColProj { path }),
        ));
    }
    {
        let c = Rc::clone(ctrl);
        let r = Rc::clone(refresh);
        io_bar.append(&open_file_button(
            s(snap, "printer-action-open-proj"),
            false,
            s(snap, "printer-action-open-proj"),
            win,
            move |path| dispatch_deferred(&c, &r, UiCommand::ImportColProj { path }),
        ));
    }
    root.append(&io_bar);

    // Dedicated Strip Scan Workbench Card (click any row to rescan!)
    let strip_card = visual_card(
        s(snap, "printer-section-workbench"),
        Some(
            snap.printer_status_note
                .as_deref()
                .unwrap_or(s(snap, "printer-rescan-row-hint")),
        ),
    );
    let strip_area = live_chart_widget(ctrl, ChartKind::PrinterStrips, 480, 240);
    let total_rows = snap.printer_rows_per_page.clamp(1, 24);
    let click = gtk::GestureClick::new();
    {
        let c = Rc::clone(ctrl);
        let r = Rc::clone(refresh);
        let area_c = strip_area.clone();
        click.connect_pressed(move |_, _, _, y| {
            let h = f64::from(area_c.height().max(1));
            let frac = ((y - 10.0) / (h - 20.0)).clamp(0.0, 0.999);
            let row = (frac * f64::from(total_rows)).floor() as u32;
            dispatch_deferred(&c, &r, UiCommand::PrinterSelectRowForRescan { row });
        });
    }
    strip_area.add_controller(click);
    strip_card.append(&strip_area);

    let sim_bar = button_bar();
    for (key, cmd) in [
        (
            "printer-action-scan-ok",
            UiCommand::PrinterSimulateStripPass,
        ),
        (
            "printer-action-scan-err",
            UiCommand::PrinterSimulateStripSpeedError,
        ),
        (
            "printer-action-white-tile",
            UiCommand::PrinterCalibrateWhiteTile,
        ),
    ] {
        sim_bar.append(&action_btn(s(snap, key), false, ctrl, refresh, cmd));
    }
    strip_card.append(&sim_bar);
    root.append(&strip_card);

    // Closed-Loop Argyll Printer Pipeline Card
    let pipe_card = visual_card(
        s(snap, "printer-section-pipeline"),
        Some(&snap.printer_targen_cli),
    );
    let pipe_bar = button_bar();
    for (key, cmd) in [
        ("printer-step-targen", UiCommand::StartLivePrinterTargen),
        (
            "printer-step-printtarg",
            UiCommand::StartLivePrinterPrinttarg,
        ),
        ("printer-step-chartread", UiCommand::StartLiveChartread),
        ("printer-step-colprof", UiCommand::StartLivePrinterColprof),
    ] {
        pipe_bar.append(&action_btn(s(snap, key), false, ctrl, refresh, cmd));
    }
    pipe_card.append(&pipe_bar);
    root.append(&pipe_card);
}

fn build_scanner_view(
    root: &gtk::Box,
    win: &adw::ApplicationWindow,
    ctrl: &SharedCtrl,
    refresh: &RefreshFn,
    snap: &UiSnapshot,
) {
    let outliers_text = if snap.scanner_flagged_patches.is_empty() {
        "0".to_owned()
    } else if snap.scanner_flagged_patches.len() <= 3 {
        snap.scanner_flagged_patches.join(", ")
    } else {
        format!(
            "{} ({}…)",
            snap.scanner_flagged_patches.len(),
            snap.scanner_flagged_patches[..2].join(", ")
        )
    };

    root.append(&kpi_grid(&[
        (s(snap, "kpi-file"), snap.scanner_image_label.clone(), None),
        (
            s(snap, "kpi-resolution"),
            format!(
                "{}×{} · {}-bit",
                snap.scanner_image_width, snap.scanner_image_height, snap.scanner_image_bpp
            ),
            None,
        ),
        (
            s(snap, "kpi-zoom"),
            format!(
                "{:.0}% / {:.0}%",
                snap.scanner_zoom * 100.0,
                snap.scanner_inner_shrink * 100.0
            ),
            None,
        ),
        (
            s(snap, "kpi-outliers"),
            outliers_text,
            Some(snap.scanner_flagged_patches.is_empty()),
        ),
    ]));

    // Target Template & Files Form
    let cfg_group = adw::PreferencesGroup::builder()
        .title(esc(s(snap, "scanner-section-target")))
        .build();

    let tpl_model =
        gtk::StringList::new(&["IT8.7/2", "IT8.7/1", "ColorChecker 24", "ColorChecker SG"]);
    let tpl_row = adw::ComboRow::builder()
        .title(s(snap, "scanner-target-label"))
        .subtitle(&snap.scanner_target_cht)
        .model(&tpl_model)
        .selected(match snap.scanner_target_kind.as_str() {
            "It871Transmissive" => 1,
            "ColorChecker24" => 2,
            "ColorCheckerSg" => 3,
            _ => 0,
        })
        .build();
    {
        let c = Rc::clone(ctrl);
        let r = Rc::clone(refresh);
        tpl_row.connect_selected_notify(move |row| {
            let kind = match row.selected() {
                1 => "it8_7_1",
                2 => "cc24",
                3 => "ccsg",
                _ => "it8_7_2",
            };
            dispatch_deferred(&c, &r, UiCommand::SetScannerTarget { kind: kind.into() });
        });
    }
    cfg_group.add(&tpl_row);
    root.append(&cfg_group);

    // Row 1: Primary file import + mode segmented toggle + Argyll steps
    let bar1 = gtk::Box::new(gtk::Orientation::Horizontal, 10);
    {
        let c = Rc::clone(ctrl);
        let r = Rc::clone(refresh);
        bar1.append(&open_file_button(
            s(snap, "scanner-action-import-tiff"),
            true,
            s(snap, "scanner-action-import-tiff"),
            win,
            move |path| dispatch_deferred(&c, &r, UiCommand::ImportScannerTiff { path }),
        ));
    }
    {
        let c = Rc::clone(ctrl);
        let r = Rc::clone(refresh);
        bar1.append(&open_file_button(
            s(snap, "scanner-action-import-ref"),
            false,
            s(snap, "scanner-action-import-ref"),
            win,
            move |path| dispatch_deferred(&c, &r, UiCommand::SetScannerRefPath { path }),
        ));
    }
    bar1.append(&segmented_bar(
        &[
            (
                s(snap, "scanner-mode-corners"),
                !snap.scanner_pan_mode,
                UiCommand::ScannerSetPanMode { pan_mode: false },
            ),
            (
                s(snap, "scanner-mode-pan"),
                snap.scanner_pan_mode,
                UiCommand::ScannerSetPanMode { pan_mode: true },
            ),
        ],
        ctrl,
        refresh,
    ));
    root.append(&bar1);

    // Row 2: Zoom / Margin / Reset (keeps Scanner strictly within 1160px!)
    let bar2 = button_bar();
    bar2.append(&action_btn(
        s(snap, "scanner-zoom-in"),
        false,
        ctrl,
        refresh,
        UiCommand::ScannerZoomBy { factor: 1.25 },
    ));
    bar2.append(&action_btn(
        s(snap, "scanner-zoom-out"),
        false,
        ctrl,
        refresh,
        UiCommand::ScannerZoomBy { factor: 0.8 },
    ));
    bar2.append(&action_btn(
        s(snap, "scanner-margin-down"),
        false,
        ctrl,
        refresh,
        UiCommand::AdjustScannerShrink { delta: -0.05 },
    ));
    bar2.append(&action_btn(
        s(snap, "scanner-margin-up"),
        false,
        ctrl,
        refresh,
        UiCommand::AdjustScannerShrink { delta: 0.05 },
    ));
    bar2.append(&action_btn(
        s(snap, "scanner-action-reset-view"),
        false,
        ctrl,
        refresh,
        UiCommand::ScannerResetView,
    ));
    root.append(&bar2);

    // Localized neutral-gray 16-bit optical stage with 60fps IN-PLACE drag & pan!
    let stage_w: i32 = 560;
    let stage_h: i32 = 350;
    let rgba = ctrl
        .borrow()
        .render_scanner_rgba(stage_w as u32, stage_h as u32);
    let bg_tex = rgba_to_texture(rgba, stage_w, stage_h);
    let pic = gtk::Picture::for_paintable(&bg_tex);
    pic.set_size_request(stage_w, stage_h);

    let overlay_dl: Rc<RefCell<DrawList>> = Rc::new(RefCell::new(ctrl.borrow().build_chart(
        ChartKind::ScannerOverlay,
        stage_w as f32,
        stage_h as f32,
    )));
    let draw_area = gtk::DrawingArea::builder()
        .content_width(stage_w)
        .content_height(stage_h)
        .build();
    {
        let dl_ref = Rc::clone(&overlay_dl);
        draw_area.set_draw_func(move |_area, cr, _, _| {
            draw_list_on_cairo(cr, &dl_ref.borrow());
        });
    }

    let loupe_pic = gtk::Picture::new();
    loupe_pic.set_size_request(148, 148);
    loupe_pic.set_halign(gtk::Align::Start);
    loupe_pic.set_valign(gtk::Align::Start);
    loupe_pic.set_hexpand(false);
    loupe_pic.set_vexpand(false);
    loupe_pic.set_can_shrink(false);
    if let Some(loupe_rgba) = ctrl.borrow().render_scanner_loupe_rgba(148) {
        loupe_pic.set_paintable(Some(&rgba_to_texture(loupe_rgba, 148, 148)));
    }

    type ScannerDragTuple = (usize, f64, f64, f64, f64);
    let drag = gtk::GestureDrag::new();
    let drag_state: Rc<RefCell<Option<ScannerDragTuple>>> = Rc::new(RefCell::new(None));
    let pan_mode = snap.scanner_pan_mode;
    {
        let c = Rc::clone(ctrl);
        let ds = Rc::clone(&drag_state);
        let dl_ref = Rc::clone(&overlay_dl);
        let da_ref = draw_area.clone();
        let lp_ref = loupe_pic.clone();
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
            *dl_ref.borrow_mut() =
                c.borrow()
                    .build_chart(ChartKind::ScannerOverlay, stage_w as f32, stage_h as f32);
            da_ref.queue_draw();
            if let Some(l_rgba) = c.borrow().render_scanner_loupe_rgba(148) {
                lp_ref.set_paintable(Some(&rgba_to_texture(l_rgba, 148, 148)));
            }
        });
    }
    {
        let c = Rc::clone(ctrl);
        let ds = Rc::clone(&drag_state);
        let pic_ref = pic.clone();
        let dl_ref = Rc::clone(&overlay_dl);
        let da_ref = draw_area.clone();
        let lp_ref = loupe_pic.clone();
        drag.connect_drag_update(move |_, ox, oy| {
            let mut slot = ds.borrow_mut();
            if let Some((idx, sx, sy, last_ox, last_oy)) = *slot {
                if pan_mode {
                    let zoom = c.borrow().state().scanner.zoom.max(1.0);
                    let du = -((ox - last_ox) as f32 / stage_w as f32) / zoom;
                    let dv = -((oy - last_oy) as f32 / stage_h as f32) / zoom;
                    *slot = Some((idx, sx, sy, ox, oy));
                    drop(slot);
                    c.borrow_mut().dispatch(UiCommand::ScannerPanBy { du, dv });
                    let new_rgba = c
                        .borrow()
                        .render_scanner_rgba(stage_w as u32, stage_h as u32);
                    pic_ref.set_paintable(Some(&rgba_to_texture(new_rgba, stage_w, stage_h)));
                    *dl_ref.borrow_mut() = c.borrow().build_chart(
                        ChartKind::ScannerOverlay,
                        stage_w as f32,
                        stage_h as f32,
                    );
                    da_ref.queue_draw();
                } else {
                    let (u, v) = c.borrow().state().scanner.viewport_to_norm(
                        (sx + ox) as f32,
                        (sy + oy) as f32,
                        stage_w as f32,
                        stage_h as f32,
                    );
                    drop(slot);
                    c.borrow_mut().dispatch(UiCommand::ScannerMoveCorner {
                        index: idx,
                        u,
                        v,
                        dragging: true,
                    });
                    *dl_ref.borrow_mut() = c.borrow().build_chart(
                        ChartKind::ScannerOverlay,
                        stage_w as f32,
                        stage_h as f32,
                    );
                    da_ref.queue_draw();
                    if let Some(l_rgba) = c.borrow().render_scanner_loupe_rgba(148) {
                        lp_ref.set_paintable(Some(&rgba_to_texture(l_rgba, 148, 148)));
                    }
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
                dispatch_deferred(&c, &r, UiCommand::ScannerEndDrag);
            }
        });
    }
    draw_area.add_controller(drag);

    let overlay = gtk::Overlay::new();
    overlay.set_child(Some(&pic));
    overlay.add_overlay(&draw_area);

    let canvas_box = gtk::Box::new(gtk::Orientation::Horizontal, 16);
    canvas_box.add_css_class("achroma-stage-dark");
    canvas_box.append(&overlay);

    let loupe_col = gtk::Box::new(gtk::Orientation::Vertical, 10);
    let corner_btns = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    for (idx, lbl) in ["TL", "TR", "BR", "BL"].into_iter().enumerate() {
        let btn = action_btn(
            lbl,
            false,
            ctrl,
            refresh,
            UiCommand::ScannerSelectCorner { index: Some(idx) },
        );
        if snap.scanner_active_corner == Some(idx) {
            btn.add_css_class("stage-active");
        }
        corner_btns.append(&btn);
    }
    loupe_col.append(&corner_btns);
    let loupe_lbl = gtk::Label::new(Some(s(snap, "scanner-loupe-label")));
    loupe_lbl.set_halign(gtk::Align::Start);
    loupe_lbl.add_css_class("caption");
    loupe_col.append(&loupe_lbl);
    loupe_col.append(&loupe_pic);
    canvas_box.append(&loupe_col);
    root.append(&canvas_box);

    // Scanner Argyll Pipeline Card (cleanly placed below stage)
    let sc_pipe = visual_card(
        s(snap, "scanner-title"),
        Some(s(snap, "scanner-breadcrumb")),
    );
    let sc_bar = button_bar();
    sc_bar.append(&action_btn(
        s(snap, "scanner-step-scanin"),
        false,
        ctrl,
        refresh,
        UiCommand::StartLiveScannerScanin,
    ));
    sc_bar.append(&action_btn(
        s(snap, "scanner-step-colprof"),
        false,
        ctrl,
        refresh,
        UiCommand::StartLiveScannerColprof,
    ));
    sc_pipe.append(&sc_bar);
    root.append(&sc_pipe);
}

fn build_spot_view(root: &gtk::Box, ctrl: &SharedCtrl, refresh: &RefreshFn, snap: &UiSnapshot) {
    let de_str = snap
        .spot_delta_e_ref
        .map(|d| format!("{d:.2}"))
        .unwrap_or_else(|| "—".to_owned());

    // Compact 4-column KPI strip
    root.append(&kpi_grid(&[
        (
            s(snap, "spot-luminance"),
            format!("{:.1} cd/m²", snap.spot_xyz[1]),
            None,
        ),
        (
            s(snap, "spot-cct"),
            format!("{:.0} K", snap.spot_cct_k),
            None,
        ),
        (s(snap, "spot-de"), de_str, None),
        (
            s(snap, "spot-cri"),
            format!("Ra {:.0} · R9 {:.0}", snap.spot_cri_ra, snap.spot_cri_r9),
            None,
        ),
    ]));

    // Refined localized neutral-gray swatch comparison stage
    let stage = gtk::Box::new(gtk::Orientation::Vertical, 10);
    stage.add_css_class("achroma-stage-dark");

    let stage_hdr = gtk::Box::new(gtk::Orientation::Horizontal, 10);
    let stage_t = gtk::Label::new(Some(s(snap, "spot-swatch-stage-title")));
    stage_t.add_css_class("heading");
    stage_t.set_halign(gtk::Align::Start);
    let coords_lbl = gtk::Label::new(Some(&format!(
        "xy ({:.4}, {:.4}) · u'v' ({:.4}, {:.4}) · {:.0} lx",
        snap.spot_xy[0], snap.spot_xy[1], snap.spot_uv[0], snap.spot_uv[1], snap.spot_lux
    )));
    coords_lbl.set_hexpand(true);
    coords_lbl.set_halign(gtk::Align::End);
    coords_lbl.add_css_class("caption");
    coords_lbl.add_css_class("dim-label");
    stage_hdr.append(&stage_t);
    stage_hdr.append(&coords_lbl);
    stage.append(&stage_hdr);

    let swatch_area = gtk::DrawingArea::builder()
        .content_width(480)
        .content_height(74)
        .hexpand(true)
        .build();
    let m_rgb = snap.spot_swatch_rgb;
    let ref_opt = snap.spot_ref_swatch_rgb;
    let m_lbl = format!(
        "{}  #{:02X}{:02X}{:02X}",
        s(snap, "spot-swatch-measured"),
        m_rgb[0],
        m_rgb[1],
        m_rgb[2]
    );
    let r_lbl = match ref_opt {
        Some(r) => format!(
            "{}  #{:02X}{:02X}{:02X}",
            s(snap, "spot-swatch-reference"),
            r[0],
            r[1],
            r[2]
        ),
        None => s(snap, "spot-no-ref").to_owned(),
    };
    swatch_area.set_draw_func(move |_, cr, w, h| {
        let wf = f64::from(w);
        let hf = f64::from(h);
        let half = wf * 0.5;

        // Left: Measured swatch
        cr.set_source_rgb(
            f64::from(m_rgb[0]) / 255.0,
            f64::from(m_rgb[1]) / 255.0,
            f64::from(m_rgb[2]) / 255.0,
        );
        cr.rectangle(0.0, 0.0, half - 1.0, hf);
        let _ = cr.fill();

        // Right: Reference swatch (muted dark neutral when unset)
        let r_rgb = ref_opt.unwrap_or([0x36, 0x36, 0x3A]);
        cr.set_source_rgb(
            f64::from(r_rgb[0]) / 255.0,
            f64::from(r_rgb[1]) / 255.0,
            f64::from(r_rgb[2]) / 255.0,
        );
        cr.rectangle(half + 1.0, 0.0, half - 1.0, hf);
        let _ = cr.fill();

        // Center divider
        cr.set_source_rgb(0.12, 0.12, 0.13);
        cr.rectangle(half - 1.0, 0.0, 2.0, hf);
        let _ = cr.fill();

        // Automatic WCAG contrast text color on each half
        let lum_m =
            0.299 * f64::from(m_rgb[0]) + 0.587 * f64::from(m_rgb[1]) + 0.114 * f64::from(m_rgb[2]);
        let lum_r =
            0.299 * f64::from(r_rgb[0]) + 0.587 * f64::from(r_rgb[1]) + 0.114 * f64::from(r_rgb[2]);

        cr.select_font_face("Sans", cairo::FontSlant::Normal, cairo::FontWeight::Bold);
        cr.set_font_size(12.0);
        if lum_m > 140.0 {
            cr.set_source_rgb(0.10, 0.10, 0.12);
        } else {
            cr.set_source_rgb(0.95, 0.95, 0.96);
        }
        cr.move_to(14.0, hf - 14.0);
        let _ = cr.show_text(&m_lbl);

        if lum_r > 140.0 {
            cr.set_source_rgb(0.10, 0.10, 0.12);
        } else {
            cr.set_source_rgb(0.92, 0.92, 0.94);
        }
        cr.move_to(half + 14.0, hf - 14.0);
        let _ = cr.show_text(&r_lbl);
    });
    stage.append(&swatch_area);

    let advice_bar = gtk::Box::new(gtk::Orientation::Horizontal, 10);
    let advice_lbl = gtk::Label::new(Some(&format!(
        "{}: {:.0} cd/m²  ·  Lab ({:.1}, {:+.1}, {:+.1})",
        s(snap, "spot-ambient-advice"),
        snap.spot_recommended_nits,
        snap.spot_lab[0],
        snap.spot_lab[1],
        snap.spot_lab[2]
    )));
    advice_lbl.set_hexpand(true);
    advice_lbl.set_halign(gtk::Align::Start);
    advice_lbl.add_css_class("caption");
    advice_bar.append(&advice_lbl);
    advice_bar.append(&action_btn(
        s(snap, "spot-apply-recommended"),
        false,
        ctrl,
        refresh,
        UiCommand::ApplyRecommendedLuminance,
    ));
    stage.append(&advice_bar);
    root.append(&stage);

    // Rainbow SPD Card + clean action controls
    let spd_card = visual_card(
        s(snap, "spot-section-live"),
        Some(&format!(
            "XYZ ({:.1}, {:.1}, {:.1}) · CLI: {}",
            snap.spot_xyz[0], snap.spot_xyz[1], snap.spot_xyz[2], snap.spot_cli
        )),
    );
    spd_card.append(&live_chart_widget(ctrl, ChartKind::SpotSpd, 480, 210));

    let act_bar = button_bar();
    act_bar.append(&action_btn(
        s(snap, "spot-action-measure"),
        true,
        ctrl,
        refresh,
        UiCommand::SpotSimulateReading,
    ));
    act_bar.append(&action_btn(
        s(snap, "spot-action-set-ref"),
        false,
        ctrl,
        refresh,
        UiCommand::SpotSetReference,
    ));
    act_bar.append(&action_btn(
        if snap.spot_ambient_mode {
            s(snap, "spot-mode-ambient")
        } else {
            s(snap, "spot-mode-emissive")
        },
        false,
        ctrl,
        refresh,
        UiCommand::SpotToggleAmbient,
    ));
    act_bar.append(&action_btn(
        s(snap, "spot-action-run-live"),
        false,
        ctrl,
        refresh,
        UiCommand::StartLiveSpotread,
    ));
    spd_card.append(&act_bar);
    root.append(&spd_card);

    let opts = adw::PreferencesGroup::new();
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
                dispatch_deferred(&c, &r, UiCommand::SpotToggleContinuous);
            }
        });
    }
    opts.add(&cont_row);
    root.append(&opts);
}

fn build_profiles_view(
    root: &gtk::Box,
    win: &adw::ApplicationWindow,
    ctrl: &SharedCtrl,
    refresh: &RefreshFn,
    snap: &UiSnapshot,
) {
    root.append(&segmented_bar(
        &[
            (
                s(snap, "profiles-subtab-inspector"),
                snap.profiles_subtab != "lut3d",
                UiCommand::SetProfilesSubtab {
                    tab: "inspector".into(),
                },
            ),
            (
                s(snap, "profiles-subtab-lut3d"),
                snap.profiles_subtab == "lut3d",
                UiCommand::SetProfilesSubtab {
                    tab: "lut3d".into(),
                },
            ),
        ],
        ctrl,
        refresh,
    ));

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
                    dispatch_deferred(&c, &r, UiCommand::SetLutSourceSpace { space: sp.into() });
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
                    dispatch_deferred(&c, &r, UiCommand::SetLutGridSize { size: sz });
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
                    dispatch_deferred(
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
                move |path| dispatch_deferred(&c, &r, UiCommand::ExportCubeLut { path }),
            ));
        }
        lut_group.add(&exp_row);
        root.append(&lut_group);
        return;
    }

    // Inspector Summary Card + Clean Action Bar
    let insp_card = visual_card(
        s(snap, "profiles-section-inspector"),
        Some(&format!(
            "{} · {} / {} · {} B · VCGT: {} · MHC2: {} · {:.1}% sRGB / {:.1}% P3",
            snap.profile_selected_label,
            snap.profile_class,
            snap.profile_color_space,
            snap.profile_size_bytes,
            if snap.profile_has_vcgt { "✓" } else { "—" },
            if snap.profile_has_mhc2 { "✓" } else { "—" },
            snap.profile_srgb_pct.unwrap_or(0.0),
            snap.profile_p3_pct.unwrap_or(0.0),
        )),
    );

    let btn_row = button_bar();
    {
        let c = Rc::clone(ctrl);
        let r = Rc::clone(refresh);
        btn_row.append(&open_file_button(
            s(snap, "profiles-action-import"),
            true,
            s(snap, "profiles-action-import"),
            win,
            move |path| dispatch_deferred(&c, &r, UiCommand::ImportProfile { path }),
        ));
    }
    {
        let c = Rc::clone(ctrl);
        let r = Rc::clone(refresh);
        btn_row.append(&open_file_button(
            s(snap, "profiles-action-import-compare"),
            false,
            s(snap, "profiles-action-import-compare"),
            win,
            move |path| dispatch_deferred(&c, &r, UiCommand::ImportCompareProfile { path }),
        ));
    }
    btn_row.append(&action_btn(
        s(snap, "profiles-action-compare-p3"),
        false,
        ctrl,
        refresh,
        UiCommand::SetCompareBuiltinP3,
    ));
    btn_row.append(&action_btn(
        s(snap, "profiles-action-compare-srgb"),
        false,
        ctrl,
        refresh,
        UiCommand::SetCompareBuiltinSrgb,
    ));
    btn_row.append(&action_btn(
        s(snap, "profiles-action-clear-compare"),
        false,
        ctrl,
        refresh,
        UiCommand::ClearCompareProfile,
    ));
    insp_card.append(&btn_row);
    root.append(&insp_card);

    // Dual CIE & TRC Cards (1:1 live pixel aspect ratio)
    let charts_grid = gtk::Grid::new();
    charts_grid.set_column_homogeneous(true);
    charts_grid.set_column_spacing(14);
    charts_grid.set_hexpand(true);

    let cie_card = visual_card(
        s(snap, "profiles-section-gamut"),
        snap.profile_compare_label.as_deref(),
    );
    cie_card.append(&live_chart_widget(
        ctrl,
        ChartKind::ProfileDualCie,
        300,
        230,
    ));
    charts_grid.attach(&cie_card, 0, 0, 1, 1);

    let trc_card = visual_card("1D TRC / VCGT", Some(&snap.profile_selected_label));
    trc_card.append(&live_chart_widget(ctrl, ChartKind::ProfileTrc, 300, 230));
    charts_grid.attach(&trc_card, 1, 0, 1, 1);
    root.append(&charts_grid);

    if !snap.installed_profiles.is_empty() {
        let sys_group = adw::PreferencesGroup::builder()
            .title(esc(s(snap, "profiles-section-dirs")))
            .build();
        for p in snap.installed_profiles.iter().take(12) {
            let name = std::path::Path::new(p)
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| p.clone());
            let is_active = name == snap.profile_selected_label;
            let row = adw::ActionRow::builder()
                .title(esc(&name))
                .subtitle(esc(p))
                .build();
            row.add_suffix(&action_btn(
                if is_active {
                    s(snap, "action-active")
                } else {
                    s(snap, "action-inspect")
                },
                false,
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
        .title(esc(s(snap, "profiles-section-deploy")))
        .description(esc(&format!("{} · {}", plan.backend_label, plan.notes)))
        .build();
    let apply_row = adw::ActionRow::builder()
        .title(esc(s(snap, "profiles-deploy-apply-cmd")))
        .subtitle(esc(&plan.apply_command_preview))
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
    // Runtime card (clean status row + separate action toolbar — zero squished text!)
    let rt_group = adw::PreferencesGroup::builder()
        .title(esc(s(snap, "instruments-section-runtime")))
        .description(esc(&snap.argyll_manifest_summary))
        .build();

    let status_sub = if snap.installing_argyll {
        s(snap, "status-downloading")
    } else {
        s(snap, "instruments-runtime-hint")
    };
    let status_row = adw::ActionRow::builder()
        .title(esc(&snap.argyll_status))
        .subtitle(esc(status_sub))
        .build();
    rt_group.add(&status_row);
    root.append(&rt_group);

    let rt_bar = button_bar();
    rt_bar.append(&action_btn(
        s(snap, "instruments-action-download"),
        !snap.argyll_ready,
        ctrl,
        refresh,
        UiCommand::DownloadOfficialArgyll,
    ));
    {
        let c = Rc::clone(ctrl);
        let r = Rc::clone(refresh);
        rt_bar.append(&open_file_button(
            s(snap, "instruments-action-import-archive"),
            false,
            s(snap, "instruments-action-import-archive"),
            win,
            move |path| dispatch_deferred(&c, &r, UiCommand::ImportArgyllArchive { path }),
        ));
    }
    rt_bar.append(&action_btn(
        s(snap, "action-rescan"),
        false,
        ctrl,
        refresh,
        UiCommand::RescanEnvironment,
    ));
    root.append(&rt_bar);

    // Wireless LAN Patch Server Card
    let w_sub = if snap.wireless_running {
        format!(
            "{} · {:.0}% · Seq #{}",
            snap.wireless_lan_url,
            snap.wireless_window_scale * 100.0,
            snap.wireless_sequence
        )
    } else {
        s(snap, "wireless-stopped").to_owned()
    };
    let w_card = visual_card(s(snap, "instruments-section-wireless"), Some(&w_sub));
    let w_bar = button_bar();
    w_bar.append(&action_btn(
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
    ));
    if snap.wireless_running {
        for (key, r, g, b) in [
            ("wireless-patch-white", 1.0, 1.0, 1.0),
            ("wireless-patch-gray", 0.5, 0.5, 0.5),
            ("wireless-patch-red", 1.0, 0.0, 0.0),
        ] {
            w_bar.append(&action_btn(
                s(snap, key),
                false,
                ctrl,
                refresh,
                UiCommand::SetWirelessPatchColor { r, g, b },
            ));
        }
    }
    w_card.append(&w_bar);
    if snap.wireless_running {
        let qr_widget = live_chart_widget(ctrl, ChartKind::WirelessQr, 176, 176);
        qr_widget.set_hexpand(false);
        qr_widget.set_halign(gtk::Align::Start);
        w_card.append(&qr_widget);
    }
    root.append(&w_card);

    // USB Instruments Group
    let usb_group = adw::PreferencesGroup::builder()
        .title(esc(s(snap, "instruments-section-usb")))
        .build();
    if snap.usb_instruments.is_empty() {
        usb_group.add(
            &adw::ActionRow::builder()
                .title(esc(s(snap, "instruments-usb-empty")))
                .build(),
        );
    } else {
        for dev in &snap.usb_instruments {
            let sub = dev.remediation_hint.as_deref().unwrap_or(&dev.device_path);
            usb_group.add(
                &adw::ActionRow::builder()
                    .title(esc(&format!(
                        "{} ({:04x}:{:04x}) · {}",
                        dev.vendor_name, dev.vid, dev.pid, dev.access
                    )))
                    .subtitle(esc(sub))
                    .build(),
            );
        }
    }
    root.append(&usb_group);
}
