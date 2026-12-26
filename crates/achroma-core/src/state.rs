//! Unidirectional state machine covering Display, Printer, Scanner, Spot, Profiles, and Instruments.

use crate::i18n::Locale;
use achroma_argyll::command::{
    CalQuality, ChartReadArgs, DisplayCalArgs, PrintTargArgs, SpotReadArgs, TargetGenArgs,
    ToneCurveTarget,
};
use achroma_argyll::mock::{
    MOCK_COLORMUNKI_DIAL_PROMPT, MOCK_I1DISPLAY_DISPCAL, MOCK_I1PRO_CHARTREAD,
    MOCK_SPYDER_PERMISSION_ERROR, replay_transcript,
};
use achroma_argyll::{
    ArgyllEvent, BinaryAvailability, InstrumentFamily, SpotReading, TuningReading, discover_argyll,
};
use achroma_charts::{SheetLayoutSpec, compute_sheet_layout};
use achroma_color::{
    DISPLAY_P3_PRIMARIES, GamutMetrics, Lab, SRGB_PRIMARIES, TargetKind, VerificationReport,
    VerificationSample, compute_gamut_metrics, delta_e_2000, evaluate_verification,
};
use achroma_hal::{PlatformCapabilities, detect_platform_capabilities, scan_installed_profiles};
use achroma_session::{ColProjBundle, PrinterColorSpace, row_index_to_label};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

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
pub struct PrinterState {
    pub project_name: String,
    pub color_space: PrinterColorSpace,
    pub instrument_code: String,
    pub paper_size: String,
    pub total_patches: u32,
    pub layout: SheetLayoutSpec,
    pub completed_rows: u32,
    pub failed_row: Option<u32>,
    pub audio_cue_enabled: bool,
    pub white_tile_calibrated: bool,
}

impl Default for PrinterState {
    fn default() -> Self {
        let layout = compute_sheet_layout("i1", "A4", 480);
        Self {
            project_name: "Epson_P900_Hahnemuhle_Baryta".to_owned(),
            color_space: PrinterColorSpace::Rgb,
            instrument_code: "i1".to_owned(),
            paper_size: "A4".to_owned(),
            total_patches: 480,
            layout,
            completed_rows: 3,
            failed_row: None,
            audio_cue_enabled: true,
            white_tile_calibrated: true,
        }
    }
}

impl PrinterState {
    pub fn active_row_label(&self) -> String {
        row_index_to_label(
            self.completed_rows
                .min(self.layout.rows_per_page.saturating_sub(1)),
        )
    }

    pub fn targen_cli(&self) -> String {
        let cs_flag = match self.color_space {
            PrinterColorSpace::Rgb => "-d2",
            PrinterColorSpace::Cmyk => "-d4",
            PrinterColorSpace::Grayscale => "-d0",
        };
        TargetGenArgs {
            color_space_flag: cs_flag.to_owned(),
            total_patches: self.total_patches,
            gray_steps: 32,
            total_ink_limit: (self.color_space == PrinterColorSpace::Cmyk).then_some(280),
            output_stem: self.project_name.clone(),
        }
        .preview_command_line()
    }

    pub fn printtarg_cli(&self) -> String {
        PrintTargArgs {
            instrument_flag: self.instrument_code.clone(),
            paper_size: self.paper_size.clone(),
            tiff_dpi: 300,
            stem: self.project_name.clone(),
        }
        .preview_command_line()
    }

    pub fn chartread_cli(&self) -> String {
        ChartReadArgs {
            resume_partial: self.completed_rows > 0,
            patch_mode: false,
            stem: self.project_name.clone(),
        }
        .preview_command_line()
    }

    pub fn to_bundle(&self) -> ColProjBundle {
        let mut bundle = ColProjBundle::new_printer_job(
            &self.project_name,
            self.color_space,
            &self.paper_size,
            self.layout.rows_per_page,
            self.layout.cols_per_row,
            self.layout.pages,
        );
        for r in 0..self.completed_rows {
            bundle.record_strip_accepted(&row_index_to_label(r));
        }
        if let Some(f) = self.failed_row {
            bundle.record_strip_error(&row_index_to_label(f));
        }
        bundle
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScannerState {
    pub target_kind: TargetKind,
    pub inner_shrink: f32,
    pub flagged_patches: Vec<String>,
    pub clip_count: u32,
}

impl Default for ScannerState {
    fn default() -> Self {
        Self {
            target_kind: TargetKind::It872Reflective,
            inner_shrink: 0.80,
            flagged_patches: vec!["B04".to_owned()],
            clip_count: 0,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SpotState {
    pub ambient_mode: bool,
    pub current: SpotReading,
    pub reference_lab: Option<Lab>,
    pub delta_e_to_ref: Option<f64>,
}

impl Default for SpotState {
    fn default() -> Self {
        Self {
            ambient_mode: false,
            current: SpotReading {
                xyz: [114.20, 120.10, 130.80],
                lab: [99.80, -0.21, 0.45],
                cct_kelvin: Some(6510.0),
                lux: Some(412.0),
            },
            reference_lab: None,
            delta_e_to_ref: None,
        }
    }
}

impl SpotState {
    pub fn cli_preview(&self) -> String {
        SpotReadArgs {
            ambient: self.ambient_mode,
            spectral: true,
            display_mode: (!self.ambient_mode).then_some('l'),
        }
        .preview_command_line()
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AppState {
    pub route: Route,
    pub locale: Locale,
    pub neutral_gray_mode: bool,
    pub oled_panel_guard: bool,
    pub cie_use_uv_1976: bool,
    pub vcgt_tray_guard_active: bool,
    pub show_terminal_drawer: bool,
    pub tuning_hud_open: bool,
    pub settings_window_open: bool,
    pub preset: DisplayPreset,
    pub display_args: DisplayCalArgs,
    pub argyll_status: BinaryAvailability,
    pub connected_instrument: Option<(String, InstrumentFamily)>,
    pub live_tuning: TuningReading,
    pub verification: VerificationReport,
    pub gamut_metrics: GamutMetrics,
    pub installed_profiles: Vec<PathBuf>,
    pub raw_pty_log: Vec<String>,
    pub printer: PrinterState,
    pub scanner: ScannerState,
    pub spot: SpotState,
    pub capabilities: PlatformCapabilities,
}

impl Default for AppState {
    fn default() -> Self {
        let capabilities = detect_platform_capabilities();
        let installed_profiles = scan_installed_profiles(&capabilities.profile_search_dirs);
        let argyll_status = discover_argyll(None);

        let sample_verify = evaluate_verification(&default_verification_patches(), 1.5, 3.0);
        let gamut_metrics = compute_gamut_metrics(&DISPLAY_P3_PRIMARIES);

        Self {
            route: Route::Display,
            locale: Locale::ZhCn,
            neutral_gray_mode: true,
            oled_panel_guard: false,
            cie_use_uv_1976: false,
            vcgt_tray_guard_active: capabilities.supports_vcgt_tray_guard,
            show_terminal_drawer: false,
            tuning_hud_open: false,
            settings_window_open: false,
            preset: DisplayPreset::SrgbD65,
            display_args: DisplayCalArgs::default(),
            argyll_status,
            connected_instrument: None,
            live_tuning: TuningReading {
                luminance_nits: 118.4,
                cct_kelvin: 6720.0,
                delta_e: 1.42,
                red_offset_pct: 1.4,
                green_offset_pct: 0.0,
                blue_offset_pct: -2.1,
            },
            verification: sample_verify,
            gamut_metrics,
            installed_profiles,
            raw_pty_log: vec![
                "achroma: ready. Waiting for ArgyllCMS PTY session or mock replay.".to_owned(),
            ],
            printer: PrinterState::default(),
            scanner: ScannerState::default(),
            spot: SpotState::default(),
            capabilities,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    Navigate(Route),
    ToggleLocale,
    ToggleNeutralGray,
    ToggleOledGuard,
    ToggleCieMode,
    ToggleTerminalDrawer,
    ToggleVcgtGuard,
    SetTuningHudOpen(bool),
    SetSettingsWindowOpen(bool),
    ApplyDisplayPreset(DisplayPreset),
    ApplyArgyllEvent(ArgyllEvent),
    ReplayMockInstrument(InstrumentFamily),
    SendRawTerminalKey(String),
    RescanEnvironment,
    // Printer actions
    SetPrinterPatchCount(u32),
    SetPrinterColorSpace(PrinterColorSpace),
    PrinterSimulateStripPass,
    PrinterSimulateStripSpeedError,
    PrinterCalibrateWhiteTile,
    // Scanner actions
    SetScannerTarget(TargetKind),
    AdjustScannerShrink(f32),
    // Spot actions
    SpotToggleAmbient,
    SpotSetReference,
    SpotSimulateReading,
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
            Action::ToggleCieMode => self.cie_use_uv_1976 = !self.cie_use_uv_1976,
            Action::ToggleTerminalDrawer => self.show_terminal_drawer = !self.show_terminal_drawer,
            Action::ToggleVcgtGuard => self.vcgt_tray_guard_active = !self.vcgt_tray_guard_active,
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
                        self.gamut_metrics = compute_gamut_metrics(&SRGB_PRIMARIES);
                    }
                    DisplayPreset::DisplayP3 => {
                        self.display_args.white_point_kelvin = Some(6500);
                        self.display_args.white_level_nits = Some(120.0);
                        self.display_args.tone_curve = ToneCurveTarget::Srgb;
                        self.display_args.quality = CalQuality::Medium;
                        self.gamut_metrics = compute_gamut_metrics(&DISPLAY_P3_PRIMARIES);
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
                ArgyllEvent::SpotUpdate(spot) => {
                    self.spot.current = spot;
                    if let Some(r_lab) = self.spot.reference_lab {
                        let c_lab = Lab {
                            l: spot.lab[0],
                            a: spot.lab[1],
                            b: spot.lab[2],
                        };
                        self.spot.delta_e_to_ref = Some(delta_e_2000(c_lab, r_lab));
                    }
                }
                ArgyllEvent::RawLine(line) => {
                    self.push_log(line);
                }
                _ => {}
            },
            Action::ReplayMockInstrument(family) => {
                let transcript = match family {
                    InstrumentFamily::I1Display => MOCK_I1DISPLAY_DISPCAL,
                    InstrumentFamily::I1Pro => MOCK_I1PRO_CHARTREAD,
                    InstrumentFamily::Spyder => MOCK_SPYDER_PERMISSION_ERROR,
                    InstrumentFamily::ColorMunki | InstrumentFamily::Unknown => {
                        MOCK_COLORMUNKI_DIAL_PROMPT
                    }
                };
                for ev in replay_transcript(transcript) {
                    self.reduce(Action::ApplyArgyllEvent(ev));
                }
            }
            Action::SendRawTerminalKey(key) => {
                self.push_log(format!("> [PTY stdin] sent key: {key}"));
            }
            Action::RescanEnvironment => {
                self.capabilities = detect_platform_capabilities();
                self.installed_profiles =
                    scan_installed_profiles(&self.capabilities.profile_search_dirs);
                self.argyll_status = discover_argyll(None);
                self.push_log(
                    "achroma: rescanned HAL displays, USB instruments, ICC dirs, and ArgyllCMS."
                        .to_owned(),
                );
            }
            Action::SetPrinterPatchCount(n) => {
                self.printer.total_patches = n;
                self.printer.layout = compute_sheet_layout(
                    &self.printer.instrument_code,
                    &self.printer.paper_size,
                    n,
                );
                self.printer.completed_rows = 0;
                self.printer.failed_row = None;
            }
            Action::SetPrinterColorSpace(cs) => {
                self.printer.color_space = cs;
            }
            Action::PrinterSimulateStripPass => {
                self.printer.failed_row = None;
                if self.printer.completed_rows < self.printer.layout.rows_per_page {
                    let row = self.printer.active_row_label();
                    self.printer.completed_rows += 1;
                    self.push_log(format!(
                        "chartread: strip {row} accepted (checkpoint saved)"
                    ));
                }
            }
            Action::PrinterSimulateStripSpeedError => {
                let active = self.printer.completed_rows;
                let row = self.printer.active_row_label();
                self.printer.failed_row = Some(active);
                self.push_log(format!("chartread: strip {row} failed (scan too fast)"));
            }
            Action::PrinterCalibrateWhiteTile => {
                self.printer.white_tile_calibrated = true;
                self.push_log("i1Pro: white reference tile calibrated.".to_owned());
            }
            Action::SetScannerTarget(kind) => {
                self.scanner.target_kind = kind;
            }
            Action::AdjustScannerShrink(delta) => {
                self.scanner.inner_shrink = (self.scanner.inner_shrink + delta).clamp(0.50, 0.95);
            }
            Action::SpotToggleAmbient => {
                self.spot.ambient_mode = !self.spot.ambient_mode;
            }
            Action::SpotSetReference => {
                let c = self.spot.current.lab;
                self.spot.reference_lab = Some(Lab {
                    l: c[0],
                    a: c[1],
                    b: c[2],
                });
                self.spot.delta_e_to_ref = Some(0.0);
            }
            Action::SpotSimulateReading => {
                let next = SpotReading {
                    xyz: [113.85, 119.60, 129.90],
                    lab: [99.65, -0.35, 0.72],
                    cct_kelvin: Some(6485.0),
                    lux: Some(408.0),
                };
                self.reduce(Action::ApplyArgyllEvent(ArgyllEvent::SpotUpdate(next)));
            }
        }
    }

    fn push_log(&mut self, line: String) {
        self.raw_pty_log.push(line);
        if self.raw_pty_log.len() > 24 {
            let drain = self.raw_pty_log.len() - 24;
            self.raw_pty_log.drain(0..drain);
        }
    }
}

fn default_verification_patches() -> Vec<VerificationSample> {
    vec![
        (
            "D01".into(),
            [115, 82, 68],
            [116, 82, 68],
            Lab {
                l: 37.9,
                a: 13.5,
                b: 14.0,
            },
            Lab {
                l: 38.1,
                a: 13.6,
                b: 14.1,
            },
        ),
        (
            "D02".into(),
            [194, 150, 130],
            [193, 150, 131],
            Lab {
                l: 65.7,
                a: 18.1,
                b: 17.8,
            },
            Lab {
                l: 65.5,
                a: 17.8,
                b: 17.7,
            },
        ),
        (
            "D03".into(),
            [98, 122, 157],
            [97, 123, 157],
            Lab {
                l: 49.9,
                a: -4.3,
                b: -22.2,
            },
            Lab {
                l: 50.0,
                a: -4.1,
                b: -22.0,
            },
        ),
        (
            "D04".into(),
            [87, 108, 67],
            [88, 108, 66],
            Lab {
                l: 43.1,
                a: -13.0,
                b: 22.1,
            },
            Lab {
                l: 43.3,
                a: -12.8,
                b: 21.8,
            },
        ),
        (
            "D05".into(),
            [214, 126, 44],
            [210, 126, 48],
            Lab {
                l: 62.6,
                a: 36.1,
                b: 57.1,
            },
            Lab {
                l: 62.1,
                a: 34.8,
                b: 55.2,
            },
        ),
        (
            "D06".into(),
            [175, 54, 60],
            [174, 56, 61],
            Lab {
                l: 42.1,
                a: 53.4,
                b: 28.2,
            },
            Lab {
                l: 42.3,
                a: 52.8,
                b: 27.9,
            },
        ),
        (
            "D07".into(),
            [231, 199, 31],
            [231, 198, 34],
            Lab {
                l: 81.7,
                a: 4.0,
                b: 79.8,
            },
            Lab {
                l: 81.6,
                a: 4.3,
                b: 79.1,
            },
        ),
        (
            "D08".into(),
            [243, 243, 242],
            [242, 243, 242],
            Lab {
                l: 96.5,
                a: -0.4,
                b: 1.2,
            },
            Lab {
                l: 96.4,
                a: -0.3,
                b: 1.1,
            },
        ),
        (
            "D09".into(),
            [200, 200, 200],
            [200, 200, 199],
            Lab {
                l: 81.2,
                a: -0.6,
                b: -0.3,
            },
            Lab {
                l: 81.1,
                a: -0.5,
                b: -0.1,
            },
        ),
        (
            "D10".into(),
            [160, 160, 160],
            [160, 161, 160],
            Lab {
                l: 66.7,
                a: -0.7,
                b: -0.5,
            },
            Lab {
                l: 66.8,
                a: -0.6,
                b: -0.4,
            },
        ),
        (
            "D11".into(),
            [122, 122, 121],
            [122, 122, 122],
            Lab {
                l: 50.8,
                a: -0.1,
                b: -0.2,
            },
            Lab {
                l: 50.9,
                a: -0.2,
                b: -0.3,
            },
        ),
        (
            "D12".into(),
            [52, 52, 52],
            [53, 52, 52],
            Lab {
                l: 20.5,
                a: -0.1,
                b: -0.2,
            },
            Lab {
                l: 20.8,
                a: 0.0,
                b: -0.1,
            },
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preset_oled_printer_and_mock_replay_work_end_to_end() {
        let mut state = AppState::default();
        state.reduce(Action::ApplyDisplayPreset(DisplayPreset::PrintSoftProofD50));
        state.reduce(Action::ToggleOledGuard);
        let cmd = state.display_args.preview_command_line();
        assert!(cmd.contains("-t5000"));
        assert!(cmd.contains("-b90.0"));
        assert!(cmd.contains("-gL"));
        assert!(cmd.contains("-P0.5,0.5,0.45"));

        state.reduce(Action::ReplayMockInstrument(InstrumentFamily::I1Display));
        assert!(state.connected_instrument.is_some());

        let before = state.printer.completed_rows;
        state.reduce(Action::PrinterSimulateStripPass);
        assert_eq!(state.printer.completed_rows, before + 1);

        state.reduce(Action::SpotSetReference);
        state.reduce(Action::SpotSimulateReading);
        assert!(state.spot.delta_e_to_ref.unwrap() > 0.0);
    }
}
