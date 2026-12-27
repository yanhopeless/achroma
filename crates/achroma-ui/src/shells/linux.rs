//! Linux GNOME HIG / Libadwaita shell:
//! - 46px CSD split HeaderBar
//! - Left pane primary menu (`≡` Popover) housing Preferences modal, Shortcuts, Rescan
//! - Centered HeaderBar title + pill Suggested Action buttons
//! - Modal AdwPreferencesDialog overlay (Preferences kept out of primary sidebar)

use crate::icons::{IconId, brand_logo, platform_icon};
use crate::shells::{RuntimeHandles, neutral_mode_label, route_title};
use crate::tokens::PlatformTokens;
use crate::views::{render_active_view, render_settings_view};
use crate::widgets::action_button;
use achroma_core::{Action, AppState, Localizer, Route};
use nsh_base::{popover, title_bar};
use nsh_core::prelude::*;

pub fn render_linux_shell(
    state: Signal<AppState>,
    handles: RuntimeHandles,
    s: &AppState,
    loc: &Localizer,
    t: PlatformTokens,
) -> impl IntoElement {
    // Primary menu button (`≡`) with native `nsh_base::popover`
    let menu_trigger = view()
        .p_2()
        .rounded(px(8.0))
        .bg(t.control_bg)
        .border_1()
        .border_color(t.border)
        .label("Menu")
        .active(|st| st.opacity(0.75))
        .child(platform_icon(
            IconId::Menu,
            t.platform,
            t.text_primary_hex,
            15.0,
        ));

    let prefs_label = loc.text("settings-title");
    let rescan_label = loc.text("action-rescan");
    let shortcuts_hint = loc.text("shell-shortcuts-hint");
    let menu_popover = popover().trigger(menu_trigger).child(
        view()
            .w(px(240.0))
            .flex_col()
            .gap_2()
            .p_3()
            .rounded(px(12.0))
            .bg(t.card_bg)
            .border_1()
            .border_color(t.border)
            .child(action_button(prefs_label, false, t, move || {
                state.update(|st| st.reduce(Action::SetLinuxPrefsModalOpen(true)));
            }))
            .child(action_button(rescan_label, false, t, move || {
                state.update(|st| st.reduce(Action::RescanEnvironment));
            }))
            .child(
                text(shortcuts_hint)
                    .text_size(px(11.0))
                    .text_color(t.text_secondary),
            ),
    );

    let sidebar_header = title_bar()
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
                                .text_size(px(14.0))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(t.text_primary),
                        ),
                )
                .child(menu_popover),
        );

    let sidebar = view()
        .w(px(t.sidebar_width))
        .h_full()
        .flex_col()
        .bg(t.sidebar_bg)
        .border_r_1()
        .border_color(t.border)
        .child(sidebar_header)
        .child(
            view()
                .flex_1()
                .flex_col()
                .gap_1()
                .p_2()
                .child(adw_nav_row(
                    IconId::Display,
                    loc.text("nav-display"),
                    s.route == Route::Display,
                    t,
                    move || state.update(|st| st.reduce(Action::Navigate(Route::Display))),
                ))
                .child(adw_nav_row(
                    IconId::Printer,
                    loc.text("nav-printer"),
                    s.route == Route::Printer,
                    t,
                    move || state.update(|st| st.reduce(Action::Navigate(Route::Printer))),
                ))
                .child(adw_nav_row(
                    IconId::Scanner,
                    loc.text("nav-scanner"),
                    s.route == Route::Scanner,
                    t,
                    move || state.update(|st| st.reduce(Action::Navigate(Route::Scanner))),
                ))
                .child(view().h(px(1.0)).my_2().bg(t.border))
                .child(adw_nav_row(
                    IconId::Spot,
                    loc.text("nav-spot"),
                    s.route == Route::Spot,
                    t,
                    move || state.update(|st| st.reduce(Action::Navigate(Route::Spot))),
                ))
                .child(adw_nav_row(
                    IconId::Profiles,
                    loc.text("nav-profiles"),
                    s.route == Route::Profiles,
                    t,
                    move || state.update(|st| st.reduce(Action::Navigate(Route::Profiles))),
                ))
                .child(adw_nav_row(
                    IconId::Instruments,
                    loc.text("nav-instruments"),
                    s.route == Route::Instruments,
                    t,
                    move || state.update(|st| st.reduce(Action::Navigate(Route::Instruments))),
                )),
        );

    let content_header = title_bar()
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
                        .child(action_button(
                            loc.text("nav-settings"),
                            false,
                            t,
                            move || {
                                state.update(|st| st.reduce(Action::SetLinuxPrefsModalOpen(true)));
                            },
                        )),
                ),
        );

    let main_pane = view()
        .flex_1()
        .flex_col()
        .bg(t.window_bg)
        .child(content_header)
        .child(render_active_view(state, handles, t));

    // Centered AdwPreferencesDialog-style modal overlay
    let prefs_modal = s.linux_prefs_modal_open.then(|| {
        view()
            .absolute()
            .top(px(0.0))
            .left(px(0.0))
            .w_full()
            .h_full()
            .z_index(40)
            .bg(rgba(0x0000_0088))
            .items_center()
            .justify_center()
            .p_5()
            .child(
                view()
                    .w(px(580.0))
                    .max_h(percentage(85.0))
                    .flex_col()
                    .rounded(px(14.0))
                    .bg(t.window_bg)
                    .border_1()
                    .border_color(t.border)
                    .overflow_hidden()
                    .child(
                        view()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .px_4()
                            .py_3()
                            .bg(t.card_bg)
                            .border_b_1()
                            .border_color(t.border)
                            .child(
                                text(loc.text("settings-title"))
                                    .text_size(px(15.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(t.text_primary),
                            )
                            .child(action_button(
                                loc.text("action-close"),
                                false,
                                t,
                                move || {
                                    state.update(|st| {
                                        st.reduce(Action::SetLinuxPrefsModalOpen(false))
                                    });
                                },
                            )),
                    )
                    .child(
                        scroll()
                            .flex_1()
                            .child(view().p_4().child(render_settings_view(state, s, loc, t))),
                    ),
            )
    });

    view()
        .relative()
        .flex_1()
        .flex_row()
        .bg(t.window_bg)
        .child(sidebar)
        .child(main_pane)
        .children(prefs_modal)
}

fn adw_nav_row(
    icon: IconId,
    label: String,
    active: bool,
    t: PlatformTokens,
    on_press: impl Fn() + 'static,
) -> View {
    let bg = if active {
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
        .flex_row()
        .items_center()
        .gap_3()
        .px_3()
        .py(px(10.0))
        .rounded(px(8.0))
        .bg(bg)
        .active(|s| s.opacity(0.75))
        .on_press(on_press)
        .child(platform_icon(icon, t.platform, icon_hex, 16.0))
        .child(
            text(label)
                .text_size(px(13.0))
                .font_weight(if active {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::NORMAL
                })
                .text_color(t.text_primary),
        )
}
