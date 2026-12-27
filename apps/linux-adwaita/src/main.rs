//! True native Linux GNOME HIG / Libadwaita 1.5 + native Wayland desktop application.
//! Uses authentic `AdwNavigationSplitView`, `AdwHeaderBar`, `AdwBanner`, `AdwToastOverlay`,
//! `AdwPreferencesDialog`, preserved scroll positions, and zero-chroma neutral-gray measurement mode.

mod canvas;
mod views;

use achroma_ffi::{AchromaController, UiCommand, UiSnapshot};
use adw::prelude::*;
use gtk::{gdk, gio, glib};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;
use views::{SharedCtrl, build_active_page_content};

const APP_ID: &str = "dev.achroma.app";

const NEUTRAL_CSS: &str = r#"
window.achroma-neutral,
window.achroma-neutral .navigation-sidebar,
window.achroma-neutral headerbar {
    background-color: #1C1C1C;
    color: #E2E2E2;
}
window.achroma-neutral .boxed-list,
window.achroma-neutral list.boxed-list > row {
    background-color: #262626;
    color: #E2E2E2;
}
"#;

fn s<'a>(snap: &'a UiSnapshot, key: &'a str) -> &'a str {
    snap.strings.get(key).map(|v| v.as_str()).unwrap_or(key)
}

fn main() -> glib::ExitCode {
    let app = adw::Application::builder().application_id(APP_ID).build();
    app.connect_activate(build_ui);
    app.run()
}

fn build_ui(app: &adw::Application) {
    let provider = gtk::CssProvider::new();
    provider.load_from_string(NEUTRAL_CSS);
    if let Some(display) = gdk::Display::default() {
        gtk::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }

    let ctrl: SharedCtrl = Rc::new(RefCell::new(AchromaController::new()));

    let win = adw::ApplicationWindow::builder()
        .application(app)
        .title("Achroma")
        .default_width(1220)
        .default_height(800)
        .build();

    let toast_overlay = adw::ToastOverlay::new();
    let split = adw::NavigationSplitView::new();
    split.set_min_sidebar_width(220.0);
    split.set_max_sidebar_width(272.0);

    // Sidebar HeaderBar + primary menu
    let sidebar_header = adw::HeaderBar::new();
    let menu = gio::Menu::new();
    menu.append(Some("Preferences"), Some("win.preferences"));
    menu.append(Some("Tuning HUD"), Some("win.tuning-hud"));
    menu.append(Some("Neutral Gray"), Some("win.toggle-neutral"));
    menu.append(Some("EN / 中文"), Some("win.toggle-locale"));
    menu.append(Some("Rescan"), Some("win.rescan"));

    let menu_btn = gtk::MenuButton::builder()
        .icon_name("open-menu-symbolic")
        .menu_model(&menu)
        .tooltip_text("Menu")
        .build();
    sidebar_header.pack_end(&menu_btn);

    let nav_list = gtk::ListBox::new();
    nav_list.add_css_class("navigation-sidebar");
    nav_list.set_selection_mode(gtk::SelectionMode::Single);

    let routes: &[(&str, &str, &str)] = &[
        ("display", "nav-display", "video-display-symbolic"),
        ("printer", "nav-printer", "printer-symbolic"),
        ("scanner", "nav-scanner", "scanner-symbolic"),
        ("spot", "nav-spot", "color-select-symbolic"),
        ("profiles", "nav-profiles", "preferences-color-symbolic"),
        (
            "instruments",
            "nav-instruments",
            "drive-removable-media-symbolic",
        ),
    ];

    let sidebar_view = adw::ToolbarView::new();
    sidebar_view.add_top_bar(&sidebar_header);
    sidebar_view.set_content(Some(&nav_list));
    let sidebar_page = adw::NavigationPage::builder()
        .title("Achroma")
        .child(&sidebar_view)
        .build();

    // Content HeaderBar + dismissible AdwBanner + persistent ScrolledWindow
    let content_header = adw::HeaderBar::new();
    let prefs_btn = gtk::Button::from_icon_name("preferences-system-symbolic");
    let neutral_toggle = gtk::ToggleButton::with_label("Neutral Gray");
    let locale_btn = gtk::Button::with_label("中文 / EN");
    content_header.pack_end(&prefs_btn);
    content_header.pack_end(&locale_btn);
    content_header.pack_end(&neutral_toggle);

    let banner = adw::Banner::new("");
    let content_scroll = gtk::ScrolledWindow::builder()
        .hscrollbar_policy(gtk::PolicyType::Never)
        .vexpand(true)
        .hexpand(true)
        .build();

    let content_inner = gtk::Box::new(gtk::Orientation::Vertical, 0);
    content_inner.append(&banner);
    content_inner.append(&content_scroll);

    let content_view = adw::ToolbarView::new();
    content_view.add_top_bar(&content_header);
    content_view.set_content(Some(&content_inner));
    let content_page = adw::NavigationPage::builder()
        .title("Display")
        .child(&content_view)
        .build();

    split.set_sidebar(Some(&sidebar_page));
    split.set_content(Some(&content_page));
    toast_overlay.set_child(Some(&split));
    win.set_content(Some(&toast_overlay));

    let last_route: Rc<RefCell<String>> = Rc::new(RefCell::new(String::new()));
    let refresh_slot: Rc<RefCell<Option<views::RefreshFn>>> = Rc::new(RefCell::new(None));

    let win_c = win.clone();
    let ctrl_c = Rc::clone(&ctrl);
    let nav_list_c = nav_list.clone();
    let content_page_c = content_page.clone();
    let content_scroll_c = content_scroll.clone();
    let banner_c = banner.clone();
    let neutral_toggle_c = neutral_toggle.clone();
    let locale_btn_c = locale_btn.clone();
    let prefs_btn_c = prefs_btn.clone();
    let last_route_c = Rc::clone(&last_route);
    let refresh_slot_c = Rc::clone(&refresh_slot);

    let refresh_fn: views::RefreshFn = Rc::new(move || {
        let snap = ctrl_c.borrow().snapshot();

        // System-native theme while browsing; strict zero-chroma neutral gray while measuring.
        let style_mgr = adw::StyleManager::default();
        if snap.effective_neutral_gray {
            style_mgr.set_color_scheme(adw::ColorScheme::ForceDark);
            win_c.add_css_class("achroma-neutral");
        } else {
            style_mgr.set_color_scheme(adw::ColorScheme::Default);
            win_c.remove_css_class("achroma-neutral");
        }

        neutral_toggle_c.set_label(s(&snap, "mode-neutral-gray"));
        locale_btn_c.set_label(s(&snap, "locale-switch"));
        prefs_btn_c.set_tooltip_text(Some(s(&snap, "settings-title")));
        if neutral_toggle_c.is_active() != snap.neutral_gray_locked {
            neutral_toggle_c.set_active(snap.neutral_gray_locked);
        }

        // Rebuild sidebar rows with localized titles
        while let Some(child) = nav_list_c.first_child() {
            nav_list_c.remove(&child);
        }
        let mut active_idx: i32 = 0;
        for (i, (route_id, ftl_key, icon_name)) in routes.iter().enumerate() {
            let label = s(&snap, ftl_key);
            let hbox = gtk::Box::new(gtk::Orientation::Horizontal, 10);
            hbox.set_margin_top(6);
            hbox.set_margin_bottom(6);
            hbox.set_margin_start(6);
            hbox.set_margin_end(6);
            hbox.append(&gtk::Image::from_icon_name(icon_name));
            hbox.append(&gtk::Label::new(Some(label)));
            let row = gtk::ListBoxRow::new();
            row.set_child(Some(&hbox));
            row.set_widget_name(route_id);
            nav_list_c.append(&row);
            if snap.route == *route_id {
                active_idx = i as i32;
                content_page_c.set_title(label);
            }
        }
        if let Some(row) = nav_list_c.row_at_index(active_idx) {
            nav_list_c.select_row(Some(&row));
        }

        if let Some(notice) = &snap.notice {
            banner_c.set_title(notice);
            banner_c.set_button_label(Some(s(&snap, "action-dismiss")));
            banner_c.set_revealed(true);
        } else {
            banner_c.set_revealed(false);
        }

        // Preserve vertical scroll position unless route changed
        let route_changed = *last_route_c.borrow() != snap.route;
        let saved_v = if route_changed {
            *last_route_c.borrow_mut() = snap.route.clone();
            0.0
        } else {
            content_scroll_c.vadjustment().value()
        };

        if let Some(rf) = refresh_slot_c.borrow().as_ref() {
            let clamp = build_active_page_content(&win_c, &ctrl_c, rf, &snap);
            content_scroll_c.set_child(Some(&clamp));
            if saved_v > 0.0 {
                let sc = content_scroll_c.clone();
                glib::idle_add_local_once(move || {
                    sc.vadjustment().set_value(saved_v);
                });
            }
        }
    });

    *refresh_slot.borrow_mut() = Some(Rc::clone(&refresh_fn));

    // Dismissible banner button
    {
        let c = Rc::clone(&ctrl);
        let rf = Rc::clone(&refresh_fn);
        banner.connect_button_clicked(move |_| {
            c.borrow_mut().dispatch(UiCommand::ClearNotice);
            rf();
        });
    }

    // Sidebar navigation handler
    {
        let c = Rc::clone(&ctrl);
        let rf = Rc::clone(&refresh_fn);
        nav_list.connect_row_activated(move |_, row| {
            let route = row.widget_name().to_string();
            if c.borrow().route_slug() != route {
                c.borrow_mut().dispatch(UiCommand::Navigate { route });
                rf();
            }
        });
    }

    // Header buttons
    {
        let c = Rc::clone(&ctrl);
        let rf = Rc::clone(&refresh_fn);
        neutral_toggle.connect_toggled(move |btn| {
            let cur = c.borrow().state().neutral_gray_locked;
            if btn.is_active() != cur {
                c.borrow_mut().dispatch(UiCommand::ToggleNeutralGrayLock);
                rf();
            }
        });
    }
    {
        let c = Rc::clone(&ctrl);
        let rf = Rc::clone(&refresh_fn);
        locale_btn.connect_clicked(move |_| {
            c.borrow_mut().dispatch(UiCommand::ToggleLocale);
            rf();
        });
    }
    {
        let win_p = win.clone();
        let c = Rc::clone(&ctrl);
        let rf = Rc::clone(&refresh_fn);
        prefs_btn.connect_clicked(move |_| {
            show_preferences_dialog(&win_p, &c, &rf);
        });
    }

    // Window actions (`Ctrl+,` Preferences, `Ctrl+H` Tuning HUD, `Ctrl+Shift+G` Neutral Gray, `Ctrl+R` Rescan)
    {
        let act_prefs = gio::SimpleAction::new("preferences", None);
        let win_p = win.clone();
        let c = Rc::clone(&ctrl);
        let rf = Rc::clone(&refresh_fn);
        act_prefs.connect_activate(move |_, _| {
            show_preferences_dialog(&win_p, &c, &rf);
        });
        win.add_action(&act_prefs);
        app.set_accels_for_action("win.preferences", &["<Primary>comma"]);
    }
    {
        let act_hud = gio::SimpleAction::new("tuning-hud", None);
        let win_h = win.clone();
        let c = Rc::clone(&ctrl);
        let rf = Rc::clone(&refresh_fn);
        act_hud.connect_activate(move |_, _| {
            views::show_tuning_hud_dialog(&win_h, &c, &rf);
        });
        win.add_action(&act_hud);
        app.set_accels_for_action("win.tuning-hud", &["<Primary>h"]);
    }
    {
        let act_ng = gio::SimpleAction::new("toggle-neutral", None);
        let c = Rc::clone(&ctrl);
        let rf = Rc::clone(&refresh_fn);
        act_ng.connect_activate(move |_, _| {
            c.borrow_mut().dispatch(UiCommand::ToggleNeutralGrayLock);
            rf();
        });
        win.add_action(&act_ng);
        app.set_accels_for_action("win.toggle-neutral", &["<Primary><Shift>g"]);
    }
    {
        let act_loc = gio::SimpleAction::new("toggle-locale", None);
        let c = Rc::clone(&ctrl);
        let rf = Rc::clone(&refresh_fn);
        act_loc.connect_activate(move |_, _| {
            c.borrow_mut().dispatch(UiCommand::ToggleLocale);
            rf();
        });
        win.add_action(&act_loc);
    }
    {
        let act_rescan = gio::SimpleAction::new("rescan", None);
        let c = Rc::clone(&ctrl);
        let rf = Rc::clone(&refresh_fn);
        let toast_o = toast_overlay.clone();
        act_rescan.connect_activate(move |_, _| {
            let snap = c.borrow_mut().dispatch(UiCommand::RescanEnvironment);
            toast_o.add_toast(adw::Toast::new(s(&snap, "action-rescan")));
            rf();
        });
        win.add_action(&act_rescan);
        app.set_accels_for_action("win.rescan", &["<Primary>r"]);
    }

    // Poll live ArgyllCMS PTY stream & background archive installer at ~8 Hz
    {
        let c = Rc::clone(&ctrl);
        let rf = Rc::clone(&refresh_fn);
        glib::timeout_add_local(Duration::from_millis(125), move || {
            if c.borrow_mut().poll_live_job() {
                rf();
            }
            glib::ControlFlow::Continue
        });
    }

    refresh_fn();
    win.present();
}

pub fn show_preferences_dialog(
    win: &adw::ApplicationWindow,
    ctrl: &SharedCtrl,
    refresh: &views::RefreshFn,
) {
    let snap = ctrl.borrow().snapshot();
    let dialog = adw::PreferencesDialog::builder()
        .title(s(&snap, "settings-title"))
        .build();

    // Page 1: General & Look
    let general_page = adw::PreferencesPage::builder()
        .title(s(&snap, "settings-tab-general"))
        .icon_name("preferences-desktop-appearance-symbolic")
        .build();

    let appearance = adw::PreferencesGroup::builder()
        .title(s(&snap, "settings-section-general"))
        .description(&snap.config_data_dir)
        .build();

    let ng_row = adw::SwitchRow::builder()
        .title(s(&snap, "mode-neutral-gray"))
        .subtitle(s(&snap, "settings-neutral-lock-sub"))
        .active(snap.neutral_gray_locked)
        .build();
    {
        let c = Rc::clone(ctrl);
        let rf = Rc::clone(refresh);
        ng_row.connect_active_notify(move |sw| {
            let live = c.borrow().state().neutral_gray_locked;
            if sw.is_active() != live {
                c.borrow_mut().dispatch(UiCommand::ToggleNeutralGrayLock);
                rf();
            }
        });
    }
    appearance.add(&ng_row);

    let oled_row = adw::SwitchRow::builder()
        .title(if snap.oled_panel_guard {
            s(&snap, "display-oled-on")
        } else {
            s(&snap, "display-oled-off")
        })
        .subtitle(s(&snap, "display-oled-sub"))
        .active(snap.oled_panel_guard)
        .build();
    {
        let c = Rc::clone(ctrl);
        let rf = Rc::clone(refresh);
        oled_row.connect_active_notify(move |sw| {
            let live = c.borrow().state().oled_panel_guard;
            if sw.is_active() != live {
                c.borrow_mut().dispatch(UiCommand::ToggleOledGuard);
                rf();
            }
        });
    }
    appearance.add(&oled_row);

    let vcgt_row = adw::SwitchRow::builder()
        .title(s(&snap, "settings-vcgt-guard"))
        .active(snap.vcgt_tray_guard_active)
        .build();
    {
        let c = Rc::clone(ctrl);
        let rf = Rc::clone(refresh);
        vcgt_row.connect_active_notify(move |sw| {
            let live = c.borrow().state().vcgt_tray_guard_active;
            if sw.is_active() != live {
                c.borrow_mut().dispatch(UiCommand::ToggleVcgtGuard);
                rf();
            }
        });
    }
    appearance.add(&vcgt_row);

    let locale_row = adw::ActionRow::builder()
        .title(s(&snap, "locale-switch"))
        .subtitle(&snap.locale)
        .build();
    let loc_btn = gtk::Button::with_label(s(&snap, "locale-switch"));
    loc_btn.set_valign(gtk::Align::Center);
    {
        let c = Rc::clone(ctrl);
        let rf = Rc::clone(refresh);
        loc_btn.connect_clicked(move |_| {
            c.borrow_mut().dispatch(UiCommand::ToggleLocale);
            rf();
        });
    }
    locale_row.add_suffix(&loc_btn);
    appearance.add(&locale_row);

    general_page.add(&appearance);
    dialog.add(&general_page);

    // Page 2: ArgyllCMS & Paths
    let runtime_page = adw::PreferencesPage::builder()
        .title(s(&snap, "settings-tab-runtime"))
        .icon_name("utilities-terminal-symbolic")
        .build();

    let paths_group = adw::PreferencesGroup::builder()
        .title(s(&snap, "instruments-section-runtime"))
        .description(&snap.argyll_status)
        .build();

    let argyll_entry = adw::EntryRow::builder()
        .title(s(&snap, "settings-argyll-path"))
        .text(&snap.config_custom_argyll_dir)
        .show_apply_button(true)
        .build();
    {
        let c = Rc::clone(ctrl);
        let rf = Rc::clone(refresh);
        argyll_entry.connect_apply(move |entry| {
            let txt = entry.text().to_string();
            c.borrow_mut().dispatch(UiCommand::SetCustomArgyllDir {
                path: (!txt.trim().is_empty()).then_some(txt),
            });
            rf();
        });
    }
    paths_group.add(&argyll_entry);

    let jobs_entry = adw::EntryRow::builder()
        .title(s(&snap, "settings-jobs-path"))
        .text(&snap.config_custom_jobs_dir)
        .show_apply_button(true)
        .build();
    {
        let c = Rc::clone(ctrl);
        let rf = Rc::clone(refresh);
        jobs_entry.connect_apply(move |entry| {
            let txt = entry.text().to_string();
            c.borrow_mut().dispatch(UiCommand::SetCustomJobsDir {
                path: (!txt.trim().is_empty()).then_some(txt),
            });
            rf();
        });
    }
    paths_group.add(&jobs_entry);

    let dweb_row = adw::SwitchRow::builder()
        .title(s(&snap, "wayland-dweb-title"))
        .subtitle(s(&snap, "wayland-dweb-sub"))
        .active(snap.wayland_dweb_enabled)
        .build();
    {
        let c = Rc::clone(ctrl);
        let rf = Rc::clone(refresh);
        dweb_row.connect_active_notify(move |sw| {
            let live = c.borrow().state().display_args.web_port.is_some();
            if sw.is_active() != live {
                c.borrow_mut().dispatch(UiCommand::ToggleWaylandWebBridge);
                rf();
            }
        });
    }
    paths_group.add(&dweb_row);

    let port_entry = adw::EntryRow::builder()
        .title(s(&snap, "settings-dweb-port"))
        .text(snap.config_wayland_dweb_port.to_string())
        .show_apply_button(true)
        .build();
    {
        let c = Rc::clone(ctrl);
        let rf = Rc::clone(refresh);
        port_entry.connect_apply(move |entry| {
            if let Ok(port) = entry.text().trim().parse::<u16>() {
                c.borrow_mut()
                    .dispatch(UiCommand::SetWaylandDwebPort { port });
                rf();
            }
        });
    }
    paths_group.add(&port_entry);

    let reset_row = adw::ActionRow::builder()
        .title(s(&snap, "action-reset-defaults"))
        .subtitle(&snap.argyll_manifest_summary)
        .build();
    let save_def_btn = gtk::Button::with_label(s(&snap, "settings-tab-targets"));
    save_def_btn.set_valign(gtk::Align::Center);
    {
        let c = Rc::clone(ctrl);
        let rf = Rc::clone(refresh);
        save_def_btn.connect_clicked(move |_| {
            c.borrow_mut().dispatch(UiCommand::SaveDefaultTargets);
            rf();
        });
    }
    let reset_btn = gtk::Button::with_label(s(&snap, "action-reset-defaults"));
    reset_btn.add_css_class("destructive-action");
    reset_btn.set_valign(gtk::Align::Center);
    {
        let c = Rc::clone(ctrl);
        let rf = Rc::clone(refresh);
        reset_btn.connect_clicked(move |_| {
            c.borrow_mut().dispatch(UiCommand::ResetConfigToDefaults);
            rf();
        });
    }
    reset_row.add_suffix(&save_def_btn);
    reset_row.add_suffix(&reset_btn);
    paths_group.add(&reset_row);

    runtime_page.add(&paths_group);
    dialog.add(&runtime_page);

    // Page 3: About
    let about_page = adw::PreferencesPage::builder()
        .title(s(&snap, "settings-tab-about"))
        .icon_name("help-about-symbolic")
        .build();
    let about_group = adw::PreferencesGroup::builder()
        .title(s(&snap, "app-version"))
        .description(s(&snap, "settings-about-body"))
        .build();
    about_page.add(&about_group);
    dialog.add(&about_page);

    dialog.present(Some(win));
}
