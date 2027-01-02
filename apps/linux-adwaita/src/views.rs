//! Genuine GNOME HIG / Libadwaita 1.5 Bento Studio views:
//! - Bespoke Studio Alabaster (Light), Obsidian Studio (Dark) & ISO 12646 Neutral Gray cohesion
//! - 12-column Bento Studio layouts putting primary charts & comparators ABOVE THE FOLD
//! - 100% native Pango GTK4 widgets for Spot color swatches (ZERO Cairo toy-font mojibake!)
//! - Non-destructive SpinRows, deferred idle rebuilds, 60fps in-place Scanner drag/pan,
//!   and 1:1 pixel-native live Cairo/PangoCairo charts.

use crate::canvas::{draw_list_on_cairo, live_chart_widget, rgba_to_texture};
use achroma_charts::DrawList;
use achroma_ffi::{AchromaController, ChartKind, UiCommand, UiSnapshot};
use adw::prelude::*;
use gtk::{gio, glib, pango};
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

/// Clean natural-width horizontal button bar.
fn button_bar() -> gtk::Box {
    let bx = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    bx.set_halign(gtk::Align::Start);
    bx
}

/// 12-column responsive Bento Studio grid.
fn bento_grid() -> gtk::Grid {
    let g = gtk::Grid::new();
    g.set_column_homogeneous(true);
    g.set_column_spacing(14);
    g.set_row_spacing(14);
    g.set_hexpand(true);
    g
}

/// Sleek segmented pill bar (idempotent: clicking the already-active segment is a clean no-op).
fn segmented_bar(
    items: &[(&str, bool, UiCommand)],
    ctrl: &SharedCtrl,
    refresh: &RefreshFn,
) -> gtk::Box {
    segmented_bar_styled(items, false, ctrl, refresh)
}

fn mini_segmented_bar(
    items: &[(&str, bool, UiCommand)],
    ctrl: &SharedCtrl,
    refresh: &RefreshFn,
) -> gtk::Box {
    segmented_bar_styled(items, true, ctrl, refresh)
}

fn segmented_bar_styled(
    items: &[(&str, bool, UiCommand)],
    compact: bool,
    ctrl: &SharedCtrl,
    refresh: &RefreshFn,
) -> gtk::Box {
    let bar = gtk::Box::new(gtk::Orientation::Horizontal, 2);
    bar.add_css_class("achroma-segbar");
    if compact {
        bar.add_css_class("seg-compact");
    }
    bar.set_halign(gtk::Align::Start);
    for (label, active, cmd) in items {
        let btn = gtk::Button::with_label(label);
        if *active {
            btn.add_css_class("seg-active");
        } else {
            let c = Rc::clone(ctrl);
            let r = Rc::clone(refresh);
            let cmd_c = cmd.clone();
            btn.connect_clicked(move |_| {
                dispatch_deferred(&c, &r, cmd_c.clone());
            });
        }
        bar.append(&btn);
    }
    bar
}

/// Subtle metadata pill chip.
fn pill_badge(text: &str, extra_class: Option<&str>) -> gtk::Label {
    let lbl = gtk::Label::new(Some(text));
    lbl.add_css_class("achroma-pill");
    if let Some(cls) = extra_class {
        lbl.add_css_class(cls);
    }
    lbl
}

/// Compact mini telemetry tile for structured numeric readouts.
fn metric_tile(label: &str, value: &str) -> gtk::Box {
    let bx = gtk::Box::new(gtk::Orientation::Vertical, 3);
    bx.add_css_class("achroma-metric-tile");
    bx.set_hexpand(true);

    let lt = gtk::Label::new(Some(label));
    lt.set_halign(gtk::Align::Start);
    lt.set_ellipsize(pango::EllipsizeMode::End);
    lt.add_css_class("caption");
    lt.add_css_class("dim-label");

    let lv = gtk::Label::new(Some(value));
    lv.set_halign(gtk::Align::Start);
    lv.set_ellipsize(pango::EllipsizeMode::End);
    lv.set_tooltip_text(Some(value));
    lv.add_css_class("achroma-metric-value");

    bx.append(&lt);
    bx.append(&lv);
    bx
}

/// Compact 4-column responsive KPI strip with guaranteed ellipsizing.
fn kpi_grid(items: &[(&str, String, Option<bool>)]) -> gtk::Grid {
    let grid = gtk::Grid::new();
    grid.set_column_homogeneous(true);
    grid.set_column_spacing(12);
    grid.set_row_spacing(12);
    grid.set_hexpand(true);

    for (idx, (title, value, status)) in items.iter().enumerate() {
        let card = gtk::Box::new(gtk::Orientation::Vertical, 5);
        card.add_css_class("achroma-kpi");
        card.set_hexpand(true);

        let lbl_t = gtk::Label::new(Some(title));
        lbl_t.set_xalign(0.0);
        lbl_t.set_hexpand(true);
        lbl_t.set_ellipsize(pango::EllipsizeMode::End);
        lbl_t.set_width_chars(1);
        lbl_t.add_css_class("achroma-kpi-label");
        lbl_t.add_css_class("dim-label");

        let lbl_v = gtk::Label::new(Some(value));
        lbl_v.set_xalign(0.0);
        lbl_v.set_hexpand(true);
        lbl_v.set_ellipsize(pango::EllipsizeMode::End);
        lbl_v.set_width_chars(1);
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

/// Framed visual card for charts, heatmaps, and Bento modules.
fn visual_card(title: &str, subtitle: Option<&str>) -> gtk::Box {
    visual_card_with_accessory(title, subtitle, None::<&gtk::Widget>)
}

fn visual_card_with_accessory(
    title: &str,
    subtitle: Option<&str>,
    accessory: Option<&impl IsA<gtk::Widget>>,
) -> gtk::Box {
    let card = gtk::Box::new(gtk::Orientation::Vertical, 12);
    card.add_css_class("achroma-card");
    card.set_hexpand(true);

    let top = gtk::Box::new(gtk::Orientation::Horizontal, 10);
    let head = gtk::Box::new(gtk::Orientation::Vertical, 2);
    head.set_hexpand(true);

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
    top.append(&head);
    if let Some(acc) = accessory {
        acc.set_valign(gtk::Align::Center);
        top.append(acc);
    }
    card.append(&top);
    card
}

/// 100% native GTK4 color swatch tile (solid Cairo RGB fill + native Pango gtk::Label pill).
/// ZERO `cr.show_text` calls — guarantees crisp CJK + Unicode rendering with zero mojibake!
fn swatch_tile(rgb: [u8; 3], caption: &str) -> gtk::Overlay {
    let area = gtk::DrawingArea::builder()
        .content_height(112)
        .hexpand(true)
        .build();
    area.set_draw_func(move |_, cr, w, h| {
        cr.set_source_rgb(
            f64::from(rgb[0]) / 255.0,
            f64::from(rgb[1]) / 255.0,
            f64::from(rgb[2]) / 255.0,
        );
        cr.rectangle(0.0, 0.0, f64::from(w), f64::from(h));
        let _ = cr.fill();
    });

    let lum = 0.299 * f64::from(rgb[0]) + 0.587 * f64::from(rgb[1]) + 0.114 * f64::from(rgb[2]);
    let pill = gtk::Label::new(Some(caption));
    pill.set_halign(gtk::Align::Start);
    pill.set_valign(gtk::Align::End);
    pill.set_margin_start(10);
    pill.set_margin_end(10);
    pill.set_margin_bottom(10);
    pill.set_ellipsize(pango::EllipsizeMode::End);
    pill.add_css_class(if lum > 140.0 {
        "achroma-swatch-pill-dark"
    } else {
        "achroma-swatch-pill-light"
    });

    let ov = gtk::Overlay::new();
    ov.set_hexpand(true);
    ov.set_child(Some(&area));
    ov.add_overlay(&pill);
    ov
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
        .content_width(520)
        .content_height(420)
        .build();

    let body = gtk::Box::new(gtk::Orientation::Vertical, 12);
    body.set_margin_top(16);
    body.set_margin_bottom(16);
    body.set_margin_start(18);
    body.set_margin_end(18);
    body.add_css_class("achroma-stage-dark");

    let summary = gtk::Label::new(None);
    summary.set_halign(gtk::Align::Start);
    summary.add_css_class("heading");
    body.append(&summary);

    let guidance = gtk::Label::new(None);
    guidance.set_halign(gtk::Align::Start);
    guidance.set_wrap(true);
    guidance.add_css_class("caption");
    body.append(&guidance);

    let mut ch_widgets: Vec<(&'static str, gtk::Label, gtk::ProgressBar)> = Vec::new();
    for ch in ["R", "G", "B"] {
        let rbox = gtk::Box::new(gtk::Orientation::Horizontal, 12);
        let lbl = gtk::Label::new(None);
        lbl.set_width_chars(10);
        lbl.set_halign(gtk::Align::Start);
        let bar = gtk::ProgressBar::new();
        bar.set_valign(gtk::Align::Center);
        bar.set_hexpand(true);
        rbox.append(&lbl);
        rbox.append(&bar);
        body.append(&rbox);
        ch_widgets.push((ch, lbl, bar));
    }

    let update_hud = {
        let summary_c = summary.clone();
        let guidance_c = guidance.clone();
        move |sn: &UiSnapshot| {
            let live_tag = if sn.tuning_is_live {
                s(sn, "badge-live-data")
            } else {
                s(sn, "badge-sample-data")
            };
            summary_c.set_label(&format!(
                "{}: {:.1} cd/m²  ·  {}: {:.0} K  ·  {}: {:.2}  ({})",
                s(sn, "hud-luminance"),
                sn.tuning_luminance_nits,
                s(sn, "hud-cct"),
                sn.tuning_cct_k,
                s(sn, "hud-de"),
                sn.tuning_delta_e,
                live_tag
            ));
            let target_k = f64::from(sn.display_white_point_k.unwrap_or(6500));
            let hint = if !sn.tuning_is_live {
                s(sn, "hud-waiting-live").to_owned()
            } else if sn.tuning_delta_e <= 1.0 {
                s(sn, "hud-hint-ok").to_owned()
            } else if sn.tuning_cct_k > target_k + 80.0 {
                s(sn, "hud-hint-cool").to_owned()
            } else if sn.tuning_cct_k < target_k - 80.0 {
                s(sn, "hud-hint-warm").to_owned()
            } else {
                s(sn, "hud-hint-ok").to_owned()
            };
            guidance_c.set_label(&hint);

            let offsets = [sn.tuning_r_pct, sn.tuning_g_pct, sn.tuning_b_pct];
            for ((ch, lbl, bar), off) in ch_widgets.iter().zip(offsets) {
                lbl.set_label(&format!("{ch}  {:+.1}%", off));
                bar.set_fraction(((off + 5.0) / 10.0).clamp(0.0, 1.0));
            }
        }
    };
    update_hud(&snap);

    // Interactive Argyll `dispcal` OSD menu controls (`1`, `2`, `3`, `6`) + live keys (`Space`, `7`, `Esc`)
    let osd_row = button_bar();
    for (ftl, key) in [
        ("hud-osd-black", "1\n"),
        ("hud-osd-white-point", "2\n"),
        ("hud-osd-white-level", "3\n"),
        ("hud-osd-check-all", "6\n"),
    ] {
        osd_row.append(&action_btn(
            s(&snap, ftl),
            false,
            ctrl,
            refresh,
            UiCommand::SendPtyKey { key: key.into() },
        ));
    }
    body.append(&osd_row);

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
        UiCommand::SendPtyKey { key: "7\n".into() },
    ));
    pty_row.append(&action_btn(
        s(&snap, "pty-key-esc"),
        false,
        ctrl,
        refresh,
        UiCommand::SendPtyKey { key: "Esc".into() },
    ));
    body.append(&pty_row);

    // Live 125ms refresh loop scoped cleanly to the dialog's lifetime (stops automatically on close)
    let alive = Rc::new(RefCell::new(true));
    {
        let alive_c = Rc::clone(&alive);
        dialog.connect_closed(move |_| {
            *alive_c.borrow_mut() = false;
        });
    }
    {
        let c = Rc::clone(ctrl);
        let alive_c = Rc::clone(&alive);
        glib::timeout_add_local(std::time::Duration::from_millis(125), move || {
            if !*alive_c.borrow() {
                return glib::ControlFlow::Break;
            }
            if let Ok(guard) = c.try_borrow() {
                let live_snap = guard.snapshot();
                drop(guard);
                update_hud(&live_snap);
            }
            glib::ControlFlow::Continue
        });
    }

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
    let container = gtk::Box::new(gtk::Orientation::Vertical, 16);
    container.set_margin_top(16);
    container.set_margin_bottom(28);
    container.set_margin_start(22);
    container.set_margin_end(22);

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
    // Top Studio Header: segmented sub-tabs on left, live device pill badge on right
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

    let spacer = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    spacer.set_hexpand(true);
    header_bar.append(&spacer);

    let dev_pill = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    dev_pill.add_css_class("achroma-device-pill");
    dev_pill.set_valign(gtk::Align::Center);
    let dot = gtk::Label::new(Some("●"));
    dot.add_css_class(if snap.connected_instrument.is_some() {
        "status-dot-ok"
    } else {
        "status-dot-warn"
    });
    let mon_lbl = gtk::Label::new(Some(&format!(
        "{} · {}",
        snap.primary_display,
        snap.connected_instrument
            .as_deref()
            .unwrap_or(s(snap, "wizard-stage-idle"))
    )));
    mon_lbl.set_ellipsize(pango::EllipsizeMode::End);
    mon_lbl.set_max_width_chars(38);
    dev_pill.append(&dot);
    dev_pill.append(&mon_lbl);
    header_bar.append(&dev_pill);
    root.append(&header_bar);

    let verified = !snap.verify_worst_patch.is_empty();
    let verify_status = if !verified {
        s(snap, "verify-pending")
    } else if snap.verify_passed {
        s(snap, "verify-pass")
    } else {
        s(snap, "verify-fail")
    };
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
            if verified {
                format!("{:.2} · {verify_status}", snap.verify_mean_de)
            } else {
                verify_status.to_owned()
            },
            verified.then_some(snap.verify_passed),
        ),
        (
            s(snap, "kpi-gamut"),
            format!(
                "{:.0}% / {:.0}%",
                snap.srgb_coverage_pct, snap.p3_coverage_pct
            ),
            None,
        ),
    ]));

    if snap.display_subtab == "uniformity" {
        build_uniformity_subview(root, ctrl, refresh, snap);
        return;
    }

    // First-Run Onboarding Card when ArgyllCMS 3.0+ is not yet installed
    if !snap.argyll_ready {
        let ob = visual_card(
            s(snap, "onboarding-title"),
            Some(s(snap, "onboarding-body")),
        );
        let ob_bar = button_bar();
        let dl = action_btn(
            s(snap, "instruments-action-download"),
            true,
            ctrl,
            refresh,
            UiCommand::DownloadOfficialArgyll,
        );
        dl.set_sensitive(!snap.installing_argyll);
        ob_bar.append(&dl);
        ob_bar.append(&action_btn(
            s(snap, "nav-instruments"),
            false,
            ctrl,
            refresh,
            UiCommand::Navigate {
                route: "instruments".into(),
            },
        ));
        ob.append(&ob_bar);
        root.append(&ob);
    }

    // 1. HERO BENTO DECK (7 cols Left: Auto Calibration | 5 cols Right: Live CIE Gamut ABOVE THE FOLD)
    let hero = bento_grid();

    let wiz_card = visual_card(
        s(snap, "display-section-wizard"),
        snap.active_prompt
            .as_deref()
            .or(snap.active_job_dir.as_deref()),
    );
    wiz_card.set_vexpand(true);

    // Clean 5-step horizontal stepper with subtle chevrons (zero redundant breadcrumbs!)
    let step_strip = gtk::Box::new(gtk::Orientation::Horizontal, 5);
    for (idx, step_key) in [
        "wizard-step-1",
        "wizard-step-2",
        "wizard-step-3",
        "wizard-step-4",
        "wizard-step-5",
    ]
    .into_iter()
    .enumerate()
    {
        if idx > 0 {
            let sep = gtk::Label::new(Some("›"));
            sep.add_css_class("achroma-step-sep");
            step_strip.append(&sep);
        }
        let step_num = (idx + 1) as u8;
        let lbl = gtk::Label::new(Some(s(snap, step_key)));
        lbl.add_css_class("achroma-step-pill");
        if snap.auto_cal_step_index > step_num || snap.auto_cal_stage == "completed" {
            lbl.add_css_class("step-done");
        } else if snap.auto_cal_step_index == step_num && snap.live_job_running {
            lbl.add_css_class("step-active");
        }
        step_strip.append(&lbl);
    }
    wiz_card.append(&step_strip);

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
    let start_wiz_btn = action_btn(
        s(snap, "display-wizard-start"),
        !snap.live_job_running,
        ctrl,
        refresh,
        UiCommand::StartAutoCalibration,
    );
    start_wiz_btn.set_sensitive(!snap.live_job_running);
    wiz_btns.append(&start_wiz_btn);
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

    // Inline wizard option checkboxes (clean, zero wasted vertical form rows!)
    let wiz_checks = gtk::Box::new(gtk::Orientation::Vertical, 4);
    wiz_checks.set_margin_top(4);
    let skip_chk = gtk::CheckButton::builder()
        .label(s(snap, "display-wizard-skip-osd"))
        .active(snap.skip_osd_tuning)
        .build();
    {
        let c = Rc::clone(ctrl);
        let r = Rc::clone(refresh);
        skip_chk.connect_toggled(move |chk| {
            let live = c.borrow().state().skip_osd_tuning;
            if chk.is_active() != live {
                dispatch_deferred(
                    &c,
                    &r,
                    UiCommand::SetSkipOsdTuning {
                        skip: chk.is_active(),
                    },
                );
            }
        });
    }
    let auto_chk = gtk::CheckButton::builder()
        .label(s(snap, "display-wizard-auto-deploy"))
        .active(snap.auto_deploy_on_pass)
        .build();
    {
        let c = Rc::clone(ctrl);
        let r = Rc::clone(refresh);
        auto_chk.connect_toggled(move |chk| {
            let live = c.borrow().state().auto_deploy_on_pass;
            if chk.is_active() != live {
                dispatch_deferred(
                    &c,
                    &r,
                    UiCommand::SetAutoDeployOnPass {
                        enabled: chk.is_active(),
                    },
                );
            }
        });
    }
    wiz_checks.append(&skip_chk);
    wiz_checks.append(&auto_chk);
    let ind_chk = gtk::CheckButton::builder()
        .label(s(snap, "display-independent-verify"))
        .active(snap.independent_verification)
        .build();
    {
        let c = Rc::clone(ctrl);
        let r = Rc::clone(refresh);
        ind_chk.connect_toggled(move |chk| {
            let live = c.borrow().state().independent_verification;
            if chk.is_active() != live {
                dispatch_deferred(
                    &c,
                    &r,
                    UiCommand::SetIndependentVerification {
                        enabled: chk.is_active(),
                    },
                );
            }
        });
    }
    wiz_checks.append(&ind_chk);
    wiz_card.append(&wiz_checks);
    hero.attach(&wiz_card, 0, 0, 7, 1);

    // Right Hero Card: Live CIE Gamut with unambiguous 2-segment xy | u'v' switcher
    let cie_switch = mini_segmented_bar(
        &[
            ("xy", !snap.cie_use_uv_1976, UiCommand::ToggleCieMode),
            ("u'v'", snap.cie_use_uv_1976, UiCommand::ToggleCieMode),
        ],
        ctrl,
        refresh,
    );
    let cie_card = visual_card_with_accessory(
        if snap.cie_use_uv_1976 {
            "CIE 1976 u'v'"
        } else {
            "CIE 1931 xy"
        },
        Some(&format!(
            "sRGB {:.0}% · P3 {:.0}% · Adobe {:.0}%",
            snap.srgb_coverage_pct, snap.p3_coverage_pct, snap.adobe_rgb_coverage_pct
        )),
        Some(&cie_switch),
    );
    cie_card.append(&live_chart_widget(ctrl, ChartKind::DisplayCie, 280, 218));
    hero.attach(&cie_card, 7, 0, 5, 1);
    root.append(&hero);

    // 2. Calibration Targets & Exact Numeric Parameters (live non-destructive SpinRows)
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
            .title(esc(s(snap, "display-select-monitor")))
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
        .title(esc(s(snap, "display-target-preset")))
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

    let wp_adj = gtk::Adjustment::new(
        f64::from(snap.display_white_point_k.unwrap_or(6500)),
        3000.0,
        10000.0,
        100.0,
        500.0,
        0.0,
    );
    let wp_spin = adw::SpinRow::builder()
        .title(esc(s(snap, "display-target-wp")))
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

    let lum_adj = gtk::Adjustment::new(
        f64::from(snap.display_luminance_nits.unwrap_or(120.0)),
        40.0,
        1000.0,
        5.0,
        20.0,
        0.0,
    );
    let lum_spin = adw::SpinRow::builder()
        .title(esc(s(snap, "display-target-lum")))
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

    let curve_model = gtk::StringList::new(&[
        "Gamma 2.2",
        "sRGB",
        "L*",
        "BT.1886 (2.4)",
        s(snap, "curve-pq"),
        s(snap, "curve-hlg"),
        s(snap, "curve-native"),
    ]);
    let curve_row = adw::ComboRow::builder()
        .title(esc(s(snap, "display-target-curve")))
        .model(&curve_model)
        .selected(match snap.display_tone_curve.as_str() {
            "srgb" => 1,
            "lstar" => 2,
            "bt1886" => 3,
            "pq" => 4,
            "hlg" => 5,
            "native" => 6,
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
                4 => "pq",
                5 => "hlg",
                6 => "native",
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

    // Exact custom CIE (x, y) white point & Custom Gamma entries
    let xy_text = match (snap.display_white_x, snap.display_white_y) {
        (Some(x), Some(y)) => format!("{x:.4}, {y:.4}"),
        _ => String::new(),
    };
    let xy_entry = adw::EntryRow::builder()
        .title(esc(s(snap, "display-target-xy")))
        .text(&xy_text)
        .show_apply_button(true)
        .build();
    {
        let c = Rc::clone(ctrl);
        let cli_lbl = cli_preview.clone();
        xy_entry.connect_apply(move |entry| {
            let raw = entry.text().to_string();
            let parts: Vec<f64> = raw
                .split(|ch: char| ch == ',' || ch.is_whitespace())
                .filter_map(|t| t.trim().parse::<f64>().ok())
                .collect();
            let cmd = if parts.len() == 2 {
                UiCommand::SetDisplayWhiteXy {
                    x: Some(parts[0]),
                    y: Some(parts[1]),
                }
            } else {
                UiCommand::SetDisplayWhiteXy { x: None, y: None }
            };
            let next = c.borrow_mut().dispatch(cmd);
            cli_lbl.set_label(&next.dispcal_cli);
        });
    }
    target_group.add(&xy_entry);

    let custom_g_init = snap
        .display_tone_curve
        .strip_prefix("gamma:")
        .and_then(|v| v.parse::<f64>().ok())
        .unwrap_or(2.2);
    let gamma_adj = gtk::Adjustment::new(custom_g_init, 1.0, 3.6, 0.05, 0.2, 0.0);
    let gamma_spin = adw::SpinRow::builder()
        .title(esc(s(snap, "display-target-gamma")))
        .adjustment(&gamma_adj)
        .digits(2)
        .build();
    {
        let c = Rc::clone(ctrl);
        let cli_lbl = cli_preview.clone();
        gamma_spin.connect_value_notify(move |sp| {
            let g = sp.value() as f32;
            let next = c
                .borrow_mut()
                .dispatch(UiCommand::SetDisplayCustomGamma { gamma: g });
            cli_lbl.set_label(&next.dispcal_cli);
        });
    }
    target_group.add(&gamma_spin);

    let qual_model = gtk::StringList::new(&[
        s(snap, "display-quality-low"),
        s(snap, "display-quality-medium"),
        s(snap, "display-quality-high"),
    ]);
    let qual_row = adw::ComboRow::builder()
        .title(esc(s(snap, "display-target-quality")))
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

    // Pro Argyll parameters: Measurement Mode (-y), Patch Count, colprof Algorithm & Verification Standard
    let mode_model = gtk::StringList::new(&[
        "LCD / White LED (-yl)",
        "OLED / Wide Gamut (-ye)",
        "CRT / Refresh (-yc)",
        "Projector (-yp)",
    ]);
    let mode_row = adw::ComboRow::builder()
        .title(esc(s(snap, "display-mode-flag")))
        .model(&mode_model)
        .selected(match snap.display_mode_flag.as_str() {
            "e" => 1,
            "c" => 2,
            "p" => 3,
            _ => 0,
        })
        .build();
    {
        let c = Rc::clone(ctrl);
        let cli_lbl = cli_preview.clone();
        mode_row.connect_selected_notify(move |row| {
            let m = match row.selected() {
                1 => "e",
                2 => "c",
                3 => "p",
                _ => "l",
            };
            if c.borrow().snapshot().display_mode_flag != m {
                let next = c
                    .borrow_mut()
                    .dispatch(UiCommand::SetDisplayModeFlag { mode: m.into() });
                cli_lbl.set_label(&next.dispcal_cli);
            }
        });
    }
    target_group.add(&mode_row);

    let patch_cnt_model = gtk::StringList::new(&["Auto", "24", "48", "96", "192", "480"]);
    let patch_cnt_row = adw::ComboRow::builder()
        .title(esc(s(snap, "display-patch-count")))
        .model(&patch_cnt_model)
        .selected(match snap.display_patch_count {
            24 => 1,
            48 => 2,
            96 => 3,
            192 => 4,
            480 => 5,
            _ => 0,
        })
        .build();
    {
        let c = Rc::clone(ctrl);
        let r = Rc::clone(refresh);
        patch_cnt_row.connect_selected_notify(move |row| {
            let cnt = match row.selected() {
                1 => 24,
                2 => 48,
                3 => 96,
                4 => 192,
                5 => 480,
                _ => 0,
            };
            if c.borrow().state().display_patch_count != cnt {
                dispatch_deferred(&c, &r, UiCommand::SetDisplayPatchCount { count: cnt });
            }
        });
    }
    target_group.add(&patch_cnt_row);

    let algo_model = gtk::StringList::new(&[
        "Curves + Matrix (-as)",
        "Single Curve + Matrix (-aG)",
        "XYZ LUT (-ax)",
        "Lab LUT (-al)",
    ]);
    let algo_row = adw::ComboRow::builder()
        .title(esc(s(snap, "display-colprof-algo")))
        .model(&algo_model)
        .selected(match snap.display_colprof_algorithm.as_str() {
            "single_curve_matrix" => 1,
            "xyz_lut" => 2,
            "lab_lut" => 3,
            _ => 0,
        })
        .build();
    {
        let c = Rc::clone(ctrl);
        let r = Rc::clone(refresh);
        algo_row.connect_selected_notify(move |row| {
            let a = match row.selected() {
                1 => "single_curve_matrix",
                2 => "xyz_lut",
                3 => "lab_lut",
                _ => "curves_matrix",
            };
            if c.borrow().snapshot().display_colprof_algorithm != a {
                dispatch_deferred(
                    &c,
                    &r,
                    UiCommand::SetDisplayColprofAlgorithm {
                        algorithm: a.into(),
                    },
                );
            }
        });
    }
    target_group.add(&algo_row);

    let vstd_model = gtk::StringList::new(&[
        "ISO 12646 (Display)",
        "sRGB Reference",
        "Display P3",
        "Rec.709 / BT.1886",
        "ISO 12647-7 / Fogra",
    ]);
    let vstd_row = adw::ComboRow::builder()
        .title(esc(s(snap, "display-verify-standard")))
        .model(&vstd_model)
        .selected(match snap.verification_standard.as_str() {
            "srgb" => 1,
            "display_p3" => 2,
            "rec709_bt1886" => 3,
            "iso12647_fogra" => 4,
            _ => 0,
        })
        .build();
    {
        let c = Rc::clone(ctrl);
        let r = Rc::clone(refresh);
        vstd_row.connect_selected_notify(move |row| {
            let st = match row.selected() {
                1 => "srgb",
                2 => "display_p3",
                3 => "rec709_bt1886",
                4 => "iso12647_fogra",
                _ => "iso12646",
            };
            if c.borrow().snapshot().verification_standard != st {
                dispatch_deferred(
                    &c,
                    &r,
                    UiCommand::SetVerificationStandard {
                        standard: st.into(),
                    },
                );
            }
        });
    }
    target_group.add(&vstd_row);

    let oled_row = adw::SwitchRow::builder()
        .title(esc(if snap.oled_panel_guard {
            s(snap, "display-oled-on")
        } else {
            s(snap, "display-oled-off")
        }))
        .subtitle(esc(s(snap, "display-oled-sub")))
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
        .title(esc(s(snap, "display-ccss-import")))
        .subtitle(esc(snap
            .display_ccmx_summary
            .as_deref()
            .or(snap.display_ccss_path.as_deref())
            .unwrap_or("—")))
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
        s(snap, "display-ccmx-live"),
        false,
        ctrl,
        refresh,
        UiCommand::StartLiveCcxxMake,
    ));
    ccss_row.add_suffix(&action_btn(
        s(snap, "display-oeminst"),
        false,
        ctrl,
        refresh,
        UiCommand::StartLiveOemInst,
    ));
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

    // 3. Side-by-Side Analytics Bento Deck: 1D VCGT/TRC + Verification ΔE2000
    let analytics = bento_grid();

    let trc_card = visual_card("1D VCGT / TRC", Some("R / G / B Tone Response Curve"));
    trc_card.append(&live_chart_widget(ctrl, ChartKind::DisplayTrc, 280, 212));
    analytics.attach(&trc_card, 0, 0, 6, 1);

    let ver_badge = pill_badge(
        verify_status,
        verified.then_some(if snap.verify_passed {
            "status-pass"
        } else {
            "status-fail"
        }),
    );
    let stats = verified.then(|| {
        format!(
            "ΔE2000 {:.2} · P95 {:.2} · Max {:.2} ({})",
            snap.verify_mean_de, snap.verify_p95_de, snap.verify_max_de, snap.verify_worst_patch
        )
    });
    let ver_card = visual_card_with_accessory(
        s(snap, "display-section-verify"),
        stats.as_deref(),
        Some(&ver_badge),
    );
    if verified {
        ver_card.append(&live_chart_widget(ctrl, ChartKind::DeltaEHeatmap, 280, 148));
    }
    let export_row = button_bar();
    let record = action_btn(
        s(snap, "display-action-record-history"),
        false,
        ctrl,
        refresh,
        UiCommand::RecordCalibrationSnapshot,
    );
    record.set_sensitive(verified);
    export_row.append(&record);
    {
        let c = Rc::clone(ctrl);
        let r = Rc::clone(refresh);
        let export_html = save_file_button(
            s(snap, "display-action-export-html"),
            false,
            s(snap, "display-action-export-html"),
            "achroma-verification-report.html",
            win,
            move |path| dispatch_deferred(&c, &r, UiCommand::ExportHtmlReport { path }),
        );
        export_html.set_sensitive(verified);
        export_row.append(&export_html);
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
    {
        let c = Rc::clone(ctrl);
        let r = Rc::clone(refresh);
        let btn = save_file_button(
            s(snap, "display-export-verify-csv"),
            false,
            s(snap, "display-export-verify-csv"),
            "achroma-patches.csv",
            win,
            move |path| dispatch_deferred(&c, &r, UiCommand::ExportVerificationCsv { path }),
        );
        btn.set_sensitive(verified);
        export_row.append(&btn);
    }
    {
        let c = Rc::clone(ctrl);
        let r = Rc::clone(refresh);
        let btn = save_file_button(
            s(snap, "display-export-verify-json"),
            false,
            s(snap, "display-export-verify-json"),
            "achroma-verification.json",
            win,
            move |path| dispatch_deferred(&c, &r, UiCommand::ExportVerificationJson { path }),
        );
        btn.set_sensitive(verified);
        export_row.append(&btn);
    }
    ver_card.append(&export_row);
    analytics.attach(&ver_card, 6, 0, 6, 1);
    root.append(&analytics);

    // 4. History Drift Trend Card
    let trend_card = visual_card(s(snap, "display-section-history"), None);
    trend_card.append(&live_chart_widget(ctrl, ChartKind::HistoryTrend, 480, 140));
    root.append(&trend_card);

    // 5. Sleek Foldout Expanders for Power-User Pipeline / PTY & Native Wayland (zero default clutter!)
    let adv_group = adw::PreferencesGroup::new();

    let pipe_exp = adw::ExpanderRow::builder()
        .title(esc(s(snap, "display-section-advanced")))
        .subtitle(esc(&snap.dispcal_cli))
        .expanded(snap.show_terminal_drawer)
        .build();
    // Persist expanded state in AppState so 125ms PTY ticks never collapse the drawer!
    {
        let c = Rc::clone(ctrl);
        pipe_exp.connect_expanded_notify(move |exp| {
            if let Ok(mut guard) = c.try_borrow_mut()
                && exp.is_expanded() != guard.state().show_terminal_drawer
            {
                guard.dispatch(UiCommand::ToggleTerminalDrawer);
            }
        });
    }

    let pipe_box = gtk::Box::new(gtk::Orientation::Vertical, 10);
    pipe_box.set_margin_top(10);
    pipe_box.set_margin_bottom(10);
    pipe_box.set_margin_start(14);
    pipe_box.set_margin_end(14);
    pipe_box.append(&cli_preview);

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
    pipe_box.append(&pipe_bar);

    let log_lbl = gtk::Label::new(Some(&snap.raw_pty_log.join("\n")));
    log_lbl.set_halign(gtk::Align::Start);
    log_lbl.set_wrap(true);
    log_lbl.set_selectable(true);
    log_lbl.add_css_class("achroma-mono");
    pipe_box.append(&log_lbl);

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
        keys.append(&action_btn(s(snap, key_ftl), false, ctrl, refresh, cmd));
    }
    pipe_box.append(&keys);
    pipe_exp.add_row(&pipe_box);
    adv_group.add(&pipe_exp);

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
    let wl_exp = adw::ExpanderRow::builder()
        .title(esc(s(snap, "wayland-section-title")))
        .subtitle(esc(&wl_desc))
        .expanded(wl.active)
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
    wl_exp.add_row(&dweb_row);

    let patch_row = adw::ActionRow::builder()
        .title(esc(if snap.wayland_patch_open {
            s(snap, "wayland-patch-close")
        } else {
            s(snap, "wayland-patch-open")
        }))
        .subtitle(esc(if snap.wayland_patch_status.is_empty() {
            "wl_surface + wp_color_management_surface_v1"
        } else {
            &snap.wayland_patch_status
        }))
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
    wl_exp.add_row(&patch_row);
    if snap.wayland_patch_open {
        let color_bar = button_bar();
        color_bar.set_margin_top(6);
        color_bar.set_margin_bottom(8);
        color_bar.set_margin_start(14);
        color_bar.set_margin_end(14);
        for (lbl, (r, g, b)) in [
            (s(snap, "wireless-patch-white"), (1.0, 1.0, 1.0)),
            (s(snap, "wireless-patch-gray"), (0.5, 0.5, 0.5)),
            (s(snap, "wireless-patch-red"), (1.0, 0.0, 0.0)),
            ("G", (0.0, 1.0, 0.0)),
            ("B", (0.0, 0.0, 1.0)),
        ] {
            color_bar.append(&action_btn(
                lbl,
                false,
                ctrl,
                refresh,
                UiCommand::SetWaylandPatchColor { r, g, b },
            ));
        }
        wl_exp.add_row(&color_bar);
    }
    adv_group.add(&wl_exp);

    root.append(&adv_group);
}

fn build_uniformity_subview(
    root: &gtk::Box,
    ctrl: &SharedCtrl,
    refresh: &RefreshFn,
    snap: &UiSnapshot,
) {
    let badge = pill_badge(
        &snap.uniformity_status,
        if snap.uniformity_passed {
            Some("status-pass")
        } else if snap.uniformity_status == s(snap, "verify-fail") {
            Some("status-fail")
        } else {
            None
        },
    );
    let card = visual_card_with_accessory(
        s(snap, "uniformity-title"),
        Some(&format!(
            "{} · Max ΔLum {:.1}% · Max ΔE {:.2}",
            s(snap, "uniformity-criterion"),
            snap.uniformity_max_lum_delta_pct,
            snap.uniformity_max_de
        )),
        Some(&badge),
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

    let area = live_chart_widget(ctrl, ChartKind::DisplayUniformity, 480, 340);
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

    // 2-Column Studio Bento Workspace: Left (5 cols) Chart Setup | Right (7 cols) Strip Workbench + Pipeline
    let deck = bento_grid();

    let left_col = gtk::Box::new(gtk::Orientation::Vertical, 12);
    let chart_group = adw::PreferencesGroup::builder()
        .title(esc(s(snap, "printer-section-chart")))
        .build();

    let name_entry = adw::EntryRow::builder()
        .title(esc(s(snap, "printer-title")))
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
        .title(esc(s(snap, "printer-paper-size")))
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

    let cs_model = gtk::StringList::new(&["RGB", "CMYK", s(snap, "color-space-gray")]);
    let cs_row = adw::ComboRow::builder()
        .title(esc(s(snap, "printer-color-space")))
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
        .title(esc(s(snap, "printer-instrument")))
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
        .title(esc(s(snap, "printer-patches")))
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
        .title(esc(s(snap, "printer-fwa-toggle")))
        .subtitle(esc(&snap.printer_illuminant))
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

    let illum_model = gtk::StringList::new(&["D50", "D65", "A", "F2"]);
    let illum_row = adw::ComboRow::builder()
        .title(esc(s(snap, "printer-illuminant")))
        .model(&illum_model)
        .selected(match snap.printer_illuminant.as_str() {
            "D65" => 1,
            "A" => 2,
            "F2" => 3,
            _ => 0,
        })
        .build();
    {
        let c = Rc::clone(ctrl);
        let r = Rc::clone(refresh);
        illum_row.connect_selected_notify(move |row| {
            let ill = match row.selected() {
                1 => "D65",
                2 => "A",
                3 => "F2",
                _ => "D50",
            };
            if c.borrow().state().printer.illuminant != ill {
                dispatch_deferred(
                    &c,
                    &r,
                    UiCommand::SetPrinterIlluminant {
                        illuminant: ill.into(),
                    },
                );
            }
        });
    }
    chart_group.add(&illum_row);

    if snap.printer_color_space.eq_ignore_ascii_case("cmyk") {
        let ink_adj = gtk::Adjustment::new(
            f64::from(snap.printer_ink_limit),
            160.0,
            400.0,
            10.0,
            20.0,
            0.0,
        );
        let ink_spin = adw::SpinRow::builder()
            .title(esc(s(snap, "printer-ink-limit")))
            .adjustment(&ink_adj)
            .digits(0)
            .build();
        {
            let c = Rc::clone(ctrl);
            let r = Rc::clone(refresh);
            ink_spin.connect_value_notify(move |sp| {
                let lim = sp.value().round() as u32;
                if c.borrow().state().printer.cmyk_ink_limit != lim {
                    dispatch_deferred(&c, &r, UiCommand::SetPrinterInkLimit { limit: lim });
                }
            });
        }
        chart_group.add(&ink_spin);
    }
    left_col.append(&chart_group);

    let io_col = gtk::Box::new(gtk::Orientation::Vertical, 8);
    {
        let c = Rc::clone(ctrl);
        let r = Rc::clone(refresh);
        let exp_btn = save_file_button(
            s(snap, "printer-action-export-tiff"),
            true,
            s(snap, "printer-action-export-tiff"),
            "printer_chart_untagged16.tif",
            win,
            move |path| dispatch_deferred(&c, &r, UiCommand::ExportUntaggedChartTiff { path }),
        );
        exp_btn.set_hexpand(true);
        io_col.append(&exp_btn);
    }
    let proj_row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    proj_row.set_homogeneous(true);
    {
        let c = Rc::clone(ctrl);
        let r = Rc::clone(refresh);
        proj_row.append(&save_file_button(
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
        proj_row.append(&open_file_button(
            s(snap, "printer-action-open-proj"),
            false,
            s(snap, "printer-action-open-proj"),
            win,
            move |path| dispatch_deferred(&c, &r, UiCommand::ImportColProj { path }),
        ));
    }
    io_col.append(&proj_row);
    left_col.append(&io_col);
    deck.attach(&left_col, 0, 0, 5, 1);

    // Right column: Interactive Strip Workbench + 4-Step Pipeline
    let right_col = gtk::Box::new(gtk::Orientation::Vertical, 14);

    let strip_card = visual_card(
        s(snap, "printer-section-workbench"),
        Some(
            snap.printer_status_note
                .as_deref()
                .unwrap_or(s(snap, "printer-rescan-row-hint")),
        ),
    );
    let strip_area = live_chart_widget(ctrl, ChartKind::PrinterStrips, 360, 260);
    let total_rows = snap.printer_rows_per_page.clamp(1, 40);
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

    let sim_bar = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    sim_bar.append(&action_btn(
        s(snap, "printer-step-chartread"),
        true,
        ctrl,
        refresh,
        UiCommand::StartLiveChartread,
    ));
    sim_bar.append(&action_btn(
        s(snap, "printer-action-white-tile"),
        false,
        ctrl,
        refresh,
        UiCommand::PrinterCalibrateWhiteTile,
    ));
    let sim_sp = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    sim_sp.set_hexpand(true);
    sim_bar.append(&sim_sp);
    for (key, cmd) in [
        (
            "printer-action-scan-ok",
            UiCommand::PrinterSimulateStripPass,
        ),
        (
            "printer-action-scan-err",
            UiCommand::PrinterSimulateStripSpeedError,
        ),
    ] {
        let b = action_btn(s(snap, key), false, ctrl, refresh, cmd);
        b.add_css_class("flat");
        sim_bar.append(&b);
    }
    strip_card.append(&sim_bar);
    right_col.append(&strip_card);

    let pipe_card = visual_card(s(snap, "printer-section-pipeline"), None);
    let pipe_grid = gtk::Grid::new();
    pipe_grid.set_column_homogeneous(true);
    pipe_grid.set_column_spacing(8);
    pipe_grid.set_row_spacing(8);
    for (i, (key, cmd)) in [
        ("printer-step-targen", UiCommand::StartLivePrinterTargen),
        (
            "printer-step-printtarg",
            UiCommand::StartLivePrinterPrinttarg,
        ),
        ("printer-step-chartread", UiCommand::StartLiveChartread),
        ("printer-step-colprof", UiCommand::StartLivePrinterColprof),
    ]
    .into_iter()
    .enumerate()
    {
        let btn = action_btn(s(snap, key), false, ctrl, refresh, cmd);
        btn.set_hexpand(true);
        pipe_grid.attach(&btn, (i % 2) as i32, (i / 2) as i32, 1, 1);
    }
    pipe_card.append(&pipe_grid);
    right_col.append(&pipe_card);

    deck.attach(&right_col, 5, 0, 7, 1);
    root.append(&deck);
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

    // Compact Studio Control Card (keeps everything cleanly above the 16-bit stage!)
    let ctrl_card = visual_card(
        s(snap, "scanner-section-target"),
        Some(&snap.scanner_target_cht),
    );

    let bar1 = gtk::Box::new(gtk::Orientation::Horizontal, 8);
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
    let tpl_dd =
        gtk::DropDown::from_strings(&["IT8.7/2", "IT8.7/1", "ColorChecker 24", "ColorChecker SG"]);
    tpl_dd.set_valign(gtk::Align::Center);
    let cur_tpl = match snap.scanner_target_kind.as_str() {
        "It871Transmissive" => 1,
        "ColorChecker24" => 2,
        "ColorCheckerSg" => 3,
        _ => 0,
    };
    tpl_dd.set_selected(cur_tpl);
    {
        let c = Rc::clone(ctrl);
        let r = Rc::clone(refresh);
        tpl_dd.connect_selected_notify(move |dd| {
            let sel = dd.selected();
            if sel != cur_tpl {
                let kind = match sel {
                    1 => "it8_7_1",
                    2 => "cc24",
                    3 => "ccsg",
                    _ => "it8_7_2",
                };
                dispatch_deferred(&c, &r, UiCommand::SetScannerTarget { kind: kind.into() });
            }
        });
    }
    bar1.append(&tpl_dd);

    let bar1_sp = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    bar1_sp.set_hexpand(true);
    bar1.append(&bar1_sp);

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
    ctrl_card.append(&bar1);

    let bar2 = button_bar();
    for (key, cmd) in [
        ("scanner-zoom-out", UiCommand::ScannerZoomBy { factor: 0.8 }),
        ("scanner-zoom-in", UiCommand::ScannerZoomBy { factor: 1.25 }),
        (
            "scanner-margin-down",
            UiCommand::AdjustScannerShrink { delta: -0.05 },
        ),
        (
            "scanner-margin-up",
            UiCommand::AdjustScannerShrink { delta: 0.05 },
        ),
        ("scanner-action-reset-view", UiCommand::ScannerResetView),
    ] {
        bar2.append(&action_btn(s(snap, key), false, ctrl, refresh, cmd));
    }
    ctrl_card.append(&bar2);
    root.append(&ctrl_card);

    // Localized neutral-gray 16-bit optical stage with 60fps IN-PLACE drag & pan!
    let stage_w: i32 = 580;
    let stage_h: i32 = 362;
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
    loupe_pic.set_size_request(156, 156);
    loupe_pic.set_halign(gtk::Align::Start);
    loupe_pic.set_valign(gtk::Align::Start);
    loupe_pic.set_hexpand(false);
    loupe_pic.set_vexpand(false);
    loupe_pic.set_can_shrink(false);
    if let Some(loupe_rgba) = ctrl.borrow().render_scanner_loupe_rgba(156) {
        loupe_pic.set_paintable(Some(&rgba_to_texture(loupe_rgba, 156, 156)));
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
            if let Some(l_rgba) = c.borrow().render_scanner_loupe_rgba(156) {
                lp_ref.set_paintable(Some(&rgba_to_texture(l_rgba, 156, 156)));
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
                    if let Some(l_rgba) = c.borrow().render_scanner_loupe_rgba(156) {
                        lp_ref.set_paintable(Some(&rgba_to_texture(l_rgba, 156, 156)));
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
            let was_active = ds.borrow_mut().take().is_some();
            if was_active && !pan_mode {
                dispatch_deferred(&c, &r, UiCommand::ScannerEndDrag);
            }
        });
    }
    {
        let c = Rc::clone(ctrl);
        let r = Rc::clone(refresh);
        let ds = Rc::clone(&drag_state);
        drag.connect_cancel(move |_, _| {
            let was_active = ds.borrow_mut().take().is_some();
            if was_active && !pan_mode {
                dispatch_deferred(&c, &r, UiCommand::ScannerEndDrag);
            }
        });
    }
    draw_area.add_controller(drag);

    let overlay = gtk::Overlay::new();
    overlay.set_child(Some(&pic));
    overlay.add_overlay(&draw_area);

    let canvas_box = gtk::Box::new(gtk::Orientation::Horizontal, 18);
    canvas_box.add_css_class("achroma-stage-dark");
    canvas_box.append(&overlay);

    let loupe_col = gtk::Box::new(gtk::Orientation::Vertical, 12);
    loupe_col.set_hexpand(true);

    let corner_btns = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    for (idx, lbl) in ["TL", "TR", "BR", "BL"].into_iter().enumerate() {
        let btn = action_btn(
            lbl,
            false,
            ctrl,
            refresh,
            UiCommand::ScannerSelectCorner { index: Some(idx) },
        );
        if snap.scanner_active_corner.unwrap_or(0) == idx {
            btn.add_css_class("stage-active");
        }
        corner_btns.append(&btn);
    }
    loupe_col.append(&corner_btns);

    let loupe_lbl = gtk::Label::new(Some(s(snap, "scanner-loupe-label")));
    loupe_lbl.set_halign(gtk::Align::Start);
    loupe_lbl.add_css_class("caption");
    loupe_col.append(&loupe_lbl);

    let loupe_frame = gtk::Box::new(gtk::Orientation::Vertical, 0);
    loupe_frame.add_css_class("achroma-loupe-frame");
    loupe_frame.set_halign(gtk::Align::Start);
    loupe_frame.append(&loupe_pic);
    loupe_col.append(&loupe_frame);

    let preflight_text = if snap.scanner_clipped_pixels > 0 {
        format!(
            "{} ({} px)",
            s(snap, "scanner-clip-banner"),
            snap.scanner_clipped_pixels
        )
    } else {
        s(snap, "scanner-input-ok").to_owned()
    };
    let preflight_lbl = gtk::Label::new(Some(&preflight_text));
    preflight_lbl.set_halign(gtk::Align::Start);
    preflight_lbl.set_wrap(true);
    preflight_lbl.set_max_width_chars(24);
    preflight_lbl.add_css_class("caption");
    preflight_lbl.add_css_class(if snap.scanner_clipped_pixels > 0 {
        "status-fail"
    } else {
        "dim-label"
    });
    loupe_col.append(&preflight_lbl);

    let sc_pipe_btns = gtk::Box::new(gtk::Orientation::Vertical, 8);
    sc_pipe_btns.set_margin_top(6);
    let scanin_btn = action_btn(
        s(snap, "scanner-step-scanin"),
        false,
        ctrl,
        refresh,
        UiCommand::StartLiveScannerScanin,
    );
    scanin_btn.set_hexpand(true);
    let colprof_btn = action_btn(
        s(snap, "scanner-step-colprof"),
        true,
        ctrl,
        refresh,
        UiCommand::StartLiveScannerColprof,
    );
    colprof_btn.set_hexpand(true);
    sc_pipe_btns.append(&scanin_btn);
    sc_pipe_btns.append(&colprof_btn);
    loupe_col.append(&sc_pipe_btns);

    canvas_box.append(&loupe_col);
    root.append(&canvas_box);
}

fn build_spot_view(root: &gtk::Box, ctrl: &SharedCtrl, refresh: &RefreshFn, snap: &UiSnapshot) {
    let de_str = snap
        .spot_delta_e_ref
        .map(|d| format!("{d:.2}"))
        .unwrap_or_else(|| "—".to_owned());
    let de_pass = snap.spot_delta_e_ref.map(|d| d <= 2.0);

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
        (s(snap, "spot-de"), de_str, de_pass),
        (
            s(snap, "spot-cri"),
            format!("Ra {:.0} · R9 {:.0}", snap.spot_cri_ra, snap.spot_cri_r9),
            None,
        ),
    ]));

    // 2-Column Studio Bento Deck:
    // Left (5 cols): Localized Neutral-Gray Swatch Comparator (100% Native GTK4 Pango labels — ZERO mojibake!)
    // Right (7 cols): Chromaticity Telemetry 2×2 Grid + ISO 12646 Ambient Target Advisor + Mode controls
    let top_deck = bento_grid();

    let stage = gtk::Box::new(gtk::Orientation::Vertical, 12);
    stage.add_css_class("achroma-stage-dark");
    stage.set_vexpand(true);

    let stage_t = gtk::Label::new(Some(s(snap, "spot-swatch-stage-title")));
    stage_t.add_css_class("heading");
    stage_t.set_halign(gtk::Align::Start);
    stage.append(&stage_t);

    let m_rgb = snap.spot_swatch_rgb;
    let r_rgb = snap.spot_ref_swatch_rgb.unwrap_or([0x32, 0x32, 0x36]);
    let m_lbl = format!(
        "{}  #{:02X}{:02X}{:02X}",
        s(snap, "spot-swatch-measured"),
        m_rgb[0],
        m_rgb[1],
        m_rgb[2]
    );
    let r_lbl = match snap.spot_ref_swatch_rgb {
        Some(r) => format!(
            "{}  #{:02X}{:02X}{:02X}",
            s(snap, "spot-swatch-reference"),
            r[0],
            r[1],
            r[2]
        ),
        None => s(snap, "spot-no-ref").to_owned(),
    };

    let swatch_row = gtk::Box::new(gtk::Orientation::Horizontal, 2);
    swatch_row.set_homogeneous(true);
    swatch_row.add_css_class("achroma-swatch-frame");
    swatch_row.set_overflow(gtk::Overflow::Hidden);
    swatch_row.append(&swatch_tile(m_rgb, &m_lbl));
    swatch_row.append(&swatch_tile(r_rgb, &r_lbl));
    stage.append(&swatch_row);

    let sw_btns = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    sw_btns.set_homogeneous(true);
    sw_btns.append(&action_btn(
        s(snap, "spot-action-measure"),
        true,
        ctrl,
        refresh,
        UiCommand::SpotSimulateReading,
    ));
    sw_btns.append(&action_btn(
        s(snap, "spot-action-set-ref"),
        false,
        ctrl,
        refresh,
        UiCommand::SpotSetReference,
    ));
    stage.append(&sw_btns);
    top_deck.attach(&stage, 0, 0, 5, 1);

    // Right Bento Card: Structured Chromaticity Telemetry + Ambient Advisor + Measurement Controls
    let tele_card = visual_card(s(snap, "spot-section-telemetry"), None);

    let tgrid = gtk::Grid::new();
    tgrid.set_column_homogeneous(true);
    tgrid.set_column_spacing(8);
    tgrid.set_row_spacing(8);
    tgrid.attach(
        &metric_tile(
            "CIE 1931 xy",
            &format!("{:.4}, {:.4}", snap.spot_xy[0], snap.spot_xy[1]),
        ),
        0,
        0,
        1,
        1,
    );
    tgrid.attach(
        &metric_tile(
            "CIE 1976 u'v'",
            &format!("{:.4}, {:.4}", snap.spot_uv[0], snap.spot_uv[1]),
        ),
        1,
        0,
        1,
        1,
    );
    tgrid.attach(
        &metric_tile(
            "CIE L*a*b*",
            &format!(
                "{:.1}, {:+.1}, {:+.1}",
                snap.spot_lab[0], snap.spot_lab[1], snap.spot_lab[2]
            ),
        ),
        0,
        1,
        1,
        1,
    );
    tgrid.attach(
        &metric_tile(
            "CIE XYZ · Lux",
            &format!(
                "{:.0}, {:.0}, {:.0} · {:.0} lx",
                snap.spot_xyz[0], snap.spot_xyz[1], snap.spot_xyz[2], snap.spot_lux
            ),
        ),
        1,
        1,
        1,
        1,
    );
    tele_card.append(&tgrid);

    let advice_row = gtk::Box::new(gtk::Orientation::Horizontal, 10);
    let advice_lbl = gtk::Label::new(Some(&format!(
        "{}: {:.0} cd/m²",
        s(snap, "spot-ambient-advice"),
        snap.spot_recommended_nits
    )));
    advice_lbl.set_hexpand(true);
    advice_lbl.set_halign(gtk::Align::Start);
    advice_lbl.set_ellipsize(pango::EllipsizeMode::End);
    advice_lbl.add_css_class("caption");
    advice_row.append(&advice_lbl);
    advice_row.append(&action_btn(
        s(snap, "spot-apply-recommended"),
        false,
        ctrl,
        refresh,
        UiCommand::ApplyRecommendedLuminance,
    ));
    tele_card.append(&advice_row);

    let mode_row = gtk::Box::new(gtk::Orientation::Horizontal, 10);
    mode_row.append(&mini_segmented_bar(
        &[
            (
                s(snap, "spot-mode-emissive"),
                !snap.spot_ambient_mode,
                UiCommand::SpotToggleAmbient,
            ),
            (
                s(snap, "spot-mode-ambient"),
                snap.spot_ambient_mode,
                UiCommand::SpotToggleAmbient,
            ),
        ],
        ctrl,
        refresh,
    ));
    mode_row.append(&action_btn(
        s(snap, "spot-action-run-live"),
        false,
        ctrl,
        refresh,
        UiCommand::StartLiveSpotread,
    ));
    let cont_chk = gtk::CheckButton::builder()
        .label(s(snap, "spot-continuous"))
        .active(snap.spot_continuous_mode)
        .valign(gtk::Align::Center)
        .build();
    {
        let c = Rc::clone(ctrl);
        let r = Rc::clone(refresh);
        cont_chk.connect_toggled(move |chk| {
            let live = c.borrow().state().spot.continuous_mode;
            if chk.is_active() != live {
                dispatch_deferred(&c, &r, UiCommand::SpotToggleContinuous);
            }
        });
    }
    mode_row.append(&cont_chk);
    tele_card.append(&mode_row);

    top_deck.attach(&tele_card, 5, 0, 7, 1);
    root.append(&top_deck);

    // Full-Width 72-Band Smooth Visible-Spectrum Rainbow SPD Card (clean minimal header)
    let spd_card = visual_card(s(snap, "spot-section-live"), None);
    spd_card.append(&live_chart_widget(ctrl, ChartKind::SpotSpd, 480, 238));
    root.append(&spd_card);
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
            .title(esc(s(snap, "profiles-section-lut3d")))
            .description(esc(s(snap, "profiles-lut-note")))
            .build();

        let src_model = gtk::StringList::new(&[
            "Rec.709 (BT.1886)",
            "sRGB",
            "Display P3",
            "Adobe RGB (1998)",
            "Rec.2020 (SDR)",
            "Rec.2020 PQ (HDR10)",
        ]);
        let src_row = adw::ComboRow::builder()
            .title(esc(s(snap, "profiles-lut-source")))
            .model(&src_model)
            .selected(match snap.lut_source_space.as_str() {
                "srgb" => 1,
                "display_p3" => 2,
                "adobe_rgb" => 3,
                "rec2020" => 4,
                "rec2020_pq" => 5,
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
                    3 => "adobe_rgb",
                    4 => "rec2020",
                    5 => "rec2020_pq",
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
            .title(esc(s(snap, "profiles-lut-grid")))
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
            s(snap, "intent-perceptual"),
            s(snap, "intent-relative"),
            s(snap, "intent-absolute"),
        ]);
        let intent_row = adw::ComboRow::builder()
            .title(esc(s(snap, "profiles-lut-intent")))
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
            .title(esc(&snap.profile_selected_label))
            .subtitle(esc(&format!("{}³ .cube", snap.lut_grid_size)))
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

    // Inspector Summary Card with sleek metadata pill chips
    let insp_card = visual_card(
        s(snap, "profiles-section-inspector"),
        Some(&snap.profile_selected_label),
    );
    let pills = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    pills.append(&pill_badge(
        &format!("{} / {}", snap.profile_class, snap.profile_color_space),
        None,
    ));
    pills.append(&pill_badge(&format!("{} B", snap.profile_size_bytes), None));
    pills.append(&pill_badge(
        if snap.profile_has_vcgt {
            "VCGT ✓"
        } else {
            "VCGT —"
        },
        snap.profile_has_vcgt.then_some("status-pass"),
    ));
    pills.append(&pill_badge(
        if snap.profile_has_mhc2 {
            "MHC2 ✓"
        } else {
            "MHC2 —"
        },
        snap.profile_has_mhc2.then_some("status-pass"),
    ));
    pills.append(&pill_badge(
        &format!(
            "v{} · sRGB {:.1}% · P3 {:.1}% · Adobe {:.1}%",
            snap.profile_icc_version,
            snap.profile_srgb_pct.unwrap_or(0.0),
            snap.profile_p3_pct.unwrap_or(0.0),
            snap.profile_adobe_pct.unwrap_or(0.0),
        ),
        None,
    ));
    if let Some(cct) = snap.profile_cct_k {
        pills.append(&pill_badge(&format!("{cct:.0} K"), None));
    }
    if !snap.profile_tags.is_empty() {
        pills.append(&pill_badge(
            &format!(
                "{}: {}",
                s(snap, "profiles-tags-label"),
                snap.profile_tags.len()
            ),
            None,
        ));
    }
    insp_card.append(&pills);

    let btn_row = gtk::Box::new(gtk::Orientation::Horizontal, 10);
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
    let cmp_sp = gtk::Box::new(gtk::Orientation::Horizontal, 0);
    cmp_sp.set_hexpand(true);
    btn_row.append(&cmp_sp);
    let cmp_lbl = snap.profile_compare_label.as_deref().unwrap_or("");
    let is_cmp_srgb = cmp_lbl.contains("sRGB");
    let is_cmp_p3 = cmp_lbl.contains("P3");
    let is_cmp_none = snap.profile_compare_label.is_none();
    btn_row.append(&mini_segmented_bar(
        &[
            (
                s(snap, "profiles-action-clear-compare"),
                is_cmp_none,
                UiCommand::ClearCompareProfile,
            ),
            (
                s(snap, "profiles-action-compare-srgb"),
                is_cmp_srgb,
                UiCommand::SetCompareBuiltinSrgb,
            ),
            (
                s(snap, "profiles-action-compare-p3"),
                is_cmp_p3,
                UiCommand::SetCompareBuiltinP3,
            ),
        ],
        ctrl,
        refresh,
    ));
    insp_card.append(&btn_row);
    root.append(&insp_card);

    // Side-by-side Dual CIE & TRC Cards
    let charts_grid = bento_grid();
    let cie_card = visual_card(
        s(snap, "profiles-section-gamut"),
        snap.profile_compare_label.as_deref(),
    );
    cie_card.append(&live_chart_widget(
        ctrl,
        ChartKind::ProfileDualCie,
        300,
        232,
    ));
    charts_grid.attach(&cie_card, 0, 0, 6, 1);

    let trc_card = visual_card("1D TRC / VCGT", Some(&snap.profile_selected_label));
    trc_card.append(&live_chart_widget(ctrl, ChartKind::ProfileTrc, 300, 232));
    charts_grid.attach(&trc_card, 6, 0, 6, 1);
    root.append(&charts_grid);

    if !snap.installed_profiles.is_empty() {
        let sys_group = adw::PreferencesGroup::builder()
            .title(esc(s(snap, "profiles-section-dirs")))
            .build();
        let search_entry = gtk::SearchEntry::builder()
            .placeholder_text(s(snap, "profiles-search-placeholder"))
            .margin_bottom(6)
            .build();
        let list_box = gtk::Box::new(gtk::Orientation::Vertical, 4);
        let mut row_entries: Vec<(String, adw::ActionRow)> = Vec::new();
        for p in &snap.installed_profiles {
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
            list_box.append(&row);
            row_entries.push((
                format!("{} {}", name.to_ascii_lowercase(), p.to_ascii_lowercase()),
                row,
            ));
        }
        search_entry.connect_search_changed(move |se| {
            let q = se.text().to_string().to_ascii_lowercase();
            for (haystack, row) in &row_entries {
                row.set_visible(q.is_empty() || haystack.contains(&q));
            }
        });
        sys_group.add(&search_entry);
        sys_group.add(&list_box);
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
    let bypass_row = adw::ActionRow::builder()
        .title(esc(s(snap, "profiles-deploy-bypass")))
        .subtitle(esc(&plan.bypass_command_preview))
        .build();
    bypass_row.add_suffix(&action_btn(
        s(snap, "display-bypass-now"),
        false,
        ctrl,
        refresh,
        UiCommand::ExecuteCalibrationBypass,
    ));
    dep_group.add(&bypass_row);
    root.append(&dep_group);
}

fn build_instruments_view(
    root: &gtk::Box,
    win: &adw::ApplicationWindow,
    ctrl: &SharedCtrl,
    refresh: &RefreshFn,
    snap: &UiSnapshot,
) {
    // 2-Column Studio Bento Deck: Left (6 cols) Argyll Runtime + USB | Right (6 cols) LAN Wireless Patch Server
    let deck = bento_grid();

    let left_col = gtk::Box::new(gtk::Orientation::Vertical, 14);

    let rt_badge = pill_badge(
        if snap.argyll_ready {
            s(snap, "sidebar-argyll-ready")
        } else if snap.installing_argyll {
            "…"
        } else {
            s(snap, "sidebar-argyll-missing")
        },
        Some(if snap.argyll_ready {
            "status-pass"
        } else {
            "status-fail"
        }),
    );
    let rt_card = visual_card_with_accessory(
        s(snap, "instruments-section-runtime"),
        Some(&snap.argyll_status),
        Some(&rt_badge),
    );
    let rt_hint = gtk::Label::new(Some(if snap.installing_argyll {
        s(snap, "status-downloading")
    } else {
        s(snap, "instruments-runtime-hint")
    }));
    rt_hint.set_halign(gtk::Align::Start);
    rt_hint.set_wrap(true);
    rt_hint.add_css_class("caption");
    rt_hint.add_css_class("dim-label");
    rt_card.append(&rt_hint);

    let rt_bar = button_bar();
    let dl_btn = action_btn(
        s(snap, "instruments-action-download"),
        !snap.argyll_ready,
        ctrl,
        refresh,
        UiCommand::DownloadOfficialArgyll,
    );
    dl_btn.set_sensitive(!snap.installing_argyll);
    rt_bar.append(&dl_btn);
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
    rt_card.append(&rt_bar);
    left_col.append(&rt_card);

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
    left_col.append(&usb_group);
    deck.attach(&left_col, 0, 0, 6, 1);

    // Right Bento Card: LAN Wireless Patch Server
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
    w_card.append(&w_bar);

    if snap.wireless_running {
        let patch_bar = button_bar();
        for (key, r, g, b) in [
            ("wireless-patch-white", 1.0, 1.0, 1.0),
            ("wireless-patch-gray", 0.5, 0.5, 0.5),
            ("wireless-patch-red", 1.0, 0.0, 0.0),
        ] {
            patch_bar.append(&action_btn(
                s(snap, key),
                false,
                ctrl,
                refresh,
                UiCommand::SetWirelessPatchColor { r, g, b },
            ));
        }
        w_card.append(&patch_bar);

        let qr_widget = live_chart_widget(ctrl, ChartKind::WirelessQr, 184, 184);
        qr_widget.set_hexpand(false);
        qr_widget.set_halign(gtk::Align::Start);
        w_card.append(&qr_widget);
    }
    deck.attach(&w_card, 6, 0, 6, 1);
    root.append(&deck);
}
