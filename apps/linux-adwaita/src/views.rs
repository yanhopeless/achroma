//! Genuine GNOME HIG / Libadwaita 1.5 views (`AdwPreferencesGroup`, `AdwActionRow`,
//! `AdwSwitchRow`, `AdwClamp`, `gtk::FileDialog`) backed directly by `AchromaController`.

use crate::canvas::{chart_widget, draw_list_on_cairo, rgba_to_texture, svg_picture};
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

pub fn build_active_page(
    win: &adw::ApplicationWindow,
    ctrl: &SharedCtrl,
    refresh: &RefreshFn,
    snap: &UiSnapshot,
) -> gtk::ScrolledWindow {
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

    let clamp = adw::Clamp::builder()
        .maximum_size(940)
        .tightening_threshold(640)
        .child(&container)
        .build();

    gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .vexpand(true)
        .hexpand(true)
        .child(&clamp)
        .build()
}

fn build_display_view(
    root: &gtk::Box,
    win: &adw::ApplicationWindow,
    ctrl: &SharedCtrl,
    refresh: &RefreshFn,
    snap: &UiSnapshot,
) {
    // 1. Device, instrument & OLED guard
    let dev_group = adw::PreferencesGroup::builder()
        .title(s(snap, "display-section-device"))
        .build();

    let display_row = adw::ActionRow::builder()
        .title(&snap.primary_display)
        .subtitle(
            snap.connected_instrument
                .as_deref()
                .unwrap_or("No instrument attached (live PTY & mock replay ready)"),
        )
        .build();
    display_row.add_suffix(&action_btn(
        if snap.live_job_running {
            "Stop dispcal"
        } else {
            "Run dispcal"
        },
        !snap.live_job_running,
        ctrl,
        refresh,
        if snap.live_job_running {
            UiCommand::StopLiveJob
        } else {
            UiCommand::StartLiveDispcal
        },
    ));
    dev_group.add(&display_row);

    let oled_row = adw::SwitchRow::builder()
        .title(if snap.oled_panel_guard {
            s(snap, "display-oled-on")
        } else {
            s(snap, "display-oled-off")
        })
        .subtitle("10% APL window + black surround to prevent OLED ABL drift")
        .active(snap.oled_panel_guard)
        .build();
    {
        let c = Rc::clone(ctrl);
        let r = Rc::clone(refresh);
        let current = snap.oled_panel_guard;
        oled_row.connect_active_notify(move |sw| {
            if sw.is_active() != current {
                dispatch_and_refresh(&c, &r, UiCommand::ToggleOledGuard);
            }
        });
    }
    dev_group.add(&oled_row);
    root.append(&dev_group);

    // 2. Native Wayland Color Pipeline (`wp_color_manager_v1`)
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
        format!("{} · Compositor / colord ICC path", wl.compositor_label)
    } else {
        "Non-Wayland session (auto-activates wp_color_manager_v1 under native Wayland)".to_owned()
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
        let cur = snap.wayland_dweb_enabled;
        dweb_row.connect_active_notify(move |sw| {
            if sw.is_active() != cur {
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
            "Pure-Rust wl_surface + wp_color_management_surface_v1 identity passthrough"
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
        color_box.append(&action_btn(
            s(snap, "wireless-patch-white"),
            false,
            ctrl,
            refresh,
            UiCommand::SetWaylandPatchColor {
                r: 1.0,
                g: 1.0,
                b: 1.0,
            },
        ));
        color_box.append(&action_btn(
            s(snap, "wireless-patch-gray"),
            false,
            ctrl,
            refresh,
            UiCommand::SetWaylandPatchColor {
                r: 0.5,
                g: 0.5,
                b: 0.5,
            },
        ));
        color_box.append(&action_btn(
            s(snap, "wireless-patch-red"),
            false,
            ctrl,
            refresh,
            UiCommand::SetWaylandPatchColor {
                r: 1.0,
                g: 0.0,
                b: 0.0,
            },
        ));
        wl_group.add(&color_box);
    }
    root.append(&wl_group);

    // 3. Target presets & live ArgyllCMS CLI
    let target_group = adw::PreferencesGroup::builder()
        .title(s(snap, "display-section-target"))
        .description(&snap.dispcal_cli)
        .build();

    let preset_box = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    for (id, key) in [
        ("srgb_d65", "display-preset-srgb"),
        ("display_p3", "display-preset-p3"),
        ("soft_proof_d50", "display-preset-softproof"),
        ("native", "display-preset-native"),
    ] {
        preset_box.append(&action_btn(
            s(snap, key),
            snap.preset == id,
            ctrl,
            refresh,
            UiCommand::ApplyDisplayPreset {
                preset: id.to_owned(),
            },
        ));
    }
    target_group.add(&preset_box);
    root.append(&target_group);

    // 4. CIE Gamut & TRC Charts
    let charts_row = gtk::Box::new(gtk::Orientation::Horizontal, 16);
    charts_row.set_homogeneous(true);
    let cie_dl = ctrl.borrow().build_chart(ChartKind::DisplayCie, 360.0, 220.0);
    let trc_dl = ctrl.borrow().build_chart(ChartKind::DisplayTrc, 360.0, 220.0);
    charts_row.append(&chart_widget(cie_dl, 300, 210));
    charts_row.append(&chart_widget(trc_dl, 300, 210));
    root.append(&charts_row);

    // 5. Verification, History & Reports
    let ver_group = adw::PreferencesGroup::builder()
        .title(s(snap, "display-section-verify"))
        .description(format!(
            "Mean ΔE {:.2} · P95 ΔE {:.2} · Max ΔE {:.2} ({}) · {}",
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

    let export_row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    export_row.set_margin_top(10);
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
            "Export HTML Verification Report",
            "achroma-verification-report.html",
            win,
            move |path| dispatch_and_refresh(&c, &r, UiCommand::ExportHtmlReport { path }),
        ));
    }
    {
        let c = Rc::clone(ctrl);
        let r = Rc::clone(refresh);
        export_row.append(&save_file_button(
            s(snap, "display-action-export-csv"),
            false,
            "Export Calibration History CSV",
            "achroma-history.csv",
            win,
            move |path| dispatch_and_refresh(&c, &r, UiCommand::ExportHistoryCsv { path }),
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
        snap.show_terminal_drawer,
        ctrl,
        refresh,
        UiCommand::ToggleTerminalDrawer,
    ));
    ver_group.add(&export_row);
    root.append(&ver_group);

    if snap.show_terminal_drawer {
        let pty_group = adw::PreferencesGroup::builder()
            .title("Raw ArgyllCMS PTY Console")
            .description(snap.raw_pty_log.join("\n"))
            .build();
        let keys = gtk::Box::new(gtk::Orientation::Horizontal, 8);
        for (lbl, cmd) in [
            ("Send Space", UiCommand::SendPtyKey { key: "Space".into() }),
            ("Send 7", UiCommand::SendPtyKey { key: "7".into() }),
            ("Send Esc", UiCommand::SendPtyKey { key: "Esc".into() }),
            (
                "Replay i1Display",
                UiCommand::ReplayMock {
                    family: "i1display".into(),
                },
            ),
        ] {
            keys.append(&action_btn(lbl, false, ctrl, refresh, cmd));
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
            "{} · {} · {} patches · {} pages ({} rows × {} cols)",
            snap.printer_project_name,
            snap.printer_color_space,
            snap.printer_total_patches,
            snap.printer_pages,
            snap.printer_rows_per_page,
            snap.printer_cols_per_row
        ))
        .build();

    let cs_row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    for (lbl, sp) in [("RGB", "rgb"), ("CMYK", "cmyk"), ("Grayscale", "gray")] {
        cs_row.append(&action_btn(
            lbl,
            snap.printer_color_space.eq_ignore_ascii_case(sp),
            ctrl,
            refresh,
            UiCommand::SetPrinterColorSpace {
                space: sp.to_owned(),
            },
        ));
    }
    for n in [210_u32, 480, 960] {
        cs_row.append(&action_btn(
            &format!("{n}"),
            snap.printer_total_patches == n,
            ctrl,
            refresh,
            UiCommand::SetPrinterPatchCount { count: n },
        ));
    }
    chart_group.add(&cs_row);

    let io_row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    io_row.set_margin_top(8);
    {
        let c = Rc::clone(ctrl);
        let r = Rc::clone(refresh);
        io_row.append(&save_file_button(
            s(snap, "printer-action-save-colproj"),
            false,
            "Save .colproj Archive",
            "printer_job.colproj",
            win,
            move |path| dispatch_and_refresh(&c, &r, UiCommand::ExportColProj { path }),
        ));
    }
    {
        let c = Rc::clone(ctrl);
        let r = Rc::clone(refresh);
        io_row.append(&open_file_button(
            s(snap, "printer-action-open-colproj"),
            false,
            "Open .colproj Archive",
            win,
            move |path| dispatch_and_refresh(&c, &r, UiCommand::ImportColProj { path }),
        ));
    }
    {
        let c = Rc::clone(ctrl);
        let r = Rc::clone(refresh);
        io_row.append(&save_file_button(
            s(snap, "printer-action-export-tiff"),
            true,
            "Export Untagged 16-bit Chart TIFF",
            "printer_chart_untagged16.tif",
            win,
            move |path| dispatch_and_refresh(&c, &r, UiCommand::ExportUntaggedChartTiff { path }),
        ));
    }
    chart_group.add(&io_row);
    root.append(&chart_group);

    let strip_group = adw::PreferencesGroup::builder()
        .title(s(snap, "printer-section-strips"))
        .description(format!(
            "Active Row {} ({}/{}) · {}",
            snap.printer_active_row_label,
            snap.printer_completed_rows,
            snap.printer_rows_per_page,
            snap.printer_chartread_cli
        ))
        .build();

    let strip_dl = ctrl
        .borrow()
        .build_chart(ChartKind::PrinterStrips, 680.0, 210.0);
    strip_group.add(&chart_widget(strip_dl, 500, 190));

    let act_row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    act_row.set_margin_top(8);
    act_row.append(&action_btn(
        s(snap, "printer-action-next-row"),
        true,
        ctrl,
        refresh,
        UiCommand::PrinterSimulateStripPass,
    ));
    act_row.append(&action_btn(
        s(snap, "printer-action-sim-speed-err"),
        false,
        ctrl,
        refresh,
        UiCommand::PrinterSimulateStripSpeedError,
    ));
    act_row.append(&action_btn(
        s(snap, "printer-action-white-tile"),
        false,
        ctrl,
        refresh,
        UiCommand::PrinterCalibrateWhiteTile,
    ));
    act_row.append(&action_btn(
        "Run chartread",
        false,
        ctrl,
        refresh,
        UiCommand::StartLiveChartread,
    ));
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
    let target_group = adw::PreferencesGroup::builder()
        .title(s(snap, "scanner-section-target"))
        .description(format!(
            "{} ({}×{} {}b · clip {:.2}%) · {}",
            snap.scanner_image_label,
            snap.scanner_image_width,
            snap.scanner_image_height,
            snap.scanner_image_bpp,
            snap.scanner_clip_pct,
            snap.scanner_target_cht
        ))
        .build();

    let ctrl_row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    {
        let c = Rc::clone(ctrl);
        let r = Rc::clone(refresh);
        ctrl_row.append(&open_file_button(
            s(snap, "scanner-action-import-tiff"),
            true,
            "Import 16-bit Linear Scanner TIFF",
            win,
            move |path| dispatch_and_refresh(&c, &r, UiCommand::ImportScannerTiff { path }),
        ));
    }
    for (lbl, k) in [
        ("IT8.7/2", "it8_7_2"),
        ("IT8.7/1", "it8_7_1"),
        ("ColorChecker 24", "cc24"),
        ("ColorChecker SG", "ccsg"),
    ] {
        ctrl_row.append(&action_btn(
            lbl,
            false,
            ctrl,
            refresh,
            UiCommand::SetScannerTarget { kind: k.to_owned() },
        ));
    }
    ctrl_row.append(&action_btn(
        s(snap, "scanner-action-reset-view"),
        false,
        ctrl,
        refresh,
        UiCommand::ScannerResetView,
    ));
    target_group.add(&ctrl_row);
    root.append(&target_group);

    // Interactive 16-bit RGBA viewport + transparent `.cht` vector overlay + 2.5x Loupe
    let stage_w: i32 = 580;
    let stage_h: i32 = 360;
    let rgba = ctrl
        .borrow()
        .render_scanner_rgba(stage_w as u32, stage_h as u32);
    let bg_tex = rgba_to_texture(rgba, stage_w, stage_h);
    let pic = gtk::Picture::for_paintable(&bg_tex);
    pic.set_size_request(stage_w, stage_h);

    let overlay_dl = ctrl
        .borrow()
        .build_chart(ChartKind::ScannerOverlay, stage_w as f32, stage_h as f32);
    let draw_area = gtk::DrawingArea::builder()
        .content_width(stage_w)
        .content_height(stage_h)
        .build();
    draw_area.set_draw_func(move |_area, cr, _, _| {
        draw_list_on_cairo(cr, &overlay_dl);
    });

    // Pointer click selects/moves nearest corner fiducial
    let click = gtk::GestureClick::new();
    {
        let c = Rc::clone(ctrl);
        let r = Rc::clone(refresh);
        click.connect_pressed(move |_, _, x, y| {
            let u = (x as f32 / stage_w as f32).clamp(0.0, 1.0);
            let v = (y as f32 / stage_h as f32).clamp(0.0, 1.0);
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
            dispatch_and_refresh(
                &c,
                &r,
                UiCommand::ScannerMoveCorner {
                    index: best_idx,
                    u,
                    v,
                    dragging: false,
                },
            );
        });
    }
    draw_area.add_controller(click);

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
        loupe_col.append(&gtk::Label::new(Some(s(snap, "scanner-loupe-title"))));
        loupe_col.append(&lp);
    }
    canvas_box.append(&loupe_col);
    root.append(&canvas_box);
}

fn build_spot_view(
    root: &gtk::Box,
    ctrl: &SharedCtrl,
    refresh: &RefreshFn,
    snap: &UiSnapshot,
) {
    let de_str = snap
        .spot_delta_e_ref
        .map(|d| format!("ΔE2000 {d:.2}"))
        .unwrap_or_else(|| "No reference".to_owned());

    let group = adw::PreferencesGroup::builder()
        .title(s(snap, "spot-section-live"))
        .description(format!(
            "{:.1} cd/m² · {:.0} K · {de_str} · XYZ ({:.2}, {:.2}, {:.2}) · Lab ({:.2}, {:.2}, {:.2})",
            snap.spot_xyz[1],
            snap.spot_cct_k,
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

    let row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    row.set_margin_top(10);
    row.append(&action_btn(
        s(snap, "spot-action-measure"),
        true,
        ctrl,
        refresh,
        UiCommand::SpotSimulateReading,
    ));
    row.append(&action_btn(
        s(snap, "spot-action-set-ref"),
        false,
        ctrl,
        refresh,
        UiCommand::SpotSetReference,
    ));
    row.append(&action_btn(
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
    row.append(&action_btn(
        "Run spotread",
        false,
        ctrl,
        refresh,
        UiCommand::StartLiveSpotread,
    ));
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

    let btn_row = gtk::Box::new(gtk::Orientation::Horizontal, 8);
    {
        let c = Rc::clone(ctrl);
        let r = Rc::clone(refresh);
        btn_row.append(&open_file_button(
            s(snap, "profiles-action-import"),
            true,
            "Import ICC / ICM Profile",
            win,
            move |path| dispatch_and_refresh(&c, &r, UiCommand::ImportProfile { path }),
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

    // Native OS / Wayland Compositor Deployment Group
    let plan = &snap.deploy_plan;
    let dep_group = adw::PreferencesGroup::builder()
        .title(s(snap, "profiles-section-deploy"))
        .description(format!("{} · {}", plan.backend_label, plan.notes))
        .build();
    let apply_row = adw::ActionRow::builder()
        .title("Apply Command")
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

    let status_row = adw::ActionRow::builder()
        .title(&snap.argyll_status)
        .subtitle("Isolated app-local ArgyllCMS 3.5+ runtime (Apache-2.0 host / external PTY)")
        .build();
    status_row.add_suffix(&action_btn(
        "Download Official 3.5.0",
        !snap.argyll_ready,
        ctrl,
        refresh,
        UiCommand::DownloadOfficialArgyll,
    ));
    {
        let c = Rc::clone(ctrl);
        let r = Rc::clone(refresh);
        status_row.add_suffix(&open_file_button(
            "Import .tgz/.zip",
            false,
            "Import Official ArgyllCMS Archive",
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

    // Wireless LAN patch server + QR pairing
    let w_group = adw::PreferencesGroup::builder()
        .title(s(snap, "instruments-section-wireless"))
        .description(if snap.wireless_running {
            format!(
                "{} · Patch Scale {:.0}% · Seq #{}",
                snap.wireless_lan_url,
                snap.wireless_window_scale * 100.0,
                snap.wireless_sequence
            )
        } else {
            s(snap, "wireless-stopped").to_owned()
        })
        .build();

    let w_row = gtk::Box::new(gtk::Orientation::Horizontal, 10);
    w_row.append(&action_btn(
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
        w_row.append(&action_btn(
            s(snap, "wireless-patch-white"),
            false,
            ctrl,
            refresh,
            UiCommand::SetWirelessPatchColor {
                r: 1.0,
                g: 1.0,
                b: 1.0,
            },
        ));
        w_row.append(&action_btn(
            s(snap, "wireless-patch-gray"),
            false,
            ctrl,
            refresh,
            UiCommand::SetWirelessPatchColor {
                r: 0.5,
                g: 0.5,
                b: 0.5,
            },
        ));
        w_row.append(&action_btn(
            s(snap, "wireless-patch-red"),
            false,
            ctrl,
            refresh,
            UiCommand::SetWirelessPatchColor {
                r: 1.0,
                g: 0.0,
                b: 0.0,
            },
        ));
    }
    w_group.add(&w_row);
    if let Some(svg) = &snap.wireless_qr_svg {
        w_group.add(&svg_picture(svg, 152));
    }
    root.append(&w_group);

    // USB Instruments & udev permissions
    let usb_group = adw::PreferencesGroup::builder()
        .title(s(snap, "instruments-section-usb"))
        .build();
    if snap.usb_instruments.is_empty() {
        usb_group.add(
            &adw::ActionRow::builder()
                .title("No supported USB colorimeters detected")
                .subtitle("Connect an X-Rite / Calibrite / Datacolor Spyder instrument or use Mock Replay.")
                .build(),
        );
    } else {
        for dev in &snap.usb_instruments {
            let sub = dev
                .remediation_hint
                .as_deref()
                .unwrap_or(&dev.device_path);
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
