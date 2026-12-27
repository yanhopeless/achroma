//! Android Material Design 3 adaptive shell:
//! - Compact (< 600dp): Small Top App Bar + 4-item Bottom Navigation Bar with pill indicator (>= 48dp targets)
//! - Expanded (>= 600dp Tablet / Foldable): Left 84dp Navigation Rail + wider content workbench

use crate::icons::{IconId, brand_logo, platform_icon};
use crate::shells::{RuntimeHandles, neutral_mode_label};
use crate::tokens::PlatformTokens;
use crate::views::render_active_view;
use crate::widgets::action_button;
use achroma_core::{Action, AppState, Localizer, Route};
use nsh_core::prelude::*;

pub fn render_android_shell(
    state: Signal<AppState>,
    handles: RuntimeHandles,
    s: &AppState,
    loc: &Localizer,
    t: PlatformTokens,
    tablet_rail: bool,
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
            view()
                .flex_row()
                .items_center()
                .gap_2()
                .child(brand_logo(22.0))
                .child(
                    text(loc.text("app-name"))
                        .text_size(px(16.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(t.text_primary),
                ),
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
                .child(
                    view()
                        .min_w(px(44.0))
                        .min_h(px(44.0))
                        .items_center()
                        .justify_center()
                        .rounded(px(22.0))
                        .label(loc.text("nav-settings"))
                        .bg(if s.route == Route::Settings {
                            t.accent_soft
                        } else {
                            rgba(0x0000_0000)
                        })
                        .on_press(move || {
                            state.update(|st| st.reduce(Action::Navigate(Route::Settings)))
                        })
                        .child(platform_icon(
                            IconId::Settings,
                            t.platform,
                            t.text_primary_hex,
                            18.0,
                        )),
                ),
        );

    if tablet_rail {
        let rail = view()
            .w(px(t.sidebar_width))
            .h_full()
            .flex_col()
            .items_center()
            .justify_between()
            .py_3()
            .bg(t.sidebar_bg)
            .border_r_1()
            .border_color(t.border)
            .child(
                view()
                    .flex_col()
                    .items_center()
                    .gap_2()
                    .child(m3_nav_destination(
                        IconId::Spot,
                        loc.text("nav-spot"),
                        s.route == Route::Spot,
                        t,
                        move || {
                            haptic(Haptic::Selection);
                            state.update(|st| st.reduce(Action::Navigate(Route::Spot)));
                        },
                    ))
                    .child(m3_nav_destination(
                        IconId::Printer,
                        loc.text("nav-printer"),
                        s.route == Route::Printer,
                        t,
                        move || {
                            haptic(Haptic::Selection);
                            state.update(|st| st.reduce(Action::Navigate(Route::Printer)));
                        },
                    ))
                    .child(m3_nav_destination(
                        IconId::Scanner,
                        loc.text("nav-scanner"),
                        s.route == Route::Scanner,
                        t,
                        move || {
                            haptic(Haptic::Selection);
                            state.update(|st| st.reduce(Action::Navigate(Route::Scanner)));
                        },
                    ))
                    .child(m3_nav_destination(
                        IconId::Display,
                        loc.text("nav-display"),
                        s.route == Route::Display,
                        t,
                        move || {
                            haptic(Haptic::Selection);
                            state.update(|st| st.reduce(Action::Navigate(Route::Display)));
                        },
                    ))
                    .child(m3_nav_destination(
                        IconId::Profiles,
                        loc.text("nav-profiles"),
                        s.route == Route::Profiles,
                        t,
                        move || {
                            haptic(Haptic::Selection);
                            state.update(|st| st.reduce(Action::Navigate(Route::Profiles)));
                        },
                    )),
            )
            .child(m3_nav_destination(
                IconId::Instruments,
                loc.text("nav-instruments"),
                s.route == Route::Instruments,
                t,
                move || {
                    haptic(Haptic::Selection);
                    state.update(|st| st.reduce(Action::Navigate(Route::Instruments)));
                },
            ));

        view()
            .flex_1()
            .flex_col()
            .p_safe_area()
            .bg(t.window_bg)
            .child(top_bar)
            .child(
                view()
                    .flex_1()
                    .flex_row()
                    .child(rail)
                    .child(render_active_view(state, handles, t)),
            )
    } else {
        let bottom_bar = view()
            .flex_row()
            .justify_around()
            .items_center()
            .py_2()
            .bg(t.sidebar_bg)
            .border_t_1()
            .border_color(t.border)
            .child(m3_nav_destination(
                IconId::Spot,
                loc.text("nav-spot"),
                s.route == Route::Spot,
                t,
                move || {
                    haptic(Haptic::Selection);
                    state.update(|st| st.reduce(Action::Navigate(Route::Spot)));
                },
            ))
            .child(m3_nav_destination(
                IconId::Printer,
                loc.text("nav-printer"),
                s.route == Route::Printer,
                t,
                move || {
                    haptic(Haptic::Selection);
                    state.update(|st| st.reduce(Action::Navigate(Route::Printer)));
                },
            ))
            .child(m3_nav_destination(
                IconId::Scanner,
                loc.text("nav-scanner"),
                s.route == Route::Scanner,
                t,
                move || {
                    haptic(Haptic::Selection);
                    state.update(|st| st.reduce(Action::Navigate(Route::Scanner)));
                },
            ))
            .child(m3_nav_destination(
                IconId::Display,
                loc.text("nav-display"),
                s.route == Route::Display,
                t,
                move || {
                    haptic(Haptic::Selection);
                    state.update(|st| st.reduce(Action::Navigate(Route::Display)));
                },
            ));

        view()
            .flex_1()
            .flex_col()
            .p_safe_area()
            .bg(t.window_bg)
            .child(top_bar)
            .child(render_active_view(state, handles, t))
            .child(bottom_bar)
    }
}

/// Material 3 navigation destination with active tonal pill indicator and >= 48dp touch hitbox.
fn m3_nav_destination(
    icon: IconId,
    label: String,
    active: bool,
    t: PlatformTokens,
    on_press: impl Fn() + 'static,
) -> View {
    let pill_bg = if active {
        t.accent_soft
    } else {
        rgba(0x0000_0000)
    };
    let icon_hex = if active {
        t.text_primary_hex
    } else {
        t.text_secondary_hex
    };
    view()
        .min_w(px(64.0))
        .min_h(px(48.0))
        .flex_col()
        .items_center()
        .justify_center()
        .gap_1()
        .active(|s| s.opacity(0.75))
        .on_press(on_press)
        .child(
            view()
                .px_4()
                .py_1()
                .rounded(px(16.0))
                .bg(pill_bg)
                .child(platform_icon(icon, t.platform, icon_hex, 18.0)),
        )
        .child(
            text(label)
                .text_size(px(11.0))
                .font_weight(if active {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::NORMAL
                })
                .text_color(if active {
                    t.text_primary
                } else {
                    t.text_secondary
                }),
        )
}
