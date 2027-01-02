//! True native Linux GNOME HIG / Libadwaita 1.5 + native Wayland desktop application.
//! Features a bespoke Studio Optical Color System across all 4 explicit appearance modes
//! (`System | Light (Studio Alabaster) | Dark (Obsidian Studio) | NeutralGray (ISO 12646)`),
//! grouped persistent navigation sidebar, live runtime status footer, and zero-flicker
//! widget lifecycle management.

mod canvas;
mod views;

use achroma_ffi::{AchromaController, UiCommand, UiSnapshot};
use adw::prelude::*;
use gtk::{gdk, gio, glib, pango};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::Duration;
use views::{SharedCtrl, build_active_page_content};

const APP_ID: &str = "dev.achroma.app";

const APP_CSS: &str = r#"
/* Replace distro orange with Studio Optical Cobalt at the palette root */
@define-color accent_bg_color #2563EB;
@define-color accent_fg_color #FFFFFF;
@define-color accent_color #2563EB;

/* ============================================================================
   1. STUDIO ALABASTER — Light Mode
   ============================================================================ */
window.achroma-light {
    background-color: #F4F6F9;
    color: #0F172A;
}
window.achroma-light headerbar {
    background-color: #F4F6F9;
    color: #0F172A;
    border-bottom: 1px solid rgba(15, 23, 42, 0.06);
    box-shadow: none;
}
window.achroma-light .achroma-sidebar-shell {
    background-color: #EBEEF3;
    border-right: 1px solid rgba(15, 23, 42, 0.08);
}
window.achroma-light .achroma-sidebar-shell headerbar {
    background-color: #EBEEF3;
    border-bottom: 1px solid rgba(15, 23, 42, 0.06);
}
window.achroma-light list.navigation-sidebar {
    background-color: transparent;
    color: #1E293B;
}
window.achroma-light list.navigation-sidebar > row:selected {
    background-color: rgba(37, 99, 235, 0.11);
    color: #1D4ED8;
    font-weight: 600;
}
window.achroma-light list.navigation-sidebar > row:hover:not(:selected) {
    background-color: rgba(15, 23, 42, 0.045);
}
window.achroma-light .achroma-card,
window.achroma-light .achroma-kpi {
    background-color: #FFFFFF;
    color: #0F172A;
    border: 1px solid rgba(15, 23, 42, 0.08);
    box-shadow: 0 1px 2px rgba(15, 23, 42, 0.04), 0 4px 12px rgba(15, 23, 42, 0.025);
}
window.achroma-light .boxed-list,
window.achroma-light list.boxed-list > row {
    background-color: #FFFFFF;
    color: #0F172A;
}
window.achroma-light .boxed-list {
    border: 1px solid rgba(15, 23, 42, 0.08);
    box-shadow: 0 1px 2px rgba(15, 23, 42, 0.035);
}
window.achroma-light .dim-label {
    color: #64748B;
}
window.achroma-light .achroma-segbar {
    background-color: #E5E9F0;
    border: 1px solid rgba(15, 23, 42, 0.05);
}
window.achroma-light .achroma-segbar button {
    color: #475569;
}
window.achroma-light .achroma-segbar button.seg-active {
    background-color: #FFFFFF;
    color: #0F172A;
    box-shadow: 0 1px 3px rgba(15, 23, 42, 0.10);
}
window.achroma-light button.suggested-action {
    background-color: #2563EB;
    color: #FFFFFF;
    border: 1px solid #1D4ED8;
    box-shadow: 0 1px 2px rgba(37, 99, 235, 0.22);
}
window.achroma-light button.suggested-action:hover {
    background-color: #1D4ED8;
}
window.achroma-light button.suggested-action:disabled {
    opacity: 0.48;
}
window.achroma-light .achroma-segbar button:focus-visible,
window.achroma-light .achroma-sidebar-footer:focus-visible {
    outline: 2px solid #2563EB;
    outline-offset: 2px;
}
window.achroma-light switch:checked {
    background-color: #2563EB;
}
window.achroma-light checkbutton check:checked {
    background-color: #2563EB;
    border-color: #1D4ED8;
    color: #FFFFFF;
}
window.achroma-light checkbutton check:checked:hover {
    background-color: #1D4ED8;
}
window.achroma-light progressbar > trough {
    background-color: #E2E8F0;
}
window.achroma-light progressbar > trough > progress {
    background-color: #2563EB;
}
window.achroma-light .achroma-pill,
window.achroma-light .achroma-device-pill {
    background-color: #FFFFFF;
    color: #334155;
    border: 1px solid rgba(15, 23, 42, 0.09);
}
window.achroma-light .achroma-sidebar-footer {
    background-color: rgba(255, 255, 255, 0.78);
    border: 1px solid rgba(15, 23, 42, 0.08);
    color: #334155;
}
window.achroma-light .achroma-sidebar-footer:hover {
    background-color: #FFFFFF;
    border-color: rgba(37, 99, 235, 0.28);
}
window.achroma-light .achroma-metric-tile {
    background-color: #F8FAFC;
    border: 1px solid rgba(15, 23, 42, 0.07);
}
window.achroma-light .achroma-step-pill {
    background-color: #F1F5F9;
    color: #64748B;
    border: 1px solid rgba(15, 23, 42, 0.06);
}
window.achroma-light .achroma-step-pill.step-active {
    background-color: rgba(37, 99, 235, 0.12);
    color: #1D4ED8;
    border-color: rgba(37, 99, 235, 0.30);
}
window.achroma-light .achroma-step-pill.step-done {
    background-color: rgba(22, 163, 74, 0.11);
    color: #15803D;
    border-color: rgba(22, 163, 74, 0.25);
}

/* ============================================================================
   2. OBSIDIAN STUDIO — Dark Mode
   ============================================================================ */
window.achroma-dark {
    background-color: #13161B;
    color: #F1F5F9;
}
window.achroma-dark headerbar {
    background-color: #13161B;
    color: #F1F5F9;
    border-bottom: 1px solid #222733;
    box-shadow: none;
}
window.achroma-dark .achroma-sidebar-shell {
    background-color: #0F1217;
    border-right: 1px solid #222733;
}
window.achroma-dark .achroma-sidebar-shell headerbar {
    background-color: #0F1217;
    border-bottom: 1px solid #1E232E;
}
window.achroma-dark list.navigation-sidebar {
    background-color: transparent;
    color: #CBD5E1;
}
window.achroma-dark list.navigation-sidebar > row:selected {
    background-color: rgba(77, 141, 246, 0.16);
    color: #84B6FF;
    font-weight: 600;
}
window.achroma-dark list.navigation-sidebar > row:hover:not(:selected) {
    background-color: rgba(255, 255, 255, 0.045);
}
window.achroma-dark .achroma-card,
window.achroma-dark .achroma-kpi {
    background-color: #1B1F27;
    color: #F1F5F9;
    border: 1px solid #2A303D;
    box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.04), 0 2px 8px rgba(0, 0, 0, 0.24);
}
window.achroma-dark .boxed-list,
window.achroma-dark list.boxed-list > row {
    background-color: #1B1F27;
    color: #F1F5F9;
}
window.achroma-dark .boxed-list {
    border: 1px solid #2A303D;
}
window.achroma-dark .dim-label {
    color: #94A3B8;
}
window.achroma-dark .achroma-segbar {
    background-color: #0E1116;
    border: 1px solid #232834;
}
window.achroma-dark .achroma-segbar button {
    color: #94A3B8;
}
window.achroma-dark .achroma-segbar button.seg-active {
    background-color: #242B38;
    color: #F8FAFC;
    box-shadow: 0 1px 3px rgba(0, 0, 0, 0.35);
}
window.achroma-dark button.suggested-action {
    background-color: #3B82F6;
    color: #FFFFFF;
    border: 1px solid #5294FF;
    box-shadow: 0 1px 3px rgba(0, 0, 0, 0.35);
}
window.achroma-dark button.suggested-action:hover {
    background-color: #4D8DF6;
}
window.achroma-dark button.suggested-action:disabled {
    opacity: 0.45;
}
window.achroma-dark .achroma-segbar button:focus-visible,
window.achroma-dark .achroma-sidebar-footer:focus-visible {
    outline: 2px solid #4D8DF6;
    outline-offset: 2px;
}
window.achroma-dark switch:checked {
    background-color: #4D8DF6;
}
window.achroma-dark checkbutton check:checked {
    background-color: #3B82F6;
    border-color: #5294FF;
    color: #FFFFFF;
}
window.achroma-dark checkbutton check:checked:hover {
    background-color: #4D8DF6;
}
window.achroma-dark progressbar > trough {
    background-color: #262C38;
}
window.achroma-dark progressbar > trough > progress {
    background-color: #4D8DF6;
}
window.achroma-dark .achroma-pill,
window.achroma-dark .achroma-device-pill {
    background-color: #1B1F27;
    color: #CBD5E1;
    border: 1px solid #2D3442;
}
window.achroma-dark .achroma-sidebar-footer {
    background-color: #171B22;
    border: 1px solid #252B37;
    color: #CBD5E1;
}
window.achroma-dark .achroma-sidebar-footer:hover {
    background-color: #1E242E;
    border-color: rgba(77, 141, 246, 0.35);
}
window.achroma-dark .achroma-metric-tile {
    background-color: #151920;
    border: 1px solid #252B37;
}
window.achroma-dark .achroma-step-pill {
    background-color: #151920;
    color: #7E8BA0;
    border: 1px solid #252B37;
}
window.achroma-dark .achroma-step-pill.step-active {
    background-color: rgba(77, 141, 246, 0.18);
    color: #84B6FF;
    border-color: rgba(77, 141, 246, 0.38);
}
window.achroma-dark .achroma-step-pill.step-done {
    background-color: rgba(52, 211, 153, 0.14);
    color: #4ADE80;
    border-color: rgba(52, 211, 153, 0.30);
}

/* ============================================================================
   3. ISO 12646 NEUTRAL GRAY — Strict Zero-Chroma (R == G == B) Grading Mode
   ============================================================================ */
window.achroma-neutral {
    background-color: #1C1C1C;
    color: #E6E6E6;
}
window.achroma-neutral headerbar {
    background-color: #1C1C1C;
    color: #E6E6E6;
    border-bottom: 1px solid #2C2C2C;
    box-shadow: none;
}
window.achroma-neutral .achroma-sidebar-shell {
    background-color: #161616;
    border-right: 1px solid #2B2B2B;
}
window.achroma-neutral .achroma-sidebar-shell headerbar {
    background-color: #161616;
    border-bottom: 1px solid #272727;
}
window.achroma-neutral list.navigation-sidebar {
    background-color: transparent;
    color: #CCCCCC;
}
window.achroma-neutral list.navigation-sidebar > row:selected {
    background-color: #2E2E2E;
    color: #F4F4F4;
    font-weight: 600;
}
window.achroma-neutral list.navigation-sidebar > row:hover:not(:selected) {
    background-color: #222222;
}
window.achroma-neutral .achroma-card,
window.achroma-neutral .achroma-kpi {
    background-color: #242424;
    color: #E6E6E6;
    border: 1px solid #343434;
    box-shadow: none;
}
window.achroma-neutral .boxed-list,
window.achroma-neutral list.boxed-list > row {
    background-color: #242424;
    color: #E6E6E6;
}
window.achroma-neutral .boxed-list {
    border: 1px solid #343434;
}
window.achroma-neutral .dim-label {
    color: #9A9A9A;
}
window.achroma-neutral .achroma-segbar {
    background-color: #161616;
    border: 1px solid #2E2E2E;
}
window.achroma-neutral .achroma-segbar button {
    color: #9E9E9E;
}
window.achroma-neutral .achroma-segbar button.seg-active {
    background-color: #2E2E2E;
    color: #F2F2F2;
    box-shadow: none;
}
window.achroma-neutral button.suggested-action {
    background-color: #DADADA;
    color: #141414;
    border: 1px solid #EAEAEA;
    box-shadow: none;
}
window.achroma-neutral button.suggested-action:hover {
    background-color: #EAEAEA;
}
window.achroma-neutral button.suggested-action:disabled {
    opacity: 0.42;
}
window.achroma-neutral .achroma-segbar button:focus-visible,
window.achroma-neutral .achroma-sidebar-footer:focus-visible {
    outline: 2px solid #DADADA;
    outline-offset: 2px;
}
window.achroma-neutral switch:checked {
    background-color: #CCCCCC;
}
window.achroma-neutral checkbutton check:checked {
    background-color: #DADADA;
    border-color: #EAEAEA;
    color: #141414;
}
window.achroma-neutral checkbutton check:checked:hover {
    background-color: #EAEAEA;
}
window.achroma-neutral progressbar > trough {
    background-color: #303030;
}
window.achroma-neutral progressbar > trough > progress {
    background-color: #D2D2D2;
}
window.achroma-neutral .achroma-pill,
window.achroma-neutral .achroma-device-pill {
    background-color: #242424;
    color: #D4D4D4;
    border: 1px solid #383838;
}
window.achroma-neutral .achroma-sidebar-footer {
    background-color: #202020;
    border: 1px solid #323232;
    color: #CFCFCF;
}
window.achroma-neutral .achroma-sidebar-footer:hover {
    background-color: #282828;
    border-color: #464646;
}
window.achroma-neutral .achroma-metric-tile {
    background-color: #1D1D1D;
    border: 1px solid #303030;
}
window.achroma-neutral .achroma-step-pill {
    background-color: #1D1D1D;
    color: #8E8E8E;
    border: 1px solid #303030;
}
window.achroma-neutral .achroma-step-pill.step-active,
window.achroma-neutral .achroma-step-pill.step-done {
    background-color: #323232;
    color: #F0F0F0;
    border-color: #4A4A4A;
}

/* ============================================================================
   4. SHARED STRUCTURAL & TYPOGRAPHIC REFINEMENTS
   ============================================================================ */
.achroma-card {
    border-radius: 14px;
    padding: 18px 20px;
}
.achroma-kpi {
    border-radius: 12px;
    padding: 13px 16px;
}
.achroma-kpi-label {
    font-size: 11px;
    font-weight: 600;
    letter-spacing: 0.02em;
}
.achroma-kpi-value {
    font-size: 16.5px;
    font-weight: 700;
    font-feature-settings: "tnum";
}
.achroma-nav-section {
    font-size: 11px;
    font-weight: 700;
    letter-spacing: 0.05em;
    opacity: 0.54;
    padding: 12px 14px 4px 14px;
}
list.navigation-sidebar > row {
    border-radius: 9px;
    margin: 2px 8px;
    transition: background-color 140ms ease;
}
list.navigation-sidebar > row.achroma-nav-hdr-row {
    background: transparent;
    margin: 0;
    padding: 0;
}
.achroma-sidebar-footer {
    border-radius: 10px;
    padding: 9px 11px;
    margin: 10px;
    transition: background-color 140ms ease, border-color 140ms ease;
}
.achroma-segbar {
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
    transition: background-color 140ms ease, color 140ms ease;
}
.achroma-segbar.seg-compact button {
    padding: 3px 10px;
    min-height: 24px;
    font-size: 12px;
}
.achroma-step-sep {
    opacity: 0.35;
    font-size: 11px;
}
.achroma-segbar button.seg-active {
    font-weight: 600;
}
.achroma-pill,
.achroma-device-pill {
    border-radius: 999px;
    padding: 4px 11px;
    font-size: 11.5px;
    font-weight: 600;
    font-feature-settings: "tnum";
}
.achroma-step-pill {
    border-radius: 999px;
    padding: 3px 9px;
    font-size: 11px;
    font-weight: 600;
}
.achroma-metric-tile {
    border-radius: 10px;
    padding: 9px 12px;
}
.achroma-metric-value {
    font-size: 13.5px;
    font-weight: 600;
    font-feature-settings: "tnum";
}
progressbar > trough {
    min-height: 6px;
    border-radius: 999px;
}
progressbar > trough > progress {
    min-height: 6px;
    border-radius: 999px;
}
/* Localized zero-chroma optical surround (Scanner 16-bit stage & Spot swatch comparator) */
.achroma-stage-dark {
    background-color: #1A1A1A;
    color: #EAEAEA;
    border-radius: 14px;
    padding: 15px 17px;
    border: 1px solid #303030;
}
.achroma-stage-dark label {
    color: #E6E6E6;
}
.achroma-stage-dark .dim-label {
    color: #B6B6BE;
    opacity: 1.0;
}
.achroma-stage-dark button {
    background-color: #2B2B2E;
    color: #F2F2F4;
    border: 1px solid #404046;
}
.achroma-stage-dark button:hover {
    background-color: #37373C;
}
.achroma-stage-dark button.suggested-action {
    background-color: #2563EB;
    color: #FFFFFF;
    border-color: #3B82F6;
}
.achroma-stage-dark button.suggested-action label {
    color: #FFFFFF;
}
.achroma-stage-dark button.suggested-action:hover {
    background-color: #1D4ED8;
}
.achroma-stage-dark button.stage-active {
    background-color: #2563EB;
    color: #FFFFFF;
    border-color: transparent;
}
.achroma-stage-dark button.stage-active label {
    color: #FFFFFF;
}
window.achroma-neutral .achroma-stage-dark button.suggested-action,
window.achroma-neutral .achroma-stage-dark button.stage-active {
    background-color: #DADADA;
    color: #141414;
    border-color: #EAEAEA;
}
window.achroma-neutral .achroma-stage-dark button.suggested-action label,
window.achroma-neutral .achroma-stage-dark button.stage-active label {
    color: #141414;
}
window.achroma-neutral .achroma-stage-dark button.suggested-action:hover {
    background-color: #EAEAEA;
}
.achroma-swatch-frame {
    border-radius: 10px;
    border: 1px solid #343438;
    background-color: #141414;
}
.achroma-stage-dark label.achroma-swatch-pill-dark,
.achroma-swatch-pill-dark {
    background-color: rgba(15, 18, 24, 0.78);
    color: #F8FAFC;
    border-radius: 6px;
    padding: 4px 9px;
    font-size: 11.5px;
    font-weight: 600;
    font-feature-settings: "tnum";
}
.achroma-stage-dark label.achroma-swatch-pill-light,
.achroma-swatch-pill-light {
    background-color: rgba(12, 12, 14, 0.72);
    color: #F4F4F6;
    border: 1px solid rgba(255, 255, 255, 0.16);
    border-radius: 6px;
    padding: 4px 9px;
    font-size: 11.5px;
    font-weight: 600;
    font-feature-settings: "tnum";
}
.achroma-loupe-frame {
    border-radius: 10px;
    border: 1px solid #44444A;
    padding: 2px;
    background-color: #141414;
}
.achroma-mono {
    font-family: monospace;
    font-size: 11px;
    opacity: 0.76;
}
.achroma-chart {
    border-radius: 8px;
}
.status-pass {
    color: #16A34A;
    font-weight: 700;
}
.status-fail {
    color: #DC2626;
    font-weight: 700;
}
.status-dot-ok {
    color: #22C55E;
    font-size: 10px;
}
.status-dot-warn {
    color: #F59E0B;
    font-size: 10px;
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

fn apply_studio_window_classes(
    win: &adw::ApplicationWindow,
    style_mgr: &adw::StyleManager,
    theme_mode: &str,
) {
    win.remove_css_class("achroma-light");
    win.remove_css_class("achroma-dark");
    win.remove_css_class("achroma-neutral");

    match theme_mode {
        "light" => {
            style_mgr.set_color_scheme(adw::ColorScheme::ForceLight);
            win.add_css_class("achroma-light");
        }
        "dark" => {
            style_mgr.set_color_scheme(adw::ColorScheme::ForceDark);
            win.add_css_class("achroma-dark");
        }
        "neutral_gray" => {
            style_mgr.set_color_scheme(adw::ColorScheme::ForceDark);
            win.add_css_class("achroma-neutral");
        }
        _ => {
            style_mgr.set_color_scheme(adw::ColorScheme::Default);
            if style_mgr.is_dark() {
                win.add_css_class("achroma-dark");
            } else {
                win.add_css_class("achroma-light");
            }
        }
    }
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

    let style_mgr_init = adw::StyleManager::default();
    ctrl.borrow_mut().dispatch(UiCommand::SetSystemDarkMode {
        dark: style_mgr_init.is_dark(),
    });

    let win = adw::ApplicationWindow::builder()
        .application(app)
        .title("Achroma")
        .default_width(1180)
        .default_height(800)
        .width_request(940)
        .height_request(640)
        .build();

    let toast_overlay = adw::ToastOverlay::new();
    let split = adw::NavigationSplitView::new();
    split.set_min_sidebar_width(214.0);
    split.set_max_sidebar_width(250.0);

    // Sidebar HeaderBar + localized primary menu
    let sidebar_header = adw::HeaderBar::new();
    let menu = gio::Menu::new();
    let menu_btn = gtk::MenuButton::builder()
        .icon_name("open-menu-symbolic")
        .menu_model(&menu)
        .tooltip_text("Menu")
        .build();
    sidebar_header.pack_end(&menu_btn);

    let nav_list = gtk::ListBox::new();
    nav_list.add_css_class("navigation-sidebar");
    nav_list.set_selection_mode(gtk::SelectionMode::Single);
    nav_list.set_vexpand(true);

    // Grouped navigation routes with persistent non-selectable section headers
    type NavSection = (
        &'static str,
        &'static [(&'static str, &'static str, &'static str)],
    );
    const SECTIONS: &[NavSection] = &[
        (
            "group-calibration",
            &[
                ("display", "nav-display", "video-display-symbolic"),
                ("printer", "nav-printer", "printer-symbolic"),
                ("scanner", "nav-scanner", "scanner-symbolic"),
            ],
        ),
        (
            "group-tools",
            &[
                ("spot", "nav-spot", "color-select-symbolic"),
                ("profiles", "nav-profiles", "preferences-color-symbolic"),
            ],
        ),
        (
            "group-devices",
            &[(
                "instruments",
                "nav-instruments",
                "drive-removable-media-symbolic",
            )],
        ),
    ];

    let mut section_labels: Vec<(&'static str, gtk::Label)> = Vec::new();
    let mut nav_items: Vec<(&'static str, &'static str, gtk::ListBoxRow, gtk::Label)> = Vec::new();

    for (sec_key, items) in SECTIONS {
        let sec_lbl = gtk::Label::new(Some(sec_key));
        sec_lbl.set_halign(gtk::Align::Start);
        sec_lbl.add_css_class("achroma-nav-section");
        let hdr_row = gtk::ListBoxRow::new();
        hdr_row.set_selectable(false);
        hdr_row.set_activatable(false);
        hdr_row.add_css_class("achroma-nav-hdr-row");
        hdr_row.set_child(Some(&sec_lbl));
        nav_list.append(&hdr_row);
        section_labels.push((sec_key, sec_lbl));

        for (route_id, ftl_key, icon_name) in *items {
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
            nav_items.push((route_id, ftl_key, row, lbl));
        }
    }

    // Sleek clickable live Runtime / Meter footer button at bottom of sidebar (jumps straight to Instruments!)
    let footer_box = gtk::Box::new(gtk::Orientation::Vertical, 3);
    let footer_top = gtk::Box::new(gtk::Orientation::Horizontal, 6);
    let footer_dot = gtk::Label::new(Some("●"));
    footer_dot.add_css_class("status-dot-ok");
    let footer_rt = gtk::Label::new(Some("ArgyllCMS"));
    footer_rt.set_halign(gtk::Align::Start);
    footer_rt.set_ellipsize(pango::EllipsizeMode::End);
    footer_rt.add_css_class("caption");
    footer_top.append(&footer_dot);
    footer_top.append(&footer_rt);

    let footer_dev = gtk::Label::new(Some(""));
    footer_dev.set_halign(gtk::Align::Start);
    footer_dev.set_ellipsize(pango::EllipsizeMode::End);
    footer_dev.add_css_class("caption");
    footer_dev.add_css_class("dim-label");
    footer_box.append(&footer_top);
    footer_box.append(&footer_dev);

    let footer_btn = gtk::Button::builder().child(&footer_box).build();
    footer_btn.add_css_class("achroma-sidebar-footer");

    let sidebar_body = gtk::Box::new(gtk::Orientation::Vertical, 0);
    sidebar_body.append(&nav_list);
    sidebar_body.append(&footer_btn);

    let sidebar_view = adw::ToolbarView::new();
    sidebar_view.add_css_class("achroma-sidebar-shell");
    sidebar_view.add_top_bar(&sidebar_header);
    sidebar_view.set_content(Some(&sidebar_body));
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
    let last_rendered_ver: Rc<RefCell<u64>> = Rc::new(RefCell::new(0));
    let last_stage: Rc<RefCell<String>> = Rc::new(RefCell::new(String::new()));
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
    let menu_c = menu.clone();
    let menu_btn_c = menu_btn.clone();
    let footer_dot_c = footer_dot.clone();
    let footer_rt_c = footer_rt.clone();
    let footer_dev_c = footer_dev.clone();
    let last_page_c = Rc::clone(&last_page_key);
    let last_loc_c = Rc::clone(&last_locale);
    let last_ver_c = Rc::clone(&last_rendered_ver);
    let last_stage_c = Rc::clone(&last_stage);
    let updating_nav_c = Rc::clone(&updating_nav);
    let updating_theme_c = Rc::clone(&updating_theme_ui);
    let refresh_slot_c = Rc::clone(&refresh_slot);

    let refresh_fn: views::RefreshFn = Rc::new(move || {
        let Ok(ctrl_guard) = ctrl_c.try_borrow() else {
            return;
        };
        let snap = ctrl_guard.snapshot();
        drop(ctrl_guard);

        // Apply bespoke Studio Optical Palette for the active explicit mode
        let style_mgr = adw::StyleManager::default();
        apply_studio_window_classes(&win_c, &style_mgr, &snap.theme_mode);

        // Update theme dropdown, primary menu & sidebar labels ONLY when locale actually changes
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

            menu_c.remove_all();
            menu_c.append(Some(s(&snap, "menu-preferences")), Some("win.preferences"));
            menu_c.append(Some(s(&snap, "menu-hud")), Some("win.tuning-hud"));
            menu_c.append(Some(s(&snap, "locale-switch")), Some("win.toggle-locale"));
            menu_c.append(Some(s(&snap, "menu-rescan")), Some("win.rescan"));
            menu_btn_c.set_tooltip_text(Some(s(&snap, "shell-menu-title")));

            for (sec_key, sec_lbl) in &section_labels {
                sec_lbl.set_label(s(&snap, sec_key));
            }
            for (_, ftl_key, _, lbl) in &nav_items {
                lbl.set_label(s(&snap, ftl_key));
            }
            locale_btn_c.set_label(s(&snap, "locale-switch"));
            prefs_btn_c.set_tooltip_text(Some(s(&snap, "settings-title")));
        }

        // Auto-open live Tuning HUD when dispcal pauses at interactive OSD confirmation
        let prev_stage = last_stage_c.borrow().clone();
        if prev_stage != snap.auto_cal_stage {
            *last_stage_c.borrow_mut() = snap.auto_cal_stage.clone();
            if snap.auto_cal_stage == "osd_confirm"
                && let Some(rf) = refresh_slot_c.borrow().as_ref()
            {
                let win_h = win_c.clone();
                let c_h = Rc::clone(&ctrl_c);
                let rf_h = Rc::clone(rf);
                glib::idle_add_local_once(move || {
                    views::show_tuning_hud_dialog(&win_h, &c_h, &rf_h);
                });
            }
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

        // Update sidebar live status footer (concise 2-word badge — never truncates!)
        footer_dot_c.remove_css_class("status-dot-ok");
        footer_dot_c.remove_css_class("status-dot-warn");
        footer_dot_c.add_css_class(if snap.argyll_ready {
            "status-dot-ok"
        } else {
            "status-dot-warn"
        });
        let short_rt = if snap.argyll_ready {
            s(&snap, "sidebar-argyll-ready")
        } else {
            s(&snap, "sidebar-argyll-missing")
        };
        footer_rt_c.set_label(short_rt);
        footer_rt_c.set_tooltip_text(Some(&snap.argyll_status));
        let dev_txt = snap
            .connected_instrument
            .as_deref()
            .unwrap_or(&snap.primary_display);
        footer_dev_c.set_label(dev_txt);
        footer_dev_c.set_tooltip_text(Some(dev_txt));

        // Sync active sidebar row without destroying rows
        *updating_nav_c.borrow_mut() = true;
        for (route_id, ftl_key, row, _) in &nav_items {
            if snap.route == *route_id {
                content_page_c.set_title(s(&snap, ftl_key));
                nav_list_c.select_row(Some(row));
            }
        }
        *updating_nav_c.borrow_mut() = false;

        if let Some(notice) = &snap.notice {
            banner_c.set_title(notice);
            banner_c.set_button_label(Some(s(&snap, "action-dismiss")));
            banner_c.set_revealed(true);
        } else {
            banner_c.set_revealed(false);
        }

        // Skip tearing down the widget tree if snapshot_version hasn't changed
        let page_key = format!(
            "{}:{}:{}",
            snap.route, snap.display_subtab, snap.profiles_subtab
        );
        let page_changed = *last_page_c.borrow() != page_key;
        if !page_changed && !locale_changed && *last_ver_c.borrow() == snap.snapshot_version {
            return;
        }
        *last_ver_c.borrow_mut() = snap.snapshot_version;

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
                if !route.is_empty() && c.borrow().route_slug() != route {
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
        footer_btn.connect_clicked(move |_| {
            if c.borrow().route_slug() != "instruments" {
                c.borrow_mut().dispatch(UiCommand::Navigate {
                    route: "instruments".into(),
                });
                let rf2 = Rc::clone(&rf);
                glib::idle_add_local_once(move || rf2());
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

    // Navigation & Stop-Job keyboard shortcuts (`Ctrl+1..6`, `Escape`)
    for (idx, route_id) in [
        ("1", "display"),
        ("2", "printer"),
        ("3", "scanner"),
        ("4", "spot"),
        ("5", "profiles"),
        ("6", "instruments"),
    ] {
        let act_name = format!("nav-{route_id}");
        let act = gio::SimpleAction::new(&act_name, None);
        let c = Rc::clone(&ctrl);
        let rf = Rc::clone(&refresh_fn);
        let r_owned = route_id.to_owned();
        act.connect_activate(move |_, _| {
            if let Ok(mut g) = c.try_borrow_mut() {
                g.dispatch(UiCommand::Navigate {
                    route: r_owned.clone(),
                });
            }
            let rf2 = Rc::clone(&rf);
            glib::idle_add_local_once(move || rf2());
        });
        win.add_action(&act);
        app.set_accels_for_action(&format!("win.{act_name}"), &[&format!("<Primary>{idx}")]);
    }
    {
        let act_stop = gio::SimpleAction::new("stop-job", None);
        let c = Rc::clone(&ctrl);
        let rf = Rc::clone(&refresh_fn);
        act_stop.connect_activate(move |_, _| {
            if let Ok(mut g) = c.try_borrow_mut()
                && g.snapshot().live_job_running
            {
                g.dispatch(UiCommand::CancelAutoCalibration);
                let rf2 = Rc::clone(&rf);
                glib::idle_add_local_once(move || rf2());
            }
        });
        win.add_action(&act_stop);
        app.set_accels_for_action("win.stop-job", &["Escape"]);
    }

    // Poll live ArgyllCMS PTY stream, background installer & optional continuous Spot polling
    {
        let c = Rc::clone(&ctrl);
        let rf = Rc::clone(&refresh_fn);
        let tick = Rc::new(RefCell::new(0_u32));
        glib::timeout_add_local(Duration::from_millis(125), move || {
            let Ok(mut guard) = c.try_borrow_mut() else {
                return glib::ControlFlow::Continue;
            };
            let mut changed = guard.poll_live_job();
            let mut t = tick.borrow_mut();
            *t = t.wrapping_add(1);
            if (*t).is_multiple_of(8)
                && guard.state().spot.continuous_mode
                && guard.route_slug() == "spot"
            {
                guard.dispatch(UiCommand::SpotSimulateReading);
                changed = true;
            }
            drop(guard);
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
        .subtitle(if snap.vcgt_guard_supported {
            s(
                &snap,
                if snap.vcgt_tray_guard_active {
                    "tray-vcgt-active"
                } else {
                    "tray-vcgt-paused"
                },
            )
        } else {
            s(&snap, "wayland-status-inactive")
        })
        .active(snap.vcgt_tray_guard_active)
        .sensitive(snap.vcgt_guard_supported)
        .build();
    {
        let c = Rc::clone(ctrl);
        let rf = Rc::clone(refresh);
        vcgt_row.connect_active_notify(move |sw| {
            if let Ok(mut guard) = c.try_borrow_mut()
                && sw.is_active() != guard.state().vcgt_tray_guard_active
            {
                guard.dispatch(UiCommand::ToggleVcgtGuard);
                let rf2 = Rc::clone(&rf);
                glib::idle_add_local_once(move || rf2());
            }
        });
    }
    appearance.add(&vcgt_row);

    if snap.vcgt_guard_supported {
        let autostart_row = adw::ActionRow::builder()
            .title(esc(s(&snap, "profiles-vcgt-autostart")))
            .subtitle("~/.config/autostart/achroma-vcgt-loader.desktop")
            .build();
        let auto_btn = gtk::Button::with_label(s(&snap, "dialog-install"));
        auto_btn.set_valign(gtk::Align::Center);
        {
            let c = Rc::clone(ctrl);
            let rf = Rc::clone(refresh);
            auto_btn.connect_clicked(move |_| {
                if let Ok(mut g) = c.try_borrow_mut() {
                    g.dispatch(UiCommand::InstallVcgtAutostart);
                }
                let rf2 = Rc::clone(&rf);
                glib::idle_add_local_once(move || rf2());
            });
        }
        autostart_row.add_suffix(&auto_btn);
        appearance.add(&autostart_row);
    }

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

    // Dedicated Defaults & Workflow Preferences Page
    let targets_page = adw::PreferencesPage::builder()
        .title(s(&snap, "settings-tab-targets"))
        .icon_name("preferences-color-symbolic")
        .build();
    let targets_group = adw::PreferencesGroup::builder()
        .title(esc(s(&snap, "display-section-wizard")))
        .build();
    let skip_osd_row = adw::SwitchRow::builder()
        .title(esc(s(&snap, "display-wizard-skip-osd")))
        .active(snap.skip_osd_tuning)
        .build();
    {
        let c = Rc::clone(ctrl);
        let rf = Rc::clone(refresh);
        skip_osd_row.connect_active_notify(move |sw| {
            if let Ok(mut g) = c.try_borrow_mut()
                && sw.is_active() != g.state().skip_osd_tuning
            {
                g.dispatch(UiCommand::SetSkipOsdTuning {
                    skip: sw.is_active(),
                });
                let rf2 = Rc::clone(&rf);
                glib::idle_add_local_once(move || rf2());
            }
        });
    }
    targets_group.add(&skip_osd_row);

    let auto_dep_row = adw::SwitchRow::builder()
        .title(esc(s(&snap, "display-wizard-auto-deploy")))
        .active(snap.auto_deploy_on_pass)
        .build();
    {
        let c = Rc::clone(ctrl);
        let rf = Rc::clone(refresh);
        auto_dep_row.connect_active_notify(move |sw| {
            if let Ok(mut g) = c.try_borrow_mut()
                && sw.is_active() != g.state().auto_deploy_on_pass
            {
                g.dispatch(UiCommand::SetAutoDeployOnPass {
                    enabled: sw.is_active(),
                });
                let rf2 = Rc::clone(&rf);
                glib::idle_add_local_once(move || rf2());
            }
        });
    }
    targets_group.add(&auto_dep_row);

    let ind_ver_row = adw::SwitchRow::builder()
        .title(esc(s(&snap, "display-independent-verify")))
        .active(snap.independent_verification)
        .build();
    {
        let c = Rc::clone(ctrl);
        let rf = Rc::clone(refresh);
        ind_ver_row.connect_active_notify(move |sw| {
            if let Ok(mut g) = c.try_borrow_mut()
                && sw.is_active() != g.state().independent_verification
            {
                g.dispatch(UiCommand::SetIndependentVerification {
                    enabled: sw.is_active(),
                });
                let rf2 = Rc::clone(&rf);
                glib::idle_add_local_once(move || rf2());
            }
        });
    }
    targets_group.add(&ind_ver_row);
    targets_page.add(&targets_group);
    dialog.add(&targets_page);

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
    let argyll_pick = gtk::Button::with_label(s(&snap, "action-browse"));
    argyll_pick.set_valign(gtk::Align::Center);
    {
        let win_p = win.clone();
        let entry_c = argyll_entry.clone();
        let c = Rc::clone(ctrl);
        let rf = Rc::clone(refresh);
        let title = s(&snap, "settings-argyll-path").to_owned();
        argyll_pick.connect_clicked(move |_| {
            let fd = gtk::FileDialog::builder().title(&title).build();
            let entry_c2 = entry_c.clone();
            let c2 = Rc::clone(&c);
            let rf2 = Rc::clone(&rf);
            fd.select_folder(Some(&win_p), gio::Cancellable::NONE, move |res| {
                if let Ok(file) = res
                    && let Some(path) = file.path()
                {
                    let p_str = path.display().to_string();
                    entry_c2.set_text(&p_str);
                    if let Ok(mut g) = c2.try_borrow_mut() {
                        g.dispatch(UiCommand::SetCustomArgyllDir { path: Some(p_str) });
                    }
                    rf2();
                }
            });
        });
    }
    argyll_entry.add_suffix(&argyll_pick);
    {
        let c = Rc::clone(ctrl);
        let rf = Rc::clone(refresh);
        argyll_entry.connect_apply(move |entry| {
            let txt = entry.text().to_string();
            if let Ok(mut g) = c.try_borrow_mut() {
                g.dispatch(UiCommand::SetCustomArgyllDir {
                    path: (!txt.trim().is_empty()).then_some(txt),
                });
            }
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
    let jobs_pick = gtk::Button::with_label(s(&snap, "action-browse"));
    jobs_pick.set_valign(gtk::Align::Center);
    {
        let win_p = win.clone();
        let entry_c = jobs_entry.clone();
        let c = Rc::clone(ctrl);
        let rf = Rc::clone(refresh);
        let title = s(&snap, "settings-jobs-path").to_owned();
        jobs_pick.connect_clicked(move |_| {
            let fd = gtk::FileDialog::builder().title(&title).build();
            let entry_c2 = entry_c.clone();
            let c2 = Rc::clone(&c);
            let rf2 = Rc::clone(&rf);
            fd.select_folder(Some(&win_p), gio::Cancellable::NONE, move |res| {
                if let Ok(file) = res
                    && let Some(path) = file.path()
                {
                    let p_str = path.display().to_string();
                    entry_c2.set_text(&p_str);
                    if let Ok(mut g) = c2.try_borrow_mut() {
                        g.dispatch(UiCommand::SetCustomJobsDir { path: Some(p_str) });
                    }
                    rf2();
                }
            });
        });
    }
    jobs_entry.add_suffix(&jobs_pick);
    {
        let c = Rc::clone(ctrl);
        let rf = Rc::clone(refresh);
        jobs_entry.connect_apply(move |entry| {
            let txt = entry.text().to_string();
            if let Ok(mut g) = c.try_borrow_mut() {
                g.dispatch(UiCommand::SetCustomJobsDir {
                    path: (!txt.trim().is_empty()).then_some(txt),
                });
            }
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

#[cfg(test)]
mod tests {
    use super::*;
    use achroma_ffi::ChartKind;

    #[test]
    fn escapes_pango_markup_and_builds_all_charts() {
        assert_eq!(esc("R&G <B>").as_str(), "R&amp;G &lt;B&gt;");
        let tmp = std::env::temp_dir().join(format!("achroma-gtk-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        let ctrl = AchromaController::new_with_data_dir(Some(tmp.clone()));
        let snap = ctrl.snapshot();
        assert!(!s(&snap, "nav-display").is_empty());
        assert!(!s(&snap, "onboarding-title").is_empty());
        for kind in [
            ChartKind::DisplayCie,
            ChartKind::DisplayTrc,
            ChartKind::DeltaEHeatmap,
            ChartKind::HistoryTrend,
            ChartKind::DisplayUniformity,
            ChartKind::PrinterStrips,
            ChartKind::ScannerOverlay,
            ChartKind::SpotSpd,
            ChartKind::ProfileDualCie,
            ChartKind::ProfileTrc,
            ChartKind::WirelessQr,
        ] {
            let dl = ctrl.build_chart(kind, 400.0, 220.0);
            assert!(!dl.ops.is_empty(), "empty draw list for {kind:?}");
        }
        let _ = std::fs::remove_dir_all(&tmp);
    }
}
