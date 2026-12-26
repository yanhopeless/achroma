//! Multi-window root (`main`, floating/secondary-display `tuning-hud`, and macOS `settings`).

use crate::shells::render_platform_shell;
use crate::tokens::{PlatformKind, PlatformTokens};
use crate::views::{action_button, render_settings_view};
use achroma_core::{Action, AppState, Localizer};
use nsh_core::desktop::{TitleBarOptions, TitleBarStyle, WindowAttributes};
use nsh_core::element::desktop::window as app_window;
use nsh_core::prelude::*;

pub fn render_achroma_root() -> impl IntoElement {
    let state = signal(AppState::default());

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
                // Tuning HUD always enforces neutral gray surface regardless of system theme.
                let t = PlatformTokens::resolve(PlatformKind::from_nsh_os(os()), true, true);
                let r = s.live_tuning;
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
