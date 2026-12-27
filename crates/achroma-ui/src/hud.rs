//! Multi-window root (`main`, neutral-gray `tuning-hud`, standalone macOS `settings`),
//! live `WirelessPatchServer` handle, native `ApplicationMenu`, and `Tray` VCGT guard.

use crate::shells::{RuntimeHandles, render_platform_shell};
use crate::tokens::{PlatformKind, PlatformTokens};
use crate::views::render_settings_view;
use crate::widgets::action_button;
use achroma_core::{Action, AppState, Localizer, Route};
use achroma_hal::WaylandPatchHandle;
use achroma_net::WirelessPatchServer;
use fluent_bundle::FluentValue;
use nsh_core::desktop::{TitleBarOptions, TitleBarStyle, WindowAttributes};
use nsh_core::element::desktop::{
    MenuItem, set_application_menu, set_tray, tray, window as app_window,
};
use nsh_core::prelude::*;

pub fn render_achroma_root() -> impl IntoElement {
    let state = signal(AppState::default());
    let handles = RuntimeHandles {
        wireless: stored::<Option<WirelessPatchServer>>(None),
        wayland_patch: stored::<Option<WaylandPatchHandle>>(None),
    };

    // Register native desktop Application Menu & optional System Tray VCGT Guard.
    effect(move || {
        let s = state.get();
        let loc = Localizer::new(s.locale);
        let platform = PlatformKind::resolve(s.shell_override, os(), horizontal_size_class());

        set_application_menu(Some(vec![
            MenuItem::submenu(
                "Achroma",
                [
                    MenuItem::new(loc.text("settings-title"))
                        .shortcut("mod+,")
                        .on_select(move || match platform {
                            PlatformKind::MacOsHig => {
                                state.update(|st| st.reduce(Action::SetSettingsWindowOpen(true)));
                            }
                            PlatformKind::LinuxLibadwaita => {
                                state.update(|st| st.reduce(Action::SetLinuxPrefsModalOpen(true)));
                            }
                            _ => {
                                state.update(|st| st.reduce(Action::Navigate(Route::Settings)));
                            }
                        }),
                    MenuItem::separator(),
                    MenuItem::new(loc.text("mode-neutral-gray"))
                        .shortcut("mod+shift+g")
                        .on_select(move || {
                            state.update(|st| st.reduce(Action::ToggleNeutralGrayLock));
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
                    MenuItem::new(loc.text("shell-inspector-toggle"))
                        .shortcut("alt+mod+i")
                        .on_select(move || {
                            state.update(|st| st.reduce(Action::ToggleMacOsInspector));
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
                let s = state.get();
                let platform =
                    PlatformKind::resolve(s.shell_override, os(), horizontal_size_class());
                let tokens = PlatformTokens::resolve(platform, dark(), s.effective_neutral_gray());
                render_platform_shell(state, handles, tokens)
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
                let platform =
                    PlatformKind::resolve(s.shell_override, os(), horizontal_size_class());
                // Tuning HUD strictly enforces neutral gray surfaces to prevent optical contamination.
                let t = PlatformTokens::resolve(platform, true, true);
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
                let platform =
                    PlatformKind::resolve(s.shell_override, os(), horizontal_size_class());
                let t = PlatformTokens::resolve(platform, dark(), s.effective_neutral_gray());
                view()
                    .flex_1()
                    .p_4()
                    .bg(t.window_bg)
                    .child(render_settings_view(state, &s, &loc, t))
            }))
        });

    view().child(main_win).child(tuning_hud).child(settings_win)
}
