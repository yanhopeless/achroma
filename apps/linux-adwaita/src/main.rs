//! True native Linux GNOME HIG / Libadwaita 1.5 + native Wayland desktop application.
//! Supports 4 explicit appearance modes (`System | Light | Dark | NeutralGray`) without
//! ever flipping the window theme unexpectedly when switching tabs, and preserves live
//! sidebar / dropdown / popover widgets cleanly across state updates.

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

const APP_CSS: &str = r#"
window.achroma-neutral,
window.achroma-neutral .navigation-sidebar,
window.achroma-neutral headerbar {
    background-color: #1C1C1C;
    color: #E2E2E2;
}
window.achroma-neutral .boxed-list,
window.achroma-neutral list.boxed-list > row,
window.achroma-neutral .achroma-card,
window.achroma-neutral .achroma-kpi {
    background-color: #262626;
    color: #E2E2E2;
    border-color: #363636;
}
.achroma-card {
    background-color: @card_bg_color;
    color: @card_fg_color;
    border-radius: 12px;
    padding: 14px 16px;
    border: 1px solid alpha(@window_fg_color, 0.08);
}
.achroma-kpi {
    background-color: @card_bg_color;
    color: @card_fg_color;
    border-radius: 10px;
    padding: 10px 14px;
    border: 1px solid alpha(@window_fg_color, 0.08);
}
.achroma-kpi-value {
    font-size: 15px;
    font-weight: 700;
    font-feature-settings: "tnum";
}
.achroma-segbar {
    background-color: alpha(@window_fg_color, 0.06);
    border-radius: 10px;
    padding: 3px;
}
.achroma-segbar button {
    background: transparent;
    border: none;
    box-shadow: none;
    border-radius: 7px;
    padding: 6px 14px;
    font-weight: 500;
    min-height: 28px;
}
.achroma-segbar button.seg-active {
    background-color: @card_bg_color;
    color: @window_fg_color;
    font-weight: 600;
    box-shadow: 0 1px 3px rgba(0, 0, 0, 0.12);
}
.achroma-stage-dark {
    background-color: #1E1E1E;
    color: #EAEAEA;
    border-radius: 12px;
    padding: 14px 16px;
    border: 1px solid #323232;
}
.achroma-stage-dark label {
    color: #E2E2E2;
}
.achroma-stage-dark .dim-label {
    color: #A4A4A8;
}
.achroma-stage-dark button {
    background-color: #2E2E32;
    color: #F0F0F2;
    border: 1px solid #44444A;
}
.achroma-stage-dark button:hover {
    background-color: #3A3A40;
}
.achroma-stage-dark button.stage-active {
    background-color: @accent_bg_color;
    color: @accent_fg_color;
    border-color: transparent;
}
.achroma-mono {
    font-family: monospace;
    font-size: 11px;
    opacity: 0.78;
}
.achroma-chart {
    border-radius: 8px;
}
.status-pass {
    color: #2B8A4E;
    font-weight: 600;
}
.status-fail {
    color: #D14343;
    font-weight: 600;
}
"#;

fn s<'a>(snap: &'a UiSnapshot, key: &'a str) -> &'a str {
    snap.strings.get(key).map(|v| v.as_str()).unwrap_or(key)
}

fn esc(text: &str) -> glib::GString {
    glib::markup_escape_text(text)
}

fn main() -> glib::ExitCode {
    let app = adw::Application::builder().application_id(APP_ID).build();
    app.connect_activate(build_ui);
    app.run()
}

fn build_ui(app: &adw::Application) {
    let provider = gtk::CssProvider::new();
    provider.load_from_string(APP_CSS);
    if let Some(display) = gdk::Display::default() {
        gtk::style_context_add_provider_for_display(
            &display,
            &provider,
            gtk::STYLE_PROVIDER_PRIORITY_APPLICATION,
        );
    }

    let ctrl: SharedCtrl = Rc::new(RefCell::new(AchromaController::new()));

    // Sync initial GNOME dark/light scheme into core so Light/Dark charts match immediately
    let style_mgr_init = adw::StyleManager::default();
    ctrl.borrow_mut().dispatch(UiCommand::SetSystemDarkMode {
        dark: style_mgr_init.is_dark(),
    });

    let win = adw::ApplicationWindow::builder()
        .application(app)
        .title("Achroma")
        .default_width(1160)
        .default_height(780)
        .width_request(920)
        .height_request(640)
        .build();

    let toast_overlay = adw::ToastOverlay::new();
    let split = adw::NavigationSplitView::new();
    split.set_min_sidebar_width(208.0);
    split.set_max_sidebar_width(248.0);

    // Sidebar HeaderBar + primary menu
    let sidebar_header = adw::HeaderBar::new();
    let menu = gio::Menu::new();
    menu.append(Some("Preferences"), Some("win.preferences"));
    menu.append(Some("Tuning HUD"), Some("win.tuning-hud"));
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

    // Build persistent sidebar rows ONCE (never destroyed on clicks!)
    let mut nav_labels: Vec<gtk::Label> = Vec::with_capacity(routes.len());
    for (route_id, _ftl_key, icon_name) in routes {
        let hbox = gtk::Box::new(gtk::Orientation::Horizontal, 10);
        hbox.set_margin_top(7);
        hbox.set_margin_bottom(7);
        hbox.set_margin_start(8);
        hbox.set_margin_end(8);
        hbox.append(&gtk::Image::from_icon_name(icon_name));
        let lbl = gtk::Label::new(Some(route_id));
        lbl.set_halign(gtk::Align::Start);
        hbox.append(&lbl);
        let row = gtk::ListBoxRow::new();
        row.set_child(Some(&hbox));
        row.set_widget_name(route_id);
        nav_list.append(&row);
        nav_labels.push(lbl);
    }

    let sidebar_view = adw::ToolbarView::new();
    sidebar_view.add_top_bar(&sidebar_header);
    sidebar_view.set_content(Some(&nav_list));
    let sidebar_page = adw::NavigationPage::builder()
        .title("Achroma")
        .child(&sidebar_view)
        .build();

    // Content HeaderBar with persistent 4-mode Appearance dropdown
    let content_header = adw::HeaderBar::new();
    let prefs_btn = gtk::Button::from_icon_name("preferences-system-symbolic");
    let locale_btn = gtk::Button::with_label("中文 / EN");
    let theme_dropdown = gtk::DropDown::from_strings(&["System", "Light", "Dark", "Neutral Gray"]);
    theme_dropdown.set_valign(gtk::Align::Center);
    content_header.pack_end(&prefs_btn);
    content_header.pack_end(&locale_btn);
    content_header.pack_end(&theme_dropdown);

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

    let last_page_key: Rc<RefCell<String>> = Rc::new(RefCell::new(String::new()));
    let last_locale: Rc<RefCell<String>> = Rc::new(RefCell::new(String::new()));
    let updating_nav: Rc<RefCell<bool>> = Rc::new(RefCell::new(false));
    let updating_theme_ui: Rc<RefCell<bool>> = Rc::new(RefCell::new(false));
    let refresh_slot: Rc<RefCell<Option<views::RefreshFn>>> = Rc::new(RefCell::new(None));

    let win_c = win.clone();
    let ctrl_c = Rc::clone(&ctrl);
    let nav_list_c = nav_list.clone();
    let content_page_c = content_page.clone();
    let content_scroll_c = content_scroll.clone();
    let banner_c = banner.clone();
    let theme_dd_c = theme_dropdown.clone();
    let locale_btn_c = locale_btn.clone();
    let prefs_btn_c = prefs_btn.clone();
    let last_page_c = Rc::clone(&last_page_key);
    let last_loc_c = Rc::clone(&last_locale);
    let updating_nav_c = Rc::clone(&updating_nav);
    let updating_theme_c = Rc::clone(&updating_theme_ui);
    let refresh_slot_c = Rc::clone(&refresh_slot);

    let refresh_fn: views::RefreshFn = Rc::new(move || {
        let snap = ctrl_c.borrow().snapshot();

        // Apply explicit 4-mode theme (NEVER auto-flips when switching tabs)
        let style_mgr = adw::StyleManager::default();
        match snap.theme_mode.as_str() {
            "light" => {
                style_mgr.set_color_scheme(adw::ColorScheme::ForceLight);
                win_c.remove_css_class("achroma-neutral");
            }
            "dark" => {
                style_mgr.set_color_scheme(adw::ColorScheme::ForceDark);
                win_c.remove_css_class("achroma-neutral");
            }
            "neutral_gray" => {
                style_mgr.set_color_scheme(adw::ColorScheme::ForceDark);
                win_c.add_css_class("achroma-neutral");
            }
            _ => {
                style_mgr.set_color_scheme(adw::ColorScheme::Default);
                win_c.remove_css_class("achroma-neutral");
            }
        }

        // Update theme dropdown strings ONLY when locale actually changes (never kills active popover!)
        let locale_changed = *last_loc_c.borrow() != snap.locale;
        if locale_changed {
            *last_loc_c.borrow_mut() = snap.locale.clone();
            *updating_theme_c.borrow_mut() = true;
            let theme_model = gtk::StringList::new(&[
                s(&snap, "theme-system"),
                s(&snap, "theme-light"),
                s(&snap, "theme-dark"),
                s(&snap, "theme-neutral-gray"),
            ]);
            theme_dd_c.set_model(Some(&theme_model));
            *updating_theme_c.borrow_mut() = false;

            for (idx, (_, ftl_key, _)) in routes.iter().enumerate() {
                if let Some(lbl) = nav_labels.get(idx) {
                    lbl.set_label(s(&snap, ftl_key));
                }
            }
            locale_btn_c.set_label(s(&snap, "locale-switch"));
            prefs_btn_c.set_tooltip_text(Some(s(&snap, "settings-title")));
        }

        let theme_idx = match snap.theme_mode.as_str() {
            "light" => 1,
            "dark" => 2,
            "neutral_gray" => 3,
            _ => 0,
        };
        if theme_dd_c.selected() != theme_idx {
            *updating_theme_c.borrow_mut() = true;
            theme_dd_c.set_selected(theme_idx);
            *updating_theme_c.borrow_mut() = false;
        }

        // Sync active sidebar row without destroying rows
        *updating_nav_c.borrow_mut() = true;
        let mut active_idx: i32 = 0;
        for (i, (route_id, ftl_key, _)) in routes.iter().enumerate() {
            if snap.route == *route_id {
                active_idx = i as i32;
                content_page_c.set_title(s(&snap, ftl_key));
            }
        }
        if let Some(row) = nav_list_c.row_at_index(active_idx) {
            nav_list_c.select_row(Some(&row));
        }
        *updating_nav_c.borrow_mut() = false;

        if let Some(notice) = &snap.notice {
            banner_c.set_title(notice);
            banner_c.set_button_label(Some(s(&snap, "action-dismiss")));
            banner_c.set_revealed(true);
        } else {
            banner_c.set_revealed(false);
        }

        let page_key = format!(
            "{}:{}:{}",
            snap.route, snap.display_subtab, snap.profiles_subtab
        );
        let page_changed = *last_page_c.borrow() != page_key;
        let target_v = if page_changed {
            *last_page_c.borrow_mut() = page_key;
            0.0
        } else {
            content_scroll_c.vadjustment().value()
        };

        if let Some(rf) = refresh_slot_c.borrow().as_ref() {
            let clamp = build_active_page_content(&win_c, &ctrl_c, rf, &snap);
            content_scroll_c.set_child(Some(&clamp));
            let sc = content_scroll_c.clone();
            glib::idle_add_local_once(move || {
                sc.vadjustment().set_value(target_v);
            });
        }
    });

    *refresh_slot.borrow_mut() = Some(Rc::clone(&refresh_fn));

    // Listen to GNOME OS dark-mode switches when in System mode
    {
        let c = Rc::clone(&ctrl);
        let rf = Rc::clone(&refresh_fn);
        style_mgr_init.connect_dark_notify(move |mgr| {
            let cur_mode = c.borrow().state().theme_mode;
            if cur_mode == achroma_ffi::ThemeMode::System {
                c.borrow_mut().dispatch(UiCommand::SetSystemDarkMode {
                    dark: mgr.is_dark(),
                });
                let rf2 = Rc::clone(&rf);
                glib::idle_add_local_once(move || rf2());
            }
        });
    }

    // Appearance dropdown handler (deferred refresh so GTK finishes closing popover cleanly)
    {
        let c = Rc::clone(&ctrl);
        let rf = Rc::clone(&refresh_fn);
        let guard = Rc::clone(&updating_theme_ui);
        theme_dropdown.connect_selected_notify(move |dd| {
            if *guard.borrow() {
                return;
            }
            let mode = match dd.selected() {
                1 => "light",
                2 => "dark",
                3 => "neutral_gray",
                _ => "system",
            };
            if c.borrow().state().theme_mode.slug() != mode {
                c.borrow_mut().dispatch(UiCommand::SetThemeMode {
                    mode: mode.to_owned(),
                });
                let rf2 = Rc::clone(&rf);
                glib::idle_add_local_once(move || rf2());
            }
        });
    }

    {
        let c = Rc::clone(&ctrl);
        let rf = Rc::clone(&refresh_fn);
        banner.connect_button_clicked(move |_| {
            c.borrow_mut().dispatch(UiCommand::ClearNotice);
            let rf2 = Rc::clone(&rf);
            glib::idle_add_local_once(move || rf2());
        });
    }

    // Immediate single-click sidebar selection (persistent rows, zero rebuild)
    {
        let c = Rc::clone(&ctrl);
        let rf = Rc::clone(&refresh_fn);
        let guard = Rc::clone(&updating_nav);
        nav_list.connect_row_selected(move |_, opt_row| {
            if *guard.borrow() {
                return;
            }
            if let Some(row) = opt_row {
                let route = row.widget_name().to_string();
                if c.borrow().route_slug() != route {
                    c.borrow_mut().dispatch(UiCommand::Navigate { route });
                    let rf2 = Rc::clone(&rf);
                    glib::idle_add_local_once(move || rf2());
                }
            }
        });
    }

    {
        let c = Rc::clone(&ctrl);
        let rf = Rc::clone(&refresh_fn);
        locale_btn.connect_clicked(move |_| {
            c.borrow_mut().dispatch(UiCommand::ToggleLocale);
            let rf2 = Rc::clone(&rf);
            glib::idle_add_local_once(move || rf2());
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

    // Window actions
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
        let act_loc = gio::SimpleAction::new("toggle-locale", None);
        let c = Rc::clone(&ctrl);
        let rf = Rc::clone(&refresh_fn);
        act_loc.connect_activate(move |_, _| {
            c.borrow_mut().dispatch(UiCommand::ToggleLocale);
            let rf2 = Rc::clone(&rf);
            glib::idle_add_local_once(move || rf2());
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
            let rf2 = Rc::clone(&rf);
            glib::idle_add_local_once(move || rf2());
        });
        win.add_action(&act_rescan);
        app.set_accels_for_action("win.rescan", &["<Primary>r"]);
    }

    // Poll live ArgyllCMS PTY stream, background installer & optional continuous Spot polling
    {
        let c = Rc::clone(&ctrl);
        let rf = Rc::clone(&refresh_fn);
        let tick = Rc::new(RefCell::new(0_u32));
        glib::timeout_add_local(Duration::from_millis(125), move || {
            let mut changed = c.borrow_mut().poll_live_job();
            let mut t = tick.borrow_mut();
            *t = t.wrapping_add(1);
            if *t % 8 == 0 && c.borrow().state().spot.continuous_mode {
                c.borrow_mut().dispatch(UiCommand::SpotSimulateReading);
                changed = true;
            }
            if changed {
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

    let general_page = adw::PreferencesPage::builder()
        .title(s(&snap, "settings-tab-general"))
        .icon_name("preferences-desktop-appearance-symbolic")
        .build();

    let appearance = adw::PreferencesGroup::builder()
        .title(esc(s(&snap, "settings-section-general")))
        .description(esc(&snap.config_data_dir))
        .build();

    let theme_model = gtk::StringList::new(&[
        s(&snap, "theme-system"),
        s(&snap, "theme-light"),
        s(&snap, "theme-dark"),
        s(&snap, "theme-neutral-gray"),
    ]);
    let theme_row = adw::ComboRow::builder()
        .title(esc(s(&snap, "theme-label")))
        .subtitle(esc(s(&snap, "settings-neutral-lock-sub")))
        .model(&theme_model)
        .selected(match snap.theme_mode.as_str() {
            "light" => 1,
            "dark" => 2,
            "neutral_gray" => 3,
            _ => 0,
        })
        .build();
    {
        let c = Rc::clone(ctrl);
        let rf = Rc::clone(refresh);
        theme_row.connect_selected_notify(move |row| {
            let mode = match row.selected() {
                1 => "light",
                2 => "dark",
                3 => "neutral_gray",
                _ => "system",
            };
            if c.borrow().state().theme_mode.slug() != mode {
                c.borrow_mut().dispatch(UiCommand::SetThemeMode {
                    mode: mode.to_owned(),
                });
                let rf2 = Rc::clone(&rf);
                glib::idle_add_local_once(move || rf2());
            }
        });
    }
    appearance.add(&theme_row);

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
                let rf2 = Rc::clone(&rf);
                glib::idle_add_local_once(move || rf2());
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
                let rf2 = Rc::clone(&rf);
                glib::idle_add_local_once(move || rf2());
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
            let rf2 = Rc::clone(&rf);
            glib::idle_add_local_once(move || rf2());
        });
    }
    locale_row.add_suffix(&loc_btn);
    appearance.add(&locale_row);

    general_page.add(&appearance);
    dialog.add(&general_page);

    let runtime_page = adw::PreferencesPage::builder()
        .title(s(&snap, "settings-tab-runtime"))
        .icon_name("utilities-terminal-symbolic")
        .build();

    let paths_group = adw::PreferencesGroup::builder()
        .title(esc(s(&snap, "instruments-section-runtime")))
        .description(esc(&snap.argyll_status))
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
            let rf2 = Rc::clone(&rf);
            glib::idle_add_local_once(move || rf2());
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
            let rf2 = Rc::clone(&rf);
            glib::idle_add_local_once(move || rf2());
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
                let rf2 = Rc::clone(&rf);
                glib::idle_add_local_once(move || rf2());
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
                let rf2 = Rc::clone(&rf);
                glib::idle_add_local_once(move || rf2());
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
            let rf2 = Rc::clone(&rf);
            glib::idle_add_local_once(move || rf2());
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
            let rf2 = Rc::clone(&rf);
            glib::idle_add_local_once(move || rf2());
        });
    }
    reset_row.add_suffix(&save_def_btn);
    reset_row.add_suffix(&reset_btn);
    paths_group.add(&reset_row);

    runtime_page.add(&paths_group);
    dialog.add(&runtime_page);

    let about_page = adw::PreferencesPage::builder()
        .title(s(&snap, "settings-tab-about"))
        .icon_name("help-about-symbolic")
        .build();
    let about_group = adw::PreferencesGroup::builder()
        .title(esc(s(&snap, "app-version")))
        .description(esc(s(&snap, "settings-about-body")))
        .build();
    about_page.add(&about_group);
    dialog.add(&about_page);

    dialog.present(Some(win));
}
