//! Multi-window root (`main`, floating/secondary-display `tuning-hud`, macOS `settings`),
//! desktop native `ApplicationMenu` (`mod+,`), and `Tray` VCGT guard integration.

use crate::shells::render_platform_shell;
use crate::tokens::{PlatformKind, PlatformTokens};
use crate::views::{action_button, render_settings_view};
use achroma_core::{Action, AppState, Localizer, Route};
use fluent_bundle::FluentValue;
use nsh_core::desktop::{TitleBarOptions, TitleBarStyle, WindowAttributes};
use nsh_core::element::desktop::{
    MenuItem, set_application_menu, set_tray, tray, window as app_window,
};
use nsh_core::prelude::*;

pub fn render_achroma_root() -> impl IntoElement {
    let state = signal(AppState::default());

    // Register native desktop Application Menu & optional System Tray VCGT Guard.
    effect(move || {
        let s = state.get();
        let loc = Localizer::new(s.locale);
        let macos_settings = PlatformKind::from_nsh_os(os()) == PlatformKind::MacOsHig;

        set_application_menu(Some(vec![
            MenuItem::submenu(
                "Achroma",
                [
                    MenuItem::new(loc.text("settings-title"))
                        .shortcut("mod+,")
                        .on_select(move || {
                            if macos_settings {
                                state.update(|st| st.reduce(Action::SetSettingsWindowOpen(true)));
                            } else {
                                state.update(|st| st.reduce(Action::Navigate(Route::Settings)));
                            }
                        }),
                    MenuItem::separator(),
                    MenuItem::new(loc.text("mode-neutral-gray"))
                        .shortcut("mod+shift+g")
                        .on_select(move || {
                            state.update(|st| st.reduce(Action::ToggleNeutralGray));
                        }),
                ],
            ),
            MenuItem::submenu(
                loc.text("nav-display"),
                [
                    MenuItem::new(loc.text("display-action-hud"))
                        .shortcut("mod+h")
                        .on_select(move || {
                            state.update(|st| st.reduce(Action::SetTuningHudOpen(true)));
                        }),
                    MenuItem::new(loc.text("display-action-terminal"))
                        .shortcut("mod+`")
                        .on_select(move || {
                            state.update(|st| st.reduce(Action::ToggleTerminalDrawer));
                        }),
                ],
            ),
            MenuItem::submenu(
                loc.text("nav-instruments"),
                [MenuItem::new(loc.text("action-rescan"))
                    .shortcut("mod+r")
                    .on_select(move || {
                        state.update(|st| st.reduce(Action::RescanEnvironment));
                    })],
            ),
        ]));

        let vcgt_label = if s.vcgt_tray_guard_active {
            loc.text("tray-vcgt-active")
        } else {
            loc.text("tray-vcgt-paused")
        };

        set_tray(Some(tray().tooltip("Achroma").menu([
            MenuItem::new(vcgt_label).on_select(move || {
                state.update(|st| st.reduce(Action::ToggleVcgtGuard));
            }),
            MenuItem::separator(),
            MenuItem::new(loc.text("nav-spot")).on_select(move || {
                state.update(|st| st.reduce(Action::Navigate(Route::Spot)));
            }),
            MenuItem::new(loc.text("nav-display")).on_select(move || {
                state.update(|st| st.reduce(Action::Navigate(Route::Display)));
            }),
        ])));
    });

    let mut tb = TitleBarOptions::default();
    tb.style = TitleBarStyle::Hidden;
    let mut attrs = WindowAttributes::default();
    attrs.title_bar = Some(tb);

    let main_win = app_window()
        .id("main")
        .title("Achroma")
        .attributes(attrs)
        .content(move || {
            view().flex_1().child(dynamic(move || {
                let platform = PlatformKind::from_nsh_os(os());
                let s = state.get();
                let tokens = PlatformTokens::resolve(platform, dark(), s.neutral_gray_mode);
                render_platform_shell(state, tokens)
            }))
        });

    let tuning_hud = app_window()
        .id("tuning-hud")
        .title("Achroma HUD")
        .open(move || state.get().tuning_hud_open)
        .content(move || {
            view().flex_1().child(dynamic(move || {
                let s = state.get();
                let loc = Localizer::new(s.locale);
                // Tuning HUD strictly enforces neutral gray surfaces to avoid optical contamination.
                let t = PlatformTokens::resolve(PlatformKind::from_nsh_os(os()), true, true);
                let r = s.live_tuning;
                let target_k = s.display_args.white_point_kelvin.unwrap_or(6500);
                let hint = if r.delta_e <= 0.5 {
                    loc.text("hud-hint-ok")
                } else if r.cct_kelvin > f64::from(target_k) {
                    loc.text_with_args(
                        "hud-hint-cool",
                        &[
                            ("current", FluentValue::from(r.cct_kelvin.round() as i64)),
                            ("target", FluentValue::from(i64::from(target_k))),
                        ],
                    )
                } else {
                    loc.text_with_args(
                        "hud-hint-warm",
                        &[
                            ("current", FluentValue::from(r.cct_kelvin.round() as i64)),
                            ("target", FluentValue::from(i64::from(target_k))),
                        ],
                    )
                };

                view()
                    .flex_1()
                    .flex_col()
                    .gap_3()
                    .p_4()
                    .bg(t.window_bg)
                    .child(
                        text(loc.text("hud-title"))
                            .text_size(px(15.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(t.text_primary),
                    )
                    .child(
                        text(format!(
                            "ΔE {:.2}   ·   {:.0} K   ·   {:.1} cd/m²",
                            r.delta_e, r.cct_kelvin, r.luminance_nits
                        ))
                        .text_size(px(18.0))
                        .tabular_nums()
                        .text_color(t.text_primary),
                    )
                    .child(
                        text(format!(
                            "R {:+.1}%    G {:+.1}%    B {:+.1}%",
                            r.red_offset_pct, r.green_offset_pct, r.blue_offset_pct
                        ))
                        .text_size(px(14.0))
                        .tabular_nums()
                        .text_color(t.text_secondary),
                    )
                    .child(text(hint).text_size(px(12.0)).text_color(t.text_secondary))
                    .child(action_button(
                        loc.text("action-close"),
                        false,
                        t,
                        move || {
                            state.update(|st| st.reduce(Action::SetTuningHudOpen(false)));
                        },
                    ))
            }))
        });

    let settings_win = app_window()
        .id("settings")
        .title("Preferences")
        .open(move || state.get().settings_window_open)
        .content(move || {
            view().flex_1().child(dynamic(move || {
                let s = state.get();
                let loc = Localizer::new(s.locale);
                let t = PlatformTokens::resolve(
                    PlatformKind::from_nsh_os(os()),
                    dark(),
                    s.neutral_gray_mode,
                );
                view()
                    .flex_1()
                    .p_4()
                    .bg(t.window_bg)
                    .child(render_settings_view(state, &s, &loc, t))
            }))
        });

    view().child(main_win).child(tuning_hud).child(settings_win)
}
