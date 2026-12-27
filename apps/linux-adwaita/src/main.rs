//! True native Linux GNOME HIG / Libadwaita 1.5 + native Wayland desktop application.
//! Uses authentic `AdwNavigationSplitView`, `AdwHeaderBar`, `AdwBanner`, `AdwToastOverlay`,
//! `AdwPreferencesDialog`, and zero-chroma neutral-gray measurement mode.

mod canvas;
mod views;

use achroma_ffi::{AchromaController, UiCommand};
use adw::prelude::*;
use gtk::{gdk, gio, glib};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;
use views::{SharedCtrl, build_active_page};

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
        .default_width(1180)
        .default_height(780)
        .build();

    let toast_overlay = adw::ToastOverlay::new();
    let split = adw::NavigationSplitView::new();
    split.set_min_sidebar_width(220.0);
    split.set_max_sidebar_width(268.0);

    // Sidebar HeaderBar + primary `≡` menu
    let sidebar_header = adw::HeaderBar::new();
    let menu = gio::Menu::new();
    menu.append(Some("Preferences"), Some("win.preferences"));
    menu.append(Some("Toggle Neutral Gray"), Some("win.toggle-neutral"));
    menu.append(Some("EN / 中文"), Some("win.toggle-locale"));
    menu.append(Some("Rescan Hardware"), Some("win.rescan"));

    let menu_btn = gtk::MenuButton::builder()
        .icon_name("open-menu-symbolic")
        .menu_model(&menu)
        .tooltip_text("Main Menu")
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
        ("instruments", "nav-instruments", "drive-removable-media-symbolic"),
    ];

    let sidebar_view = adw::ToolbarView::new();
    sidebar_view.add_top_bar(&sidebar_header);
    sidebar_view.set_content(Some(&nav_list));
    let sidebar_page = adw::NavigationPage::builder()
        .title("Achroma")
        .child(&sidebar_view)
        .build();

    // Content HeaderBar + Banner + dynamic body host
    let content_header = adw::HeaderBar::new();
    let neutral_toggle = gtk::ToggleButton::with_label("Neutral Gray");
    let locale_btn = gtk::Button::with_label("EN / 中文");
    content_header.pack_end(&locale_btn);
    content_header.pack_end(&neutral_toggle);

    let banner = adw::Banner::new("");
    let content_host = gtk::Box::new(gtk::Orientation::Vertical, 0);
    content_host.set_vexpand(true);
    content_host.set_hexpand(true);

    let content_inner = gtk::Box::new(gtk::Orientation::Vertical, 0);
    content_inner.append(&banner);
    content_inner.append(&content_host);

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

    // Shared reactive rebuild closure
    let refresh_slot: Rc<RefCell<Option<views::RefreshFn>>> = Rc::new(RefCell::new(None));
    let win_c = win.clone();
    let ctrl_c = Rc::clone(&ctrl);
    let nav_list_c = nav_list.clone();
    let content_page_c = content_page.clone();
    let content_host_c = content_host.clone();
    let banner_c = banner.clone();
    let neutral_toggle_c = neutral_toggle.clone();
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

        if neutral_toggle_c.is_active() != snap.neutral_gray_locked {
            neutral_toggle_c.set_active(snap.neutral_gray_locked);
        }

        // Rebuild sidebar labels to match active locale
        while let Some(child) = nav_list_c.first_child() {
            nav_list_c.remove(&child);
        }
        let mut active_idx: i32 = 0;
        for (i, (route_id, ftl_key, icon_name)) in routes.iter().enumerate() {
            let label = snap
                .strings
                .get(*ftl_key)
                .map(|s| s.as_str())
                .unwrap_or(*route_id);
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
            banner_c.set_revealed(true);
        } else {
            banner_c.set_revealed(false);
        }

        while let Some(child) = content_host_c.first_child() {
            content_host_c.remove(&child);
        }
        if let Some(rf) = refresh_slot_c.borrow().as_ref() {
            let page = build_active_page(&win_c, &ctrl_c, rf, &snap);
            content_host_c.append(&page);
        }
    });

    *refresh_slot.borrow_mut() = Some(Rc::clone(&refresh_fn));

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

    // Window actions (`Ctrl+,` Preferences dialog, `Ctrl+Shift+G` Neutral Gray, `Ctrl+R` Rescan)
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
            c.borrow_mut().dispatch(UiCommand::RescanEnvironment);
            toast_o.add_toast(adw::Toast::new("Rescanned displays, USB instruments & ArgyllCMS"));
            rf();
        });
        win.add_action(&act_rescan);
        app.set_accels_for_action("win.rescan", &["<Primary>r"]);
    }

    // Poll live ArgyllCMS PTY stream at ~8 Hz without blocking UI thread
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

fn show_preferences_dialog(
    win: &adw::ApplicationWindow,
    ctrl: &SharedCtrl,
    refresh: &views::RefreshFn,
) {
    let snap = ctrl.borrow().snapshot();
    let dialog = adw::PreferencesDialog::builder()
        .title("Preferences")
        .build();

    let page = adw::PreferencesPage::new();
    let appearance = adw::PreferencesGroup::builder()
        .title("Appearance & Calibration Discipline")
        .build();

    let ng_row = adw::SwitchRow::builder()
        .title("Lock Zero-Chroma Neutral Gray")
        .subtitle("Overrides system theme across all views; otherwise activates automatically during measurement")
        .active(snap.neutral_gray_locked)
        .build();
    {
        let c = Rc::clone(ctrl);
        let rf = Rc::clone(refresh);
        let cur = snap.neutral_gray_locked;
        ng_row.connect_active_notify(move |sw| {
            if sw.is_active() != cur {
                c.borrow_mut().dispatch(UiCommand::ToggleNeutralGrayLock);
                rf();
            }
        });
    }
    appearance.add(&ng_row);

    let dweb_row = adw::SwitchRow::builder()
        .title("Wayland Native Patch Bridge (-dweb:8088)")
        .subtitle("Use pure-Rust wp_color_management_surface_v1 identity patch surface on Wayland")
        .active(snap.wayland_dweb_enabled)
        .build();
    {
        let c = Rc::clone(ctrl);
        let rf = Rc::clone(refresh);
        let cur = snap.wayland_dweb_enabled;
        dweb_row.connect_active_notify(move |sw| {
            if sw.is_active() != cur {
                c.borrow_mut().dispatch(UiCommand::ToggleWaylandWebBridge);
                rf();
            }
        });
    }
    appearance.add(&dweb_row);
    page.add(&appearance);

    let runtime = adw::PreferencesGroup::builder()
        .title("ArgyllCMS 3.0+ Runtime")
        .build();
    runtime.add(
        &adw::ActionRow::builder()
            .title(&snap.argyll_status)
            .subtitle(&snap.argyll_manifest_summary)
            .build(),
    );
    page.add(&runtime);

    dialog.add(&page);
    dialog.present(Some(win));
}
