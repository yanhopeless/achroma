//! Unidirectional state machine covering Display (Calibrate & Uniformity), Printer,
//! Scanner (Corners & Pan), Spot & Spectral (Swatch, CRI, Lux advice), Profiles & 3D LUT,
//! Persistent Settings (`config.toml`), 4-mode Appearance (System/Light/Dark/NeutralGray),
//! 1-Click Auto Calibration Wizard, and Wireless Patch Server/Receiver.

use crate::i18n::Locale;
use achroma_argyll::command::{
    CalQuality, ChartReadArgs, ColProfAlgorithm, ColProfArgs, DispReadArgs, DisplayCalArgs,
    PrintTargArgs, ScanInArgs, SpotReadArgs, TargetGenArgs, ToneCurveTarget, sanitize_argyll_stem,
    sanitize_flag_token,
};
use achroma_argyll::mock::{
    MOCK_COLORMUNKI_DIAL_PROMPT, MOCK_I1DISPLAY_DISPCAL, MOCK_I1PRO_CHARTREAD,
    MOCK_SPYDER_PERMISSION_ERROR, replay_transcript,
};
use achroma_argyll::{
    ArgyllEvent, BinaryAvailability, InstrumentFamily, InstrumentPrompt, SpotReading,
    TuningReading, discover_argyll,
};
use achroma_charts::{CornerQuad, SheetLayoutSpec, compute_sheet_layout};
use achroma_color::{
    DISPLAY_P3_PRIMARIES, Decoded16BitImage, GamutMetrics, IccSummary, Lab, Lut3dSpec, LutIntent,
    LutSourceSpace, PatchVerification, SRGB_PRIMARIES, TargetKind, TargetTemplate, UniformityGrid,
    VerificationReport, VerificationStandard, Xyz, cie_1931_xy_to_1976_uv, compute_gamut_metrics,
    decode_16bit_tiff_bytes, delta_e_2000, detect_patch_outliers_in_quad, estimate_cri_ra_r9,
    inspect_icc_bytes, lab_to_srgb_u8, recommended_nits_for_ambient_lux,
    synthesize_demo_target_16bit, verify::summarize_patches_for_standard,
};
use achroma_hal::{
    CompositorDeployPlan, PlatformCapabilities, build_deploy_plan_for_display,
    bypass_display_calibration, deploy_icc_profile_for_display, detect_platform_capabilities,
    scan_installed_profiles,
};
use achroma_session::{
    AchromaConfig, CalibrationHistoryEntry, CalibrationHistoryLedger, ColProjBundle,
    HtmlReportInput, PrinterColorSpace, default_app_data_dir, render_self_contained_html_report,
    row_index_to_label, utc_now_iso8601,
};
use fluent_bundle::FluentValue;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::Arc;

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
#[serde(rename_all = "snake_case")]
pub enum ThemeMode {
    System,
    Light,
    Dark,
    NeutralGray,
}

impl ThemeMode {
    pub fn parse_str(s: &str) -> Self {
        match s.to_ascii_lowercase().as_str() {
            "light" => Self::Light,
            "dark" => Self::Dark,
            "neutral_gray" | "neutral" => Self::NeutralGray,
            _ => Self::System,
        }
    }

    pub fn slug(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::Light => "light",
            Self::Dark => "dark",
            Self::NeutralGray => "neutral_gray",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AutoCalStage {
    Idle,
    RunningDispcal,
    WaitingOsdConfirm,
    RunningDispread,
    RunningColprof,
    RunningProfcheck,
    Deploying,
    Completed,
    Failed(String),
}

impl AutoCalStage {
    pub fn slug(&self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::RunningDispcal => "dispcal",
            Self::WaitingOsdConfirm => "osd_confirm",
            Self::RunningDispread => "dispread",
            Self::RunningColprof => "colprof",
            Self::RunningProfcheck => "profcheck",
            Self::Deploying => "deploying",
            Self::Completed => "completed",
            Self::Failed(_) => "failed",
        }
    }

    pub fn is_running(&self) -> bool {
        !matches!(self, Self::Idle | Self::Completed | Self::Failed(_))
    }

    pub fn step_index(&self) -> u8 {
        match self {
            Self::Idle => 0,
            Self::RunningDispcal | Self::WaitingOsdConfirm => 1,
            Self::RunningDispread => 2,
            Self::RunningColprof => 3,
            Self::RunningProfcheck => 4,
            Self::Deploying | Self::Completed => 5,
            Self::Failed(_) => 0,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DisplayPreset {
    SrgbD65,
    DisplayP3,
    PrintSoftProofD50,
    NativeProfileOnly,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ShellOverride {
    Auto,
    WindowsFluent2,
    MacOsHig,
    LinuxLibadwaita,
    AndroidPhone,
    AndroidTablet,
}

impl ShellOverride {
    pub fn from_env() -> Self {
        match std::env::var("ACHROMA_SHELL_PREVIEW")
            .unwrap_or_default()
            .to_ascii_lowercase()
            .as_str()
        {
            "windows" | "fluent" => Self::WindowsFluent2,
            "macos" | "hig" => Self::MacOsHig,
            "linux" | "adwaita" => Self::LinuxLibadwaita,
            "android" | "android-phone" => Self::AndroidPhone,
            "android-tablet" | "tablet" => Self::AndroidTablet,
            _ => Self::Auto,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SettingsTab {
    General,
    Targets,
    Runtime,
    About,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PrinterState {
    pub project_name: String,
    pub color_space: PrinterColorSpace,
    pub instrument_code: String,
    pub paper_size: String,
    pub total_patches: u32,
    pub cmyk_ink_limit: u32,
    pub fwa_compensation: bool,
    pub illuminant: String,
    pub layout: SheetLayoutSpec,
    pub completed_rows: u32,
    pub failed_row: Option<u32>,
    pub audio_cue_enabled: bool,
    pub white_tile_calibrated: bool,
    pub last_status_note: Option<String>,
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
            cmyk_ink_limit: 280,
            fwa_compensation: false,
            illuminant: "D50".to_owned(),
            layout,
            completed_rows: 0,
            failed_row: None,
            audio_cue_enabled: true,
            white_tile_calibrated: false,
            last_status_note: None,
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

    pub fn targen_args(&self) -> TargetGenArgs {
        let cs_flag = match self.color_space {
            PrinterColorSpace::Rgb => "-d2",
            PrinterColorSpace::Cmyk => "-d4",
            PrinterColorSpace::Grayscale => "-d0",
        };
        TargetGenArgs {
            color_space_flag: cs_flag.to_owned(),
            total_patches: self.total_patches,
            gray_steps: 32,
            total_ink_limit: (self.color_space == PrinterColorSpace::Cmyk)
                .then_some(self.cmyk_ink_limit),
            output_stem: self.project_name.clone(),
        }
    }

    pub fn targen_cli(&self) -> String {
        self.targen_args().preview_command_line()
    }

    pub fn printtarg_args(&self) -> PrintTargArgs {
        PrintTargArgs {
            instrument_flag: self.instrument_code.clone(),
            paper_size: self.paper_size.clone(),
            tiff_dpi: 300,
            stem: self.project_name.clone(),
        }
    }

    pub fn printtarg_cli(&self) -> String {
        self.printtarg_args().preview_command_line()
    }

    pub fn chartread_args(&self) -> ChartReadArgs {
        ChartReadArgs {
            resume_partial: self.completed_rows > 0,
            patch_mode: false,
            stem: self.project_name.clone(),
        }
    }

    pub fn chartread_cli(&self) -> String {
        self.chartread_args().preview_command_line()
    }

    pub fn colprof_args(&self) -> ColProfArgs {
        ColProfArgs {
            algorithm: ColProfAlgorithm::LabLut,
            quality: CalQuality::High,
            description: format!("{} ({})", self.project_name, self.paper_size),
            fwa_compensation: self.fwa_compensation,
            illuminant: self.illuminant.clone(),
            input_stem: self.project_name.clone(),
        }
    }

    pub fn colprof_cli(&self) -> String {
        self.colprof_args().preview_command_line()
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

    pub fn load_from_bundle(&mut self, bundle: &ColProjBundle) {
        self.project_name = sanitize_argyll_stem(&bundle.manifest.name, "printer_project");
        if let Some(cs) = bundle.manifest.color_space {
            self.color_space = cs;
        }
        if let Some(paper) = &bundle.manifest.paper_size {
            self.paper_size = sanitize_flag_token(paper, "A4");
        }
        if let Some(sp) = &bundle.manifest.strip_progress {
            let pages = sp.pages.clamp(1, 64);
            let rows = sp.total_rows.clamp(1, 200);
            let cols = sp.cols_per_row.clamp(1, 200);
            let total_patches = rows
                .saturating_mul(cols)
                .saturating_mul(pages)
                .clamp(24, 16384);
            self.total_patches = total_patches;
            self.layout = SheetLayoutSpec {
                pages,
                rows_per_page: rows,
                cols_per_row: cols,
                total_patches,
            };
            self.completed_rows = (sp.completed_rows.len() as u32).min(rows.saturating_mul(pages));
            self.failed_row = sp
                .failed_row
                .as_deref()
                .and_then(|label| (0..rows).find(|&idx| row_index_to_label(idx) == label));
        }
    }
}

/// Interactive 16-bit scanner image viewport + 4-corner fiducial alignment + pan mode state.
#[derive(Debug, Clone)]
pub struct ScannerCanvasState {
    pub target_kind: TargetKind,
    pub inner_shrink: f32,
    pub zoom: f32,
    pub pan_u: f32,
    pub pan_v: f32,
    /// When `true`, dragging pans the zoomed viewport; when `false`, dragging moves corner fiducials.
    pub pan_mode: bool,
    pub corners_norm: [(f32, f32); 4],
    pub active_corner: Option<usize>,
    pub dragging_corner: bool,
    pub flagged_patches: Vec<String>,
    pub image_path: Option<PathBuf>,
    pub ref_path: Option<PathBuf>,
    pub image: Arc<Decoded16BitImage>,
}

impl PartialEq for ScannerCanvasState {
    fn eq(&self, other: &Self) -> bool {
        self.target_kind == other.target_kind
            && self.inner_shrink == other.inner_shrink
            && self.zoom == other.zoom
            && self.pan_u == other.pan_u
            && self.pan_v == other.pan_v
            && self.pan_mode == other.pan_mode
            && self.corners_norm == other.corners_norm
            && self.active_corner == other.active_corner
            && self.dragging_corner == other.dragging_corner
            && self.flagged_patches == other.flagged_patches
            && self.image_path == other.image_path
            && self.ref_path == other.ref_path
            && Arc::ptr_eq(&self.image, &other.image)
    }
}

impl Default for ScannerCanvasState {
    fn default() -> Self {
        let image = Arc::new(synthesize_demo_target_16bit(720, 480));
        let mut s = Self {
            target_kind: TargetKind::It872Reflective,
            inner_shrink: 0.80,
            zoom: 1.0,
            pan_u: 0.5,
            pan_v: 0.5,
            pan_mode: false,
            corners_norm: [
                (0.0625, 0.0714),
                (0.9375, 0.0714),
                (0.9375, 0.9286),
                (0.0625, 0.9286),
            ],
            active_corner: None,
            dragging_corner: false,
            flagged_patches: Vec::new(),
            image_path: None,
            ref_path: None,
            image,
        };
        s.recompute_outliers();
        s
    }
}

impl ScannerCanvasState {
    pub fn reset_view_and_corners(&mut self) {
        self.zoom = 1.0;
        self.pan_u = 0.5;
        self.pan_v = 0.5;
        self.pan_mode = false;
        self.corners_norm = [
            (0.0625, 0.0714),
            (0.9375, 0.0714),
            (0.9375, 0.9286),
            (0.0625, 0.9286),
        ];
        self.active_corner = None;
        self.dragging_corner = false;
        self.recompute_outliers();
    }

    pub fn recompute_outliers(&mut self) {
        let tmpl = TargetTemplate::build(self.target_kind, self.inner_shrink);
        let outliers = detect_patch_outliers_in_quad(
            &tmpl,
            self.corners_norm,
            &self.image.rgb16,
            self.image.width,
            self.image.height,
            4.0,
        );
        self.flagged_patches = outliers.into_iter().take(12).map(|o| o.patch_id).collect();
    }

    pub fn viewport_norm_rect(&self) -> (f32, f32, f32, f32) {
        let span = (1.0 / self.zoom.clamp(1.0, 6.0)).clamp(0.15, 1.0);
        let half = span * 0.5;
        let cu = self.pan_u.clamp(half, 1.0 - half);
        let cv = self.pan_v.clamp(half, 1.0 - half);
        (cu - half, cv - half, span, span)
    }

    pub fn corners_in_viewport(&self, canvas_w: f32, canvas_h: f32) -> CornerQuad {
        let (u0, v0, su, sv) = self.viewport_norm_rect();
        let map = |(u, v): (f32, f32)| -> (f32, f32) {
            (((u - u0) / su) * canvas_w, ((v - v0) / sv) * canvas_h)
        };
        CornerQuad {
            top_left: map(self.corners_norm[0]),
            top_right: map(self.corners_norm[1]),
            bottom_right: map(self.corners_norm[2]),
            bottom_left: map(self.corners_norm[3]),
        }
    }

    pub fn viewport_to_norm(&self, px: f32, py: f32, canvas_w: f32, canvas_h: f32) -> (f32, f32) {
        let (u0, v0, su, sv) = self.viewport_norm_rect();
        let u = (u0 + (px / canvas_w.max(1.0)) * su).clamp(0.0, 1.0);
        let v = (v0 + (py / canvas_h.max(1.0)) * sv).clamp(0.0, 1.0);
        (u, v)
    }

    pub fn load_decoded_image(&mut self, decoded: Decoded16BitImage, path: Option<PathBuf>) {
        self.image_path = path;
        self.image = Arc::new(decoded);
        self.reset_view_and_corners();
    }

    pub fn scanin_cli(&self, cht_path: &Path, output_ti3: &Path) -> String {
        let tiff = self
            .image_path
            .clone()
            .unwrap_or_else(|| PathBuf::from(&self.image.label));
        let ref_file = self
            .ref_path
            .clone()
            .unwrap_or_else(|| PathBuf::from("reference.txt"));
        ScanInArgs {
            tiff_path: tiff,
            cht_path: cht_path.to_path_buf(),
            ref_path: ref_file,
            output_ti3: output_ti3.to_path_buf(),
            diagnostic_image: Some(output_ti3.with_extension("diag.tif")),
        }
        .preview_command_line()
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SpotState {
    pub ambient_mode: bool,
    pub continuous_mode: bool,
    pub current: SpotReading,
    pub reference_lab: Option<Lab>,
    pub delta_e_to_ref: Option<f64>,
    pub spectrum: Vec<(f32, f32)>,
}

impl Default for SpotState {
    fn default() -> Self {
        Self {
            ambient_mode: false,
            continuous_mode: false,
            current: SpotReading {
                xyz: [114.20, 120.10, 130.80],
                lab: [99.80, -0.21, 0.45],
                cct_kelvin: Some(6510.0),
                lux: Some(185.0),
                cri_ra: None,
                cri_r9: None,
                tlci: None,
                duv: None,
            },
            reference_lab: None,
            delta_e_to_ref: None,
            spectrum: vec![
                (380.0, 0.04),
                (415.0, 0.14),
                (452.0, 0.94),
                (485.0, 0.36),
                (525.0, 0.62),
                (565.0, 0.56),
                (615.0, 0.86),
                (632.0, 1.00),
                (670.0, 0.38),
                (715.0, 0.08),
            ],
        }
    }
}

impl SpotState {
    pub fn spotread_args(
        &self,
        ccss_path: Option<PathBuf>,
        mode_flag: Option<char>,
    ) -> SpotReadArgs {
        SpotReadArgs {
            ambient: self.ambient_mode,
            spectral: true,
            display_mode: (!self.ambient_mode).then(|| mode_flag.unwrap_or('l')),
            ccss_path,
            measure_cri_tlci: true,
            high_res: false,
        }
    }

    pub fn cli_preview(&self) -> String {
        self.spotread_args(None, Some('l')).preview_command_line()
    }

    pub fn xy(&self) -> (f64, f64) {
        let xyz = Xyz {
            x: self.current.xyz[0],
            y: self.current.xyz[1],
            z: self.current.xyz[2],
        };
        xyz.to_xy().map(|p| (p.x, p.y)).unwrap_or((0.3127, 0.3290))
    }

    pub fn uv(&self) -> (f64, f64) {
        let (x, y) = self.xy();
        cie_1931_xy_to_1976_uv(achroma_color::Xy { x, y })
    }

    pub fn cri_ra_r9(&self) -> (f64, f64) {
        if let (Some(ra), Some(r9)) = (self.current.cri_ra, self.current.cri_r9) {
            return (ra, r9);
        }
        let (est_ra, est_r9) =
            estimate_cri_ra_r9(&self.spectrum, self.current.cct_kelvin.unwrap_or(6500.0));
        (
            self.current.cri_ra.unwrap_or(est_ra),
            self.current.cri_r9.unwrap_or(est_r9),
        )
    }

    pub fn measured_swatch_rgb(&self) -> [u8; 3] {
        lab_to_srgb_u8(Lab {
            l: self.current.lab[0],
            a: self.current.lab[1],
            b: self.current.lab[2],
        })
    }

    pub fn reference_swatch_rgb(&self) -> Option<[u8; 3]> {
        self.reference_lab.map(lab_to_srgb_u8)
    }

    pub fn recommended_display_nits(&self) -> f32 {
        recommended_nits_for_ambient_lux(self.current.lux.unwrap_or(160.0))
    }
}

/// Real parsed ICC inspector & dual-ICC comparison state.
#[derive(Debug, Clone, PartialEq)]
pub struct ProfileInspectorState {
    pub selected_path: Option<PathBuf>,
    pub selected_bytes: Option<Vec<u8>>,
    pub selected_label: String,
    pub selected: IccSummary,
    pub compare_label: Option<String>,
    pub compare: Option<IccSummary>,
}

impl Default for ProfileInspectorState {
    fn default() -> Self {
        let p3 = builtin_display_p3_summary();
        let srgb = builtin_srgb_summary();
        Self {
            selected_path: None,
            selected_bytes: moxcms::ColorProfile::new_display_p3().encode().ok(),
            selected_label: "Built-in Display P3".to_owned(),
            selected: p3,
            compare_label: Some("Built-in sRGB".to_owned()),
            compare: Some(srgb),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WaylandPatchUiState {
    pub open: bool,
    pub fullscreen: bool,
    pub ten_bit_active: bool,
    pub cm_identity_active: bool,
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub status_detail: String,
}

impl Default for WaylandPatchUiState {
    fn default() -> Self {
        Self {
            open: false,
            fullscreen: false,
            ten_bit_active: false,
            cm_identity_active: false,
            r: 0.85,
            g: 0.85,
            b: 0.85,
            status_detail: String::new(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WirelessPatchUiState {
    pub running: bool,
    pub lan_url: String,
    pub sequence: u64,
    pub r: f32,
    pub g: f32,
    pub b: f32,
    pub window_scale: f32,
    pub receiver_url: String,
    pub receiver_active: bool,
    pub receiver_r: f32,
    pub receiver_g: f32,
    pub receiver_b: f32,
    pub receiver_scale: f32,
    pub receiver_seq: u64,
    pub receiver_status: String,
}

impl Default for WirelessPatchUiState {
    fn default() -> Self {
        Self {
            running: false,
            lan_url: String::new(),
            sequence: 0,
            r: 0.85,
            g: 0.85,
            b: 0.85,
            window_scale: 0.10,
            receiver_url: String::new(),
            receiver_active: false,
            receiver_r: 0.5,
            receiver_g: 0.5,
            receiver_b: 0.5,
            receiver_scale: 0.12,
            receiver_seq: 0,
            receiver_status: String::new(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SpotReadingState {
    Preview,
    FreshEmissive,
    Unavailable,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AppState {
    pub data_dir: PathBuf,
    pub config: AchromaConfig,
    pub route: Route,
    pub display_subtab: String,
    pub profiles_subtab: String,
    pub locale: Locale,
    /// Explicit 4-mode appearance (`System | Light | Dark | NeutralGray`). Switching tabs NEVER alters this.
    pub theme_mode: ThemeMode,
    /// Reported by each OS shell so charts automatically match OS Light/Dark when `theme_mode == System`.
    pub system_is_dark: bool,
    pub neutral_gray_locked: bool,
    pub oled_panel_guard: bool,
    pub cie_use_uv_1976: bool,
    pub vcgt_tray_guard_active: bool,
    pub show_terminal_drawer: bool,
    pub tuning_hud_open: bool,
    pub settings_window_open: bool,
    pub linux_prefs_modal_open: bool,
    pub sidebar_collapsed: bool,
    pub macos_inspector_open: bool,
    pub settings_tab: SettingsTab,
    pub shell_override: ShellOverride,
    pub selected_display_index: usize,
    pub preset: DisplayPreset,
    pub display_args: DisplayCalArgs,
    /// `0` means automatic by quality (Low=24, Medium=48, High=128); otherwise explicit patch count.
    pub display_patch_count: u32,
    pub display_colprof_algorithm: ColProfAlgorithm,
    pub verification_standard: VerificationStandard,
    /// When `true`, Auto Calibration generates and reads an independent validation chart before `profcheck`.
    pub independent_verification: bool,
    pub auto_cal_stage: AutoCalStage,
    pub skip_osd_tuning: bool,
    pub auto_deploy_on_pass: bool,
    pub tuning_is_live: bool,
    pub spot_is_live: bool,
    pub scanner_is_demo: bool,
    pub uniformity: UniformityGrid,
    pub uniformity_demo: bool,
    spot_reading_state: SpotReadingState,
    pub lut3d: Lut3dSpec,
    pub ccmx_summary: Option<String>,
    pub active_job_dir: Option<PathBuf>,
    pub patch_progress: Option<(u32, u32)>,
    pub active_prompt: Option<String>,
    pub argyll_status: BinaryAvailability,
    pub connected_instrument: Option<(String, InstrumentFamily)>,
    pub live_tuning: TuningReading,
    pub verification: VerificationReport,
    pub verified_display: achroma_color::cgats::DisplayMeasurements,
    pub gamut_metrics: GamutMetrics,
    pub installed_profiles: Vec<PathBuf>,
    pub profile_inspector: ProfileInspectorState,
    pub history_ledger: CalibrationHistoryLedger,
    pub last_notice: Option<String>,
    pub raw_pty_log: Vec<String>,
    pub printer: PrinterState,
    pub scanner: ScannerCanvasState,
    pub spot: SpotState,
    pub wireless: WirelessPatchUiState,
    pub wayland_patch: WaylandPatchUiState,
    pub capabilities: PlatformCapabilities,
}

impl Default for AppState {
    fn default() -> Self {
        Self::new_with_data_dir(None)
    }
}

impl AppState {
    pub fn new_with_data_dir(override_dir: Option<PathBuf>) -> Self {
        let data_dir = default_app_data_dir(override_dir.as_deref());
        let config = AchromaConfig::load_or_default(&data_dir);
        let capabilities = detect_platform_capabilities();
        let installed_profiles = scan_installed_profiles(&capabilities.profile_search_dirs);
        let custom_argyll = config.custom_argyll_dir.as_deref().map(Path::new);
        let argyll_status = discover_argyll(custom_argyll);

        let gamut_metrics = compute_gamut_metrics(&DISPLAY_P3_PRIMARIES);

        let mut profile_inspector = ProfileInspectorState::default();
        for candidate in &installed_profiles {
            if let Ok(bytes) = std::fs::read(candidate)
                && achroma_color::icc::can_build_rgb_display_transform(&bytes)
                && let Ok(parsed) = inspect_icc_bytes(&bytes)
            {
                let name = filename_or_full(candidate);
                profile_inspector.selected_path = Some(candidate.clone());
                profile_inspector.selected_bytes = Some(bytes);
                profile_inspector.selected_label = name;
                profile_inspector.selected = parsed;
                break;
            }
        }

        let selected_display_index = config
            .preferred_display_connector
            .as_deref()
            .and_then(|conn| {
                capabilities
                    .displays
                    .iter()
                    .position(|d| d.connector == conn)
            })
            .unwrap_or(0);

        let ledger_path = data_dir.join("history.toml");
        let history_ledger = CalibrationHistoryLedger::load_or_default(&ledger_path);

        let mut display_args = DisplayCalArgs {
            display_index: capabilities
                .displays
                .get(selected_display_index)
                .map(|d| d.index)
                .unwrap_or(1),
            white_point_kelvin: Some(config.default_white_point_k),
            white_point_xy: None,
            white_level_nits: Some(config.default_luminance_nits),
            tone_curve: parse_tone_curve(&config.default_tone_curve),
            quality: parse_quality(&config.default_quality),
            patch_scale: if config.oled_panel_guard { 0.45 } else { 1.0 },
            black_background: true,
            ..Default::default()
        };
        if capabilities.wayland.active {
            display_args.web_port = Some(config.wayland_dweb_port);
        }

        let locale = if config.locale.eq_ignore_ascii_case("en-US") {
            Locale::EnUs
        } else {
            Locale::ZhCn
        };

        let theme_mode = if config.neutral_gray_locked && config.theme_mode == "system" {
            ThemeMode::NeutralGray
        } else {
            ThemeMode::parse_str(&config.theme_mode)
        };

        let wireless = WirelessPatchUiState {
            window_scale: if config.oled_panel_guard { 0.10 } else { 0.25 },
            receiver_url: config.wireless_receiver_url.clone(),
            ..Default::default()
        };

        Self {
            data_dir,
            locale,
            theme_mode,
            system_is_dark: false,
            neutral_gray_locked: theme_mode == ThemeMode::NeutralGray,
            oled_panel_guard: config.oled_panel_guard,
            cie_use_uv_1976: config.cie_use_uv_1976,
            vcgt_tray_guard_active: config.vcgt_tray_guard_active
                && capabilities.supports_vcgt_tray_guard,
            skip_osd_tuning: config.skip_osd_tuning,
            auto_deploy_on_pass: config.auto_deploy_on_pass,
            config,
            route: Route::Display,
            display_subtab: "calibrate".to_owned(),
            profiles_subtab: "inspector".to_owned(),
            show_terminal_drawer: false,
            tuning_hud_open: false,
            settings_window_open: false,
            linux_prefs_modal_open: false,
            sidebar_collapsed: false,
            macos_inspector_open: true,
            settings_tab: SettingsTab::General,
            shell_override: ShellOverride::from_env(),
            selected_display_index,
            preset: DisplayPreset::SrgbD65,
            display_args,
            display_patch_count: 0,
            display_colprof_algorithm: ColProfAlgorithm::CurvesMatrix,
            verification_standard: VerificationStandard::Iso12646,
            independent_verification: false,
            auto_cal_stage: AutoCalStage::Idle,
            tuning_is_live: false,
            spot_is_live: false,
            scanner_is_demo: true,
            uniformity: UniformityGrid::default(),
            uniformity_demo: false,
            spot_reading_state: SpotReadingState::Preview,
            lut3d: Lut3dSpec::default(),
            ccmx_summary: None,
            active_job_dir: None,
            patch_progress: None,
            active_prompt: None,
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
            verification: VerificationReport::default(),
            verified_display: Default::default(),
            gamut_metrics,
            installed_profiles,
            profile_inspector,
            history_ledger,
            last_notice: None,
            raw_pty_log: vec![
                "achroma: ready. Waiting for ArgyllCMS PTY session or mock replay.".to_owned(),
            ],
            printer: PrinterState::default(),
            scanner: ScannerCanvasState::default(),
            spot: SpotState::default(),
            wireless,
            wayland_patch: WaylandPatchUiState::default(),
            capabilities,
        }
    }

    pub fn jobs_root_dir(&self) -> PathBuf {
        self.config
            .custom_jobs_dir
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| self.data_dir.join("jobs"))
    }

    pub fn history_ledger_path(&self) -> PathBuf {
        self.data_dir.join("history.toml")
    }

    pub fn resolved_display_patch_count(&self) -> (u32, u32) {
        if self.display_patch_count >= 16 {
            let p = self.display_patch_count.clamp(16, 1024);
            let gray = (p / 4).clamp(8, 64);
            return (p, gray);
        }
        match self.display_args.quality {
            CalQuality::Low => (24, 8),
            CalQuality::Medium => (48, 12),
            CalQuality::High => (128, 24),
        }
    }

    pub fn persist_config(&self) {
        let _ = self.config.save(&self.data_dir);
    }

    pub fn dispread_args(&self, cal_file: Option<PathBuf>, ti1_stem: String) -> DispReadArgs {
        DispReadArgs {
            display_index: self.display_args.display_index,
            mode_flag: self.display_args.mode_flag,
            cal_file,
            ccss_path: self.display_args.ccss_path.clone(),
            patch_scale: self.display_args.patch_scale,
            black_background: self.display_args.black_background,
            web_port: self.display_args.web_port,
            ti1_stem,
        }
    }

    pub fn display_colprof_args(&self, stem: String) -> ColProfArgs {
        ColProfArgs {
            algorithm: self.display_colprof_algorithm,
            quality: self.display_args.quality,
            description: format!(
                "{} {}K",
                self.primary_display_name(),
                self.display_args.white_point_kelvin.unwrap_or(6500)
            ),
            fwa_compensation: false,
            // -i forces spectral processing, but display colorimeters return XYZ.
            illuminant: String::new(),
            input_stem: stem,
        }
    }
}

#[derive(Debug, Clone)]
pub enum Action {
    Navigate(Route),
    SetDisplaySubtab(String),
    SetProfilesSubtab(String),
    ToggleLocale,
    SetThemeMode(ThemeMode),
    SetSystemDarkMode(bool),
    ToggleNeutralGrayLock,
    ToggleOledGuard,
    ToggleCieMode,
    ToggleTerminalDrawer,
    ToggleVcgtGuard,
    ToggleSidebarCollapsed,
    ToggleMacOsInspector,
    SetTuningHudOpen(bool),
    SetSettingsWindowOpen(bool),
    SetLinuxPrefsModalOpen(bool),
    SetSettingsTab(SettingsTab),
    SetShellOverride(ShellOverride),
    // Display targets & multi-display & wizard
    SelectDisplay(usize),
    ApplyDisplayPreset(DisplayPreset),
    SetDisplayWhitePoint(Option<u32>),
    SetDisplayWhiteXy(Option<(f64, f64)>),
    SetDisplayLuminance(Option<f32>),
    SetDisplayToneCurve(ToneCurveTarget),
    SetDisplayCustomGamma(f32),
    SetDisplayQuality(CalQuality),
    SetDisplayModeFlag(Option<char>),
    SetDisplayPatchCount(u32),
    SetDisplayColprofAlgorithm(ColProfAlgorithm),
    SetVerificationStandard(VerificationStandard),
    SetIndependentVerification(bool),
    ExecuteCalibrationBypass,
    SetDisplayCcssPath(Option<PathBuf>),
    SetCcmxSummary(Option<String>),
    SetActiveJobDir(Option<PathBuf>),
    SetSkipOsdTuning(bool),
    SetAutoDeployOnPass(bool),
    SetAutoCalStage(AutoCalStage),
    // Display uniformity
    SetUniformityGridSize(u8),
    UniformitySelectCell {
        row: u8,
        col: u8,
    },
    UniformityMeasureSelectedCell,
    UniformityPopulateDemo,
    UniformityReset,
    // 3D LUT (.cube)
    SetLutSourceSpace(LutSourceSpace),
    SetLutGridSize(u8),
    SetLutIntent(LutIntent),
    // Settings & persistence
    SetCustomArgyllDir(Option<String>),
    SetCustomJobsDir(Option<String>),
    SetWaylandDwebPort(u16),
    SaveDefaultTargetsFromCurrent,
    ResetConfigToDefaults,
    // Argyll runtime & history
    ApplyArgyllEvent(ArgyllEvent),
    ReplayMockInstrument(InstrumentFamily),
    SendRawTerminalKey(String),
    RescanEnvironment,
    RecordCalibrationSnapshot,
    SetNotice(Option<String>),
    // Printer actions
    SetPrinterProjectName(String),
    SetPrinterPatchCount(u32),
    SetPrinterColorSpace(PrinterColorSpace),
    SetPrinterPaperSize(String),
    SetPrinterInstrument(String),
    SetPrinterFwa(bool),
    SetPrinterIlluminant(String),
    SetPrinterInkLimit(u32),
    PrinterSelectRowForRescan(u32),
    PrinterSimulateStripPass,
    PrinterSimulateStripSpeedError,
    PrinterCalibrateWhiteTile,
    PrinterLoadBundle(Box<ColProjBundle>),
    // Scanner actions
    SetScannerTarget(TargetKind),
    AdjustScannerShrink(f32),
    ScannerZoomBy(f32),
    ScannerSetPanMode(bool),
    ScannerPanBy {
        du: f32,
        dv: f32,
    },
    ScannerResetView,
    ScannerSelectCorner(Option<usize>),
    ScannerMoveCorner {
        index: usize,
        u: f32,
        v: f32,
        dragging: bool,
    },
    ScannerEndDrag,
    ScannerLoadTiffBytes {
        path: Option<PathBuf>,
        label: String,
        bytes: Vec<u8>,
    },
    SetScannerRefPath(PathBuf),
    // Spot actions
    SpotToggleAmbient,
    SpotToggleContinuous,
    SpotSetReference,
    SpotSimulateReading,
    ApplyRecommendedLuminance,
    // ICC Inspector actions
    SelectSystemProfile(PathBuf),
    InspectProfileBytes {
        path: Option<PathBuf>,
        label: String,
        bytes: Vec<u8>,
        as_compare: bool,
    },
    SetCompareBuiltinP3,
    SetCompareBuiltinSrgb,
    ClearCompareProfile,
    DeploySelectedProfile,
    // Native Wayland patch surface & `-dweb` bridge actions
    ToggleWaylandWebBridge,
    ToggleWaylandPatchFullscreen,
    SetWaylandPatchState {
        open: bool,
        ten_bit_active: bool,
        cm_identity_active: bool,
        status_detail: String,
    },
    SetWaylandPatchColor {
        r: f32,
        g: f32,
        b: f32,
    },
    // Wireless patch state sync (server & receiver)
    SetWirelessServerState {
        running: bool,
        lan_url: String,
    },
    SetWirelessPatchColor {
        r: f32,
        g: f32,
        b: f32,
        sequence: u64,
    },
    SetWirelessReceiverUrl(String),
    SetWirelessReceiverActive(bool),
    UpdateWirelessReceiverPatch {
        r: f32,
        g: f32,
        b: f32,
        scale: f32,
        sequence: u64,
        status: String,
    },
}

impl AppState {
    /// Zero-chroma Neutral Dark Gray ONLY when explicitly selected by the user — NEVER flashes dark on tab click!
    pub fn effective_neutral_gray(&self) -> bool {
        self.theme_mode == ThemeMode::NeutralGray
    }

    /// True when scientific charts should render with their Dark palette instead of Light palette.
    pub fn effective_chart_dark(&self) -> bool {
        match self.theme_mode {
            ThemeMode::Light => false,
            ThemeMode::Dark | ThemeMode::NeutralGray => true,
            ThemeMode::System => self.system_is_dark,
        }
    }

    pub fn primary_display_key(&self) -> String {
        display_key_at(&self.capabilities, self.selected_display_index)
    }

    pub fn primary_display_name(&self) -> String {
        display_name_at(&self.capabilities, self.selected_display_index)
    }

    pub fn primary_connector(&self) -> String {
        self.capabilities
            .displays
            .get(self.selected_display_index)
            .or_else(|| self.capabilities.displays.first())
            .map(|d| d.connector.clone())
            .unwrap_or_else(|| "DP-1".to_owned())
    }

    pub fn dispwin_path(&self) -> PathBuf {
        match &self.argyll_status {
            BinaryAvailability::Ready { bin_dir, .. } => {
                achroma_argyll::resolve_tool_path(bin_dir, "dispwin")
            }
            _ => PathBuf::from("dispwin"),
        }
    }

    pub fn execute_calibration_bypass(&mut self) -> bool {
        let outcome = bypass_display_calibration(
            &self.primary_connector(),
            &self.capabilities.wayland,
            self.display_args.display_index,
            &self.dispwin_path(),
        );
        self.last_notice = Some(outcome.message.clone());
        self.push_log(format!(
            "achroma: bypass [{}] -> {}",
            outcome.command_executed, outcome.message
        ));
        outcome.ok
    }

    pub fn current_deploy_plan(&self) -> CompositorDeployPlan {
        let src = self
            .profile_inspector
            .selected_path
            .clone()
            .unwrap_or_else(|| {
                self.capabilities
                    .profile_install_dir
                    .join("display_d65.icc")
            });
        build_deploy_plan_for_display(
            &src,
            &self.primary_connector(),
            &self.capabilities.profile_install_dir,
            &self.capabilities.wayland,
            self.display_args.display_index,
            &self.dispwin_path(),
        )
    }

    pub fn deploy_selected_profile(&mut self) -> bool {
        if let Some(src) = self.profile_inspector.selected_path.clone() {
            let outcome = deploy_icc_profile_for_display(
                &src,
                &self.primary_connector(),
                &self.capabilities.profile_install_dir,
                &self.capabilities.wayland,
                self.display_args.display_index,
                &self.dispwin_path(),
            );
            self.last_notice = Some(outcome.message.clone());
            self.push_log(format!(
                "achroma: deploy [{}] -> {}",
                outcome.command_executed, outcome.message
            ));
            if outcome.ok {
                self.installed_profiles =
                    scan_installed_profiles(&self.capabilities.profile_search_dirs);
            }
            outcome.ok
        } else {
            let plan = self.current_deploy_plan();
            self.last_notice = Some(format!(
                "Select or import an .icc file first. Compositor command: {}",
                plan.apply_command_preview
            ));
            false
        }
    }

    pub fn select_profile(&mut self, path: PathBuf) -> Result<(), String> {
        let bytes =
            std::fs::read(&path).map_err(|e| format!("Cannot read {}: {e}", path.display()))?;
        let summary = inspect_icc_bytes(&bytes)
            .map_err(|e| format!("Cannot inspect {}: {e}", path.display()))?;
        self.verification = VerificationReport::default();
        self.profile_inspector.selected_label = filename_or_full(&path);
        self.profile_inspector.selected_bytes = Some(bytes);
        self.profile_inspector.selected_path = Some(path);
        self.profile_inspector.selected = summary;
        Ok(())
    }

    pub fn build_html_verification_report(&self) -> String {
        let primaries = self
            .profile_inspector
            .selected
            .primaries_xy
            .unwrap_or(DISPLAY_P3_PRIMARIES);
        let now_utc = utc_now_iso8601();
        render_self_contained_html_report(&HtmlReportInput {
            title: "Achroma Display Verification Report",
            display_name: &self.primary_display_name(),
            instrument_name: &self.verified_display.instrument,
            timestamp_utc: &now_utc,
            white_point_cct_k: self.verified_display.white_point_cct_k.unwrap_or_default(),
            luminance_nits: self.verified_display.luminance_nits.unwrap_or_default(),
            measured_primaries: primaries,
            gamut: self.gamut_metrics,
            verification: &self.verification,
        })
    }

    pub fn reduce(&mut self, action: Action) {
        match action {
            Action::Navigate(r) => self.route = r,
            Action::SetDisplaySubtab(tab) => {
                self.display_subtab = if tab == "uniformity" {
                    "uniformity".to_owned()
                } else {
                    "calibrate".to_owned()
                };
            }
            Action::SetProfilesSubtab(tab) => {
                self.profiles_subtab = if tab == "lut3d" {
                    "lut3d".to_owned()
                } else {
                    "inspector".to_owned()
                };
            }
            Action::ToggleLocale => {
                self.locale = self.locale.toggle();
                self.config.locale = match self.locale {
                    Locale::ZhCn => "zh-CN".to_owned(),
                    Locale::EnUs => "en-US".to_owned(),
                };
                self.persist_config();
            }
            Action::SetThemeMode(mode) => {
                self.theme_mode = mode;
                self.neutral_gray_locked = mode == ThemeMode::NeutralGray;
                self.config.theme_mode = mode.slug().to_owned();
                self.config.neutral_gray_locked = self.neutral_gray_locked;
                self.persist_config();
            }
            Action::SetSystemDarkMode(dark) => {
                self.system_is_dark = dark;
            }
            Action::ToggleNeutralGrayLock => {
                let next = if self.theme_mode == ThemeMode::NeutralGray {
                    ThemeMode::System
                } else {
                    ThemeMode::NeutralGray
                };
                self.reduce(Action::SetThemeMode(next));
            }
            Action::ToggleOledGuard => {
                self.oled_panel_guard = !self.oled_panel_guard;
                self.config.oled_panel_guard = self.oled_panel_guard;
                self.display_args.patch_scale = if self.oled_panel_guard { 0.45 } else { 1.0 };
                self.display_args.black_background = true;
                self.wireless.window_scale = if self.oled_panel_guard { 0.10 } else { 0.25 };
                self.persist_config();
            }
            Action::ToggleCieMode => {
                self.cie_use_uv_1976 = !self.cie_use_uv_1976;
                self.config.cie_use_uv_1976 = self.cie_use_uv_1976;
                self.persist_config();
            }
            Action::ToggleTerminalDrawer => self.show_terminal_drawer = !self.show_terminal_drawer,
            Action::ToggleVcgtGuard => {
                self.vcgt_tray_guard_active = !self.vcgt_tray_guard_active;
                self.config.vcgt_tray_guard_active = self.vcgt_tray_guard_active;
                self.persist_config();
            }
            Action::ToggleSidebarCollapsed => self.sidebar_collapsed = !self.sidebar_collapsed,
            Action::ToggleMacOsInspector => self.macos_inspector_open = !self.macos_inspector_open,
            Action::SetTuningHudOpen(open) => self.tuning_hud_open = open,
            Action::SetSettingsWindowOpen(open) => self.settings_window_open = open,
            Action::SetLinuxPrefsModalOpen(open) => self.linux_prefs_modal_open = open,
            Action::SetSettingsTab(tab) => self.settings_tab = tab,
            Action::SetShellOverride(ov) => self.shell_override = ov,
            Action::SelectDisplay(idx) => {
                if idx < self.capabilities.displays.len() {
                    if idx != self.selected_display_index {
                        self.verification = VerificationReport::default();
                        self.reduce(Action::UniformityReset);
                        self.spot_reading_state = SpotReadingState::Unavailable;
                        self.active_job_dir = None;
                    }
                    self.selected_display_index = idx;
                    let d = &self.capabilities.displays[idx];
                    self.display_args.display_index = d.index;
                    self.config.preferred_display_connector = Some(d.connector.clone());
                    self.persist_config();
                }
            }
            Action::ApplyDisplayPreset(preset) => {
                if self.preset != preset {
                    self.verification = VerificationReport::default();
                }
                self.preset = preset;
                self.display_args.white_point_xy = None;
                match preset {
                    DisplayPreset::SrgbD65 => {
                        self.display_args.white_point_kelvin = Some(6500);
                        self.display_args.white_level_nits = Some(120.0);
                        self.display_args.tone_curve = ToneCurveTarget::Gamma22;
                        self.display_args.quality = CalQuality::Medium;
                        self.display_args.output_stem = "display_srgb_d65".to_owned();
                        self.gamut_metrics = compute_gamut_metrics(&SRGB_PRIMARIES);
                    }
                    DisplayPreset::DisplayP3 => {
                        self.display_args.white_point_kelvin = Some(6500);
                        self.display_args.white_level_nits = Some(120.0);
                        self.display_args.tone_curve = ToneCurveTarget::Srgb;
                        self.display_args.quality = CalQuality::Medium;
                        self.display_args.output_stem = "display_p3_d65".to_owned();
                        self.gamut_metrics = compute_gamut_metrics(&DISPLAY_P3_PRIMARIES);
                    }
                    DisplayPreset::PrintSoftProofD50 => {
                        self.display_args.white_point_kelvin = Some(5000);
                        self.display_args.white_level_nits = Some(90.0);
                        self.display_args.tone_curve = ToneCurveTarget::LStar;
                        self.display_args.quality = CalQuality::High;
                        self.display_args.output_stem = "display_softproof_d50".to_owned();
                    }
                    DisplayPreset::NativeProfileOnly => {
                        self.display_args.white_point_kelvin = None;
                        self.display_args.white_level_nits = None;
                        self.display_args.tone_curve = ToneCurveTarget::Native;
                        self.display_args.output_stem = "display_native".to_owned();
                    }
                }
            }
            Action::SetDisplayWhitePoint(k) => {
                self.display_args.white_point_xy = None;
                self.display_args.white_point_kelvin = k.map(|v| v.clamp(3000, 10000));
            }
            Action::SetDisplayWhiteXy(xy) => {
                self.display_args.white_point_xy =
                    xy.map(|(x, y)| (x.clamp(0.15, 0.55), y.clamp(0.15, 0.55)));
            }
            Action::SetDisplayLuminance(nits) => {
                self.display_args.white_level_nits = nits.map(|v| v.clamp(40.0, 1000.0));
            }
            Action::SetDisplayToneCurve(tc) => {
                self.display_args.tone_curve = tc;
            }
            Action::SetDisplayCustomGamma(g) => {
                self.display_args.tone_curve = ToneCurveTarget::CustomGamma(g.clamp(1.0, 3.6));
            }
            Action::SetDisplayQuality(q) => {
                self.display_args.quality = q;
            }
            Action::SetDisplayModeFlag(flag) => {
                self.display_args.mode_flag = flag;
            }
            Action::SetDisplayPatchCount(count) => {
                self.display_patch_count = if count == 0 { 0 } else { count.clamp(16, 1024) };
            }
            Action::SetDisplayColprofAlgorithm(algo) => {
                self.display_colprof_algorithm = algo;
            }
            Action::SetVerificationStandard(std) => {
                self.verification_standard = std;
                if !self.verification.patches.is_empty() {
                    let patches = std::mem::take(&mut self.verification.patches);
                    self.verification = summarize_patches_for_standard(patches, std);
                }
            }
            Action::SetIndependentVerification(enabled) => {
                self.independent_verification = enabled;
            }
            Action::ExecuteCalibrationBypass => {
                self.execute_calibration_bypass();
            }
            Action::SetDisplayCcssPath(path) => {
                self.display_args.ccss_path = path;
            }
            Action::SetCcmxSummary(summary) => {
                self.ccmx_summary = summary;
            }
            Action::SetActiveJobDir(dir) => {
                self.active_job_dir = dir;
            }
            Action::SetSkipOsdTuning(skip) => {
                self.skip_osd_tuning = skip;
                self.config.skip_osd_tuning = skip;
                self.persist_config();
            }
            Action::SetAutoDeployOnPass(auto_deploy) => {
                self.auto_deploy_on_pass = auto_deploy;
                self.config.auto_deploy_on_pass = auto_deploy;
                self.persist_config();
            }
            Action::SetAutoCalStage(stage) => {
                self.auto_cal_stage = stage;
            }
            // Uniformity
            Action::SetUniformityGridSize(side) => {
                let side = if side >= 5 { 5 } else { 3 };
                if self.uniformity.side != side {
                    self.uniformity = UniformityGrid::new(side);
                    self.uniformity_demo = false;
                }
            }
            Action::UniformitySelectCell { row, col } => {
                let max_i = self.uniformity.side.saturating_sub(1);
                self.uniformity.selected_row = row.min(max_i);
                self.uniformity.selected_col = col.min(max_i);
            }
            Action::UniformityMeasureSelectedCell => {
                let preview = self.spot_reading_state == SpotReadingState::Preview;
                if self.spot_reading_state == SpotReadingState::Unavailable
                    || self.spot.ambient_mode
                    || (preview
                        && !self.uniformity_demo
                        && self.uniformity.cells.iter().any(|c| c.measured))
                {
                    self.last_notice = Some(
                        crate::i18n::Localizer::new(self.locale).text("uniformity-need-reading"),
                    );
                    return;
                }
                let r = self.uniformity.selected_row;
                let c = self.uniformity.selected_col;
                if preview {
                    self.uniformity_demo = true;
                } else {
                    self.spot_reading_state = SpotReadingState::Unavailable;
                    if self.uniformity_demo {
                        self.reduce(Action::UniformityReset);
                    }
                }
                let nits = self.spot.current.xyz[1];
                let cct = self
                    .spot
                    .current
                    .cct_kelvin
                    .unwrap_or(self.live_tuning.cct_kelvin);
                let lab = self.spot.current.lab;
                self.uniformity.record_measurement(r, c, nits, cct, lab);
                // Advance cursor cleanly to next cell
                let side = self.uniformity.side;
                let next_idx = ((r as usize * side as usize + c as usize) + 1)
                    % (side as usize * side as usize);
                self.uniformity.selected_row = (next_idx / side as usize) as u8;
                self.uniformity.selected_col = (next_idx % side as usize) as u8;
            }
            Action::UniformityPopulateDemo => {
                self.uniformity_demo = true;
                self.uniformity.populate_reference_sample(
                    self.live_tuning.luminance_nits.max(80.0),
                    self.live_tuning.cct_kelvin.max(5000.0),
                );
            }
            Action::UniformityReset => {
                let side = self.uniformity.side;
                self.uniformity = UniformityGrid::new(side);
                self.uniformity_demo = false;
            }
            // 3D LUT
            Action::SetLutSourceSpace(space) => {
                self.lut3d.source_space = space;
                self.lut3d.title = format!("Achroma_{}_to_Display", space.slug());
            }
            Action::SetLutGridSize(size) => {
                self.lut3d.grid_size = match size {
                    ..=20 => 17,
                    21..=48 => 33,
                    _ => 65,
                };
            }
            Action::SetLutIntent(intent) => {
                self.lut3d.intent = intent;
            }
            // Settings
            Action::SetCustomArgyllDir(dir) => {
                let cleaned = dir.map(|s| s.trim().to_owned()).filter(|s| !s.is_empty());
                self.config.custom_argyll_dir = cleaned.clone();
                self.argyll_status = discover_argyll(cleaned.as_deref().map(Path::new));
                self.persist_config();
            }
            Action::SetCustomJobsDir(dir) => {
                let cleaned = dir.map(|s| s.trim().to_owned()).filter(|s| !s.is_empty());
                if cleaned != self.config.custom_jobs_dir {
                    self.active_job_dir = None;
                }
                self.config.custom_jobs_dir = cleaned;
                self.persist_config();
            }
            Action::SetWaylandDwebPort(port) => {
                let port = port.clamp(1024, 65535);
                self.config.wayland_dweb_port = port;
                if self.display_args.web_port.is_some() {
                    self.display_args.web_port = Some(port);
                }
                self.persist_config();
            }
            Action::SaveDefaultTargetsFromCurrent => {
                self.config.default_white_point_k =
                    self.display_args.white_point_kelvin.unwrap_or(6500);
                self.config.default_luminance_nits =
                    self.display_args.white_level_nits.unwrap_or(120.0);
                self.config.default_tone_curve = tone_curve_to_str(self.display_args.tone_curve);
                self.config.default_quality = quality_to_str(self.display_args.quality).to_owned();
                self.persist_config();
            }
            Action::ResetConfigToDefaults => {
                self.config = AchromaConfig::default();
                self.locale = Locale::ZhCn;
                self.theme_mode = ThemeMode::System;
                self.neutral_gray_locked = false;
                self.oled_panel_guard = false;
                self.cie_use_uv_1976 = false;
                self.skip_osd_tuning = false;
                self.auto_deploy_on_pass = true;
                self.vcgt_tray_guard_active = self.capabilities.supports_vcgt_tray_guard;
                self.selected_display_index = 0;
                self.reduce(Action::UniformityReset);
                self.spot_reading_state = SpotReadingState::Preview;
                self.active_job_dir = None;
                self.verification = VerificationReport::default();
                self.preset = DisplayPreset::SrgbD65;
                self.display_args = DisplayCalArgs {
                    display_index: self.capabilities.displays.first().map_or(1, |d| d.index),
                    ..Default::default()
                };
                if self.capabilities.wayland.active {
                    self.display_args.web_port = Some(self.config.wayland_dweb_port);
                }
                self.wireless.window_scale = 0.25;
                self.wireless.receiver_url.clear();
                self.argyll_status = discover_argyll(None);
                self.persist_config();
                self.last_notice =
                    Some(crate::i18n::Localizer::new(self.locale).text("notice-config-reset"));
            }
            Action::ApplyArgyllEvent(ev) => match ev {
                ArgyllEvent::InstrumentDetected { model, family } => {
                    self.connected_instrument = Some((model, family));
                }
                ArgyllEvent::Prompt(prompt) => {
                    let loc = crate::i18n::Localizer::new(self.locale);
                    let msg = match prompt {
                        InstrumentPrompt::CalibrateWhiteTile => {
                            self.printer.white_tile_calibrated = false;
                            loc.text("prompt-white-tile")
                        }
                        InstrumentPrompt::RotateDial { instruction } => instruction,
                        InstrumentPrompt::InteractiveMenuReady => {
                            if self.auto_cal_stage == AutoCalStage::RunningDispcal
                                && !self.skip_osd_tuning
                            {
                                self.auto_cal_stage = AutoCalStage::WaitingOsdConfirm;
                            }
                            loc.text("prompt-interactive-menu")
                        }
                        InstrumentPrompt::PlaceSensorOnDisplay => loc.text("prompt-place-sensor"),
                        InstrumentPrompt::SensorActionRequired { instruction } => instruction,
                        InstrumentPrompt::ReadyToScanStrip { row_label } => loc.text_with_args(
                            "prompt-ready-strip",
                            &[("row", FluentValue::from(row_label))],
                        ),
                    };
                    self.active_prompt = Some(msg.clone());
                    self.push_log(format!("achroma: [prompt] {msg}"));
                }
                ArgyllEvent::TuningUpdate(reading) => {
                    self.tuning_is_live = true;
                    self.live_tuning = reading;
                }
                ArgyllEvent::SpotUpdate(spot) => {
                    self.spot_is_live = true;
                    self.spot_reading_state = if !self.spot.ambient_mode && spot.lux.is_none() {
                        SpotReadingState::FreshEmissive
                    } else {
                        SpotReadingState::Unavailable
                    };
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
                ArgyllEvent::SpectralUpdate(pairs) => {
                    if !pairs.is_empty() {
                        self.spot.spectrum = pairs;
                    }
                }
                ArgyllEvent::PatchProgress { current, total } => {
                    self.patch_progress = Some((current, total));
                }
                ArgyllEvent::StripAccepted { row_label } => {
                    self.printer.failed_row = None;
                    let total_rows = self
                        .printer
                        .layout
                        .rows_per_page
                        .saturating_mul(self.printer.layout.pages.max(1));
                    if let Some(row_idx) = (0..total_rows)
                        .find(|&idx| row_index_to_label(idx).eq_ignore_ascii_case(&row_label))
                    {
                        self.printer.completed_rows =
                            self.printer.completed_rows.max(row_idx.saturating_add(1));
                    } else if self.printer.completed_rows < total_rows {
                        self.printer.completed_rows += 1;
                    }
                    self.printer.last_status_note = Some(format!("Strip {row_label} accepted"));
                }
                ArgyllEvent::StripError { row_label, reason } => {
                    self.printer.failed_row = Some(self.printer.completed_rows);
                    self.printer.last_status_note =
                        Some(format!("Strip {row_label} failed: {reason}"));
                    self.last_notice = Some(format!("Strip {row_label}: {reason}"));
                }
                ArgyllEvent::VerificationSummary {
                    mean_de,
                    max_de,
                    rms_de,
                    patches,
                } => {
                    let lab = |[l, a, b]: [f64; 3]| Lab { l, a, b };
                    let patches = patches
                        .into_iter()
                        .map(|p| {
                            let target_lab = lab(p.predicted_lab);
                            let measured_lab = lab(p.measured_lab);
                            PatchVerification {
                                id: p.id,
                                target_rgb: lab_to_srgb_u8(target_lab),
                                measured_rgb: lab_to_srgb_u8(measured_lab),
                                target_lab,
                                measured_lab,
                                delta_e_2000: p.delta_e,
                            }
                        })
                        .collect();
                    let std = self.verification_standard;
                    let (mean_lim, max_lim, gray_lim) = std.tolerances();
                    let mut report = summarize_patches_for_standard(patches, std);
                    // Preserve exact Argyll profcheck summary stats before patch-level rounding.
                    report.mean_de = mean_de;
                    report.max_de = max_de;
                    report.rms_de = rms_de;
                    report.passed = !report.patches.is_empty()
                        && mean_de <= mean_lim
                        && max_de <= max_lim
                        && report.gray_max_dc <= gray_lim;
                    if let Some(gamut) = self.profile_inspector.selected.gamut {
                        self.gamut_metrics = gamut;
                    }
                    self.verification = report;
                    self.reduce(Action::RecordCalibrationSnapshot);
                }
                ArgyllEvent::UsbPermissionDenied { detail } => {
                    self.active_prompt = Some(detail.clone());
                    self.last_notice = Some(format!("USB access denied: {detail}"));
                }
                ArgyllEvent::JobFinished { exit_ok } => {
                    self.patch_progress = None;
                    self.active_prompt = None;
                    self.push_log(if exit_ok {
                        "achroma: ArgyllCMS job completed (exit 0).".to_owned()
                    } else {
                        "achroma: ArgyllCMS job exited with non-zero status.".to_owned()
                    });
                }
                ArgyllEvent::RawLine(line) => {
                    self.push_log(line);
                }
            },
            Action::ReplayMockInstrument(family) => {
                let transcript = match family {
                    InstrumentFamily::I1Display => MOCK_I1DISPLAY_DISPCAL,
                    InstrumentFamily::I1Pro => MOCK_I1PRO_CHARTREAD,
                    InstrumentFamily::Spyder => MOCK_SPYDER_PERMISSION_ERROR,
                    _ => MOCK_COLORMUNKI_DIAL_PROMPT,
                };
                for ev in replay_transcript(transcript) {
                    self.reduce(Action::ApplyArgyllEvent(ev));
                }
            }
            Action::SendRawTerminalKey(key) => {
                self.push_log(format!("> [PTY stdin] sent key: {key}"));
            }
            Action::RescanEnvironment => {
                let connector = self.primary_connector();
                self.capabilities = detect_platform_capabilities();
                self.selected_display_index = self
                    .capabilities
                    .displays
                    .iter()
                    .position(|d| d.connector == connector)
                    .unwrap_or(0);
                self.display_args.display_index = self
                    .capabilities
                    .displays
                    .get(self.selected_display_index)
                    .map_or(1, |d| d.index);
                if self.primary_connector() != connector {
                    self.verification = VerificationReport::default();
                    self.reduce(Action::UniformityReset);
                    self.spot_reading_state = SpotReadingState::Unavailable;
                    self.active_job_dir = None;
                }
                self.installed_profiles =
                    scan_installed_profiles(&self.capabilities.profile_search_dirs);
                self.argyll_status =
                    discover_argyll(self.config.custom_argyll_dir.as_deref().map(Path::new));
                self.push_log(
                    "achroma: rescanned HAL displays, USB instruments, ICC dirs, and ArgyllCMS."
                        .to_owned(),
                );
            }
            Action::RecordCalibrationSnapshot => {
                let loc = crate::i18n::Localizer::new(self.locale);
                if self.verification.patches.is_empty() {
                    self.last_notice = Some(loc.text("notice-verify-first"));
                    return;
                }
                let idx = self.history_ledger.entries.len() + 1;
                let entry = CalibrationHistoryEntry {
                    id: format!("run-{idx:03}"),
                    timestamp_utc: utc_now_iso8601(),
                    display_key: self.primary_display_key(),
                    display_name: self.primary_display_name(),
                    instrument: self.verified_display.instrument.clone(),
                    white_point_cct_k: self.verified_display.white_point_cct_k.unwrap_or_default(),
                    luminance_nits: self.verified_display.luminance_nits.unwrap_or_default(),
                    contrast_ratio: self.verified_display.contrast_ratio.unwrap_or_default(),
                    mean_de2000: self.verification.mean_de,
                    p95_de2000: self.verification.p95_de,
                    max_de2000: self.verification.max_de,
                    srgb_coverage_pct: self.gamut_metrics.srgb_coverage_pct,
                    p3_coverage_pct: self.gamut_metrics.p3_coverage_pct,
                    passed: self.verification.passed,
                };
                self.history_ledger.push_entry(entry);
                let ledger_path = self.history_ledger_path();
                self.last_notice = Some(match self.history_ledger.save(&ledger_path) {
                    Ok(()) => loc.text_with_args(
                        "notice-snapshot-saved",
                        &[("index", FluentValue::from(idx))],
                    ),
                    Err(err) => {
                        self.history_ledger.entries.pop();
                        self.push_log(format!("achroma: history save failed: {err}"));
                        format!("Could not save history snapshot: {err}")
                    }
                });
            }
            Action::SetNotice(msg) => self.last_notice = msg,
            // Printer
            Action::SetPrinterProjectName(name) => {
                let safe = sanitize_argyll_stem(name.trim(), "");
                if !safe.is_empty() {
                    self.printer.project_name = safe;
                }
            }
            Action::SetPrinterPatchCount(n) => {
                self.printer.total_patches = n.clamp(24, 4096);
                self.printer.layout = compute_sheet_layout(
                    &self.printer.instrument_code,
                    &self.printer.paper_size,
                    self.printer.total_patches,
                );
                self.printer.completed_rows = 0;
                self.printer.failed_row = None;
            }
            Action::SetPrinterColorSpace(cs) => {
                self.printer.color_space = cs;
            }
            Action::SetPrinterPaperSize(paper) => {
                self.printer.paper_size = paper;
                self.printer.layout = compute_sheet_layout(
                    &self.printer.instrument_code,
                    &self.printer.paper_size,
                    self.printer.total_patches,
                );
                self.printer.completed_rows = 0;
                self.printer.failed_row = None;
            }
            Action::SetPrinterInstrument(inst) => {
                self.printer.instrument_code = inst;
                self.printer.layout = compute_sheet_layout(
                    &self.printer.instrument_code,
                    &self.printer.paper_size,
                    self.printer.total_patches,
                );
                self.printer.completed_rows = 0;
                self.printer.failed_row = None;
            }
            Action::SetPrinterFwa(enabled) => {
                self.printer.fwa_compensation = enabled;
            }
            Action::SetPrinterIlluminant(illum) => {
                self.printer.illuminant = illum;
            }
            Action::SetPrinterInkLimit(lim) => {
                self.printer.cmyk_ink_limit = lim.clamp(160, 400);
            }
            Action::PrinterSelectRowForRescan(row) => {
                let max_r = self.printer.layout.rows_per_page.saturating_sub(1);
                let r = row.min(max_r);
                self.printer.completed_rows = r;
                self.printer.failed_row = None;
                let lbl = row_index_to_label(r);
                self.printer.last_status_note = Some(format!("Selected row {lbl} for re-scan"));
                self.push_log(format!("chartread: positioned strip cursor at row {lbl}"));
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
            Action::PrinterLoadBundle(bundle) => {
                self.printer.load_from_bundle(&bundle);
                self.printer.last_status_note = Some(format!("Loaded {}", bundle.manifest.name));
            }
            // Scanner
            Action::SetScannerTarget(kind) => {
                self.scanner.target_kind = kind;
                self.scanner.recompute_outliers();
            }
            Action::AdjustScannerShrink(delta) => {
                self.scanner.inner_shrink = (self.scanner.inner_shrink + delta).clamp(0.50, 0.95);
                self.scanner.recompute_outliers();
            }
            Action::ScannerZoomBy(factor) => {
                self.scanner.zoom = (self.scanner.zoom * factor).clamp(1.0, 5.0);
                if self.scanner.zoom <= 1.01 {
                    self.scanner.pan_u = 0.5;
                    self.scanner.pan_v = 0.5;
                }
            }
            Action::ScannerSetPanMode(pan_mode) => {
                self.scanner.pan_mode = pan_mode;
            }
            Action::ScannerPanBy { du, dv } => {
                let span = (1.0 / self.scanner.zoom.clamp(1.0, 6.0)).clamp(0.15, 1.0);
                let half = span * 0.5;
                self.scanner.pan_u = (self.scanner.pan_u + du).clamp(half, 1.0 - half);
                self.scanner.pan_v = (self.scanner.pan_v + dv).clamp(half, 1.0 - half);
            }
            Action::ScannerResetView => {
                self.scanner.reset_view_and_corners();
            }
            Action::ScannerSelectCorner(corner) => {
                self.scanner.active_corner = corner;
            }
            Action::ScannerMoveCorner {
                index,
                u,
                v,
                dragging,
            } => {
                if index < 4 {
                    self.scanner.corners_norm[index] = (u.clamp(0.0, 1.0), v.clamp(0.0, 1.0));
                    self.scanner.active_corner = Some(index);
                    self.scanner.dragging_corner = dragging;
                    if !dragging {
                        self.scanner.recompute_outliers();
                    }
                }
            }
            Action::ScannerEndDrag => {
                self.scanner.dragging_corner = false;
                self.scanner.recompute_outliers();
            }
            Action::ScannerLoadTiffBytes { path, label, bytes } => {
                match decode_16bit_tiff_bytes(&label, &bytes) {
                    Ok(decoded) => {
                        self.scanner_is_demo = false;
                        self.scanner.load_decoded_image(decoded, path);
                        self.last_notice = Some(format!("Loaded TIFF: {label}"));
                    }
                    Err(e) => {
                        self.last_notice = Some(format!("TIFF decode error: {e}"));
                    }
                }
            }
            Action::SetScannerRefPath(path) => {
                self.scanner.ref_path = Some(path);
            }
            // Spot
            Action::SpotToggleAmbient => {
                self.spot.ambient_mode = !self.spot.ambient_mode;
                if self.spot_reading_state != SpotReadingState::Preview {
                    self.spot_reading_state = SpotReadingState::Unavailable;
                }
            }
            Action::SpotToggleContinuous => {
                self.spot.continuous_mode = !self.spot.continuous_mode;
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
                let jitter = (self.raw_pty_log.len() % 5) as f64 * 0.25 - 0.5;
                let next = SpotReading {
                    xyz: [113.85 + jitter, 119.60 + jitter * 0.8, 129.90 - jitter],
                    lab: [82.4 + jitter * 2.0, -3.2 + jitter * 4.5, 6.8 - jitter * 3.0],
                    cct_kelvin: Some(6485.0 + jitter * 45.0),
                    lux: Some((190.0 + jitter * 55.0).max(20.0)),
                    cri_ra: None,
                    cri_r9: None,
                    tlci: None,
                    duv: None,
                };
                self.reduce(Action::ApplyArgyllEvent(ArgyllEvent::SpotUpdate(next)));
                self.spot_is_live = false;
                self.spot_reading_state = SpotReadingState::Preview;
            }
            Action::ApplyRecommendedLuminance => {
                let rec = self.spot.recommended_display_nits();
                self.display_args.white_level_nits = Some(rec);
                self.last_notice = Some(crate::i18n::Localizer::new(self.locale).text_with_args(
                    "notice-ambient-applied",
                    &[("nits", FluentValue::from(format!("{rec:.0}")))],
                ));
            }
            // ICC Inspector
            Action::SelectSystemProfile(path) => {
                if let Err(err) = self.select_profile(path) {
                    self.last_notice = Some(err);
                }
            }
            Action::InspectProfileBytes {
                path,
                label,
                bytes,
                as_compare,
            } => match inspect_icc_bytes(&bytes) {
                Ok(summary) => {
                    if as_compare {
                        self.profile_inspector.compare_label = Some(label);
                        self.profile_inspector.compare = Some(summary);
                    } else {
                        self.verification = VerificationReport::default();
                        self.profile_inspector.selected_bytes = Some(bytes);
                        self.profile_inspector.selected_path = path;
                        self.profile_inspector.selected_label = label;
                        self.profile_inspector.selected = summary;
                    }
                }
                Err(e) => {
                    self.last_notice = Some(format!("ICC parse error: {e}"));
                }
            },
            Action::SetCompareBuiltinP3 => {
                self.profile_inspector.compare_label = Some("Built-in Display P3".to_owned());
                self.profile_inspector.compare = Some(builtin_display_p3_summary());
            }
            Action::SetCompareBuiltinSrgb => {
                self.profile_inspector.compare_label = Some("Built-in sRGB".to_owned());
                self.profile_inspector.compare = Some(builtin_srgb_summary());
            }
            Action::ClearCompareProfile => {
                self.profile_inspector.compare_label = None;
                self.profile_inspector.compare = None;
            }
            Action::DeploySelectedProfile => {
                self.deploy_selected_profile();
            }
            // Wayland
            Action::ToggleWaylandWebBridge => {
                self.display_args.web_port = if self.display_args.web_port.is_some() {
                    None
                } else {
                    Some(self.config.wayland_dweb_port)
                };
            }
            Action::ToggleWaylandPatchFullscreen => {
                self.wayland_patch.fullscreen = !self.wayland_patch.fullscreen;
            }
            Action::SetWaylandPatchState {
                open,
                ten_bit_active,
                cm_identity_active,
                status_detail,
            } => {
                self.wayland_patch.open = open;
                self.wayland_patch.ten_bit_active = ten_bit_active;
                self.wayland_patch.cm_identity_active = cm_identity_active;
                self.wayland_patch.status_detail = status_detail;
            }
            Action::SetWaylandPatchColor { r, g, b } => {
                self.wayland_patch.r = r;
                self.wayland_patch.g = g;
                self.wayland_patch.b = b;
            }
            // Wireless
            Action::SetWirelessServerState { running, lan_url } => {
                self.wireless.running = running;
                self.wireless.lan_url = lan_url;
            }
            Action::SetWirelessPatchColor { r, g, b, sequence } => {
                self.wireless.r = r;
                self.wireless.g = g;
                self.wireless.b = b;
                self.wireless.sequence = sequence;
            }
            Action::SetWirelessReceiverUrl(url) => {
                let trimmed = url.trim().to_owned();
                self.wireless.receiver_url = trimmed.clone();
                self.config.wireless_receiver_url = trimmed;
                self.persist_config();
            }
            Action::SetWirelessReceiverActive(active) => {
                self.wireless.receiver_active = active;
            }
            Action::UpdateWirelessReceiverPatch {
                r,
                g,
                b,
                scale,
                sequence,
                status,
            } => {
                self.wireless.receiver_r = r;
                self.wireless.receiver_g = g;
                self.wireless.receiver_b = b;
                self.wireless.receiver_scale = scale;
                self.wireless.receiver_seq = sequence;
                self.wireless.receiver_status = status;
            }
        }
    }

    pub fn push_log(&mut self, line: String) {
        self.raw_pty_log.push(line);
        if self.raw_pty_log.len() > 64 {
            let drain = self.raw_pty_log.len() - 64;
            self.raw_pty_log.drain(0..drain);
        }
    }
}

pub fn parse_tone_curve(s: &str) -> ToneCurveTarget {
    let lower = s.trim().to_ascii_lowercase();
    if let Some(val) = lower
        .strip_prefix("gamma:")
        .and_then(|v| v.parse::<f32>().ok())
    {
        return ToneCurveTarget::CustomGamma(val.clamp(1.0, 3.6));
    }
    match lower.as_str() {
        "srgb" => ToneCurveTarget::Srgb,
        "lstar" | "l*" => ToneCurveTarget::LStar,
        "bt1886" | "2.4" => ToneCurveTarget::Bt1886,
        "pq" | "st2084" | "pq_st2084" => ToneCurveTarget::PqSt2084,
        "hlg" => ToneCurveTarget::Hlg,
        "native" => ToneCurveTarget::Native,
        _ => ToneCurveTarget::Gamma22,
    }
}

pub fn tone_curve_to_str(tc: ToneCurveTarget) -> String {
    match tc {
        ToneCurveTarget::Gamma22 => "gamma22".to_owned(),
        ToneCurveTarget::Srgb => "srgb".to_owned(),
        ToneCurveTarget::LStar => "lstar".to_owned(),
        ToneCurveTarget::Bt1886 => "bt1886".to_owned(),
        ToneCurveTarget::PqSt2084 => "pq".to_owned(),
        ToneCurveTarget::Hlg => "hlg".to_owned(),
        ToneCurveTarget::CustomGamma(g) => format!("gamma:{g:.2}"),
        ToneCurveTarget::Native => "native".to_owned(),
    }
}

pub fn parse_quality(s: &str) -> CalQuality {
    match s.to_ascii_lowercase().as_str() {
        "low" | "l" => CalQuality::Low,
        "high" | "h" => CalQuality::High,
        _ => CalQuality::Medium,
    }
}

pub fn quality_to_str(q: CalQuality) -> &'static str {
    match q {
        CalQuality::Low => "low",
        CalQuality::Medium => "medium",
        CalQuality::High => "high",
    }
}

fn filename_or_full(p: &Path) -> String {
    p.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| p.display().to_string())
}

fn display_key_at(caps: &PlatformCapabilities, idx: usize) -> String {
    caps.displays
        .get(idx)
        .or_else(|| caps.displays.first())
        .map(|d| format!("{}:{}", d.connector, d.model_name.replace(' ', "_")))
        .unwrap_or_else(|| "Display-1".to_owned())
}

fn display_name_at(caps: &PlatformCapabilities, idx: usize) -> String {
    caps.displays
        .get(idx)
        .or_else(|| caps.displays.first())
        .map(|d| d.model_name.clone())
        .unwrap_or_else(|| "Primary Display".to_owned())
}

fn builtin_srgb_summary() -> IccSummary {
    let bytes = moxcms::ColorProfile::new_srgb()
        .encode()
        .unwrap_or_default();
    inspect_icc_bytes(&bytes)
        .unwrap_or_else(|_| fallback_summary("sRGB IEC61966-2.1", SRGB_PRIMARIES))
}

fn builtin_display_p3_summary() -> IccSummary {
    let bytes = moxcms::ColorProfile::new_display_p3()
        .encode()
        .unwrap_or_default();
    inspect_icc_bytes(&bytes)
        .unwrap_or_else(|_| fallback_summary("Display P3", DISPLAY_P3_PRIMARIES))
}

fn fallback_summary(desc: &str, primaries: [achroma_color::Xy; 3]) -> IccSummary {
    IccSummary {
        description: desc.to_owned(),
        profile_class: "Display".to_owned(),
        color_space: "Rgb".to_owned(),
        icc_version: "4.3.0".to_owned(),
        rendering_intent: "Relative Colorimetric".to_owned(),
        luminance_nits: None,
        has_chad: false,
        file_size_bytes: 0,
        has_vcgt: false,
        has_mhc2: false,
        has_embedded_target: false,
        primaries_xy: Some(primaries),
        white_point_xy: Some(achroma_color::Xy {
            x: 0.3127,
            y: 0.3290,
        }),
        cct_kelvin: Some(6504.0),
        gamut: Some(compute_gamut_metrics(&primaries)),
        trc_curves: None,
        vcgt_curves: None,
        tag_signatures: Vec::new(),
        vcgt: None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_measurement_keeps_correction_and_patch_options_without_requiring_spectra() {
        let mut state =
            AppState::new_with_data_dir(Some(std::env::temp_dir().join("achroma-args-test")));
        state.display_args.ccss_path = Some("panel correction.ccss".into());
        state.display_args.patch_scale = 0.45;
        state.display_args.web_port = None;
        let argv = state.dispread_args(None, "display".into()).to_argv();
        assert!(
            argv.windows(2)
                .any(|pair| pair == ["-X", "panel correction.ccss"])
        );
        assert!(argv.ends_with(&["-P0.5,0.5,0.45".into(), "-F".into(), "display".into()]));
        let argv = state.display_colprof_args("display".into()).to_argv();
        assert!(!argv.iter().any(|arg| arg.starts_with("-i")));
        assert!(argv.ends_with(&["-O".into(), "display.icc".into(), "display".into()]));
    }

    #[test]
    fn uniformity_uses_each_emissive_reading_once_and_preserves_dim_regions() {
        let mut state =
            AppState::new_with_data_dir(Some(std::env::temp_dir().join("achroma-grid-test")));
        assert!(!state.uniformity.is_complete());
        state.reduce(Action::UniformityPopulateDemo);
        assert!(state.uniformity_demo);
        let reading = |y| {
            Action::ApplyArgyllEvent(ArgyllEvent::SpotUpdate(SpotReading {
                xyz: [y, y, y],
                lab: [90.0, 0.0, 0.0],
                cct_kelvin: Some(6500.0),
                lux: None,
                cri_ra: None,
                cri_r9: None,
                tlci: None,
                duv: None,
            }))
        };
        state.reduce(reading(100.0));
        state.reduce(Action::UniformityMeasureSelectedCell);
        state.reduce(Action::UniformityMeasureSelectedCell);
        assert!(!state.uniformity_demo);
        assert_eq!(
            state.uniformity.cells.iter().filter(|c| c.measured).count(),
            1
        );
        state.reduce(reading(80.0));
        state.reduce(Action::UniformityMeasureSelectedCell);
        assert_eq!(state.uniformity.max_luminance_delta_pct(), 20.0);
        state.reduce(Action::SetUniformityGridSize(3));
        assert_eq!(state.uniformity.max_luminance_delta_pct(), 20.0);
        state.reduce(Action::SetUniformityGridSize(5));
        assert!(state.uniformity.cells.iter().all(|cell| !cell.measured));
    }

    #[test]
    fn switching_to_scanner_or_spot_never_forces_dark_theme() {
        let tmp = std::env::temp_dir().join(format!("achroma-state-v11-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        let mut state = AppState::new_with_data_dir(Some(tmp.clone()));
        assert_eq!(state.theme_mode, ThemeMode::System);
        assert!(!state.effective_neutral_gray());

        state.reduce(Action::Navigate(Route::Spot));
        assert!(!state.effective_neutral_gray());
        state.reduce(Action::Navigate(Route::Scanner));
        assert!(!state.effective_neutral_gray());

        state.reduce(Action::SetThemeMode(ThemeMode::NeutralGray));
        assert!(state.effective_neutral_gray());
        assert!(state.effective_chart_dark());

        state.reduce(Action::SetThemeMode(ThemeMode::Light));
        assert!(!state.effective_neutral_gray());
        assert!(!state.effective_chart_dark());

        state.reduce(Action::SetDisplayWhiteXy(Some((0.3127, 0.3290))));
        state.reduce(Action::SetDisplayCustomGamma(2.35));
        let cli = state.display_args.preview_command_line();
        assert!(cli.contains("-w0.3127,0.3290"));
        assert!(cli.contains("-g2.35"));

        state.reduce(Action::PrinterSelectRowForRescan(2));
        assert_eq!(state.printer.completed_rows, 2);

        state.reduce(Action::SetUniformityGridSize(5));
        assert_eq!(state.uniformity.cells.len(), 25);

        let _ = std::fs::remove_dir_all(&tmp);
    }

    #[test]
    fn pro_v140_controls_and_honest_printer_defaults() {
        let tmp = std::env::temp_dir().join(format!("achroma-state-v140-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        let mut state = AppState::new_with_data_dir(Some(tmp.clone()));

        // Honest initial printer state
        assert_eq!(state.printer.completed_rows, 0);
        assert!(!state.printer.white_tile_calibrated);
        assert!(!state.tuning_is_live);
        assert!(!state.spot_is_live);
        assert!(state.scanner_is_demo);

        // Display pro controls
        state.reduce(Action::SetDisplayModeFlag(Some('c')));
        state.reduce(Action::SetDisplayPatchCount(256));
        state.reduce(Action::SetDisplayColprofAlgorithm(
            achroma_argyll::ColProfAlgorithm::XyzLut,
        ));
        state.reduce(Action::SetVerificationStandard(
            achroma_color::VerificationStandard::Rec709Bt1886,
        ));
        state.reduce(Action::SetIndependentVerification(true));

        let dispcal = state.display_args.preview_command_line();
        assert!(dispcal.contains("-yc"));
        assert_eq!(state.display_patch_count, 256);
        assert!(state.independent_verification);
        let colprof_argv = state.display_colprof_args("display_d65".into()).to_argv();
        assert!(colprof_argv.contains(&"-ax".to_owned()));

        // Printer ink limit clamping
        state.reduce(Action::SetPrinterInkLimit(999));
        assert_eq!(state.printer.cmyk_ink_limit, 400);
        state.reduce(Action::SetPrinterInkLimit(50));
        assert_eq!(state.printer.cmyk_ink_limit, 160);

        // Spot reference ΔE
        state.reduce(Action::SpotSetReference);
        assert!(state.spot.delta_e_to_ref.is_some());

        let _ = std::fs::remove_dir_all(&tmp);
    }
}
