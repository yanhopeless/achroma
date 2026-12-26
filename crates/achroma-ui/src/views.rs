//! Shared responsive business views written ONCE and mounted inside every platform shell.

use crate::charts::chart_canvas;
use crate::tokens::{DialogButtonOrder, PlatformTokens};
use achroma_argyll::BinaryAvailability;
use achroma_charts::cie_plot::{DISPLAY_P3_PRIMARIES, SRGB_PRIMARIES};
use achroma_charts::{
    CieViewMode, SpdSample, TrcCurves, build_cie_plot, build_spd_plot, build_trc_plot,
};
use achroma_color::Xy;
use achroma_core::{Action, AppState, DisplayPreset, Localizer, Route};
use achroma_hal::DisplayPipelineStatus;
use nsh_core::prelude::*;

pub fn render_active_view(state: Signal<AppState>, tokens: PlatformTokens) -> impl IntoElement {
    let s = state.get();
    let loc = Localizer::new(s.locale);

    let body: AnyElement = match s.route {
        Route::Display => render_display_view(state, &s, &loc, tokens).into_element(),
        Route::Printer => render_printer_view(&s, &loc, tokens).into_element(),
        Route::Scanner => render_scanner_view(&loc, tokens).into_element(),
        Route::Spot => render_spot_view(&s, &loc, tokens).into_element(),
        Route::Profiles => render_profiles_view(&loc, tokens).into_element(),
        Route::Instruments => render_instruments_view(&s, &loc, tokens).into_element(),
        Route::Settings => render_settings_view(state, &s, &loc, tokens).into_element(),
    };

    scroll()
        .flex_1()
        .bg(tokens.window_bg)
        .child(view().flex_col().p_5().gap_4().child(body))
}

fn render_display_view(
    state: Signal<AppState>,
    s: &AppState,
    loc: &Localizer,
    t: PlatformTokens,
) -> impl IntoElement {
    let mut root = view().flex_col().gap_4().child(
        text(loc.text("display-title"))
            .text_size(px(20.0))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(t.text_primary),
    );

    if s.capabilities.display_pipeline == DisplayPipelineStatus::WaylandCompositorIccOnly {
        root = root.child(banner(loc.text("display-preflight-wayland"), t));
    }
    if s.oled_panel_guard {
        root = root.child(banner(loc.text("display-preflight-oled"), t));
    }

    // Device & instrument card
    let instrument_line = match &s.connected_instrument {
        Some((model, _)) => format!("{model} · Ready"),
        None => loc.text("status-no-instrument"),
    };

    root = root.child(
        section_card(loc.text("display-section-device"), t)
            .child(
                text(instrument_line)
                    .text_size(px(13.0))
                    .text_color(t.text_secondary),
            )
            .child(view().flex_row().gap_2().child(action_button(
                if s.oled_panel_guard {
                    "OLED ABL Guard: ON (10%)"
                } else {
                    "OLED ABL Guard: OFF"
                },
                false,
                t,
                move || state.update(|st| st.reduce(Action::ToggleOledGuard)),
            ))),
    );

    // Preset row
    let preset_row = view()
        .flex_row()
        .flex_wrap()
        .gap_2()
        .child(preset_chip(
            loc.text("display-preset-srgb"),
            s.preset == DisplayPreset::SrgbD65,
            t,
            move || {
                state.update(|st| st.reduce(Action::ApplyDisplayPreset(DisplayPreset::SrgbD65)))
            },
        ))
        .child(preset_chip(
            loc.text("display-preset-p3"),
            s.preset == DisplayPreset::DisplayP3,
            t,
            move || {
                state.update(|st| st.reduce(Action::ApplyDisplayPreset(DisplayPreset::DisplayP3)))
            },
        ))
        .child(preset_chip(
            loc.text("display-preset-softproof"),
            s.preset == DisplayPreset::PrintSoftProofD50,
            t,
            move || {
                state.update(|st| {
                    st.reduce(Action::ApplyDisplayPreset(DisplayPreset::PrintSoftProofD50))
                })
            },
        ))
        .child(preset_chip(
            loc.text("display-preset-native"),
            s.preset == DisplayPreset::NativeProfileOnly,
            t,
            move || {
                state.update(|st| {
                    st.reduce(Action::ApplyDisplayPreset(DisplayPreset::NativeProfileOnly))
                })
            },
        ));

    let cli_line = s.display_args.preview_command_line();
    root = root.child(
        section_card(loc.text("display-section-target"), t)
            .child(preset_row)
            .child(
                view()
                    .p_3()
                    .rounded(px(t.control_radius))
                    .bg(t.sidebar_bg)
                    .border_1()
                    .border_color(t.border)
                    .child(
                        text(format!("{}: {}", loc.text("display-section-cli"), cli_line))
                            .text_size(px(12.0))
                            .tabular_nums()
                            .text_color(t.text_secondary),
                    ),
            ),
    );

    // Live CIE 1931 + TRC preview charts rendered via NSH Canvas
    let cie = build_cie_plot(
        280.0,
        210.0,
        CieViewMode::Cie1931Xy,
        Some(DISPLAY_P3_PRIMARIES),
        Some(Xy {
            x: 0.3127,
            y: 0.3290,
        }),
    );
    let trc = build_trc_plot(280.0, 210.0, &TrcCurves::identity(32));

    root = root.child(
        view()
            .flex_row()
            .flex_wrap()
            .gap_3()
            .child(section_card("CIE 1931 xy (sRGB / P3)", t).child(chart_canvas(cie)))
            .child(section_card("1D VCGT / TRC", t).child(chart_canvas(trc))),
    );

    // Primary action bar honoring OS dialog/action order
    let hud_btn = action_button(loc.text("display-action-hud"), false, t, move || {
        state.update(|st| st.reduce(Action::SetTuningHudOpen(true)));
    });
    let start_btn = action_button(loc.text("display-action-start"), true, t, move || {
        state.update(|st| st.reduce(Action::SetTuningHudOpen(true)));
    });

    let actions = match t.dialog_order {
        DialogButtonOrder::ConfirmLeft => view().flex_row().gap_2().child(start_btn).child(hud_btn),
        DialogButtonOrder::CancelLeft => view().flex_row().gap_2().child(hud_btn).child(start_btn),
    };

    root.child(actions)
}

fn render_printer_view(s: &AppState, loc: &Localizer, t: PlatformTokens) -> impl IntoElement {
    view()
        .flex_col()
        .gap_4()
        .child(
            text(loc.text("printer-title"))
                .text_size(px(20.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(t.text_primary),
        )
        .child(banner(loc.text("printer-resume-note"), t))
        .child(
            section_card("Unmanaged Print Channel", t).child(
                text(s.capabilities.unmanaged_print_channel.clone())
                    .text_size(px(13.0))
                    .text_color(t.text_secondary),
            ),
        )
}

fn render_scanner_view(loc: &Localizer, t: PlatformTokens) -> impl IntoElement {
    view()
        .flex_col()
        .gap_4()
        .child(
            text(loc.text("scanner-title"))
                .text_size(px(20.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(t.text_primary),
        )
        .child(
            section_card("IT8.7 / ColorChecker Input Audit", t).child(
                text(loc.text("scanner-input-ok"))
                    .text_size(px(13.0))
                    .text_color(t.text_secondary),
            ),
        )
}

fn render_spot_view(s: &AppState, loc: &Localizer, t: PlatformTokens) -> impl IntoElement {
    let samples = [
        SpdSample {
            wavelength_nm: 380.0,
            relative_power: 0.04,
        },
        SpdSample {
            wavelength_nm: 450.0,
            relative_power: 0.96,
        },
        SpdSample {
            wavelength_nm: 525.0,
            relative_power: 0.58,
        },
        SpdSample {
            wavelength_nm: 615.0,
            relative_power: 0.84,
        },
        SpdSample {
            wavelength_nm: 632.0,
            relative_power: 1.00,
        },
        SpdSample {
            wavelength_nm: 700.0,
            relative_power: 0.08,
        },
    ];
    let spd = build_spd_plot(360.0, 160.0, &samples);
    let r = s.live_tuning;

    view()
        .flex_col()
        .gap_4()
        .child(
            text(loc.text("spot-title"))
                .text_size(px(20.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(t.text_primary),
        )
        .child(
            section_card("Live Telemetry (tabular-nums)", t)
                .child(
                    text(format!(
                        "{:.1} cd/m²   ·   {:.0} K   ·   ΔE2000 {:.2}",
                        r.luminance_nits, r.cct_kelvin, r.delta_e
                    ))
                    .text_size(px(18.0))
                    .tabular_nums()
                    .text_color(t.text_primary),
                )
                .child(chart_canvas(spd)),
        )
}

fn render_profiles_view(loc: &Localizer, t: PlatformTokens) -> impl IntoElement {
    let cie = build_cie_plot(
        340.0,
        240.0,
        CieViewMode::Cie1976Uv,
        Some(SRGB_PRIMARIES),
        None,
    );
    view()
        .flex_col()
        .gap_4()
        .child(
            text(loc.text("profiles-title"))
                .text_size(px(20.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(t.text_primary),
        )
        .child(section_card("CIE 1976 u'v' Gamut Comparator", t).child(chart_canvas(cie)))
}

fn render_instruments_view(s: &AppState, loc: &Localizer, t: PlatformTokens) -> impl IntoElement {
    let argyll_line = match &s.argyll_status {
        BinaryAvailability::Ready { version, bin_dir } => {
            format!("ArgyllCMS {version} ({})", bin_dir.display())
        }
        BinaryAvailability::LegacySystemPackage { version, .. } => {
            format!("Legacy ArgyllCMS {version} (< 3.0.0)")
        }
        BinaryAvailability::Missing => loc.text("status-argyll-missing"),
    };

    view()
        .flex_col()
        .gap_4()
        .child(
            text(loc.text("instruments-title"))
                .text_size(px(20.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(t.text_primary),
        )
        .child(
            section_card("ArgyllCMS 3.0+ Runtime", t)
                .child(
                    text(argyll_line)
                        .text_size(px(13.0))
                        .text_color(t.text_secondary),
                )
                .child(
                    text(format!(
                        "Profile install dir: {}",
                        s.capabilities.profile_install_dir.display()
                    ))
                    .text_size(px(12.0))
                    .text_color(t.text_secondary),
                ),
        )
}

pub fn render_settings_view(
    state: Signal<AppState>,
    s: &AppState,
    loc: &Localizer,
    t: PlatformTokens,
) -> impl IntoElement {
    view()
        .flex_col()
        .gap_4()
        .child(
            text(loc.text("settings-title"))
                .text_size(px(20.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(t.text_primary),
        )
        .child(
            section_card("Appearance & Copy", t).child(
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
        )
}

fn section_card(title: impl Into<String>, t: PlatformTokens) -> View {
    view()
        .flex_col()
        .gap_2()
        .p_4()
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

fn banner(msg: String, t: PlatformTokens) -> View {
    view()
        .p_3()
        .rounded(px(t.control_radius))
        .bg(t.warn_bg)
        .border_1()
        .border_color(t.border)
        .child(text(msg).text_size(px(12.0)).text_color(t.warn_fg))
}

fn preset_chip(
    label: String,
    active: bool,
    t: PlatformTokens,
    on_click: impl Fn() + 'static,
) -> View {
    action_button(label, active, t, on_click)
}

pub fn action_button(
    label: impl Into<String>,
    primary: bool,
    t: PlatformTokens,
    on_click: impl Fn() + 'static,
) -> View {
    let bg = if primary { t.accent } else { t.sidebar_bg };
    let fg = if primary { t.accent_fg } else { t.text_primary };
    view()
        .px_3()
        .py_2()
        .rounded(px(t.control_radius))
        .bg(bg)
        .border_1()
        .border_color(t.border)
        .active(|s| s.opacity(0.75))
        .on_press(on_click)
        .child(text(label.into()).text_size(px(13.0)).text_color(fg))
}
