//! macOS Apple HIG / AppKit shell:
//! - NSVisualEffectView (`MacOsBackdrop::Sidebar / BehindWindow`) translucent Source List
//! - Grouped Source List (`Calibration` / `Tools` / `Connected Instruments`)
//! - 50px Unified Toolbar + collapsible right 264px Inspector pane
//! - Standalone tabbed Preferences window (`⌘,`) instead of sidebar settings row

use crate::icons::{IconId, brand_logo, platform_icon};
use crate::shells::{RuntimeHandles, neutral_mode_label, route_title};
use crate::tokens::PlatformTokens;
use crate::views::render_active_view;
use crate::widgets::{action_button, icon_action_button};
use achroma_core::{Action, AppState, Localizer, Route};
use nsh_base::title_bar;
use nsh_core::prelude::*;

pub fn render_macos_shell(
    state: Signal<AppState>,
    handles: RuntimeHandles,
    s: &AppState,
    loc: &Localizer,
    t: PlatformTokens,
) -> impl IntoElement {
    let mut sidebar = view()
        .w(px(t.sidebar_width))
        .h_full()
        .flex_col()
        .bg(t.sidebar_bg)
        .border_r_1()
        .border_color(t.border);

    if t.use_macos_vibrancy {
        let mut bd = MacOsBackdrop::default();
        bd.material = MacOsBackdropMaterial::Sidebar;
        bd.blending = MacOsBackdropBlending::BehindWindow;
        bd.state = MacOsBackdropState::FollowsWindowActiveState;
        sidebar = sidebar.macos_backdrop(Some(bd));
    }

    // Reserve traffic-light safe bar at top of sidebar
    let sidebar_top = title_bar().h(px(t.title_bar_height)).child(
        view()
            .flex_1()
            .flex_row()
            .items_center()
            .justify_end()
            .px_3()
            .child(brand_logo(18.0)),
    );

    let instrument_entry_label = match &s.connected_instrument {
        Some((m, _)) => format!("● {m}"),
        None => loc.text("nav-instruments"),
    };

    let source_list = view()
        .flex_1()
        .flex_col()
        .gap_3()
        .px_3()
        .py_2()
        .child(source_group_label(loc.text("group-calibration"), t))
        .child(
            view()
                .flex_col()
                .gap_1()
                .child(macos_source_item(
                    IconId::Display,
                    loc.text("nav-display"),
                    s.route == Route::Display,
                    t,
                    move || state.update(|st| st.reduce(Action::Navigate(Route::Display))),
                ))
                .child(macos_source_item(
                    IconId::Printer,
                    loc.text("nav-printer"),
                    s.route == Route::Printer,
                    t,
                    move || state.update(|st| st.reduce(Action::Navigate(Route::Printer))),
                ))
                .child(macos_source_item(
                    IconId::Scanner,
                    loc.text("nav-scanner"),
                    s.route == Route::Scanner,
                    t,
                    move || state.update(|st| st.reduce(Action::Navigate(Route::Scanner))),
                )),
        )
        .child(source_group_label(loc.text("group-tools"), t))
        .child(
            view()
                .flex_col()
                .gap_1()
                .child(macos_source_item(
                    IconId::Spot,
                    loc.text("nav-spot"),
                    s.route == Route::Spot,
                    t,
                    move || state.update(|st| st.reduce(Action::Navigate(Route::Spot))),
                ))
                .child(macos_source_item(
                    IconId::Profiles,
                    loc.text("nav-profiles"),
                    s.route == Route::Profiles,
                    t,
                    move || state.update(|st| st.reduce(Action::Navigate(Route::Profiles))),
                )),
        )
        .child(source_group_label(loc.text("group-connected"), t))
        .child(macos_source_item(
            IconId::Instruments,
            instrument_entry_label,
            s.route == Route::Instruments,
            t,
            move || state.update(|st| st.reduce(Action::Navigate(Route::Instruments))),
        ));

    sidebar = sidebar.child(sidebar_top).child(source_list);

    // Unified Toolbar over detail column
    let unified_toolbar = title_bar()
        .h(px(t.title_bar_height))
        .bg(t.card_bg)
        .border_b_1()
        .border_color(t.border)
        .child(
            view()
                .flex_1()
                .flex_row()
                .items_center()
                .justify_between()
                .px_4()
                .child(
                    text(route_title(s.route, loc))
                        .text_size(px(14.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(t.text_primary),
                )
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap_2()
                        .child(action_button(
                            neutral_mode_label(s, loc),
                            s.neutral_gray_locked,
                            t,
                            move || state.update(|st| st.reduce(Action::ToggleNeutralGrayLock)),
                        ))
                        .child(action_button(
                            loc.text("locale-switch"),
                            false,
                            t,
                            move || {
                                state.update(|st| st.reduce(Action::ToggleLocale));
                            },
                        ))
                        .child(icon_action_button(
                            IconId::Settings,
                            loc.text("nav-settings"),
                            false,
                            t,
                            move || {
                                state.update(|st| st.reduce(Action::SetSettingsWindowOpen(true)));
                            },
                        ))
                        .child(icon_action_button(
                            IconId::Inspector,
                            loc.text("shell-inspector-toggle"),
                            s.macos_inspector_open,
                            t,
                            move || state.update(|st| st.reduce(Action::ToggleMacOsInspector)),
                        )),
                ),
        );

    let inspector_pane = s
        .macos_inspector_open
        .then(|| render_macos_inspector(s, loc, t));

    let detail_pane = view()
        .flex_1()
        .flex_col()
        .bg(t.window_bg)
        .child(unified_toolbar)
        .child(
            view()
                .flex_1()
                .flex_row()
                .child(render_active_view(state, handles, t))
                .children(inspector_pane),
        );

    view()
        .flex_1()
        .flex_row()
        .bg(t.window_bg)
        .child(sidebar)
        .child(detail_pane)
}

fn source_group_label(label: String, t: PlatformTokens) -> impl IntoElement {
    text(label)
        .text_size(px(11.0))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(t.text_secondary)
}

fn macos_source_item(
    icon: IconId,
    label: String,
    active: bool,
    t: PlatformTokens,
    on_press: impl Fn() + 'static,
) -> View {
    let bg = if active { t.accent } else { rgba(0x0000_0000) };
    let fg = if active { t.accent_fg } else { t.text_primary };
    let icon_hex = if active {
        t.accent_fg_hex
    } else {
        t.text_secondary_hex
    };
    view()
        .flex_row()
        .items_center()
        .gap_2()
        .px_2()
        .py(px(6.0))
        .rounded(px(6.0))
        .bg(bg)
        .active(|s| s.opacity(0.75))
        .on_press(on_press)
        .child(platform_icon(icon, t.platform, icon_hex, 15.0))
        .child(text(label).text_size(px(13.0)).text_color(fg))
}

fn render_macos_inspector(s: &AppState, loc: &Localizer, t: PlatformTokens) -> View {
    let mut rows = Vec::<(String, String)>::new();
    match s.route {
        Route::Display => {
            rows.push(("Display".into(), s.primary_display_name()));
            rows.push((
                "Gamut sRGB / P3".into(),
                format!(
                    "{:.1}% / {:.1}%",
                    s.gamut_metrics.srgb_coverage_pct, s.gamut_metrics.p3_coverage_pct
                ),
            ));
            rows.push((
                "ΔE2000 Mean / Max".into(),
                format!(
                    "{:.2} / {:.2}",
                    s.verification.mean_de, s.verification.max_de
                ),
            ));
            rows.push((
                "History Runs".into(),
                s.history_ledger.entries.len().to_string(),
            ));
        }
        Route::Printer => {
            rows.push(("Project".into(), s.printer.project_name.clone()));
            rows.push((
                "Progress".into(),
                format!(
                    "{} / {} rows",
                    s.printer.completed_rows, s.printer.layout.rows_per_page
                ),
            ));
            rows.push(("Active Row".into(), s.printer.active_row_label()));
        }
        Route::Scanner => {
            let w = s.scanner.image.width as f32;
            let h = s.scanner.image.height as f32;
            for (label, (u, v)) in ["TL", "TR", "BR", "BL"]
                .into_iter()
                .zip(s.scanner.corners_norm)
            {
                rows.push((
                    format!("Corner {label}"),
                    format!("{:.0}, {:.0} px", u * w, v * h),
                ));
            }
            rows.push(("Zoom".into(), format!("{:.0}%", s.scanner.zoom * 100.0)));
        }
        Route::Profiles => {
            let p = &s.profile_inspector.selected;
            rows.push((
                "Selected".into(),
                s.profile_inspector.selected_label.clone(),
            ));
            rows.push(("Class".into(), p.profile_class.clone()));
            rows.push((
                "VCGT / MHC2".into(),
                format!("{} / {}", p.has_vcgt, p.has_mhc2),
            ));
            rows.push((
                "Tags".into(),
                p.tag_signatures
                    .iter()
                    .take(10)
                    .cloned()
                    .collect::<Vec<_>>()
                    .join(" "),
            ));
        }
        _ => {
            rows.push((
                "Wireless Patch".into(),
                if s.wireless.running {
                    s.wireless.lan_url.clone()
                } else {
                    "Off".into()
                },
            ));
            rows.push(("Platform".into(), format!("{:?}", s.capabilities.platform)));
        }
    }

    let mut panel = view()
        .w(px(260.0))
        .h_full()
        .flex_col()
        .gap_3()
        .p_4()
        .bg(t.sidebar_bg)
        .border_l_1()
        .border_color(t.border)
        .child(
            text(loc.text("shell-inspector-toggle"))
                .text_size(px(12.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(t.text_secondary),
        );

    for (k, v) in rows {
        panel = panel.child(
            view()
                .flex_col()
                .gap_1()
                .pb_2()
                .border_b_1()
                .border_color(t.border)
                .child(text(k).text_size(px(11.0)).text_color(t.text_secondary))
                .child(
                    text(v)
                        .text_size(px(12.0))
                        .tabular_nums()
                        .text_color(t.text_primary),
                ),
        );
    }

    panel
}
