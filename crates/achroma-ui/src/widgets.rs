//! Platform-adaptive UI controls built over `nsh-core` and `nsh-base` primitives.

use crate::icons::{IconId, platform_icon};
use crate::tokens::{PlatformKind, PlatformTokens};
use nsh_base::{progress, switch};
use nsh_core::prelude::*;

/// Primary or secondary button styled to match the host platform's geometry and density.
pub fn action_button(
    label: impl Into<String>,
    primary: bool,
    t: PlatformTokens,
    on_click: impl Fn() + 'static,
) -> View {
    let radius = if primary {
        t.primary_button_radius
    } else {
        t.control_radius
    };
    let bg = if primary { t.accent } else { t.control_bg };
    let fg = if primary { t.accent_fg } else { t.text_primary };
    let py = match t.platform {
        PlatformKind::MacOsHig => 5.0,
        PlatformKind::WindowsFluent2 => 6.0,
        PlatformKind::LinuxLibadwaita => 7.0,
        PlatformKind::AndroidPhoneM3 | PlatformKind::AndroidTabletM3 => 10.0,
    };

    view()
        .px_3()
        .py(px(py))
        .rounded(px(radius))
        .bg(bg)
        .border_1()
        .border_color(if primary { t.accent } else { t.border })
        .active(|s| s.opacity(0.75))
        .on_press(on_click)
        .child(
            text(label.into())
                .text_size(px(13.0))
                .font_weight(if primary {
                    FontWeight::SEMIBOLD
                } else {
                    FontWeight::NORMAL
                })
                .text_color(fg),
        )
}

/// Icon + label compact toolbar or action button.
pub fn icon_action_button(
    icon: IconId,
    label: impl Into<String>,
    primary: bool,
    t: PlatformTokens,
    on_click: impl Fn() + 'static,
) -> View {
    let radius = if primary {
        t.primary_button_radius
    } else {
        t.control_radius
    };
    let bg = if primary { t.accent } else { t.control_bg };
    let fg = if primary { t.accent_fg } else { t.text_primary };
    let fg_hex = if primary {
        t.accent_fg_hex
    } else {
        t.text_primary_hex
    };
    let py = match t.platform {
        PlatformKind::MacOsHig => 5.0,
        PlatformKind::WindowsFluent2 => 6.0,
        PlatformKind::LinuxLibadwaita => 7.0,
        PlatformKind::AndroidPhoneM3 | PlatformKind::AndroidTabletM3 => 10.0,
    };

    view()
        .flex_row()
        .items_center()
        .gap_2()
        .px_3()
        .py(px(py))
        .rounded(px(radius))
        .bg(bg)
        .border_1()
        .border_color(if primary { t.accent } else { t.border })
        .active(|s| s.opacity(0.75))
        .on_press(on_click)
        .child(platform_icon(icon, t.platform, fg_hex, 15.0))
        .child(text(label.into()).text_size(px(13.0)).text_color(fg))
}

/// Platform-styled card container (Win11 Card, macOS Grouped Box, Libadwaita Boxed List, M3 Surface).
pub fn section_card(title: impl Into<String>, t: PlatformTokens) -> View {
    let pad = match t.platform {
        PlatformKind::MacOsHig => 14.0,
        PlatformKind::WindowsFluent2 => 16.0,
        PlatformKind::LinuxLibadwaita => 16.0,
        PlatformKind::AndroidPhoneM3 | PlatformKind::AndroidTabletM3 => 16.0,
    };
    view()
        .flex_col()
        .gap_3()
        .p(px(pad))
        .rounded(px(t.card_radius))
        .bg(t.card_bg)
        .border_1()
        .border_color(t.border)
        .child(
            text(title.into())
                .text_size(px(13.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(t.text_primary),
        )
}

/// Platform-specific non-blocking banner (Windows InfoBar left accent, AdwBanner, macOS strip, M3 card).
pub fn banner(msg: String, t: PlatformTokens) -> View {
    let base = view()
        .flex_row()
        .items_center()
        .gap_2()
        .p_3()
        .rounded(px(t.control_radius))
        .bg(t.warn_bg)
        .border_1()
        .border_color(t.border);

    match t.platform {
        PlatformKind::WindowsFluent2 => base
            .child(view().w(px(3.0)).h(px(18.0)).rounded(px(2.0)).bg(t.accent))
            .child(text(msg).text_size(px(12.0)).text_color(t.warn_fg)),
        _ => base.child(text(msg).text_size(px(12.0)).text_color(t.warn_fg)),
    }
}

/// Accessible native `nsh_base::switch` row styled as a Boxed List / Settings row per platform.
pub fn switch_row(
    title: impl Into<String>,
    subtitle: impl Into<String>,
    checked: bool,
    t: PlatformTokens,
    on_toggle: impl Fn(bool) + 'static,
) -> View {
    let track_bg = if checked { t.accent } else { t.border };
    let thumb_offset = if checked { 18.0 } else { 2.0 };
    let thumb_color = if checked { t.accent_fg } else { t.text_primary };

    view()
        .flex_row()
        .items_center()
        .justify_between()
        .min_h(px(t.row_min_height))
        .px_3()
        .py_2()
        .rounded(px(t.control_radius))
        .bg(t.control_bg)
        .border_1()
        .border_color(t.border)
        .child(
            view()
                .flex_col()
                .gap_1()
                .child(
                    text(title.into())
                        .text_size(px(13.0))
                        .text_color(t.text_primary),
                )
                .child(
                    text(subtitle.into())
                        .text_size(px(11.0))
                        .text_color(t.text_secondary),
                ),
        )
        .child(
            switch()
                .checked(checked)
                .on_change(move |next: &bool| on_toggle(*next))
                .track_style(move |s| {
                    s.w(px(38.0))
                        .h(px(22.0))
                        .rounded(px(11.0))
                        .bg(track_bg)
                        .relative()
                })
                .thumb_style(move |s| {
                    s.absolute()
                        .top(px(3.0))
                        .left(px(thumb_offset))
                        .w(px(16.0))
                        .h(px(16.0))
                        .rounded(px(8.0))
                        .bg(thumb_color)
                }),
        )
}

/// Accessible native `nsh_base::progress` bar.
pub fn progress_bar(ratio: f32, t: PlatformTokens) -> impl IntoElement {
    let clamped = ratio.clamp(0.0, 1.0);
    progress()
        .value(clamped * 100.0)
        .w_full()
        .track_style(move |s| {
            s.w_full()
                .h(px(6.0))
                .rounded(px(3.0))
                .bg(t.border)
                .overflow_hidden()
        })
        .indicator_style(move |s| s.h_full().rounded(px(3.0)).bg(t.accent))
}

/// Compact instrument-grade numeric metric tile (always tabular-nums).
pub fn metric_tile(label: impl Into<String>, value: impl Into<String>, t: PlatformTokens) -> View {
    view()
        .flex_col()
        .gap_1()
        .px_3()
        .py_2()
        .rounded(px(t.control_radius))
        .bg(t.control_bg)
        .border_1()
        .border_color(t.border)
        .child(
            text(label.into())
                .text_size(px(11.0))
                .text_color(t.text_secondary),
        )
        .child(
            text(value.into())
                .text_size(px(16.0))
                .font_weight(FontWeight::SEMIBOLD)
                .tabular_nums()
                .text_color(t.text_primary),
        )
}
