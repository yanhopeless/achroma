//! Unidirectional state machine covering Display, Printer, Scanner, Spot, Profiles,
//! Calibration History, Wireless Patch Server, and 4-platform native shell UI state.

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
use achroma_charts::{CornerQuad, SheetLayoutSpec, compute_sheet_layout};
use achroma_color::{
    DISPLAY_P3_PRIMARIES, Decoded16BitImage, GamutMetrics, IccSummary, Lab, SRGB_PRIMARIES,
    TargetKind, TargetTemplate, VerificationReport, VerificationSample, compute_gamut_metrics,
    decode_16bit_tiff_bytes, delta_e_2000, detect_patch_outliers, evaluate_verification,
    inspect_icc_bytes, inspect_icc_file, synthesize_demo_target_16bit,
};
use achroma_hal::{
    CompositorDeployPlan, PlatformCapabilities, build_deploy_plan, deploy_icc_profile,
    detect_platform_capabilities, scan_installed_profiles,
};
use achroma_session::{
    CalibrationHistoryEntry, CalibrationHistoryLedger, ColProjBundle, HtmlReportInput,
    PrinterColorSpace, render_self_contained_html_report, row_index_to_label,
};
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
    Runtime,
    Preview,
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
            layout,
            completed_rows: 3,
            failed_row: None,
            audio_cue_enabled: true,
            white_tile_calibrated: true,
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

    pub fn load_from_bundle(&mut self, bundle: &ColProjBundle) {
        self.project_name = bundle.manifest.name.clone();
        if let Some(cs) = bundle.manifest.color_space {
            self.color_space = cs;
        }
        if let Some(paper) = &bundle.manifest.paper_size {
            self.paper_size = paper.clone();
        }
        if let Some(sp) = &bundle.manifest.strip_progress {
            self.layout = SheetLayoutSpec {
                pages: sp.pages,
                rows_per_page: sp.total_rows,
                cols_per_row: sp.cols_per_row,
                total_patches: sp.total_rows * sp.cols_per_row * sp.pages.max(1),
            };
            self.completed_rows = sp.completed_rows.len() as u32;
            self.failed_row = None;
        }
    }
}

/// Interactive 16-bit scanner image viewport + 4-corner fiducial alignment state.
#[derive(Debug, Clone)]
pub struct ScannerCanvasState {
    pub target_kind: TargetKind,
    pub inner_shrink: f32,
    pub zoom: f32,
    /// Normalized viewport center `(0.0..=1.0, 0.0..=1.0)`.
    pub pan_u: f32,
    pub pan_v: f32,
    /// Four corners in normalized image coordinates `[0.0..=1.0]^2`.
    pub corners_norm: [(f32, f32); 4],
    pub active_corner: Option<usize>,
    pub dragging_corner: bool,
    pub flagged_patches: Vec<String>,
    pub image: Arc<Decoded16BitImage>,
}

impl PartialEq for ScannerCanvasState {
    fn eq(&self, other: &Self) -> bool {
        self.target_kind == other.target_kind
            && self.inner_shrink == other.inner_shrink
            && self.zoom == other.zoom
            && self.pan_u == other.pan_u
            && self.pan_v == other.pan_v
            && self.corners_norm == other.corners_norm
            && self.active_corner == other.active_corner
            && self.dragging_corner == other.dragging_corner
            && self.flagged_patches == other.flagged_patches
            && Arc::ptr_eq(&self.image, &other.image)
    }
}

impl Default for ScannerCanvasState {
    fn default() -> Self {
        let image = Arc::new(synthesize_demo_target_16bit(720, 480));
        Self {
            target_kind: TargetKind::It872Reflective,
            inner_shrink: 0.80,
            zoom: 1.0,
            pan_u: 0.5,
            pan_v: 0.5,
            corners_norm: [
                (0.0625, 0.0714),
                (0.9375, 0.0714),
                (0.9375, 0.9286),
                (0.0625, 0.9286),
            ],
            active_corner: None,
            dragging_corner: false,
            flagged_patches: vec!["B04".to_owned()],
            image,
        }
    }
}

impl ScannerCanvasState {
    pub fn reset_view_and_corners(&mut self) {
        self.zoom = 1.0;
        self.pan_u = 0.5;
        self.pan_v = 0.5;
        self.corners_norm = [
            (0.0625, 0.0714),
            (0.9375, 0.0714),
            (0.9375, 0.9286),
            (0.0625, 0.9286),
        ];
        self.active_corner = None;
        self.dragging_corner = false;
    }

    /// Computes normalized visible crop window `(u0, v0, span_u, span_v)` for current zoom/pan.
    pub fn viewport_norm_rect(&self) -> (f32, f32, f32, f32) {
        let span = (1.0 / self.zoom.clamp(1.0, 6.0)).clamp(0.15, 1.0);
        let half = span * 0.5;
        let cu = self.pan_u.clamp(half, 1.0 - half);
        let cv = self.pan_v.clamp(half, 1.0 - half);
        (cu - half, cv - half, span, span)
    }

    /// Projects normalized 4 corners onto viewport canvas coordinates (`width` × `height`).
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

    /// Maps canvas pointer coordinates `(px, py)` back to clamped normalized image coordinates.
    pub fn viewport_to_norm(&self, px: f32, py: f32, canvas_w: f32, canvas_h: f32) -> (f32, f32) {
        let (u0, v0, su, sv) = self.viewport_norm_rect();
        let u = (u0 + (px / canvas_w.max(1.0)) * su).clamp(0.0, 1.0);
        let v = (v0 + (py / canvas_h.max(1.0)) * sv).clamp(0.0, 1.0);
        (u, v)
    }

    pub fn load_decoded_image(&mut self, decoded: Decoded16BitImage) {
        let tmpl = TargetTemplate::build(self.target_kind, self.inner_shrink);
        let outliers =
            detect_patch_outliers(&tmpl, &decoded.rgb16, decoded.width, decoded.height, 4.0);
        self.flagged_patches = outliers.into_iter().take(12).map(|o| o.patch_id).collect();
        self.image = Arc::new(decoded);
        self.reset_view_and_corners();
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

/// Real parsed ICC inspector & dual-ICC comparison state.
#[derive(Debug, Clone, PartialEq)]
pub struct ProfileInspectorState {
    pub selected_path: Option<PathBuf>,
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
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct AppState {
    pub route: Route,
    pub locale: Locale,
    /// User manual lock for neutral gray across all views.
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
    pub preset: DisplayPreset,
    pub display_args: DisplayCalArgs,
    pub argyll_status: BinaryAvailability,
    pub connected_instrument: Option<(String, InstrumentFamily)>,
    pub live_tuning: TuningReading,
    pub verification: VerificationReport,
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
        let capabilities = detect_platform_capabilities();
        let installed_profiles = scan_installed_profiles(&capabilities.profile_search_dirs);
        let argyll_status = discover_argyll(None);

        let sample_verify = evaluate_verification(&default_verification_patches(), 1.5, 3.0);
        let gamut_metrics = compute_gamut_metrics(&DISPLAY_P3_PRIMARIES);

        let mut profile_inspector = ProfileInspectorState::default();
        if let Some(first_path) = installed_profiles.first()
            && let Ok(parsed) = inspect_icc_file(first_path)
        {
            let name = first_path
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_else(|| first_path.display().to_string());
            profile_inspector.selected_path = Some(first_path.clone());
            profile_inspector.selected_label = name;
            profile_inspector.selected = parsed;
        }

        let ledger_path = CalibrationHistoryLedger::default_ledger_path();
        let mut history_ledger = CalibrationHistoryLedger::load_or_default(&ledger_path);
        if history_ledger.entries.is_empty() {
            let d_key = primary_display_key(&capabilities);
            let d_name = primary_display_name(&capabilities);
            history_ledger.push_entry(CalibrationHistoryEntry {
                id: "seed-01".into(),
                timestamp_utc: "2026-11-18T10:15:00Z".into(),
                display_key: d_key.clone(),
                display_name: d_name.clone(),
                instrument: "i1DisplayPro".into(),
                white_point_cct_k: 6532.0,
                luminance_nits: 121.4,
                contrast_ratio: 1320.0,
                mean_de2000: 0.46,
                p95_de2000: 0.96,
                max_de2000: 1.38,
                srgb_coverage_pct: 99.6,
                p3_coverage_pct: 96.8,
                passed: true,
            });
            history_ledger.push_entry(CalibrationHistoryEntry {
                id: "seed-02".into(),
                timestamp_utc: "2026-12-08T14:40:00Z".into(),
                display_key: d_key.clone(),
                display_name: d_name.clone(),
                instrument: "i1DisplayPro".into(),
                white_point_cct_k: 6514.0,
                luminance_nits: 120.3,
                contrast_ratio: 1350.0,
                mean_de2000: 0.34,
                p95_de2000: 0.81,
                max_de2000: 1.04,
                srgb_coverage_pct: 99.8,
                p3_coverage_pct: 97.4,
                passed: true,
            });
            history_ledger.push_entry(CalibrationHistoryEntry {
                id: "seed-03".into(),
                timestamp_utc: "2026-12-26T20:00:00Z".into(),
                display_key: d_key,
                display_name: d_name,
                instrument: "i1DisplayPro".into(),
                white_point_cct_k: 6506.0,
                luminance_nits: 120.0,
                contrast_ratio: 1365.0,
                mean_de2000: sample_verify.mean_de,
                p95_de2000: sample_verify.p95_de,
                max_de2000: sample_verify.max_de,
                srgb_coverage_pct: gamut_metrics.srgb_coverage_pct,
                p3_coverage_pct: gamut_metrics.p3_coverage_pct,
                passed: sample_verify.passed,
            });
        }

        let mut display_args = DisplayCalArgs::default();
        if capabilities.wayland.active {
            // Native Wayland sessions use ArgyllCMS `-dweb` paired with Achroma's
            // pure-Rust `wp_color_management_surface_v1` identity patch window.
            display_args.web_port = Some(8088);
        }

        Self {
            route: Route::Display,
            locale: Locale::ZhCn,
            // Default to OS-native theme & backdrop when browsing; auto-neutral-gray during measurement.
            neutral_gray_locked: false,
            oled_panel_guard: false,
            cie_use_uv_1976: false,
            vcgt_tray_guard_active: capabilities.supports_vcgt_tray_guard,
            show_terminal_drawer: false,
            tuning_hud_open: false,
            settings_window_open: false,
            linux_prefs_modal_open: false,
            sidebar_collapsed: false,
            macos_inspector_open: true,
            settings_tab: SettingsTab::General,
            shell_override: ShellOverride::from_env(),
            preset: DisplayPreset::SrgbD65,
            display_args,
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
            profile_inspector,
            history_ledger,
            last_notice: None,
            raw_pty_log: vec![
                "achroma: ready. Waiting for ArgyllCMS PTY session or mock replay.".to_owned(),
            ],
            printer: PrinterState::default(),
            scanner: ScannerCanvasState::default(),
            spot: SpotState::default(),
            wireless: WirelessPatchUiState::default(),
            wayland_patch: WaylandPatchUiState::default(),
            capabilities,
        }
    }
}

#[derive(Debug, Clone)]
pub enum Action {
    Navigate(Route),
    ToggleLocale,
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
    ApplyDisplayPreset(DisplayPreset),
    ApplyArgyllEvent(ArgyllEvent),
    ReplayMockInstrument(InstrumentFamily),
    SendRawTerminalKey(String),
    RescanEnvironment,
    RecordCalibrationSnapshot,
    SetNotice(Option<String>),
    // Printer actions
    SetPrinterPatchCount(u32),
    SetPrinterColorSpace(PrinterColorSpace),
    PrinterSimulateStripPass,
    PrinterSimulateStripSpeedError,
    PrinterCalibrateWhiteTile,
    PrinterLoadBundle(Box<ColProjBundle>),
    // Scanner actions
    SetScannerTarget(TargetKind),
    AdjustScannerShrink(f32),
    ScannerZoomBy(f32),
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
        label: String,
        bytes: Vec<u8>,
    },
    // Spot actions
    SpotToggleAmbient,
    SpotSetReference,
    SpotSimulateReading,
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
    // Wireless patch state sync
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
}

impl AppState {
    /// True when the interface must render strict zero-chroma neutral gray (manual lock or measurement view).
    pub fn effective_neutral_gray(&self) -> bool {
        self.neutral_gray_locked
            || self.tuning_hud_open
            || matches!(self.route, Route::Spot | Route::Scanner)
    }

    pub fn primary_display_key(&self) -> String {
        primary_display_key(&self.capabilities)
    }

    pub fn primary_display_name(&self) -> String {
        primary_display_name(&self.capabilities)
    }

    pub fn primary_connector(&self) -> String {
        self.capabilities
            .displays
            .first()
            .map(|d| d.connector.clone())
            .unwrap_or_else(|| "DP-1".to_owned())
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
        build_deploy_plan(
            &src,
            &self.primary_connector(),
            &self.capabilities.profile_install_dir,
            &self.capabilities.wayland,
        )
    }

    pub fn build_html_verification_report(&self) -> String {
        let primaries = self
            .profile_inspector
            .selected
            .primaries_xy
            .unwrap_or(DISPLAY_P3_PRIMARIES);
        let instrument = self
            .connected_instrument
            .as_ref()
            .map(|(m, _)| m.as_str())
            .unwrap_or("i1DisplayPro (Reference)");
        render_self_contained_html_report(&HtmlReportInput {
            title: "Achroma Display Verification Report",
            display_name: &self.primary_display_name(),
            instrument_name: instrument,
            timestamp_utc: "2026-12-27T00:00:00Z",
            white_point_cct_k: self.live_tuning.cct_kelvin,
            luminance_nits: self.live_tuning.luminance_nits,
            measured_primaries: primaries,
            gamut: self.gamut_metrics,
            verification: &self.verification,
        })
    }

    pub fn reduce(&mut self, action: Action) {
        match action {
            Action::Navigate(r) => self.route = r,
            Action::ToggleLocale => self.locale = self.locale.toggle(),
            Action::ToggleNeutralGrayLock => self.neutral_gray_locked = !self.neutral_gray_locked,
            Action::ToggleOledGuard => {
                self.oled_panel_guard = !self.oled_panel_guard;
                self.display_args.patch_scale = if self.oled_panel_guard { 0.45 } else { 1.0 };
                self.display_args.black_background = true;
                self.wireless.window_scale = if self.oled_panel_guard { 0.10 } else { 0.25 };
            }
            Action::ToggleCieMode => self.cie_use_uv_1976 = !self.cie_use_uv_1976,
            Action::ToggleTerminalDrawer => self.show_terminal_drawer = !self.show_terminal_drawer,
            Action::ToggleVcgtGuard => self.vcgt_tray_guard_active = !self.vcgt_tray_guard_active,
            Action::ToggleSidebarCollapsed => self.sidebar_collapsed = !self.sidebar_collapsed,
            Action::ToggleMacOsInspector => self.macos_inspector_open = !self.macos_inspector_open,
            Action::SetTuningHudOpen(open) => self.tuning_hud_open = open,
            Action::SetSettingsWindowOpen(open) => self.settings_window_open = open,
            Action::SetLinuxPrefsModalOpen(open) => self.linux_prefs_modal_open = open,
            Action::SetSettingsTab(tab) => self.settings_tab = tab,
            Action::SetShellOverride(ov) => self.shell_override = ov,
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
            Action::RecordCalibrationSnapshot => {
                let idx = self.history_ledger.entries.len() + 1;
                let entry = CalibrationHistoryEntry {
                    id: format!("run-{idx:03}"),
                    timestamp_utc: "2026-12-27T03:00:00Z".into(),
                    display_key: self.primary_display_key(),
                    display_name: self.primary_display_name(),
                    instrument: self
                        .connected_instrument
                        .as_ref()
                        .map(|(m, _)| m.clone())
                        .unwrap_or_else(|| "i1DisplayPro".into()),
                    white_point_cct_k: self.live_tuning.cct_kelvin,
                    luminance_nits: self.live_tuning.luminance_nits,
                    contrast_ratio: 1380.0,
                    mean_de2000: self.verification.mean_de,
                    p95_de2000: self.verification.p95_de,
                    max_de2000: self.verification.max_de,
                    srgb_coverage_pct: self.gamut_metrics.srgb_coverage_pct,
                    p3_coverage_pct: self.gamut_metrics.p3_coverage_pct,
                    passed: self.verification.passed,
                };
                self.history_ledger.push_entry(entry);
                let _ = self
                    .history_ledger
                    .save(&CalibrationHistoryLedger::default_ledger_path());
                self.last_notice = Some(format!("Saved history snapshot #{idx}"));
            }
            Action::SetNotice(msg) => self.last_notice = msg,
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
            Action::PrinterLoadBundle(bundle) => {
                self.printer.load_from_bundle(&bundle);
                self.printer.last_status_note = Some(format!("Loaded {}", bundle.manifest.name));
            }
            Action::SetScannerTarget(kind) => {
                self.scanner.target_kind = kind;
            }
            Action::AdjustScannerShrink(delta) => {
                self.scanner.inner_shrink = (self.scanner.inner_shrink + delta).clamp(0.50, 0.95);
            }
            Action::ScannerZoomBy(factor) => {
                self.scanner.zoom = (self.scanner.zoom * factor).clamp(1.0, 5.0);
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
                }
            }
            Action::ScannerEndDrag => {
                self.scanner.dragging_corner = false;
            }
            Action::ScannerLoadTiffBytes { label, bytes } => {
                match decode_16bit_tiff_bytes(&label, &bytes) {
                    Ok(decoded) => {
                        self.scanner.load_decoded_image(decoded);
                        self.last_notice = Some(format!("Loaded TIFF: {label}"));
                    }
                    Err(e) => {
                        self.last_notice = Some(format!("TIFF decode error: {e}"));
                    }
                }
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
            Action::SelectSystemProfile(path) => {
                if let Ok(summary) = inspect_icc_file(&path) {
                    let label = filename_or_full(&path);
                    self.profile_inspector.selected_path = Some(path);
                    self.profile_inspector.selected_label = label;
                    self.profile_inspector.selected = summary;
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
                if let Some(src) = self.profile_inspector.selected_path.clone() {
                    let outcome = deploy_icc_profile(
                        &src,
                        &self.primary_connector(),
                        &self.capabilities.profile_install_dir,
                        &self.capabilities.wayland,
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
                } else {
                    let plan = self.current_deploy_plan();
                    self.last_notice = Some(format!(
                        "Select or import an .icc file first. Compositor command: {}",
                        plan.apply_command_preview
                    ));
                }
            }
            Action::ToggleWaylandWebBridge => {
                self.display_args.web_port = if self.display_args.web_port.is_some() {
                    None
                } else {
                    Some(8088)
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

fn filename_or_full(p: &Path) -> String {
    p.file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| p.display().to_string())
}

fn primary_display_key(caps: &PlatformCapabilities) -> String {
    caps.displays
        .first()
        .map(|d| format!("{}:{}", d.connector, d.model_name.replace(' ', "_")))
        .unwrap_or_else(|| "Display-1".to_owned())
}

fn primary_display_name(caps: &PlatformCapabilities) -> String {
    caps.displays
        .first()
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
        tag_signatures: Vec::new(),
        vcgt: None,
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
    fn auto_neutral_gray_history_and_corner_drag_work_end_to_end() {
        let mut state = AppState::default();
        assert!(!state.effective_neutral_gray());

        state.reduce(Action::Navigate(Route::Spot));
        assert!(state.effective_neutral_gray());

        state.reduce(Action::Navigate(Route::Display));
        assert!(!state.effective_neutral_gray());

        state.reduce(Action::ApplyDisplayPreset(DisplayPreset::PrintSoftProofD50));
        state.reduce(Action::ToggleOledGuard);
        let cmd = state.display_args.preview_command_line();
        assert!(cmd.contains("-t5000"));
        assert!(cmd.contains("-b90.0"));
        assert!(cmd.contains("-gL"));
        assert!(cmd.contains("-P0.5,0.5,0.45"));

        state.reduce(Action::ScannerMoveCorner {
            index: 0,
            u: 0.12,
            v: 0.14,
            dragging: true,
        });
        assert_eq!(state.scanner.corners_norm[0], (0.12, 0.14));
        assert!(state.scanner.dragging_corner);

        let html = state.build_html_verification_report();
        assert!(html.contains("<svg "));
    }
}
