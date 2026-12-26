//! Four platform-native navigation shells wrapping the single shared view layer (`views.rs`).

use crate::tokens::{PlatformKind, PlatformTokens};
use crate::views::{action_button, render_active_view};
use achroma_core::{Action, AppState, Localizer, Route};
use nsh_base::title_bar;
use nsh_core::prelude::*;

pub fn render_platform_shell(state: Signal<AppState>, tokens: PlatformTokens) -> impl IntoElement {
    let s = state.get();
    let loc = Localizer::new(s.locale);

    match tokens.platform {
        PlatformKind::AndroidMaterial3 => {
            render_android_shell(state, &s, &loc, tokens).into_element()
        }
        PlatformKind::MacOsHig => {
            render_desktop_split_shell(state, &s, &loc, tokens, true).into_element()
        }
        PlatformKind::WindowsFluent2 | PlatformKind::LinuxLibadwaita => {
            render_desktop_split_shell(state, &s, &loc, tokens, false).into_element()
        }
    }
}

fn render_desktop_split_shell(
    state: Signal<AppState>,
    s: &AppState,
    loc: &Localizer,
    t: PlatformTokens,
    macos_style: bool,
) -> impl IntoElement {
    let mut nav = view()
        .w(px(t.sidebar_width))
        .h_full()
        .flex_col()
        .justify_between()
        .bg(t.sidebar_bg)
        .border_r_1()
        .border_color(t.border)
        .p_3();

    let primary_items = view()
        .flex_col()
        .gap_1()
        .child(nav_item(
            loc.text("nav-display"),
            s.route == Route::Display,
            t,
            move || {
                state.update(|st| st.reduce(Action::Navigate(Route::Display)));
            },
        ))
        .child(nav_item(
            loc.text("nav-printer"),
            s.route == Route::Printer,
            t,
            move || {
                state.update(|st| st.reduce(Action::Navigate(Route::Printer)));
            },
        ))
        .child(nav_item(
            loc.text("nav-scanner"),
            s.route == Route::Scanner,
            t,
            move || {
                state.update(|st| st.reduce(Action::Navigate(Route::Scanner)));
            },
        ))
        .child(nav_item(
            loc.text("nav-spot"),
            s.route == Route::Spot,
            t,
            move || {
                state.update(|st| st.reduce(Action::Navigate(Route::Spot)));
            },
        ))
        .child(nav_item(
            loc.text("nav-profiles"),
            s.route == Route::Profiles,
            t,
            move || {
                state.update(|st| st.reduce(Action::Navigate(Route::Profiles)));
            },
        ));

    let footer_items = view()
        .flex_col()
        .gap_1()
        .child(nav_item(
            loc.text("nav-instruments"),
            s.route == Route::Instruments,
            t,
            move || state.update(|st| st.reduce(Action::Navigate(Route::Instruments))),
        ))
        .child(nav_item(
            loc.text("nav-settings"),
            s.route == Route::Settings,
            t,
            move || {
                if macos_style {
                    state.update(|st| st.reduce(Action::SetSettingsWindowOpen(true)));
                } else {
                    state.update(|st| st.reduce(Action::Navigate(Route::Settings)));
                }
            },
        ));

    nav = nav.child(primary_items).child(footer_items);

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
                    text(loc.text("app-name"))
                        .text_size(px(14.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(t.text_primary),
                )
                .child(
                    view()
                        .flex_row()
                        .gap_2()
                        .child(action_button(
                            if s.neutral_gray_mode {
                                loc.text("mode-neutral-gray")
                            } else {
                                loc.text("mode-system-theme")
                            },
                            false,
                            t,
                            move || state.update(|st| st.reduce(Action::ToggleNeutralGray)),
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

    view()
        .flex_1()
        .flex_col()
        .bg(t.window_bg)
        .child(top_bar)
        .child(
            view()
                .flex_1()
                .flex_row()
                .child(nav)
                .child(render_active_view(state, t)),
        )
}

fn render_android_shell(
    state: Signal<AppState>,
    s: &AppState,
    loc: &Localizer,
    t: PlatformTokens,
) -> impl IntoElement {
    let top_bar = view()
        .h(px(t.title_bar_height))
        .px_4()
        .flex_row()
        .items_center()
        .justify_between()
        .bg(t.sidebar_bg)
        .border_b_1()
        .border_color(t.border)
        .child(
            text(loc.text("app-name"))
                .text_size(px(16.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(t.text_primary),
        )
        .child(action_button(
            loc.text("locale-switch"),
            false,
            t,
            move || {
                state.update(|st| st.reduce(Action::ToggleLocale));
            },
        ));

    let bottom_nav = view()
        .flex_row()
        .justify_around()
        .items_center()
        .py_2()
        .bg(t.sidebar_bg)
        .border_t_1()
        .border_color(t.border)
        .child(nav_item(
            loc.text("nav-spot"),
            s.route == Route::Spot,
            t,
            move || {
                state.update(|st| st.reduce(Action::Navigate(Route::Spot)));
            },
        ))
        .child(nav_item(
            loc.text("nav-printer"),
            s.route == Route::Printer,
            t,
            move || {
                state.update(|st| st.reduce(Action::Navigate(Route::Printer)));
            },
        ))
        .child(nav_item(
            loc.text("nav-scanner"),
            s.route == Route::Scanner,
            t,
            move || {
                state.update(|st| st.reduce(Action::Navigate(Route::Scanner)));
            },
        ))
        .child(nav_item(
            loc.text("nav-display"),
            s.route == Route::Display,
            t,
            move || {
                state.update(|st| st.reduce(Action::Navigate(Route::Display)));
            },
        ));

    view()
        .flex_1()
        .flex_col()
        .p_safe_area()
        .bg(t.window_bg)
        .child(top_bar)
        .child(render_active_view(state, t))
        .child(bottom_nav)
}

fn nav_item(label: String, active: bool, t: PlatformTokens, on_press: impl Fn() + 'static) -> View {
    let bg = if active { t.accent } else { rgba(0x0000_0000) };
    let fg = if active { t.accent_fg } else { t.text_primary };
    view()
        .px_3()
        .py_2()
        .rounded(px(t.control_radius))
        .bg(bg)
        .active(|s| s.opacity(0.7))
        .on_press(on_press)
        .child(text(label).text_size(px(13.0)).text_color(fg))
}
