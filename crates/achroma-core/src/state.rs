//! Unidirectional state machine shared across Windows, macOS, Linux, and Android shells.

use crate::i18n::Locale;
use achroma_argyll::command::{CalQuality, DisplayCalArgs, ToneCurveTarget};
use achroma_argyll::{ArgyllEvent, BinaryAvailability, InstrumentFamily, TuningReading};
use achroma_hal::{PlatformCapabilities, detect_platform_capabilities};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Route {
    Display,
    Printer,
    Scanner,
    Spot,
    Profiles,
    Instruments,
    Settings,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DisplayPreset {
    SrgbD65,
    DisplayP3,
    PrintSoftProofD50,
    NativeProfileOnly,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AppState {
    pub route: Route,
    pub locale: Locale,
    pub neutral_gray_mode: bool,
    pub oled_panel_guard: bool,
    pub show_cli_preview: bool,
    pub tuning_hud_open: bool,
    pub settings_window_open: bool,
    pub preset: DisplayPreset,
    pub display_args: DisplayCalArgs,
    pub argyll_status: BinaryAvailability,
    pub connected_instrument: Option<(String, InstrumentFamily)>,
    pub live_tuning: TuningReading,
    pub capabilities: PlatformCapabilities,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            route: Route::Display,
            locale: Locale::ZhCn,
            neutral_gray_mode: true,
            oled_panel_guard: false,
            show_cli_preview: true,
            tuning_hud_open: false,
            settings_window_open: false,
            preset: DisplayPreset::SrgbD65,
            display_args: DisplayCalArgs::default(),
            argyll_status: BinaryAvailability::Missing,
            connected_instrument: None,
            live_tuning: TuningReading {
                luminance_nits: 118.4,
                cct_kelvin: 6720.0,
                delta_e: 1.42,
                red_offset_pct: 1.4,
                green_offset_pct: 0.0,
                blue_offset_pct: -2.1,
            },
            capabilities: detect_platform_capabilities(),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    Navigate(Route),
    ToggleLocale,
    ToggleNeutralGray,
    ToggleOledGuard,
    ToggleCliPreview,
    SetTuningHudOpen(bool),
    SetSettingsWindowOpen(bool),
    ApplyDisplayPreset(DisplayPreset),
    ApplyArgyllEvent(ArgyllEvent),
}

impl AppState {
    pub fn reduce(&mut self, action: Action) {
        match action {
            Action::Navigate(r) => self.route = r,
            Action::ToggleLocale => self.locale = self.locale.toggle(),
            Action::ToggleNeutralGray => self.neutral_gray_mode = !self.neutral_gray_mode,
            Action::ToggleOledGuard => {
                self.oled_panel_guard = !self.oled_panel_guard;
                self.display_args.patch_scale = if self.oled_panel_guard { 0.45 } else { 1.0 };
                self.display_args.black_background = true;
            }
            Action::ToggleCliPreview => self.show_cli_preview = !self.show_cli_preview,
            Action::SetTuningHudOpen(open) => self.tuning_hud_open = open,
            Action::SetSettingsWindowOpen(open) => self.settings_window_open = open,
            Action::ApplyDisplayPreset(preset) => {
                self.preset = preset;
                match preset {
                    DisplayPreset::SrgbD65 => {
                        self.display_args.white_point_kelvin = Some(6500);
                        self.display_args.white_level_nits = Some(120.0);
                        self.display_args.tone_curve = ToneCurveTarget::Gamma22;
                        self.display_args.quality = CalQuality::Medium;
                    }
                    DisplayPreset::DisplayP3 => {
                        self.display_args.white_point_kelvin = Some(6500);
                        self.display_args.white_level_nits = Some(120.0);
                        self.display_args.tone_curve = ToneCurveTarget::Srgb;
                        self.display_args.quality = CalQuality::Medium;
                    }
                    DisplayPreset::PrintSoftProofD50 => {
                        self.display_args.white_point_kelvin = Some(5000);
                        self.display_args.white_level_nits = Some(90.0);
                        self.display_args.tone_curve = ToneCurveTarget::LStar;
                        self.display_args.quality = CalQuality::High;
                    }
                    DisplayPreset::NativeProfileOnly => {
                        self.display_args.white_point_kelvin = None;
                        self.display_args.white_level_nits = None;
                        self.display_args.tone_curve = ToneCurveTarget::Native;
                    }
                }
            }
            Action::ApplyArgyllEvent(ev) => match ev {
                ArgyllEvent::InstrumentDetected { model, family } => {
                    self.connected_instrument = Some((model, family));
                }
                ArgyllEvent::TuningUpdate(reading) => {
                    self.live_tuning = reading;
                }
                _ => {}
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preset_and_oled_guard_update_cli_preview() {
        let mut state = AppState::default();
        state.reduce(Action::ApplyDisplayPreset(DisplayPreset::PrintSoftProofD50));
        state.reduce(Action::ToggleOledGuard);
        let cmd = state.display_args.preview_command_line();
        assert!(cmd.contains("-t5000"));
        assert!(cmd.contains("-b90.0"));
        assert!(cmd.contains("-gL"));
        assert!(cmd.contains("-P0.5,0.5,0.45"));
    }
}
