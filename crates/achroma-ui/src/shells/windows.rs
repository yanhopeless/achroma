//! Windows Fluent Design System 2 (WinUI 3) shell:
//! - WindowsBackdrop (when not in neutral-gray mode)
//! - Collapsible NavigationView with left 3px Fluent accent indicator bar
//! - Top workflow BreadcrumbBar and instrument status pill

use crate::icons::{IconId, brand_logo, platform_icon};
use crate::shells::{RuntimeHandles, neutral_mode_label};
use crate::tokens::PlatformTokens;
use crate::views::render_active_view;
use crate::widgets::action_button;
use achroma_core::{Action, AppState, Localizer, Route};
use nsh_base::title_bar;
use nsh_core::WindowsBackdrop;
use nsh_core::prelude::*;

pub fn render_windows_shell(
    state: Signal<AppState>,
    handles: RuntimeHandles,
    s: &AppState,
    loc: &Localizer,
    t: PlatformTokens,
) -> impl IntoElement {
    let collapsed = s.sidebar_collapsed;
    let nav_w = if collapsed { 56.0 } else { t.sidebar_width };

    let instrument_pill = match &s.connected_instrument {
        Some((model, _)) => format!("● {model}"),
        None => "○ USB —".to_owned(),
    };

    let top_bar = title_bar()
        .h(px(t.title_bar_height))
        .bg(t.sidebar_bg)
        .border_b_1()
        .border_color(t.border)
        .child(
            view()
                .flex_1()
                .flex_row()
                .items_center()
                .justify_between()
                .px_3()
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap_2()
                        .child(brand_logo(18.0))
                        .child(
                            text(loc.text("app-name"))
                                .text_size(px(13.0))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(t.text_primary),
                        ),
                )
                .child(
                    view()
                        .flex_row()
                        .items_center()
                        .gap_2()
                        .child(
                            view()
                                .px_2()
                                .py_1()
                                .rounded(px(4.0))
                                .bg(t.control_bg)
                                .border_1()
                                .border_color(t.border)
                                .child(
                                    text(instrument_pill)
                                        .text_size(px(11.0))
                                        .tabular_nums()
                                        .text_color(t.text_secondary),
                                ),
                        )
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
                        )),
                ),
        );

    let mut sidebar = view()
        .w(px(nav_w))
        .h_full()
        .flex_col()
        .justify_between()
        .bg(t.sidebar_bg)
        .border_r_1()
        .border_color(t.border)
        .p_2();

    if t.use_windows_backdrop {
        sidebar = sidebar.windows_backdrop(Some(WindowsBackdrop::default()));
    }

    let primary_nav = view()
        .flex_col()
        .gap_1()
        .child(
            view()
                .flex_row()
                .items_center()
                .gap_2()
                .px_2()
                .py_2()
                .rounded(px(4.0))
                .active(|st| st.opacity(0.7))
                .on_press(move || state.update(|st| st.reduce(Action::ToggleSidebarCollapsed)))
                .child(platform_icon(
                    IconId::Collapse,
                    t.platform,
                    t.text_secondary_hex,
                    16.0,
                ))
                .children((!collapsed).then(|| {
                    text(loc.text("shell-collapse-nav"))
                        .text_size(px(12.0))
                        .text_color(t.text_secondary)
                })),
        )
        .child(fluent_nav_item(
            IconId::Display,
            loc.text("nav-display"),
            s.route == Route::Display,
            collapsed,
            t,
            move || state.update(|st| st.reduce(Action::Navigate(Route::Display))),
        ))
        .child(fluent_nav_item(
            IconId::Printer,
            loc.text("nav-printer"),
            s.route == Route::Printer,
            collapsed,
            t,
            move || state.update(|st| st.reduce(Action::Navigate(Route::Printer))),
        ))
        .child(fluent_nav_item(
            IconId::Scanner,
            loc.text("nav-scanner"),
            s.route == Route::Scanner,
            collapsed,
            t,
            move || state.update(|st| st.reduce(Action::Navigate(Route::Scanner))),
        ))
        .child(fluent_nav_item(
            IconId::Spot,
            loc.text("nav-spot"),
            s.route == Route::Spot,
            collapsed,
            t,
            move || state.update(|st| st.reduce(Action::Navigate(Route::Spot))),
        ))
        .child(fluent_nav_item(
            IconId::Profiles,
            loc.text("nav-profiles"),
            s.route == Route::Profiles,
            collapsed,
            t,
            move || state.update(|st| st.reduce(Action::Navigate(Route::Profiles))),
        ));

    let footer_nav = view()
        .flex_col()
        .gap_1()
        .pt_2()
        .border_t_1()
        .border_color(t.border)
        .child(fluent_nav_item(
            IconId::Instruments,
            loc.text("nav-instruments"),
            s.route == Route::Instruments,
            collapsed,
            t,
            move || state.update(|st| st.reduce(Action::Navigate(Route::Instruments))),
        ))
        .child(fluent_nav_item(
            IconId::Settings,
            loc.text("nav-settings"),
            s.route == Route::Settings,
            collapsed,
            t,
            move || state.update(|st| st.reduce(Action::Navigate(Route::Settings))),
        ));

    sidebar = sidebar.child(primary_nav).child(footer_nav);

    // Fluent BreadcrumbBar for multi-step calibration workflows
    let breadcrumb_text = match s.route {
        Route::Display => Some(loc.text("display-breadcrumb")),
        Route::Printer => Some(loc.text("printer-breadcrumb")),
        Route::Scanner => Some(loc.text("scanner-breadcrumb")),
        _ => None,
    };

    let content_col = view()
        .flex_1()
        .flex_col()
        .bg(t.window_bg)
        .children(breadcrumb_text.map(|crumb| {
            view()
                .px_5()
                .py_2()
                .border_b_1()
                .border_color(t.border)
                .bg(t.card_bg)
                .child(text(crumb).text_size(px(12.0)).text_color(t.text_secondary))
        }))
        .child(render_active_view(state, handles, t));

    view()
        .flex_1()
        .flex_col()
        .bg(t.window_bg)
        .child(top_bar)
        .child(view().flex_1().flex_row().child(sidebar).child(content_col))
}

fn fluent_nav_item(
    icon: IconId,
    label: String,
    active: bool,
    collapsed: bool,
    t: PlatformTokens,
    on_press: impl Fn() + 'static,
) -> View {
    let bg = if active {
        t.accent_soft
    } else {
        rgba(0x0000_0000)
    };
    let fg = if active {
        t.text_primary
    } else {
        t.text_secondary
    };
    let icon_hex = if active {
        t.text_primary_hex
    } else {
        t.text_secondary_hex
    };

    view()
        .flex_row()
        .items_center()
        .gap_2()
        .px_2()
        .py_2()
        .rounded(px(4.0))
        .bg(bg)
        .active(|s| s.opacity(0.75))
        .on_press(on_press)
        .child(
            // Signature Fluent 2 left active indicator pill (3px × 16px)
            view()
                .w(px(3.0))
                .h(px(16.0))
                .rounded(px(2.0))
                .bg(if active { t.accent } else { rgba(0x0000_0000) }),
        )
        .child(platform_icon(icon, t.platform, icon_hex, 16.0))
        .children((!collapsed).then(|| {
            text(label)
                .text_size(px(13.0))
                .font_weight(if active {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::NORMAL
                })
                .text_color(fg)
        }))
}
