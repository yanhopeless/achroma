//! Stateful controller shared identically by Linux (GTK4/Libadwaita), macOS (SwiftUI),
//! Windows (WinUI 3), Android (Jetpack Compose Material 3), and iOS (SwiftUI).

use achroma_argyll::{
    ArgyllEvent, BinaryAvailability, ColLinkArgs, ColProfAlgorithm, ColProfArgs, DwebPatchBridge,
    InstallReport, InstrumentFamily, JobRunner, LiveJobHandle, ProfCheckArgs, ScanInArgs,
    TargetGenArgs, download_and_install_official_argyll, install_argyll_archive,
    manifest_for_current_target, resolve_ref_file, resolve_tool_path,
};
use achroma_charts::cie_plot::DISPLAY_P3_PRIMARIES;
use achroma_charts::{
    ChartTheme, CieViewMode, CropRect, DrawList, SpdSample, TrcCurves, TrendPoint,
    build_cie_comparison_plot_themed, build_delta_e_heatmap_themed,
    build_history_trend_plot_themed, build_qr_draw_list, build_scanner_overlay,
    build_spd_plot_themed, build_strip_workbench_grid_themed, build_trc_plot_themed,
    build_uniformity_plot, render_16bit_viewport_rgba, render_loupe_rgba, render_qr_svg,
};
use achroma_color::{
    LutIntent, LutSourceSpace, TargetKind, TargetTemplate, Xy, Xyz, generate_cube_lut,
    solve_ccmx_3x3,
};
use achroma_core::{
    Action, AppState, AutoCalStage, DisplayPreset, Locale, Localizer, Route, ThemeMode,
    parse_quality, parse_tone_curve, quality_to_str, tone_curve_to_str,
};
use achroma_hal::{
    CompositorDeployPlan, UsbAccessState, WaylandCapabilities, WaylandPatchConfig,
    WaylandPatchHandle,
};
use achroma_net::{PatchPayload, WirelessPatchServer, fetch_remote_patch};
use achroma_session::{
    ColProjBundle, PrinterColorSpace, create_session_job_dir, encode_untagged_16bit_chart_tiff,
};
use fluent_bundle::FluentValue;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChartKind {
    DisplayCie,
    DisplayTrc,
    DeltaEHeatmap,
    HistoryTrend,
    DisplayUniformity,
    PrinterStrips,
    ScannerOverlay,
    SpotSpd,
    ProfileDualCie,
    ProfileTrc,
    WirelessQr,
}

impl ChartKind {
    pub fn parse_str(s: &str) -> Option<Self> {
        match s {
            "display_cie" => Some(Self::DisplayCie),
            "display_trc" => Some(Self::DisplayTrc),
            "delta_e_heatmap" => Some(Self::DeltaEHeatmap),
            "history_trend" => Some(Self::HistoryTrend),
            "display_uniformity" => Some(Self::DisplayUniformity),
            "printer_strips" => Some(Self::PrinterStrips),
            "scanner_overlay" => Some(Self::ScannerOverlay),
            "spot_spd" => Some(Self::SpotSpd),
            "profile_dual_cie" => Some(Self::ProfileDualCie),
            "profile_trc" => Some(Self::ProfileTrc),
            "wireless_qr" => Some(Self::WirelessQr),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum UiCommand {
    Navigate {
        route: String,
    },
    SetDisplaySubtab {
        tab: String,
    },
    SetProfilesSubtab {
        tab: String,
    },
    ToggleLocale,
    SetThemeMode {
        mode: String,
    },
    SetSystemDarkMode {
        dark: bool,
    },
    ToggleNeutralGrayLock,
    ToggleOledGuard,
    ToggleCieMode,
    ToggleTerminalDrawer,
    ToggleVcgtGuard,
    SetTuningHudOpen {
        open: bool,
    },
    // Display targets & closed-loop auto wizard
    SelectDisplay {
        index: usize,
    },
    ApplyDisplayPreset {
        preset: String,
    },
    SetDisplayWhitePoint {
        kelvin: Option<u32>,
    },
    SetDisplayWhiteXy {
        x: Option<f64>,
        y: Option<f64>,
    },
    SetDisplayLuminance {
        nits: Option<f32>,
    },
    SetDisplayToneCurve {
        curve: String,
    },
    SetDisplayCustomGamma {
        gamma: f32,
    },
    SetDisplayQuality {
        quality: String,
    },
    ImportDisplayCcss {
        path: String,
    },
    ClearDisplayCcss,
    GenerateCcmxWizard,
    SetSkipOsdTuning {
        skip: bool,
    },
    SetAutoDeployOnPass {
        enabled: bool,
    },
    StartAutoCalibration,
    ConfirmOsdTuningDone,
    CancelAutoCalibration,
    // Display uniformity
    SetUniformityGridSize {
        side: u8,
    },
    UniformitySelectCell {
        row: u8,
        col: u8,
    },
    UniformityMeasureCell,
    UniformityPopulateDemo,
    UniformityReset,
    // 3D LUT (.cube)
    SetLutSourceSpace {
        space: String,
    },
    SetLutGridSize {
        size: u8,
    },
    SetLutIntent {
        intent: String,
    },
    ExportCubeLut {
        path: String,
    },
    RescanEnvironment,
    RecordCalibrationSnapshot,
    ClearNotice,
    // Settings & persistence
    SetCustomArgyllDir {
        path: Option<String>,
    },
    SetCustomJobsDir {
        path: Option<String>,
    },
    SetWaylandDwebPort {
        port: u16,
    },
    SaveDefaultTargets,
    ResetConfigToDefaults,
    // Live ArgyllCMS PTY closed-loop pipelines & Installer
    StartLiveDispcal,
    StartLiveDispread,
    StartLiveDisplayColprof,
    StartLiveDisplayProfcheck,
    StartLivePrinterTargen,
    StartLivePrinterPrinttarg,
    StartLiveChartread,
    StartLivePrinterColprof,
    StartLiveScannerScanin,
    StartLiveScannerColprof,
    StartLiveSpotread,
    StopLiveJob,
    SendPtyKey {
        key: String,
    },
    ReplayMock {
        family: String,
    },
    DownloadOfficialArgyll,
    ImportArgyllArchive {
        path: String,
    },
    // Native Wayland color-management-v1 & patch surface
    ToggleWaylandWebBridge,
    ToggleWaylandPatchFullscreen,
    OpenWaylandPatch,
    CloseWaylandPatch,
    SetWaylandPatchColor {
        r: f32,
        g: f32,
        b: f32,
    },
    // Printer workflow
    SetPrinterProjectName {
        name: String,
    },
    SetPrinterPatchCount {
        count: u32,
    },
    SetPrinterColorSpace {
        space: String,
    },
    SetPrinterPaperSize {
        paper: String,
    },
    SetPrinterInstrument {
        instrument: String,
    },
    SetPrinterFwa {
        enabled: bool,
    },
    SetPrinterIlluminant {
        illuminant: String,
    },
    SetPrinterInkLimit {
        limit: u32,
    },
    PrinterSelectRowForRescan {
        row: u32,
    },
    PrinterSimulateStripPass,
    PrinterSimulateStripSpeedError,
    PrinterCalibrateWhiteTile,
    ExportColProj {
        path: String,
    },
    ImportColProj {
        path: String,
    },
    ExportUntaggedChartTiff {
        path: String,
    },
    // Scanner workflow
    SetScannerTarget {
        kind: String,
    },
    AdjustScannerShrink {
        delta: f32,
    },
    ScannerZoomBy {
        factor: f32,
    },
    ScannerSetPanMode {
        pan_mode: bool,
    },
    ScannerPanBy {
        du: f32,
        dv: f32,
    },
    ScannerResetView,
    ScannerSelectCorner {
        index: Option<usize>,
    },
    ScannerMoveCorner {
        index: usize,
        u: f32,
        v: f32,
        dragging: bool,
    },
    ScannerEndDrag,
    ImportScannerTiff {
        path: String,
    },
    SetScannerRefPath {
        path: String,
    },
    // Spot meter
    SpotToggleAmbient,
    SpotToggleContinuous,
    SpotSetReference,
    SpotSimulateReading,
    ApplyRecommendedLuminance,
    // Profiles & deployment
    SelectSystemProfile {
        path: String,
    },
    ImportProfile {
        path: String,
    },
    ImportCompareProfile {
        path: String,
    },
    SetCompareBuiltinP3,
    SetCompareBuiltinSrgb,
    ClearCompareProfile,
    DeploySelectedProfile,
    // Reports
    ExportHtmlReport {
        path: String,
    },
    ExportHistoryCsv {
        path: String,
    },
    // Wireless LAN patch server & receiver
    StartWirelessServer,
    StopWirelessServer,
    SetWirelessPatchColor {
        r: f32,
        g: f32,
        b: f32,
    },
    SetWirelessReceiverUrl {
        url: String,
    },
    SetWirelessReceiverActive {
        active: bool,
    },
    PollWirelessReceiver,
    // Android USB OTG bridge
    RegisterAndroidUsbFd {
        fd: i32,
        vid: u16,
        pid: u16,
        device_name: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DisplaySummary {
    pub index: u8,
    pub connector: String,
    pub model_name: String,
    pub active_icc: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsbInstrumentSummary {
    pub vid: u16,
    pub pid: u16,
    pub vendor_name: String,
    pub device_path: String,
    pub access: String,
    pub remediation_hint: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoryEntrySummary {
    pub id: String,
    pub timestamp_utc: String,
    pub display_name: String,
    pub white_point_cct_k: f64,
    pub luminance_nits: f64,
    pub mean_de2000: f64,
    pub p95_de2000: f64,
    pub max_de2000: f64,
    pub passed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UiSnapshot {
    pub snapshot_version: u64,
    pub route: String,
    pub display_subtab: String,
    pub profiles_subtab: String,
    pub locale: String,
    /// `"system"` | `"light"` | `"dark"` | `"neutral_gray"`
    pub theme_mode: String,
    pub chart_dark_mode: bool,
    pub neutral_gray_locked: bool,
    pub effective_neutral_gray: bool,
    pub oled_panel_guard: bool,
    pub cie_use_uv_1976: bool,
    pub vcgt_tray_guard_active: bool,
    pub show_terminal_drawer: bool,
    pub tuning_hud_open: bool,
    pub live_job_running: bool,
    pub live_job_label: Option<String>,
    pub installing_argyll: bool,
    pub active_prompt: Option<String>,
    pub patch_progress_current: Option<u32>,
    pub patch_progress_total: Option<u32>,
    pub active_job_dir: Option<String>,
    pub notice: Option<String>,
    // 1-Click Auto Calibration Wizard
    pub auto_cal_stage: String,
    pub auto_cal_step_index: u8,
    pub skip_osd_tuning: bool,
    pub auto_deploy_on_pass: bool,
    // Display targets
    pub selected_display_index: usize,
    pub preset: String,
    pub display_white_point_k: Option<u32>,
    pub display_white_x: Option<f64>,
    pub display_white_y: Option<f64>,
    pub display_luminance_nits: Option<f32>,
    pub display_tone_curve: String,
    pub display_quality: String,
    pub display_ccss_path: Option<String>,
    pub display_ccmx_summary: Option<String>,
    pub dispcal_cli: String,
    pub primary_display: String,
    pub displays: Vec<DisplaySummary>,
    pub connected_instrument: Option<String>,
    pub argyll_status: String,
    pub argyll_ready: bool,
    pub argyll_manifest_summary: String,
    // Uniformity
    pub uniformity_side: u8,
    pub uniformity_selected_row: u8,
    pub uniformity_selected_col: u8,
    pub uniformity_max_lum_delta_pct: f64,
    pub uniformity_max_de: f64,
    pub uniformity_passed: bool,
    pub uniformity_status: String,
    // 3D LUT (.cube)
    pub lut_source_space: String,
    pub lut_grid_size: u8,
    pub lut_intent: String,
    // Persistent settings
    pub config_custom_argyll_dir: String,
    pub config_custom_jobs_dir: String,
    pub config_wayland_dweb_port: u16,
    pub config_data_dir: String,
    // Live tuning
    pub tuning_luminance_nits: f64,
    pub tuning_cct_k: f64,
    pub tuning_delta_e: f64,
    pub tuning_r_pct: f64,
    pub tuning_g_pct: f64,
    pub tuning_b_pct: f64,
    // Gamut & Verification
    pub srgb_coverage_pct: f64,
    pub p3_coverage_pct: f64,
    pub adobe_rgb_coverage_pct: f64,
    pub verify_mean_de: f64,
    pub verify_p95_de: f64,
    pub verify_max_de: f64,
    pub verify_worst_patch: String,
    pub verify_passed: bool,
    // Wayland native pipeline
    pub wayland: WaylandCapabilities,
    pub wayland_dweb_enabled: bool,
    pub wayland_patch_open: bool,
    pub wayland_patch_fullscreen: bool,
    pub wayland_patch_status: String,
    // Printer
    pub printer_project_name: String,
    pub printer_color_space: String,
    pub printer_paper_size: String,
    pub printer_instrument_code: String,
    pub printer_fwa: bool,
    pub printer_illuminant: String,
    pub printer_ink_limit: u32,
    pub printer_total_patches: u32,
    pub printer_pages: u32,
    pub printer_rows_per_page: u32,
    pub printer_cols_per_row: u32,
    pub printer_completed_rows: u32,
    pub printer_active_row_label: String,
    pub printer_failed_row: Option<u32>,
    pub printer_white_tile_ok: bool,
    pub printer_targen_cli: String,
    pub printer_printtarg_cli: String,
    pub printer_chartread_cli: String,
    pub printer_colprof_cli: String,
    pub printer_status_note: Option<String>,
    // Scanner
    pub scanner_target_kind: String,
    pub scanner_target_cht: String,
    pub scanner_inner_shrink: f32,
    pub scanner_zoom: f32,
    pub scanner_pan_u: f32,
    pub scanner_pan_v: f32,
    pub scanner_pan_mode: bool,
    pub scanner_corners_norm: [(f32, f32); 4],
    pub scanner_active_corner: Option<usize>,
    pub scanner_image_label: String,
    pub scanner_image_width: u32,
    pub scanner_image_height: u32,
    pub scanner_image_bpp: u8,
    pub scanner_clip_pct: f32,
    pub scanner_flagged_patches: Vec<String>,
    pub scanner_ref_path: Option<String>,
    // Spot
    pub spot_ambient_mode: bool,
    pub spot_continuous_mode: bool,
    pub spot_xyz: [f64; 3],
    pub spot_lab: [f64; 3],
    pub spot_xy: [f64; 2],
    pub spot_uv: [f64; 2],
    pub spot_cct_k: f64,
    pub spot_lux: f64,
    pub spot_cri_ra: f64,
    pub spot_cri_r9: f64,
    pub spot_swatch_rgb: [u8; 3],
    pub spot_ref_swatch_rgb: Option<[u8; 3]>,
    pub spot_recommended_nits: f32,
    pub spot_delta_e_ref: Option<f64>,
    pub spot_cli: String,
    // Profiles & deployment
    pub installed_profiles: Vec<String>,
    pub profile_selected_label: String,
    pub profile_compare_label: Option<String>,
    pub profile_class: String,
    pub profile_color_space: String,
    pub profile_size_bytes: usize,
    pub profile_has_vcgt: bool,
    pub profile_has_mhc2: bool,
    pub profile_cct_k: Option<f64>,
    pub profile_srgb_pct: Option<f64>,
    pub profile_p3_pct: Option<f64>,
    pub profile_adobe_pct: Option<f64>,
    pub profile_tags: Vec<String>,
    pub deploy_plan: CompositorDeployPlan,
    // History
    pub history_entries: Vec<HistoryEntrySummary>,
    // Wireless LAN patch server & receiver
    pub wireless_running: bool,
    pub wireless_lan_url: String,
    pub wireless_sequence: u64,
    pub wireless_window_scale: f32,
    pub wireless_qr_svg: Option<String>,
    pub wireless_receiver_url: String,
    pub wireless_receiver_active: bool,
    pub wireless_receiver_r: f32,
    pub wireless_receiver_g: f32,
    pub wireless_receiver_b: f32,
    pub wireless_receiver_scale: f32,
    pub wireless_receiver_seq: u64,
    pub wireless_receiver_status: String,
    // USB & PTY
    pub usb_instruments: Vec<UsbInstrumentSummary>,
    pub raw_pty_log: Vec<String>,
    // Pre-localized UI copy dictionary (Mozilla Fluent)
    pub strings: BTreeMap<String, String>,
}

#[derive(Debug, Clone)]
enum ActiveJobKind {
    AutoDispcal {
        stem: String,
    },
    DisplayTargen {
        stem: String,
        auto: bool,
    },
    AutoDispread {
        stem: String,
    },
    AutoColprof {
        stem: String,
    },
    Profcheck {
        icc_path: PathBuf,
        auto: bool,
        summary: Option<ArgyllEvent>,
    },
    DisplayColprof {
        stem: String,
    },
    PrinterColprof {
        stem: String,
    },
    ScannerColprof {
        stem: String,
    },
    Other,
}

pub struct AchromaController {
    state: AppState,
    snapshot_version: u64,
    live_job: Option<LiveJobHandle>,
    live_job_label: Option<String>,
    active_job_kind: Option<ActiveJobKind>,
    install_rx: Option<Receiver<Result<InstallReport, String>>>,
    wireless: Option<WirelessPatchServer>,
    wayland_patch: Arc<Mutex<Option<WaylandPatchHandle>>>,
    dweb_bridge: Option<DwebPatchBridge>,
    android_usb_fd: Option<i32>,
}

impl Default for AchromaController {
    fn default() -> Self {
        Self::new()
    }
}

impl AchromaController {
    pub fn new() -> Self {
        Self::new_with_data_dir(None)
    }

    pub fn new_with_data_dir(data_dir: Option<PathBuf>) -> Self {
        Self {
            state: AppState::new_with_data_dir(data_dir),
            snapshot_version: 1,
            live_job: None,
            live_job_label: None,
            active_job_kind: None,
            install_rx: None,
            wireless: None,
            wayland_patch: Arc::new(Mutex::new(None)),
            dweb_bridge: None,
            android_usb_fd: None,
        }
    }

    pub fn state(&self) -> &AppState {
        &self.state
    }

    pub fn route_slug(&self) -> &'static str {
        route_to_str(self.state.route)
    }

    pub fn record_dispatch_error(&mut self, msg: String) {
        self.state.reduce(Action::SetNotice(Some(msg)));
        self.snapshot_version += 1;
    }

    /// Polls any active background PTY ArgyllCMS process or async archive installer,
    /// and automatically chains steps when the 1-Click Auto Calibration Wizard is running.
    pub fn poll_live_job(&mut self) -> bool {
        let mut changed = false;

        if self.live_job.is_none()
            && let Some(rx) = self.install_rx.as_ref()
            && let Ok(res) = rx.try_recv()
        {
            self.install_rx = None;
            changed = true;
            match res {
                Ok(rep) => {
                    self.state.reduce(Action::RescanEnvironment);
                    self.state.reduce(Action::SetNotice(Some(format!(
                        "Installed {} ArgyllCMS files into {}",
                        rep.extracted_count,
                        rep.bin_dir.display()
                    ))));
                }
                Err(e) => {
                    self.state
                        .reduce(Action::SetNotice(Some(format!("ArgyllCMS install: {e}"))));
                }
            }
        }

        let mut finished_ok: Option<bool> = None;
        let mut auto_send_7 = false;
        if let Some(job) = self.live_job.as_mut() {
            let events = job.drain_events();
            if !events.is_empty() {
                changed = true;
                for ev in events {
                    // A summary can arrive before the process exits. Only commit
                    // this job's results after profcheck returns success.
                    if matches!(ev, ArgyllEvent::VerificationSummary { .. }) {
                        if let Some(ActiveJobKind::Profcheck { summary, .. }) =
                            &mut self.active_job_kind
                        {
                            *summary = Some(ev);
                        }
                        continue;
                    }
                    if let ArgyllEvent::Prompt(
                        achroma_argyll::InstrumentPrompt::InteractiveMenuReady,
                    ) = &ev
                        && self.state.auto_cal_stage == AutoCalStage::RunningDispcal
                        && self.state.skip_osd_tuning
                    {
                        auto_send_7 = true;
                    }
                    if let ArgyllEvent::JobFinished { exit_ok } = ev {
                        finished_ok = Some(exit_ok);
                    }
                    self.state.reduce(Action::ApplyArgyllEvent(ev));
                }
            }
        }
        if auto_send_7 && let Some(job) = self.live_job.as_mut() {
            let _ = job.send_raw_keys(b"7\n");
            self.state
                .push_log("achroma: auto-wizard skipped OSD menu (sent 7)".to_owned());
        }

        if let Some(exit_ok) = finished_ok {
            let (label, kind) = self.clear_live_job();
            if exit_ok {
                self.handle_job_completion(kind);
            } else {
                self.fail_job(format!(
                    "{label} exited with an error. Check the PTY console."
                ));
            }
        }

        if changed {
            self.snapshot_version += 1;
        }
        changed
    }

    fn clear_live_job(&mut self) -> (String, Option<ActiveJobKind>) {
        self.live_job = None;
        self.dweb_bridge = None;
        let label = self.live_job_label.take().unwrap_or_default();
        if label == "spotread" {
            self.state.spot.continuous_mode = false;
        }
        (label, self.active_job_kind.take())
    }

    fn fail_job(&mut self, message: String) {
        if self.state.auto_cal_stage.is_running() {
            self.state
                .reduce(Action::SetAutoCalStage(AutoCalStage::Failed(
                    message.clone(),
                )));
        }
        self.state.push_log(format!("achroma: {message}"));
        self.state.reduce(Action::SetNotice(Some(message)));
    }

    fn accept_verification(&mut self, icc_path: &Path, ev: ArgyllEvent) -> Result<(), String> {
        let profile = &self.state.profile_inspector;
        if profile.selected_path.as_deref() != Some(icc_path)
            || !std::fs::read(icc_path)
                .is_ok_and(|bytes| Some(&bytes) == profile.selected_bytes.as_ref())
        {
            return Err("ICC profile changed during verification. Run verification again.".into());
        }
        let data = std::fs::read(icc_path.with_extension("ti3"))
            .map_err(|e| format!("Cannot read measurement data: {e}"))?;
        let doc = achroma_color::CgatsDocument::parse(&String::from_utf8_lossy(&data))
            .map_err(|e| format!("Cannot read measurement data: {e}"))?;
        let ArgyllEvent::VerificationSummary { patches, .. } = &ev else {
            return Err("Missing verification summary.".into());
        };
        if patches.is_empty() || patches.len() != doc.rows.len() {
            return Err(format!(
                "profcheck returned {} of {} patches.",
                patches.len(),
                doc.rows.len()
            ));
        }
        self.state.verified_display = doc.display_measurements();
        self.state.reduce(Action::ApplyArgyllEvent(ev));
        Ok(())
    }

    fn handle_job_completion(&mut self, kind: Option<ActiveJobKind>) {
        let Some(kind) = kind else {
            return;
        };
        match kind {
            ActiveJobKind::AutoDispcal { stem } => {
                if !self
                    .ensure_job_dir(&stem)
                    .join(format!("{stem}.cal"))
                    .is_file()
                {
                    self.fail_job(format!("dispcal did not produce {stem}.cal"));
                    return;
                }
                self.state
                    .reduce(Action::SetAutoCalStage(AutoCalStage::RunningDispread));
                self.start_dispread_internal(stem, true);
            }
            ActiveJobKind::DisplayTargen { stem, auto } => {
                if !self
                    .ensure_job_dir(&stem)
                    .join(format!("{stem}.ti1"))
                    .is_file()
                {
                    self.fail_job(format!("targen did not produce {stem}.ti1"));
                    return;
                }
                self.launch_dispread(stem, auto);
            }
            ActiveJobKind::AutoDispread { stem } => {
                self.state
                    .reduce(Action::SetAutoCalStage(AutoCalStage::RunningColprof));
                let job_dir = self.ensure_job_dir(&stem);
                if !job_dir.join(format!("{stem}.ti3")).is_file() {
                    self.fail_job(format!("dispread did not produce {stem}.ti3"));
                    return;
                }
                let argv = self.state.display_colprof_args(stem.clone()).to_argv();
                self.launch_argyll_tool(
                    "colprof",
                    &argv[1..],
                    Some(job_dir),
                    ActiveJobKind::AutoColprof { stem },
                );
            }
            ActiveJobKind::AutoColprof { stem } => {
                self.state
                    .reduce(Action::SetAutoCalStage(AutoCalStage::RunningProfcheck));
                self.start_profcheck(&stem, true);
            }
            ActiveJobKind::Profcheck {
                icc_path,
                auto,
                summary,
            } => {
                let Some(ev) = summary else {
                    self.fail_job("profcheck returned no valid CIEDE2000 summary.".into());
                    return;
                };
                if let Err(err) = self.accept_verification(&icc_path, ev) {
                    self.fail_job(err);
                    return;
                }
                let report = &self.state.verification;
                let stats = format!("mean ΔE {:.2}, max ΔE {:.2}", report.mean_de, report.max_de);
                if !report.passed {
                    self.fail_job(format!(
                        "Verification failed ({stats}). Profile not applied."
                    ));
                    return;
                }
                if auto && self.state.auto_deploy_on_pass {
                    self.state
                        .reduce(Action::SetAutoCalStage(AutoCalStage::Deploying));
                    if !self.state.deploy_selected_profile() {
                        self.fail_job(self.state.last_notice.clone().unwrap_or_default());
                        return;
                    }
                } else {
                    self.state.reduce(Action::SetNotice(Some(format!(
                        "Verification passed ({stats})."
                    ))));
                }
                if auto {
                    self.state
                        .reduce(Action::SetAutoCalStage(AutoCalStage::Completed));
                }
            }
            ActiveJobKind::DisplayColprof { stem }
            | ActiveJobKind::PrinterColprof { stem }
            | ActiveJobKind::ScannerColprof { stem } => {
                if let Some(dir) = self.state.active_job_dir.clone() {
                    let icc_path = dir.join(format!("{stem}.icc"));
                    if let Err(err) = self.state.select_profile(icc_path.clone()) {
                        self.fail_job(err);
                    } else {
                        self.state.reduce(Action::SetNotice(Some(format!(
                            "Built & inspected ICC profile: {}",
                            icc_path.display()
                        ))));
                    }
                }
            }
            ActiveJobKind::Other => {}
        }
    }

    pub fn dispatch(&mut self, cmd: UiCommand) -> UiSnapshot {
        self.snapshot_version += 1;
        // Cancellation takes precedence over committing a queued verification result.
        if !matches!(
            cmd,
            UiCommand::StopLiveJob | UiCommand::CancelAutoCalibration
        ) {
            self.poll_live_job();
        }
        if self.live_job.is_some()
            && matches!(
                cmd,
                UiCommand::StartAutoCalibration
                    | UiCommand::StartLiveDispcal
                    | UiCommand::StartLiveDispread
                    | UiCommand::StartLiveDisplayColprof
                    | UiCommand::StartLiveDisplayProfcheck
                    | UiCommand::StartLivePrinterTargen
                    | UiCommand::StartLivePrinterPrinttarg
                    | UiCommand::StartLiveChartread
                    | UiCommand::StartLivePrinterColprof
                    | UiCommand::StartLiveScannerScanin
                    | UiCommand::StartLiveScannerColprof
                    | UiCommand::StartLiveSpotread
                    | UiCommand::SelectDisplay { .. }
                    | UiCommand::ResetConfigToDefaults
                    | UiCommand::SetCustomJobsDir { .. }
                    | UiCommand::SetCustomArgyllDir { .. }
                    | UiCommand::RescanEnvironment
                    | UiCommand::ImportColProj { .. }
                    | UiCommand::DeploySelectedProfile
                    | UiCommand::ReplayMock { .. }
            )
        {
            self.state.reduce(Action::SetNotice(Some(
                "Finish or stop the current ArgyllCMS job first.".into(),
            )));
            return self.snapshot();
        }
        match cmd {
            UiCommand::Navigate { route } => {
                if let Some(r) = parse_route(&route) {
                    self.state.reduce(Action::Navigate(r));
                }
            }
            UiCommand::SetDisplaySubtab { tab } => {
                self.state.reduce(Action::SetDisplaySubtab(tab));
            }
            UiCommand::SetProfilesSubtab { tab } => {
                self.state.reduce(Action::SetProfilesSubtab(tab));
            }
            UiCommand::ToggleLocale => self.state.reduce(Action::ToggleLocale),
            UiCommand::SetThemeMode { mode } => {
                self.state
                    .reduce(Action::SetThemeMode(ThemeMode::parse_str(&mode)));
            }
            UiCommand::SetSystemDarkMode { dark } => {
                self.state.reduce(Action::SetSystemDarkMode(dark));
            }
            UiCommand::ToggleNeutralGrayLock => self.state.reduce(Action::ToggleNeutralGrayLock),
            UiCommand::ToggleOledGuard => self.state.reduce(Action::ToggleOledGuard),
            UiCommand::ToggleCieMode => self.state.reduce(Action::ToggleCieMode),
            UiCommand::ToggleTerminalDrawer => self.state.reduce(Action::ToggleTerminalDrawer),
            UiCommand::ToggleVcgtGuard => self.state.reduce(Action::ToggleVcgtGuard),
            UiCommand::SetTuningHudOpen { open } => {
                self.state.reduce(Action::SetTuningHudOpen(open));
            }
            UiCommand::SelectDisplay { index } => {
                self.state.reduce(Action::SelectDisplay(index));
            }
            UiCommand::ApplyDisplayPreset { preset } => {
                if let Some(p) = parse_preset(&preset) {
                    self.state.reduce(Action::ApplyDisplayPreset(p));
                }
            }
            UiCommand::SetDisplayWhitePoint { kelvin } => {
                self.state.reduce(Action::SetDisplayWhitePoint(kelvin));
            }
            UiCommand::SetDisplayWhiteXy { x, y } => {
                let pair = match (x, y) {
                    (Some(xv), Some(yv)) => Some((xv, yv)),
                    _ => None,
                };
                self.state.reduce(Action::SetDisplayWhiteXy(pair));
            }
            UiCommand::SetDisplayLuminance { nits } => {
                self.state.reduce(Action::SetDisplayLuminance(nits));
            }
            UiCommand::SetDisplayToneCurve { curve } => {
                self.state
                    .reduce(Action::SetDisplayToneCurve(parse_tone_curve(&curve)));
            }
            UiCommand::SetDisplayCustomGamma { gamma } => {
                self.state.reduce(Action::SetDisplayCustomGamma(gamma));
            }
            UiCommand::SetDisplayQuality { quality } => {
                self.state
                    .reduce(Action::SetDisplayQuality(parse_quality(&quality)));
            }
            UiCommand::ImportDisplayCcss { path } => {
                let pb = PathBuf::from(&path);
                if pb.is_file() {
                    self.state.reduce(Action::SetCcmxSummary(None));
                    self.state.reduce(Action::SetDisplayCcssPath(Some(pb)));
                    self.state.reduce(Action::SetNotice(Some(format!(
                        "Loaded spectral correction: {path}"
                    ))));
                } else {
                    self.state.reduce(Action::SetNotice(Some(format!(
                        "Correction file not found: {path}"
                    ))));
                }
            }
            UiCommand::ClearDisplayCcss => {
                self.state.reduce(Action::SetDisplayCcssPath(None));
                self.state.reduce(Action::SetCcmxSummary(None));
            }
            UiCommand::GenerateCcmxWizard => {
                self.run_ccmx_wizard();
            }
            UiCommand::SetSkipOsdTuning { skip } => {
                self.state.reduce(Action::SetSkipOsdTuning(skip));
            }
            UiCommand::SetAutoDeployOnPass { enabled } => {
                self.state.reduce(Action::SetAutoDeployOnPass(enabled));
            }
            UiCommand::StartAutoCalibration => {
                let stem = self.state.display_args.output_stem.clone();
                self.state
                    .reduce(Action::SetAutoCalStage(AutoCalStage::RunningDispcal));
                self.state.verification = Default::default();
                let job_dir = match create_session_job_dir(&self.state.jobs_root_dir(), &stem) {
                    Ok(dir) => dir,
                    Err(err) => {
                        self.fail_job(format!("Cannot create calibration directory: {err}"));
                        return self.snapshot();
                    }
                };
                self.state
                    .reduce(Action::SetActiveJobDir(Some(job_dir.clone())));
                let argv = self.state.display_args.to_argv();
                self.launch_argyll_tool(
                    "dispcal",
                    &argv[1..],
                    Some(job_dir),
                    ActiveJobKind::AutoDispcal { stem },
                );
                if let Some(port) = self.state.display_args.web_port
                    && self.live_job.is_some()
                {
                    self.ensure_wayland_dweb_bridge(port);
                }
            }
            UiCommand::ConfirmOsdTuningDone => {
                if self.state.auto_cal_stage == AutoCalStage::WaitingOsdConfirm
                    && let Some(job) = self.live_job.as_mut()
                    && job.send_raw_keys(b"7\n").is_ok()
                {
                    self.state.active_prompt = None;
                    self.state
                        .reduce(Action::SetAutoCalStage(AutoCalStage::RunningDispcal));
                    self.state.push_log("achroma: OSD tuning confirmed".into());
                }
            }
            UiCommand::CancelAutoCalibration | UiCommand::StopLiveJob => {
                self.clear_live_job();
                self.state.patch_progress = None;
                self.state.active_prompt = None;
                self.state
                    .reduce(Action::SetAutoCalStage(AutoCalStage::Idle));
                self.state.reduce(Action::SetNotice(Some(
                    "Stopped active ArgyllCMS job.".into(),
                )));
            }
            // Uniformity
            UiCommand::SetUniformityGridSize { side } => {
                self.state.reduce(Action::SetUniformityGridSize(side));
            }
            UiCommand::UniformitySelectCell { row, col } => {
                self.state.reduce(Action::UniformitySelectCell { row, col });
            }
            UiCommand::UniformityMeasureCell => {
                self.state.reduce(Action::UniformityMeasureSelectedCell);
            }
            UiCommand::UniformityPopulateDemo => {
                self.state.reduce(Action::UniformityPopulateDemo);
            }
            UiCommand::UniformityReset => {
                self.state.reduce(Action::UniformityReset);
            }
            // 3D LUT (.cube)
            UiCommand::SetLutSourceSpace { space } => {
                self.state
                    .reduce(Action::SetLutSourceSpace(LutSourceSpace::parse_str(&space)));
            }
            UiCommand::SetLutGridSize { size } => {
                self.state.reduce(Action::SetLutGridSize(size));
            }
            UiCommand::SetLutIntent { intent } => {
                self.state
                    .reduce(Action::SetLutIntent(LutIntent::parse_str(&intent)));
            }
            UiCommand::ExportCubeLut { path } => {
                self.export_cube_lut(Path::new(&path));
            }
            UiCommand::RescanEnvironment => self.state.reduce(Action::RescanEnvironment),
            UiCommand::RecordCalibrationSnapshot => {
                self.state.reduce(Action::RecordCalibrationSnapshot);
            }
            UiCommand::ClearNotice => self.state.reduce(Action::SetNotice(None)),
            // Persistent settings
            UiCommand::SetCustomArgyllDir { path } => {
                self.state.reduce(Action::SetCustomArgyllDir(path));
                self.state.reduce(Action::SetNotice(Some(
                    "Saved ArgyllCMS directory and rescanned runtime.".into(),
                )));
            }
            UiCommand::SetCustomJobsDir { path } => {
                self.state.reduce(Action::SetCustomJobsDir(path));
                self.state.reduce(Action::SetNotice(Some(
                    "Saved session jobs directory.".into(),
                )));
            }
            UiCommand::SetWaylandDwebPort { port } => {
                self.state.reduce(Action::SetWaylandDwebPort(port));
            }
            UiCommand::SaveDefaultTargets => {
                self.state.reduce(Action::SaveDefaultTargetsFromCurrent);
                self.state.reduce(Action::SetNotice(Some(
                    "Saved current calibration targets as startup defaults.".into(),
                )));
            }
            UiCommand::ResetConfigToDefaults => {
                self.state.reduce(Action::ResetConfigToDefaults);
            }
            // Display closed-loop manual steps
            UiCommand::StartLiveDispcal => {
                self.state.verification = Default::default();
                let stem = self.state.display_args.output_stem.clone();
                let job_dir = self.ensure_job_dir(&stem);
                let argv = self.state.display_args.to_argv();
                let use_dweb = self.state.display_args.web_port;
                self.launch_argyll_tool("dispcal", &argv[1..], Some(job_dir), ActiveJobKind::Other);
                if let Some(port) = use_dweb
                    && self.live_job.is_some()
                {
                    self.ensure_wayland_dweb_bridge(port);
                }
            }
            UiCommand::StartLiveDispread => {
                self.state.verification = Default::default();
                let stem = self.state.display_args.output_stem.clone();
                self.start_dispread_internal(stem, false);
            }
            UiCommand::StartLiveDisplayColprof => {
                self.state.verification = Default::default();
                let stem = self.state.display_args.output_stem.clone();
                let job_dir = self.ensure_job_dir(&stem);
                let argv = self.state.display_colprof_args(stem.clone()).to_argv();
                self.launch_argyll_tool(
                    "colprof",
                    &argv[1..],
                    Some(job_dir),
                    ActiveJobKind::DisplayColprof { stem },
                );
            }
            UiCommand::StartLiveDisplayProfcheck => {
                let stem = self.state.display_args.output_stem.clone();
                self.start_profcheck(&stem, false);
            }
            // Printer closed-loop pipeline
            UiCommand::StartLivePrinterTargen => {
                let stem = self.state.printer.project_name.clone();
                let job_dir = self.ensure_job_dir(&stem);
                let argv = self.state.printer.targen_args().to_argv();
                self.launch_argyll_tool("targen", &argv[1..], Some(job_dir), ActiveJobKind::Other);
            }
            UiCommand::StartLivePrinterPrinttarg => {
                let stem = self.state.printer.project_name.clone();
                let job_dir = self.ensure_job_dir(&stem);
                let argv = self.state.printer.printtarg_args().to_argv();
                self.launch_argyll_tool(
                    "printtarg",
                    &argv[1..],
                    Some(job_dir),
                    ActiveJobKind::Other,
                );
            }
            UiCommand::StartLiveChartread => {
                let stem = self.state.printer.project_name.clone();
                let job_dir = self.ensure_job_dir(&stem);
                let argv = self.state.printer.chartread_args().to_argv();
                self.launch_argyll_tool(
                    "chartread",
                    &argv[1..],
                    Some(job_dir),
                    ActiveJobKind::Other,
                );
            }
            UiCommand::StartLivePrinterColprof => {
                let stem = self.state.printer.project_name.clone();
                let job_dir = self.ensure_job_dir(&stem);
                let argv = self.state.printer.colprof_args().to_argv();
                self.launch_argyll_tool(
                    "colprof",
                    &argv[1..],
                    Some(job_dir),
                    ActiveJobKind::PrinterColprof { stem },
                );
            }
            // Scanner closed-loop pipeline
            UiCommand::StartLiveScannerScanin => {
                let Some(tiff_path) = self.state.scanner.image_path.clone() else {
                    self.state.reduce(Action::SetNotice(Some(
                        "Import a 16-bit target TIFF file first before running scanin.".into(),
                    )));
                    return self.snapshot();
                };
                let Some(ref_path) = self.state.scanner.ref_path.clone() else {
                    self.state.reduce(Action::SetNotice(Some(
                        "Select a target reference file (.txt/.cie) before running scanin.".into(),
                    )));
                    return self.snapshot();
                };
                let stem = "scanner_target".to_owned();
                let job_dir = self.ensure_job_dir(&stem);
                let cht_name = self.state.scanner.target_kind.cht_filename();
                let cht_path = self
                    .argyll_bin_dir()
                    .and_then(|bd| resolve_ref_file(&bd, cht_name))
                    .unwrap_or_else(|| PathBuf::from(cht_name));
                let output_ti3 = job_dir.join(format!("{stem}.ti3"));
                let argv = ScanInArgs {
                    tiff_path,
                    cht_path,
                    ref_path,
                    output_ti3: output_ti3.clone(),
                    diagnostic_image: Some(output_ti3.with_extension("diag.tif")),
                }
                .to_argv();
                self.launch_argyll_tool("scanin", &argv[1..], Some(job_dir), ActiveJobKind::Other);
            }
            UiCommand::StartLiveScannerColprof => {
                let stem = "scanner_target".to_owned();
                let job_dir = self.ensure_job_dir(&stem);
                let argv = ColProfArgs {
                    algorithm: ColProfAlgorithm::XyzLut,
                    quality: self.state.display_args.quality,
                    description: format!("Scanner {}", self.state.scanner.target_kind.label()),
                    fwa_compensation: false,
                    illuminant: String::new(),
                    input_stem: stem.clone(),
                }
                .to_argv();
                self.launch_argyll_tool(
                    "colprof",
                    &argv[1..],
                    Some(job_dir),
                    ActiveJobKind::ScannerColprof { stem },
                );
            }
            UiCommand::StartLiveSpotread => {
                let argv = achroma_argyll::SpotReadArgs {
                    ambient: self.state.spot.ambient_mode,
                    spectral: true,
                    display_mode: (!self.state.spot.ambient_mode).then_some('l'),
                }
                .to_argv();
                self.launch_argyll_tool("spotread", &argv[1..], None, ActiveJobKind::Other);
            }
            UiCommand::SendPtyKey { key } => {
                if let Some(job) = self.live_job.as_mut() {
                    let bytes: &[u8] = match key.as_str() {
                        "Space" | " " => b" ",
                        "Enter" | "\n" => b"\n",
                        "Esc" => b"\x1b",
                        other => other.as_bytes(),
                    };
                    let _ = job.send_raw_keys(bytes);
                }
                self.state.reduce(Action::SendRawTerminalKey(key));
            }
            UiCommand::ReplayMock { family } => {
                let fam = match family.as_str() {
                    "i1display" => InstrumentFamily::I1Display,
                    "i1pro" => InstrumentFamily::I1Pro,
                    "spyder" => InstrumentFamily::Spyder,
                    _ => InstrumentFamily::ColorMunki,
                };
                self.state.reduce(Action::ReplayMockInstrument(fam));
            }
            UiCommand::DownloadOfficialArgyll => {
                if self.install_rx.is_some() {
                    self.state.reduce(Action::SetNotice(Some(
                        "ArgyllCMS download already in progress…".into(),
                    )));
                } else if let Some(entry) = manifest_for_current_target() {
                    let (tx, rx) = mpsc::channel();
                    self.install_rx = Some(rx);
                    self.state.reduce(Action::SetNotice(Some(format!(
                        "Downloading ArgyllCMS {} in background…",
                        entry.version
                    ))));
                    std::thread::spawn(move || {
                        let res = download_and_install_official_argyll(entry, None)
                            .map_err(|e| e.to_string());
                        let _ = tx.send(res);
                    });
                } else {
                    self.state.reduce(Action::SetNotice(Some(
                        "No prebuilt official ArgyllCMS archive for this CPU/OS. Install system package or set custom bin directory in Settings.".into(),
                    )));
                }
            }
            UiCommand::ImportArgyllArchive { path } => {
                if self.install_rx.is_some() {
                    self.state.reduce(Action::SetNotice(Some(
                        "ArgyllCMS installation already in progress…".into(),
                    )));
                } else {
                    let target = achroma_argyll::default_managed_argyll_dir();
                    let archive = PathBuf::from(path);
                    let (tx, rx) = mpsc::channel();
                    self.install_rx = Some(rx);
                    self.state.reduce(Action::SetNotice(Some(
                        "Extracting ArgyllCMS archive in background…".into(),
                    )));
                    std::thread::spawn(move || {
                        let res = install_argyll_archive(&archive, &target, None)
                            .map_err(|e| e.to_string());
                        let _ = tx.send(res);
                    });
                }
            }
            // Wayland
            UiCommand::ToggleWaylandWebBridge => {
                self.state.reduce(Action::ToggleWaylandWebBridge);
            }
            UiCommand::ToggleWaylandPatchFullscreen => {
                self.state.reduce(Action::ToggleWaylandPatchFullscreen);
            }
            UiCommand::OpenWaylandPatch => {
                self.open_wayland_patch_surface();
            }
            UiCommand::CloseWaylandPatch => {
                if let Some(mut bridge) = self.dweb_bridge.take() {
                    bridge.stop();
                }
                if let Ok(mut guard) = self.wayland_patch.lock()
                    && let Some(mut win) = guard.take()
                {
                    win.close();
                }
                self.state.reduce(Action::SetWaylandPatchState {
                    open: false,
                    ten_bit_active: false,
                    cm_identity_active: false,
                    status_detail: String::new(),
                });
            }
            UiCommand::SetWaylandPatchColor { r, g, b } => {
                let scale = if self.state.oled_panel_guard {
                    0.10
                } else {
                    0.35
                };
                if let Ok(guard) = self.wayland_patch.lock()
                    && let Some(win) = guard.as_ref()
                {
                    win.set_patch(r, g, b, scale, 0.0);
                }
                self.state.reduce(Action::SetWaylandPatchColor { r, g, b });
            }
            // Printer
            UiCommand::SetPrinterProjectName { name } => {
                self.state.reduce(Action::SetPrinterProjectName(name));
            }
            UiCommand::SetPrinterPatchCount { count } => {
                self.state.reduce(Action::SetPrinterPatchCount(count));
            }
            UiCommand::SetPrinterColorSpace { space } => {
                let cs = match space.to_ascii_lowercase().as_str() {
                    "cmyk" => PrinterColorSpace::Cmyk,
                    "gray" | "grayscale" => PrinterColorSpace::Grayscale,
                    _ => PrinterColorSpace::Rgb,
                };
                self.state.reduce(Action::SetPrinterColorSpace(cs));
            }
            UiCommand::SetPrinterPaperSize { paper } => {
                self.state.reduce(Action::SetPrinterPaperSize(paper));
            }
            UiCommand::SetPrinterInstrument { instrument } => {
                self.state.reduce(Action::SetPrinterInstrument(instrument));
            }
            UiCommand::SetPrinterFwa { enabled } => {
                self.state.reduce(Action::SetPrinterFwa(enabled));
            }
            UiCommand::SetPrinterIlluminant { illuminant } => {
                self.state.reduce(Action::SetPrinterIlluminant(illuminant));
            }
            UiCommand::SetPrinterInkLimit { limit } => {
                self.state.reduce(Action::SetPrinterInkLimit(limit));
            }
            UiCommand::PrinterSelectRowForRescan { row } => {
                self.state.reduce(Action::PrinterSelectRowForRescan(row));
            }
            UiCommand::PrinterSimulateStripPass => {
                self.state.reduce(Action::PrinterSimulateStripPass);
            }
            UiCommand::PrinterSimulateStripSpeedError => {
                self.state.reduce(Action::PrinterSimulateStripSpeedError);
            }
            UiCommand::PrinterCalibrateWhiteTile => {
                self.state.reduce(Action::PrinterCalibrateWhiteTile);
            }
            UiCommand::ExportColProj { path } => {
                let mut bundle = self.state.printer.to_bundle();
                if let Some(dir) = &self.state.active_job_dir {
                    for ext in ["ti1", "ti2", "ti3", "icc"] {
                        let fname = format!("{}.{ext}", self.state.printer.project_name);
                        let fpath = dir.join(&fname);
                        if let Ok(bytes) = std::fs::read(&fpath) {
                            bundle.files.insert(fname, bytes);
                        }
                    }
                }
                let msg = match bundle.save_zip(Path::new(&path)) {
                    Ok(()) => format!("Saved .colproj ({} files): {path}", bundle.files.len() + 1),
                    Err(e) => format!("Failed to save .colproj: {e}"),
                };
                self.state.reduce(Action::SetNotice(Some(msg)));
            }
            UiCommand::ImportColProj { path } => match ColProjBundle::load_zip(Path::new(&path)) {
                Ok(bundle) => {
                    let stem = bundle.manifest.name.clone();
                    if !bundle.files.is_empty() {
                        let job_dir = self.ensure_job_dir(&stem);
                        let _ = bundle.save_dir(&job_dir);
                    }
                    self.state
                        .reduce(Action::PrinterLoadBundle(Box::new(bundle)));
                }
                Err(e) => self.state.reduce(Action::SetNotice(Some(format!(
                    "Failed to load .colproj: {e}"
                )))),
            },
            UiCommand::ExportUntaggedChartTiff { path } => {
                let msg = match encode_untagged_16bit_chart_tiff(
                    self.state.printer.layout.cols_per_row,
                    self.state.printer.layout.rows_per_page,
                    24,
                )
                .and_then(|bytes| std::fs::write(&path, bytes).map_err(Into::into))
                {
                    Ok(()) => format!("Exported untagged 16-bit chart TIFF: {path}"),
                    Err(e) => format!("TIFF export failed: {e}"),
                };
                self.state.reduce(Action::SetNotice(Some(msg)));
            }
            // Scanner
            UiCommand::SetScannerTarget { kind } => {
                let tk = match kind.as_str() {
                    "it8_7_1" => TargetKind::It871Transmissive,
                    "cc24" => TargetKind::ColorChecker24,
                    "ccsg" => TargetKind::ColorCheckerSg,
                    _ => TargetKind::It872Reflective,
                };
                self.state.reduce(Action::SetScannerTarget(tk));
            }
            UiCommand::AdjustScannerShrink { delta } => {
                self.state.reduce(Action::AdjustScannerShrink(delta));
            }
            UiCommand::ScannerZoomBy { factor } => {
                self.state.reduce(Action::ScannerZoomBy(factor));
            }
            UiCommand::ScannerSetPanMode { pan_mode } => {
                self.state.reduce(Action::ScannerSetPanMode(pan_mode));
            }
            UiCommand::ScannerPanBy { du, dv } => {
                self.state.reduce(Action::ScannerPanBy { du, dv });
            }
            UiCommand::ScannerResetView => self.state.reduce(Action::ScannerResetView),
            UiCommand::ScannerSelectCorner { index } => {
                self.state.reduce(Action::ScannerSelectCorner(index));
            }
            UiCommand::ScannerMoveCorner {
                index,
                u,
                v,
                dragging,
            } => {
                self.state.reduce(Action::ScannerMoveCorner {
                    index,
                    u,
                    v,
                    dragging,
                });
            }
            UiCommand::ScannerEndDrag => self.state.reduce(Action::ScannerEndDrag),
            UiCommand::ImportScannerTiff { path } => match std::fs::read(&path) {
                Ok(bytes) => {
                    let pb = PathBuf::from(&path);
                    let label = pb
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or(path);
                    self.state.reduce(Action::ScannerLoadTiffBytes {
                        path: Some(pb),
                        label,
                        bytes,
                    });
                }
                Err(e) => self
                    .state
                    .reduce(Action::SetNotice(Some(format!("TIFF read error: {e}")))),
            },
            UiCommand::SetScannerRefPath { path } => {
                let pb = PathBuf::from(&path);
                if pb.exists() {
                    self.state.reduce(Action::SetScannerRefPath(pb));
                    self.state.reduce(Action::SetNotice(Some(format!(
                        "Selected reference: {path}"
                    ))));
                } else {
                    self.state.reduce(Action::SetNotice(Some(format!(
                        "Reference file not found: {path}"
                    ))));
                }
            }
            // Spot
            UiCommand::SpotToggleAmbient => self.state.reduce(Action::SpotToggleAmbient),
            UiCommand::SpotToggleContinuous => self.state.reduce(Action::SpotToggleContinuous),
            UiCommand::SpotSetReference => self.state.reduce(Action::SpotSetReference),
            UiCommand::SpotSimulateReading => {
                if let Some(job) = self.live_job.as_mut() {
                    if self.live_job_label.as_deref() == Some("spotread") {
                        let _ = job.send_raw_keys(b" ");
                    }
                } else {
                    self.state.reduce(Action::SpotSimulateReading);
                }
            }
            UiCommand::ApplyRecommendedLuminance => {
                self.state.reduce(Action::ApplyRecommendedLuminance);
            }
            // Profiles
            UiCommand::SelectSystemProfile { path } => {
                self.state
                    .reduce(Action::SelectSystemProfile(PathBuf::from(path)));
            }
            UiCommand::ImportProfile { path } => match std::fs::read(&path) {
                Ok(bytes) => {
                    let pb = PathBuf::from(&path);
                    let label = pb
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or(path);
                    self.state.reduce(Action::InspectProfileBytes {
                        path: Some(pb),
                        label,
                        bytes,
                        as_compare: false,
                    });
                }
                Err(e) => self
                    .state
                    .reduce(Action::SetNotice(Some(format!("ICC read error: {e}")))),
            },
            UiCommand::ImportCompareProfile { path } => match std::fs::read(&path) {
                Ok(bytes) => {
                    let pb = PathBuf::from(&path);
                    let label = pb
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or(path);
                    self.state.reduce(Action::InspectProfileBytes {
                        path: Some(pb),
                        label,
                        bytes,
                        as_compare: true,
                    });
                }
                Err(e) => self.state.reduce(Action::SetNotice(Some(format!(
                    "Compare ICC read error: {e}"
                )))),
            },
            UiCommand::SetCompareBuiltinP3 => self.state.reduce(Action::SetCompareBuiltinP3),
            UiCommand::SetCompareBuiltinSrgb => self.state.reduce(Action::SetCompareBuiltinSrgb),
            UiCommand::ClearCompareProfile => self.state.reduce(Action::ClearCompareProfile),
            UiCommand::DeploySelectedProfile => self.state.reduce(Action::DeploySelectedProfile),
            // Reports
            UiCommand::ExportHtmlReport { path } => {
                if self.state.verification.patches.is_empty() {
                    self.state.reduce(Action::SetNotice(Some(
                        "Run profile verification before exporting the report.".into(),
                    )));
                    return self.snapshot();
                }
                let html = self.state.build_html_verification_report();
                let msg = match std::fs::write(&path, html) {
                    Ok(()) => format!("Saved HTML verification report: {path}"),
                    Err(e) => format!("HTML export failed: {e}"),
                };
                self.state.reduce(Action::SetNotice(Some(msg)));
            }
            UiCommand::ExportHistoryCsv { path } => {
                let csv = self.state.history_ledger.to_csv();
                let msg = match std::fs::write(&path, csv) {
                    Ok(()) => format!("Exported calibration history CSV: {path}"),
                    Err(e) => format!("CSV export failed: {e}"),
                };
                self.state.reduce(Action::SetNotice(Some(msg)));
            }
            // Wireless LAN server & receiver
            UiCommand::StartWirelessServer => match WirelessPatchServer::start("0.0.0.0:0") {
                Ok(srv) => {
                    let url = srv.lan_url();
                    self.wireless = Some(srv);
                    self.state.reduce(Action::SetWirelessServerState {
                        running: true,
                        lan_url: url,
                    });
                }
                Err(e) => self.state.reduce(Action::SetNotice(Some(format!(
                    "Wireless server error: {e}"
                )))),
            },
            UiCommand::StopWirelessServer => {
                self.wireless = None;
                self.state.reduce(Action::SetWirelessServerState {
                    running: false,
                    lan_url: String::new(),
                });
            }
            UiCommand::SetWirelessPatchColor { r, g, b } => {
                if let Some(srv) = self.wireless.as_ref() {
                    srv.set_patch(PatchPayload {
                        r,
                        g,
                        b,
                        window_scale: self.state.wireless.window_scale,
                        bg_gray: 0.0,
                        sequence: 0,
                    });
                    let seq = srv.current_patch().sequence;
                    self.state.reduce(Action::SetWirelessPatchColor {
                        r,
                        g,
                        b,
                        sequence: seq,
                    });
                }
            }
            UiCommand::SetWirelessReceiverUrl { url } => {
                self.state.reduce(Action::SetWirelessReceiverUrl(url));
            }
            UiCommand::SetWirelessReceiverActive { active } => {
                self.state.reduce(Action::SetWirelessReceiverActive(active));
            }
            UiCommand::PollWirelessReceiver => {
                let url = self.state.wireless.receiver_url.clone();
                if !url.is_empty() {
                    match fetch_remote_patch(&url) {
                        Ok(p) => {
                            self.state.reduce(Action::UpdateWirelessReceiverPatch {
                                r: p.r,
                                g: p.g,
                                b: p.b,
                                scale: p.window_scale,
                                sequence: p.sequence,
                                status: format!("Seq #{} synced", p.sequence),
                            });
                        }
                        Err(e) => {
                            self.state.reduce(Action::UpdateWirelessReceiverPatch {
                                r: self.state.wireless.receiver_r,
                                g: self.state.wireless.receiver_g,
                                b: self.state.wireless.receiver_b,
                                scale: self.state.wireless.receiver_scale,
                                sequence: self.state.wireless.receiver_seq,
                                status: format!("Link waiting: {e}"),
                            });
                        }
                    }
                }
            }
            UiCommand::RegisterAndroidUsbFd {
                fd,
                vid,
                pid,
                device_name,
            } => {
                self.android_usb_fd = Some(fd);
                self.state
                    .reduce(Action::ApplyArgyllEvent(ArgyllEvent::InstrumentDetected {
                        model: format!("{device_name} ({vid:04x}:{pid:04x} · OTG fd={fd})"),
                        family: InstrumentFamily::Unknown,
                    }));
            }
        }
        self.snapshot()
    }

    fn start_dispread_internal(&mut self, stem: String, auto: bool) {
        let job_dir = self.ensure_job_dir(&stem);
        if job_dir.join(format!("{stem}.ti1")).is_file() {
            self.launch_dispread(stem, auto);
            return;
        }
        let argv = TargetGenArgs {
            color_space_flag: "-d3".to_owned(),
            total_patches: 48,
            gray_steps: 12,
            total_ink_limit: None,
            output_stem: stem.clone(),
        }
        .to_argv();
        self.launch_argyll_tool(
            "targen",
            &argv[1..],
            Some(job_dir),
            ActiveJobKind::DisplayTargen { stem, auto },
        );
    }

    fn launch_dispread(&mut self, stem: String, auto: bool) {
        let job_dir = self.ensure_job_dir(&stem);
        let cal_path = job_dir.join(format!("{stem}.cal"));
        let cal_opt = cal_path.is_file().then_some(cal_path);
        let argv = self.state.dispread_args(cal_opt, stem.clone()).to_argv();
        let kind = if auto {
            ActiveJobKind::AutoDispread { stem }
        } else {
            ActiveJobKind::Other
        };
        self.launch_argyll_tool("dispread", &argv[1..], Some(job_dir), kind);
        if let Some(port) = self.state.display_args.web_port
            && self.live_job.is_some()
        {
            self.ensure_wayland_dweb_bridge(port);
        }
    }

    fn start_profcheck(&mut self, stem: &str, auto: bool) {
        self.state.verification = Default::default();
        let job_dir = self.ensure_job_dir(stem);
        let icc_path = job_dir.join(format!("{stem}.icc"));
        if let Err(err) = self.state.select_profile(icc_path.clone()) {
            self.fail_job(err);
            return;
        }
        let argv = ProfCheckArgs {
            ti3_path: job_dir.join(format!("{stem}.ti3")),
            icc_path: icc_path.clone(),
        }
        .to_argv();
        self.launch_argyll_tool(
            "profcheck",
            &argv[1..],
            Some(job_dir),
            ActiveJobKind::Profcheck {
                icc_path,
                auto,
                summary: None,
            },
        );
    }

    fn export_cube_lut(&mut self, output_path: &Path) {
        // 1. Try ArgyllCMS `collink` when both ArgyllCMS and a real destination ICC file are available
        if let (Some(bin_dir), Some(dst_icc)) = (
            self.argyll_bin_dir(),
            self.state.profile_inspector.selected_path.clone(),
        ) {
            let job_dir = self.ensure_job_dir("lut3d");
            let src_icc = job_dir.join(format!("src_{}.icc", self.state.lut3d.source_space.slug()));
            if let Ok(bytes) = self.state.lut3d.source_space.moxcms_profile().encode()
                && std::fs::write(&src_icc, bytes).is_ok()
            {
                let args = ColLinkArgs {
                    src_profile: src_icc,
                    dst_profile: dst_icc,
                    intent_flag: self.state.lut3d.intent.argyll_flag().to_owned(),
                    grid_size: self.state.lut3d.grid_size,
                    output_cube: output_path.to_path_buf(),
                };
                let exe = resolve_tool_path(&bin_dir, "collink");
                if let Ok(out) = std::process::Command::new(&exe)
                    .args(&args.to_argv()[1..])
                    .output()
                    && out.status.success()
                    && output_path.is_file()
                {
                    self.state.reduce(Action::SetNotice(Some(format!(
                        "Exported {}³ 3D LUT via ArgyllCMS collink: {}",
                        self.state.lut3d.grid_size,
                        output_path.display()
                    ))));
                    return;
                }
            }
        }

        // 2. Pure-Rust moxcms fallback (works offline and on Android/iOS too!)
        if let Some(parent) = output_path.parent()
            && !parent.as_os_str().is_empty()
        {
            let _ = std::fs::create_dir_all(parent);
        }
        let cube = generate_cube_lut(
            &self.state.lut3d,
            self.state.profile_inspector.selected_bytes.as_deref(),
        );
        let msg = match std::fs::write(output_path, cube) {
            Ok(()) => format!(
                "Exported {}³ 3D LUT (.cube): {}",
                self.state.lut3d.grid_size,
                output_path.display()
            ),
            Err(e) => format!("3D LUT export failed: {e}"),
        };
        self.state.reduce(Action::SetNotice(Some(msg)));
    }

    fn argyll_bin_dir(&self) -> Option<PathBuf> {
        match &self.state.argyll_status {
            BinaryAvailability::Ready { bin_dir, .. } => Some(bin_dir.clone()),
            _ => None,
        }
    }

    fn ensure_job_dir(&mut self, stem: &str) -> PathBuf {
        if let Some(existing) = &self.state.active_job_dir
            && existing.exists()
        {
            return existing.clone();
        }
        let jobs_root = self.state.jobs_root_dir();
        let dir = create_session_job_dir(&jobs_root, stem).unwrap_or(jobs_root);
        self.state
            .reduce(Action::SetActiveJobDir(Some(dir.clone())));
        dir
    }

    fn open_wayland_patch_surface(&mut self) {
        let cfg = WaylandPatchConfig {
            target_connector: Some(self.state.primary_connector()),
            fullscreen: self.state.wayland_patch.fullscreen,
            window_scale: if self.state.oled_panel_guard {
                0.10
            } else {
                0.35
            },
            initial_r: self.state.wayland_patch.r,
            initial_g: self.state.wayland_patch.g,
            initial_b: self.state.wayland_patch.b,
            ..Default::default()
        };
        match WaylandPatchHandle::spawn(cfg) {
            Ok(win) => {
                let st = win.status();
                if let Ok(mut guard) = self.wayland_patch.lock() {
                    *guard = Some(win);
                }
                self.state.reduce(Action::SetWaylandPatchState {
                    open: true,
                    ten_bit_active: st.ten_bit_active,
                    cm_identity_active: st.cm_identity_active,
                    status_detail: st.summary,
                });
            }
            Err(e) => self.state.reduce(Action::SetNotice(Some(e))),
        }
    }

    fn ensure_wayland_dweb_bridge(&mut self, port: u16) {
        if !self.state.capabilities.wayland.active {
            return;
        }
        let already_open = self
            .wayland_patch
            .lock()
            .ok()
            .map(|g| g.is_some())
            .unwrap_or(false);
        if !already_open {
            self.open_wayland_patch_surface();
        }
        if let Some(mut old) = self.dweb_bridge.take() {
            old.stop();
        }
        let handle_ref = Arc::clone(&self.wayland_patch);
        let scale = if self.state.oled_panel_guard {
            0.10
        } else {
            0.35
        };
        let bridge = DwebPatchBridge::start(port, move |r, g, b| {
            if let Ok(guard) = handle_ref.lock()
                && let Some(win) = guard.as_ref()
            {
                win.set_patch(r, g, b, scale, 0.0);
            }
        });
        self.dweb_bridge = Some(bridge);
        self.state.push_log(format!(
            "achroma: Wayland -dweb:{port} bridge active -> wp_color_management_surface_v1"
        ));
    }

    fn run_ccmx_wizard(&mut self) {
        // Illustrative XYZ pairs only. Never install this example as a meter correction.
        let measured = [
            Xyz {
                x: 58.2,
                y: 27.6,
                z: 2.9,
            },
            Xyz {
                x: 24.4,
                y: 77.2,
                z: 11.8,
            },
            Xyz {
                x: 17.5,
                y: 7.9,
                z: 96.4,
            },
            Xyz {
                x: 100.1,
                y: 112.7,
                z: 111.1,
            },
        ];
        let reference = [
            Xyz {
                x: 60.4,
                y: 28.1,
                z: 3.1,
            },
            Xyz {
                x: 25.1,
                y: 78.6,
                z: 12.2,
            },
            Xyz {
                x: 18.2,
                y: 8.3,
                z: 101.4,
            },
            Xyz {
                x: 103.7,
                y: 115.0,
                z: 116.7,
            },
        ];

        match solve_ccmx_3x3(
            &measured,
            &reference,
            "Example display",
            "Example reference",
            "Example meter",
        ) {
            Ok(ccmx) => {
                let job_dir =
                    match create_session_job_dir(&self.state.jobs_root_dir(), "ccmx_example") {
                        Ok(dir) => dir,
                        Err(err) => {
                            self.state.reduce(Action::SetNotice(Some(format!(
                                "Cannot save CCMX example: {err}"
                            ))));
                            return;
                        }
                    };
                let out_path = job_dir.join("example.ccmx");
                match std::fs::write(&out_path, ccmx.to_cgats_ccmx()) {
                    Ok(()) => {
                        let summary = format!(
                            "{} [{:.3}, {:.3}, {:.3}] · {}",
                            Localizer::new(self.state.locale).text("display-ccmx-example"),
                            ccmx.m[0][0],
                            ccmx.m[1][1],
                            ccmx.m[2][2],
                            out_path.display()
                        );
                        if self.state.display_args.ccss_path.is_none() {
                            self.state
                                .reduce(Action::SetCcmxSummary(Some(summary.clone())));
                        }
                        self.state.reduce(Action::SetNotice(Some(summary)));
                    }
                    Err(e) => self.state.reduce(Action::SetNotice(Some(format!(
                        "Failed writing .ccmx file: {e}"
                    )))),
                }
            }
            Err(e) => self
                .state
                .reduce(Action::SetNotice(Some(format!("CCMX solve failed: {e}")))),
        }
    }

    fn launch_argyll_tool(
        &mut self,
        tool: &str,
        args: &[String],
        work_dir: Option<PathBuf>,
        job_kind: ActiveJobKind,
    ) {
        let bin_dir = match &self.state.argyll_status {
            BinaryAvailability::Ready { bin_dir, .. } => bin_dir.clone(),
            BinaryAvailability::LegacySystemPackage { version, .. } => {
                self.fail_job(format!(
                    "ArgyllCMS {version} is below 3.0.0. Install official 3.5.0 in Instruments or Settings."
                ));
                return;
            }
            BinaryAvailability::MissingLibrary { library } => {
                self.fail_job(missing_library_message(
                    &Localizer::new(self.state.locale),
                    library,
                ));
                return;
            }
            BinaryAvailability::Missing => {
                self.fail_job(format!(
                    "ArgyllCMS 3.0+ not found. Download/Import ArgyllCMS 3.5.0 or use Mock Replay to preview {tool}."
                ));
                return;
            }
        };

        let exe = resolve_tool_path(&bin_dir, tool);
        match JobRunner::start_pty(&exe, args, work_dir.as_deref()) {
            Ok(handle) => {
                self.live_job = Some(handle);
                self.live_job_label = Some(tool.to_owned());
                self.active_job_kind = Some(job_kind);
                let dir_note = work_dir
                    .as_ref()
                    .map(|d| format!(" (cwd: {})", d.display()))
                    .unwrap_or_default();
                self.state.reduce(Action::SetNotice(Some(format!(
                    "Started live ArgyllCMS PTY job: {tool}{dir_note}"
                ))));
            }
            Err(e) => {
                self.fail_job(format!("PTY launch failed ({tool}): {e}"));
            }
        }
    }

    pub fn build_chart(&self, kind: ChartKind, width: f32, height: f32) -> DrawList {
        let s = &self.state;
        let theme = if s.effective_chart_dark() {
            ChartTheme::Dark
        } else {
            ChartTheme::Light
        };
        let cie_mode = if s.cie_use_uv_1976 {
            CieViewMode::Cie1976Uv
        } else {
            CieViewMode::Cie1931Xy
        };
        match kind {
            ChartKind::DisplayCie => build_cie_comparison_plot_themed(
                width,
                height,
                cie_mode,
                s.profile_inspector
                    .selected
                    .primaries_xy
                    .or(Some(DISPLAY_P3_PRIMARIES)),
                None,
                s.profile_inspector.selected.white_point_xy.or(Some(Xy {
                    x: 0.3127,
                    y: 0.3290,
                })),
                theme,
            ),
            ChartKind::DisplayTrc => {
                let curves = match &s.profile_inspector.selected.trc_curves {
                    Some([r, g, b]) => TrcCurves {
                        red: r.clone(),
                        green: g.clone(),
                        blue: b.clone(),
                    },
                    None => TrcCurves::identity(32),
                };
                build_trc_plot_themed(width, height, &curves, theme)
            }
            ChartKind::DeltaEHeatmap => {
                build_delta_e_heatmap_themed(width, height, &s.verification.patches, 6, theme)
            }
            ChartKind::HistoryTrend => {
                let d_key = s.primary_display_key();
                let pts: Vec<TrendPoint> = s
                    .history_ledger
                    .entries_for_display(&d_key)
                    .into_iter()
                    .map(|e| TrendPoint {
                        mean_de2000: e.mean_de2000 as f32,
                        max_de2000: e.max_de2000 as f32,
                        cct_kelvin: e.white_point_cct_k as f32,
                    })
                    .collect();
                build_history_trend_plot_themed(width, height, &pts, theme)
            }
            ChartKind::DisplayUniformity => {
                build_uniformity_plot(width, height, &s.uniformity, theme)
            }
            ChartKind::PrinterStrips => {
                let active_row = s
                    .printer
                    .completed_rows
                    .min(s.printer.layout.rows_per_page.saturating_sub(1));
                build_strip_workbench_grid_themed(
                    width,
                    height,
                    s.printer.layout.rows_per_page,
                    s.printer.layout.cols_per_row,
                    s.printer.completed_rows,
                    active_row,
                    s.printer.failed_row,
                    theme,
                )
            }
            ChartKind::ScannerOverlay => {
                let tmpl = TargetTemplate::build(s.scanner.target_kind, s.scanner.inner_shrink);
                let quad = s.scanner.corners_in_viewport(width, height);
                build_scanner_overlay(
                    width,
                    height,
                    quad,
                    &tmpl,
                    &s.scanner.flagged_patches,
                    s.scanner.active_corner,
                )
            }
            ChartKind::SpotSpd => {
                let samples: Vec<SpdSample> = s
                    .spot
                    .spectrum
                    .iter()
                    .map(|&(wavelength_nm, relative_power)| SpdSample {
                        wavelength_nm,
                        relative_power,
                    })
                    .collect();
                build_spd_plot_themed(width, height, &samples, theme)
            }
            ChartKind::ProfileDualCie => {
                let sel = &s.profile_inspector.selected;
                let cmp = s
                    .profile_inspector
                    .compare
                    .as_ref()
                    .and_then(|c| c.primaries_xy);
                build_cie_comparison_plot_themed(
                    width,
                    height,
                    cie_mode,
                    sel.primaries_xy,
                    cmp,
                    sel.white_point_xy,
                    theme,
                )
            }
            ChartKind::ProfileTrc => {
                let curves = match &s.profile_inspector.selected.trc_curves {
                    Some([r, g, b]) => TrcCurves {
                        red: r.clone(),
                        green: g.clone(),
                        blue: b.clone(),
                    },
                    None => TrcCurves::identity(32),
                };
                build_trc_plot_themed(width, height, &curves, theme)
            }
            ChartKind::WirelessQr => {
                let payload = if s.wireless.running && !s.wireless.lan_url.is_empty() {
                    s.wireless.lan_url.as_str()
                } else {
                    "http://127.0.0.1"
                };
                build_qr_draw_list(payload, width.min(height).max(64.0))
            }
        }
    }

    pub fn render_scanner_rgba(&self, width: u32, height: u32) -> Vec<u8> {
        let sc = &self.state.scanner;
        let (u0, v0, su, sv) = sc.viewport_norm_rect();
        let (buf, src_w, src_h) = if sc.zoom > 1.5 {
            (&sc.image.rgb16, sc.image.width, sc.image.height)
        } else {
            (&sc.image.mip_rgb16, sc.image.mip_width, sc.image.mip_height)
        };
        let w = width.clamp(16, 4096);
        let h = height.clamp(16, 4096);
        render_16bit_viewport_rgba(
            buf,
            (src_w, src_h),
            CropRect {
                x: (u0 * src_w as f32).round() as u32,
                y: (v0 * src_h as f32).round() as u32,
                width: (su * src_w as f32).round().max(1.0) as u32,
                height: (sv * src_h as f32).round().max(1.0) as u32,
            },
            (w, h),
        )
        .rgba8
    }

    pub fn render_scanner_loupe_rgba(&self, size: u32) -> Option<Vec<u8>> {
        let sc = &self.state.scanner;
        let idx = sc.active_corner.unwrap_or(0);
        let (cu, cv) = sc.corners_norm[idx.min(3)];
        let s = size.clamp(32, 1024);
        Some(
            render_loupe_rgba(
                &sc.image.rgb16,
                sc.image.width,
                sc.image.height,
                (cu * sc.image.width as f32).round() as u32,
                (cv * sc.image.height as f32).round() as u32,
                s,
            )
            .rgba8,
        )
    }

    pub fn snapshot(&self) -> UiSnapshot {
        let s = &self.state;
        let loc = Localizer::new(s.locale);

        let argyll_ready = matches!(s.argyll_status, BinaryAvailability::Ready { .. });
        let argyll_status = match &s.argyll_status {
            BinaryAvailability::Ready { version, bin_dir } => {
                format!("ArgyllCMS {version} ({})", bin_dir.display())
            }
            BinaryAvailability::LegacySystemPackage { version, .. } => loc.text_with_args(
                "status-argyll-legacy",
                &[("version", FluentValue::from(version.to_string()))],
            ),
            BinaryAvailability::MissingLibrary { library } => {
                missing_library_message(&loc, library)
            }
            BinaryAvailability::Missing => loc.text("status-argyll-missing"),
        };

        let argyll_manifest_summary = manifest_for_current_target()
            .map(|m| {
                format!(
                    "ArgyllCMS {} · {} ({}/{})",
                    m.version, m.url, m.target_os, m.target_arch
                )
            })
            .unwrap_or_else(|| loc.text("instruments-manifest-none"));

        let d_key = s.primary_display_key();
        let history_entries = s
            .history_ledger
            .entries_for_display(&d_key)
            .into_iter()
            .map(|e| HistoryEntrySummary {
                id: e.id.clone(),
                timestamp_utc: e.timestamp_utc.clone(),
                display_name: e.display_name.clone(),
                white_point_cct_k: e.white_point_cct_k,
                luminance_nits: e.luminance_nits,
                mean_de2000: e.mean_de2000,
                p95_de2000: e.p95_de2000,
                max_de2000: e.max_de2000,
                passed: e.passed,
            })
            .collect();

        let sel = &s.profile_inspector.selected;
        let wireless_qr_svg = if s.wireless.running && !s.wireless.lan_url.is_empty() {
            Some(render_qr_svg(
                &s.wireless.lan_url,
                152,
                "#ECECEC",
                "#1E1E1E",
            ))
        } else {
            None
        };

        let (spot_x, spot_y) = s.spot.xy();
        let (spot_u, spot_v) = s.spot.uv();
        let (spot_ra, spot_r9) = s.spot.cri_ra_r9();

        let mut strings = BTreeMap::new();
        for key in ALL_UI_FTL_KEYS {
            strings.insert((*key).to_owned(), loc.text(key));
        }

        UiSnapshot {
            snapshot_version: self.snapshot_version,
            route: route_to_str(s.route).to_owned(),
            display_subtab: s.display_subtab.clone(),
            profiles_subtab: s.profiles_subtab.clone(),
            locale: match s.locale {
                Locale::ZhCn => "zh-CN".to_owned(),
                Locale::EnUs => "en-US".to_owned(),
            },
            theme_mode: s.theme_mode.slug().to_owned(),
            chart_dark_mode: s.effective_chart_dark(),
            neutral_gray_locked: s.neutral_gray_locked,
            effective_neutral_gray: s.effective_neutral_gray(),
            oled_panel_guard: s.oled_panel_guard,
            cie_use_uv_1976: s.cie_use_uv_1976,
            vcgt_tray_guard_active: s.vcgt_tray_guard_active,
            show_terminal_drawer: s.show_terminal_drawer,
            tuning_hud_open: s.tuning_hud_open,
            live_job_running: self.live_job.is_some(),
            live_job_label: self.live_job_label.clone(),
            installing_argyll: self.install_rx.is_some(),
            active_prompt: s.active_prompt.clone(),
            patch_progress_current: s.patch_progress.map(|(c, _)| c),
            patch_progress_total: s.patch_progress.map(|(_, t)| t),
            active_job_dir: s.active_job_dir.as_ref().map(|p| p.display().to_string()),
            notice: s.last_notice.clone(),
            auto_cal_stage: s.auto_cal_stage.slug().to_owned(),
            auto_cal_step_index: s.auto_cal_stage.step_index(),
            skip_osd_tuning: s.skip_osd_tuning,
            auto_deploy_on_pass: s.auto_deploy_on_pass,
            selected_display_index: s.selected_display_index,
            preset: preset_to_str(s.preset).to_owned(),
            display_white_point_k: s.display_args.white_point_kelvin,
            display_white_x: s.display_args.white_point_xy.map(|(x, _)| x),
            display_white_y: s.display_args.white_point_xy.map(|(_, y)| y),
            display_luminance_nits: s.display_args.white_level_nits,
            display_tone_curve: tone_curve_to_str(s.display_args.tone_curve),
            display_quality: quality_to_str(s.display_args.quality).to_owned(),
            display_ccss_path: s
                .display_args
                .ccss_path
                .as_ref()
                .map(|p| p.display().to_string()),
            display_ccmx_summary: s.ccmx_summary.clone(),
            dispcal_cli: s.display_args.preview_command_line(),
            primary_display: s.primary_display_name(),
            displays: s
                .capabilities
                .displays
                .iter()
                .map(|d| DisplaySummary {
                    index: d.index,
                    connector: d.connector.clone(),
                    model_name: d.model_name.clone(),
                    active_icc: d.active_icc.clone(),
                })
                .collect(),
            connected_instrument: s.connected_instrument.as_ref().map(|(m, _)| m.clone()),
            argyll_status,
            argyll_ready,
            argyll_manifest_summary,
            uniformity_side: s.uniformity.side,
            uniformity_selected_row: s.uniformity.selected_row,
            uniformity_selected_col: s.uniformity.selected_col,
            uniformity_max_lum_delta_pct: s.uniformity.max_luminance_delta_pct(),
            uniformity_max_de: s.uniformity.max_delta_e(),
            uniformity_passed: !s.uniformity_demo && s.uniformity.iso12646_passed(),
            uniformity_status: loc.text(if s.uniformity_demo {
                "uniformity-sample"
            } else if !s.uniformity.is_complete() {
                "verify-pending"
            } else if s.uniformity.iso12646_passed() {
                "verify-pass"
            } else {
                "verify-fail"
            }),
            lut_source_space: s.lut3d.source_space.slug().to_owned(),
            lut_grid_size: s.lut3d.grid_size,
            lut_intent: s.lut3d.intent.slug().to_owned(),
            config_custom_argyll_dir: s.config.custom_argyll_dir.clone().unwrap_or_default(),
            config_custom_jobs_dir: s
                .config
                .custom_jobs_dir
                .clone()
                .unwrap_or_else(|| s.jobs_root_dir().display().to_string()),
            config_wayland_dweb_port: s.config.wayland_dweb_port,
            config_data_dir: s.data_dir.display().to_string(),
            tuning_luminance_nits: s.live_tuning.luminance_nits,
            tuning_cct_k: s.live_tuning.cct_kelvin,
            tuning_delta_e: s.live_tuning.delta_e,
            tuning_r_pct: s.live_tuning.red_offset_pct,
            tuning_g_pct: s.live_tuning.green_offset_pct,
            tuning_b_pct: s.live_tuning.blue_offset_pct,
            srgb_coverage_pct: s.gamut_metrics.srgb_coverage_pct,
            p3_coverage_pct: s.gamut_metrics.p3_coverage_pct,
            adobe_rgb_coverage_pct: s.gamut_metrics.adobe_rgb_coverage_pct,
            verify_mean_de: s.verification.mean_de,
            verify_p95_de: s.verification.p95_de,
            verify_max_de: s.verification.max_de,
            verify_worst_patch: s.verification.worst_patch_id.clone(),
            verify_passed: s.verification.passed,
            wayland: s.capabilities.wayland.clone(),
            wayland_dweb_enabled: s.display_args.web_port.is_some(),
            wayland_patch_open: s.wayland_patch.open,
            wayland_patch_fullscreen: s.wayland_patch.fullscreen,
            wayland_patch_status: s.wayland_patch.status_detail.clone(),
            printer_project_name: s.printer.project_name.clone(),
            printer_color_space: format!("{:?}", s.printer.color_space),
            printer_paper_size: s.printer.paper_size.clone(),
            printer_instrument_code: s.printer.instrument_code.clone(),
            printer_fwa: s.printer.fwa_compensation,
            printer_illuminant: s.printer.illuminant.clone(),
            printer_ink_limit: s.printer.cmyk_ink_limit,
            printer_total_patches: s.printer.total_patches,
            printer_pages: s.printer.layout.pages,
            printer_rows_per_page: s.printer.layout.rows_per_page,
            printer_cols_per_row: s.printer.layout.cols_per_row,
            printer_completed_rows: s.printer.completed_rows,
            printer_active_row_label: s.printer.active_row_label(),
            printer_failed_row: s.printer.failed_row,
            printer_white_tile_ok: s.printer.white_tile_calibrated,
            printer_targen_cli: s.printer.targen_cli(),
            printer_printtarg_cli: s.printer.printtarg_cli(),
            printer_chartread_cli: s.printer.chartread_cli(),
            printer_colprof_cli: s.printer.colprof_cli(),
            printer_status_note: s.printer.last_status_note.clone(),
            scanner_target_kind: format!("{:?}", s.scanner.target_kind),
            scanner_target_cht: s.scanner.target_kind.cht_filename().to_owned(),
            scanner_inner_shrink: s.scanner.inner_shrink,
            scanner_zoom: s.scanner.zoom,
            scanner_pan_u: s.scanner.pan_u,
            scanner_pan_v: s.scanner.pan_v,
            scanner_pan_mode: s.scanner.pan_mode,
            scanner_corners_norm: s.scanner.corners_norm,
            scanner_active_corner: s.scanner.active_corner,
            scanner_image_label: s.scanner.image.label.clone(),
            scanner_image_width: s.scanner.image.width,
            scanner_image_height: s.scanner.image.height,
            scanner_image_bpp: s.scanner.image.audit.bits_per_sample,
            scanner_clip_pct: (s.scanner.image.audit.highlight_clip_ratio() * 100.0) as f32,
            scanner_flagged_patches: s.scanner.flagged_patches.clone(),
            scanner_ref_path: s.scanner.ref_path.as_ref().map(|p| p.display().to_string()),
            spot_ambient_mode: s.spot.ambient_mode,
            spot_continuous_mode: s.spot.continuous_mode,
            spot_xyz: s.spot.current.xyz,
            spot_lab: s.spot.current.lab,
            spot_xy: [spot_x, spot_y],
            spot_uv: [spot_u, spot_v],
            spot_cct_k: s.spot.current.cct_kelvin.unwrap_or(6500.0),
            spot_lux: s.spot.current.lux.unwrap_or(0.0),
            spot_cri_ra: spot_ra,
            spot_cri_r9: spot_r9,
            spot_swatch_rgb: s.spot.measured_swatch_rgb(),
            spot_ref_swatch_rgb: s.spot.reference_swatch_rgb(),
            spot_recommended_nits: s.spot.recommended_display_nits(),
            spot_delta_e_ref: s.spot.delta_e_to_ref,
            spot_cli: s.spot.cli_preview(),
            installed_profiles: s
                .installed_profiles
                .iter()
                .map(|p| p.display().to_string())
                .collect(),
            profile_selected_label: s.profile_inspector.selected_label.clone(),
            profile_compare_label: s.profile_inspector.compare_label.clone(),
            profile_class: sel.profile_class.clone(),
            profile_color_space: sel.color_space.clone(),
            profile_size_bytes: sel.file_size_bytes,
            profile_has_vcgt: sel.has_vcgt,
            profile_has_mhc2: sel.has_mhc2,
            profile_cct_k: sel.cct_kelvin,
            profile_srgb_pct: sel.gamut.map(|g| g.srgb_coverage_pct),
            profile_p3_pct: sel.gamut.map(|g| g.p3_coverage_pct),
            profile_adobe_pct: sel.gamut.map(|g| g.adobe_rgb_coverage_pct),
            profile_tags: sel.tag_signatures.clone(),
            deploy_plan: s.current_deploy_plan(),
            history_entries,
            wireless_running: s.wireless.running,
            wireless_lan_url: s.wireless.lan_url.clone(),
            wireless_sequence: s.wireless.sequence,
            wireless_window_scale: s.wireless.window_scale,
            wireless_qr_svg,
            wireless_receiver_url: s.wireless.receiver_url.clone(),
            wireless_receiver_active: s.wireless.receiver_active,
            wireless_receiver_r: s.wireless.receiver_r,
            wireless_receiver_g: s.wireless.receiver_g,
            wireless_receiver_b: s.wireless.receiver_b,
            wireless_receiver_scale: s.wireless.receiver_scale,
            wireless_receiver_seq: s.wireless.receiver_seq,
            wireless_receiver_status: s.wireless.receiver_status.clone(),
            usb_instruments: s
                .capabilities
                .usb_instruments
                .iter()
                .map(|u| UsbInstrumentSummary {
                    vid: u.vid,
                    pid: u.pid,
                    vendor_name: u.vendor_name.clone(),
                    device_path: u.device_path.clone(),
                    access: match u.access {
                        UsbAccessState::Accessible => "Accessible".to_owned(),
                        UsbAccessState::PermissionDenied => "PermissionDenied".to_owned(),
                        UsbAccessState::DriverSwitchNeeded => "DriverSwitchNeeded".to_owned(),
                        UsbAccessState::Unknown => "Unknown".to_owned(),
                    },
                    remediation_hint: u.remediation_hint.clone(),
                })
                .collect(),
            raw_pty_log: s.raw_pty_log.clone(),
            strings,
        }
    }
}

const ALL_UI_FTL_KEYS: &[&str] = &[
    "app-name",
    "app-version",
    "group-calibration",
    "group-tools",
    "group-devices",
    "nav-display",
    "nav-printer",
    "nav-scanner",
    "nav-spot",
    "nav-profiles",
    "nav-instruments",
    "nav-settings",
    "theme-label",
    "theme-system",
    "theme-light",
    "theme-dark",
    "theme-neutral-gray",
    "mode-neutral-gray",
    "mode-auto-native",
    "mode-neutral-auto-active",
    "locale-switch",
    "action-dismiss",
    "action-reset-defaults",
    "action-browse",
    "action-inspect",
    "action-active",
    "action-rescan",
    "action-close",
    "sidebar-argyll-ready",
    "sidebar-argyll-missing",
    "kpi-gamut",
    "kpi-space",
    "kpi-patches",
    "kpi-progress",
    "kpi-file",
    "kpi-resolution",
    "kpi-zoom",
    "kpi-outliers",
    "display-target-preset",
    "printer-color-space",
    "printer-instrument",
    "printer-patches",
    "printer-illuminant",
    "scanner-target-label",
    "spot-swatch-stage-title",
    "instruments-runtime-hint",
    "wizard-stage-idle",
    "wizard-stage-dispcal",
    "wizard-stage-osd-confirm",
    "wizard-stage-dispread",
    "wizard-stage-colprof",
    "wizard-stage-profcheck",
    "wizard-stage-deploying",
    "wizard-stage-completed",
    "wizard-stage-failed",
    "wizard-step-1",
    "wizard-step-2",
    "wizard-step-3",
    "wizard-step-4",
    "wizard-step-5",
    "display-section-advanced",
    "spot-section-telemetry",
    "status-no-instrument",
    "status-downloading",
    "display-title",
    "display-subtab-calibrate",
    "display-subtab-uniformity",
    "display-breadcrumb",
    "display-section-device",
    "display-section-target",
    "display-section-wizard",
    "display-section-pipeline",
    "display-section-cli",
    "display-section-verify",
    "display-section-history",
    "display-section-terminal",
    "display-select-monitor",
    "display-oled-on",
    "display-oled-off",
    "display-oled-sub",
    "display-preset-srgb",
    "display-preset-p3",
    "display-preset-softproof",
    "display-preset-native",
    "display-target-wp",
    "display-target-xy",
    "display-target-lum",
    "display-target-curve",
    "display-target-gamma",
    "display-target-quality",
    "display-quality-low",
    "display-quality-medium",
    "display-quality-high",
    "display-ccss-import",
    "display-ccss-clear",
    "display-ccmx-wizard",
    "display-ccmx-example",
    "display-wizard-start",
    "display-wizard-osd-done",
    "display-wizard-cancel",
    "display-wizard-skip-osd",
    "display-wizard-auto-deploy",
    "display-step-dispcal",
    "display-step-dispread",
    "display-step-colprof",
    "display-step-profcheck",
    "display-step-stop",
    "display-action-hud",
    "display-action-start",
    "display-action-terminal",
    "display-action-record-history",
    "display-action-export-html",
    "display-action-export-csv",
    "display-preflight-wayland",
    "display-preflight-oled",
    "display-history-empty",
    "verify-pass",
    "verify-fail",
    "verify-pending",
    "uniformity-sample",
    "uniformity-need-reading",
    "uniformity-title",
    "uniformity-grid-9",
    "uniformity-grid-25",
    "uniformity-measure-cell",
    "uniformity-measure-demo",
    "uniformity-reset",
    "uniformity-criterion",
    "pty-key-space",
    "pty-key-continue",
    "pty-key-esc",
    "pty-replay-i1d",
    "pty-replay-i1p",
    "pty-replay-spyder",
    "pty-replay-munki",
    "hud-title",
    "hud-luminance",
    "hud-cct",
    "hud-de",
    "hud-rgb-gain",
    "hud-hint-ok",
    "printer-title",
    "printer-breadcrumb",
    "printer-resume-note",
    "printer-section-chart",
    "printer-section-workbench",
    "printer-section-pipeline",
    "printer-paper-size",
    "printer-fwa-toggle",
    "printer-ink-limit",
    "printer-step-targen",
    "printer-step-printtarg",
    "printer-step-chartread",
    "printer-step-colprof",
    "printer-rescan-row-hint",
    "printer-action-scan-ok",
    "printer-action-scan-err",
    "printer-action-white-tile",
    "printer-action-export-tiff",
    "printer-action-save-proj",
    "printer-action-open-proj",
    "scanner-title",
    "scanner-breadcrumb",
    "scanner-section-target",
    "scanner-section-canvas",
    "scanner-mode-corners",
    "scanner-mode-pan",
    "scanner-action-import-tiff",
    "scanner-action-import-ref",
    "scanner-action-reset-view",
    "scanner-step-scanin",
    "scanner-step-colprof",
    "scanner-zoom-in",
    "scanner-zoom-out",
    "scanner-margin-down",
    "scanner-margin-up",
    "scanner-loupe-label",
    "scanner-input-ok",
    "spot-title",
    "spot-section-live",
    "spot-swatch-measured",
    "spot-swatch-reference",
    "spot-luminance",
    "spot-cct",
    "spot-de",
    "spot-cri",
    "spot-ambient-advice",
    "spot-apply-recommended",
    "spot-continuous",
    "spot-no-ref",
    "spot-mode-ambient",
    "spot-mode-emissive",
    "spot-action-measure",
    "spot-action-set-ref",
    "spot-action-run-live",
    "profiles-title",
    "profiles-subtab-inspector",
    "profiles-subtab-lut3d",
    "profiles-section-dirs",
    "profiles-section-inspector",
    "profiles-section-gamut",
    "profiles-section-deploy",
    "profiles-section-lut3d",
    "profiles-lut-source",
    "profiles-lut-grid",
    "profiles-lut-intent",
    "profiles-lut-export",
    "profiles-lut-note",
    "profiles-action-import",
    "profiles-action-import-compare",
    "profiles-action-compare-p3",
    "profiles-action-compare-srgb",
    "profiles-action-clear-compare",
    "profiles-deploy-action",
    "profiles-deploy-apply-cmd",
    "profiles-deploy-bypass",
    "instruments-title",
    "instruments-section-runtime",
    "instruments-section-usb",
    "instruments-section-wireless",
    "instruments-section-receiver",
    "instruments-action-download",
    "instruments-action-import-archive",
    "instruments-usb-empty",
    "instruments-manifest-none",
    "wireless-start",
    "wireless-stop",
    "wireless-stopped",
    "wireless-patch-white",
    "wireless-patch-gray",
    "wireless-patch-red",
    "wireless-receiver-enter",
    "wireless-receiver-exit",
    "wireless-receiver-hint",
    "wayland-section-title",
    "wayland-status-inactive",
    "wayland-dweb-title",
    "wayland-dweb-sub",
    "wayland-patch-open",
    "wayland-patch-close",
    "wayland-patch-fullscreen",
    "wayland-patch-windowed",
    "settings-title",
    "settings-tab-general",
    "settings-tab-targets",
    "settings-tab-runtime",
    "settings-tab-about",
    "settings-section-general",
    "settings-neutral-lock-sub",
    "settings-vcgt-guard",
    "settings-argyll-path",
    "settings-jobs-path",
    "settings-dweb-port",
    "settings-about-body",
];

fn missing_library_message(loc: &Localizer, library: &str) -> String {
    if library == "libXss.so.1" {
        loc.text("status-argyll-missing-xss")
    } else {
        loc.text_with_args(
            "status-argyll-missing-library",
            &[("library", FluentValue::from(library))],
        )
    }
}

fn route_to_str(r: Route) -> &'static str {
    match r {
        Route::Display => "display",
        Route::Printer => "printer",
        Route::Scanner => "scanner",
        Route::Spot => "spot",
        Route::Profiles => "profiles",
        Route::Instruments => "instruments",
        Route::Settings => "settings",
    }
}

fn parse_route(s: &str) -> Option<Route> {
    match s {
        "display" => Some(Route::Display),
        "printer" => Some(Route::Printer),
        "scanner" => Some(Route::Scanner),
        "spot" => Some(Route::Spot),
        "profiles" => Some(Route::Profiles),
        "instruments" => Some(Route::Instruments),
        "settings" => Some(Route::Settings),
        _ => None,
    }
}

fn preset_to_str(p: DisplayPreset) -> &'static str {
    match p {
        DisplayPreset::SrgbD65 => "srgb_d65",
        DisplayPreset::DisplayP3 => "display_p3",
        DisplayPreset::PrintSoftProofD50 => "soft_proof_d50",
        DisplayPreset::NativeProfileOnly => "native",
    }
}

fn parse_preset(s: &str) -> Option<DisplayPreset> {
    match s {
        "srgb_d65" => Some(DisplayPreset::SrgbD65),
        "display_p3" => Some(DisplayPreset::DisplayP3),
        "soft_proof_d50" => Some(DisplayPreset::PrintSoftProofD50),
        "native" => Some(DisplayPreset::NativeProfileOnly),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(target_os = "linux")]
    #[test]
    fn auto_calibration_only_deploys_a_fresh_verified_profile_to_the_selected_display() {
        use std::fs;
        use std::os::unix::fs::PermissionsExt;
        use std::time::{Duration, Instant};

        fn run(ctrl: &mut AchromaController) -> UiSnapshot {
            ctrl.dispatch(UiCommand::StartAutoCalibration);
            let deadline = Instant::now() + Duration::from_secs(5);
            while ctrl.live_job.is_some() {
                assert!(
                    Instant::now() < deadline,
                    "stalled at {:?}",
                    ctrl.live_job_label
                );
                ctrl.poll_live_job();
                std::thread::sleep(Duration::from_millis(5));
            }
            ctrl.snapshot()
        }

        let tmp = create_session_job_dir(&std::env::temp_dir(), "achroma_wizard").unwrap();
        let bin_dir = tmp.join("test tools");
        fs::create_dir(&bin_dir).unwrap();
        let tool = |name: &str, body: &str| {
            let path = bin_dir.join(name);
            fs::write(&path, format!("#!/bin/sh\nset -e\n{body}\n")).unwrap();
            fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
        };
        let mut ctrl = AchromaController::new_with_data_dir(Some(tmp.clone()));
        ctrl.state.capabilities.profile_install_dir = tmp.join("profiles");
        ctrl.state.capabilities.wayland = Default::default();
        ctrl.state.display_args.web_port = None;
        ctrl.state.display_args.display_index = 2;
        ctrl.state.argyll_status = BinaryAvailability::Ready {
            bin_dir: bin_dir.clone(),
            version: achroma_argyll::ArgyllVersion::MIN_SUPPORTED,
        };
        fs::write(
            bin_dir.join("source.icc"),
            LutSourceSpace::Srgb.moxcms_profile().encode().unwrap(),
        )
        .unwrap();
        tool("dispcal", "touch display_d65.cal");
        tool("targen", "touch display_d65.ti1");
        tool(
            "dispread",
            r#"test -f display_d65.ti1
cat > display_d65.ti3 <<'END'
CTI3
DEVICE_CLASS "DISPLAY"
TARGET_INSTRUMENT "Test meter"
LUMINANCE_XYZ_CDM2 "114.05 120 130.66"
BEGIN_DATA_FORMAT
SAMPLE_ID RGB_R RGB_G RGB_B XYZ_X XYZ_Y XYZ_Z
END_DATA_FORMAT
BEGIN_DATA
1 100 100 100 95.04 100 108.88
2 0 0 0 0.1 0.1 0.1
END_DATA
END"#,
        );
        tool(
            "colprof",
            r#"cp "$(dirname "$0")/source.icc" display_d65.icc"#,
        );
        tool("dispwin", r#"echo "$@" >> "$(dirname "$0")/activated""#);
        let check = "echo '[0.1] 1: 1 1 1 -> 100 0 0 should be 99.9 0 0'
                     echo '[0.7] 2: 0 0 0 -> 0 0 0 should be 0.7 0 0'
                     echo 'Profile check complete, errors(CIEDE2000): max. = 0.7, avg. = 0.4, RMS = 0.5'";
        tool("profcheck", check);
        let first = run(&mut ctrl);
        assert_eq!(first.auto_cal_stage, "completed", "{:?}", first.notice);
        assert!(first.verify_passed);
        assert_eq!(first.verify_worst_patch, "2");
        assert_eq!(first.verify_p95_de, 0.7);
        assert_eq!(ctrl.state.verification.patches.len(), 2);
        assert_eq!(ctrl.state.history_ledger.entries.len(), 1);
        let entry = &ctrl.state.history_ledger.entries[0];
        assert_eq!(entry.instrument, "Test meter");
        assert_eq!(entry.luminance_nits, 120.0);
        assert_eq!(entry.contrast_ratio, 1000.0);
        let activated = bin_dir.join("activated");
        assert!(
            fs::read_to_string(&activated)
                .unwrap()
                .starts_with("-d2 -I ")
        );

        for body in [
            "exit 0".to_owned(),
            format!("{check}\nexit 9"),
            check.lines().skip(1).collect::<Vec<_>>().join("\n"),
        ] {
            tool("profcheck", &body);
            let retry = run(&mut ctrl);
            assert_ne!(first.active_job_dir, retry.active_job_dir);
            assert_eq!(retry.auto_cal_stage, "failed");
            assert!(!retry.verify_passed);
            assert_eq!(ctrl.state.history_ledger.entries.len(), 1);
        }
        tool("profcheck", &check.replace("0.7", "4.7"));
        let failed = run(&mut ctrl);
        assert_eq!(failed.auto_cal_stage, "failed");
        assert!(!failed.verify_passed);
        assert_eq!(failed.verify_max_de, 4.7);

        tool("profcheck", check);
        tool("dispwin", "exit 5");
        let deploy_failed = run(&mut ctrl);
        assert_eq!(deploy_failed.auto_cal_stage, "failed");
        assert!(deploy_failed.verify_passed);
        assert!(deploy_failed.notice.unwrap().contains("dispwin failed"));

        tool("colprof", "exit 0");
        let missing = run(&mut ctrl);
        assert_eq!(missing.auto_cal_stage, "failed");
        assert!(missing.notice.unwrap().contains("display_d65.icc"));
        fs::remove_file(bin_dir.join("targen")).unwrap();
        let unavailable = run(&mut ctrl);
        assert_eq!(unavailable.auto_cal_stage, "failed");
        assert!(unavailable.notice.unwrap().contains("targen"));
        assert_eq!(fs::read_to_string(activated).unwrap().lines().count(), 1);
        fs::remove_dir_all(tmp).unwrap();
    }

    #[test]
    fn ccmx_example_does_not_replace_the_active_correction() {
        let tmp = create_session_job_dir(&std::env::temp_dir(), "achroma_ccmx").unwrap();
        let mut ctrl = AchromaController::new_with_data_dir(Some(tmp.clone()));
        let preview = ctrl.dispatch(UiCommand::GenerateCcmxWizard);
        assert!(preview.display_ccss_path.is_none());
        assert!(
            preview
                .display_ccmx_summary
                .unwrap()
                .contains("example.ccmx")
        );
        let selected = tmp.join("meter.ccmx");
        std::fs::write(&selected, "user correction").unwrap();
        let path = selected.display().to_string();
        let loaded = ctrl.dispatch(UiCommand::ImportDisplayCcss { path: path.clone() });
        assert!(loaded.display_ccmx_summary.is_none());
        let again = ctrl.dispatch(UiCommand::GenerateCcmxWizard);
        assert_eq!(again.display_ccss_path, Some(path));
        assert!(again.display_ccmx_summary.is_none());
        assert!(again.active_job_dir.is_none());
        std::fs::remove_dir_all(tmp).unwrap();
    }

    #[test]
    fn cancellation_ignores_queued_pty_events_and_clears_the_prompt() {
        let mut ctrl = AchromaController::new_with_data_dir(Some(
            std::env::temp_dir().join("achroma-cancel-test"),
        ));
        ctrl.state.auto_cal_stage = AutoCalStage::RunningProfcheck;
        ctrl.state.patch_progress = Some((3, 4));
        ctrl.state.active_prompt = Some("Continue".into());
        ctrl.live_job = Some(JobRunner::start_mock("Patch 4 of 4\n"));
        ctrl.live_job_label = Some("profcheck".into());
        let snap = ctrl.dispatch(UiCommand::CancelAutoCalibration);
        assert!(!snap.live_job_running);
        assert!(snap.patch_progress_current.is_none() && snap.active_prompt.is_none());
        assert_eq!(snap.auto_cal_stage, "idle");
        assert!(!ctrl.poll_live_job());
        assert!(!snap.raw_pty_log.iter().any(|line| line.contains("Patch 4")));
    }

    #[test]
    fn controller_v11_themes_uniformity_lut3d_spot_and_pan_work_end_to_end() {
        let tmp = std::env::temp_dir().join(format!("achroma-ctrl-v11-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        let mut ctrl = AchromaController::new_with_data_dir(Some(tmp.clone()));
        let snap = ctrl.snapshot();
        assert_eq!(snap.theme_mode, "system");
        assert!(snap.history_entries.is_empty());
        assert!(!snap.verify_passed);
        assert!(!snap.uniformity_passed);
        assert_eq!(snap.uniformity_status, snap.strings["verify-pending"]);
        assert!(!snap.effective_neutral_gray);
        for (k, v) in &snap.strings {
            assert_ne!(k, v, "missing FTL translation for key {k}");
        }

        // Switching to Scanner and Spot must NEVER flip window dark
        let snap = ctrl.dispatch(UiCommand::Navigate {
            route: "scanner".into(),
        });
        assert!(!snap.effective_neutral_gray);
        let snap = ctrl.dispatch(UiCommand::Navigate {
            route: "spot".into(),
        });
        assert!(!snap.effective_neutral_gray);
        assert!(snap.spot_cri_ra > 50.0);
        assert!(snap.spot_recommended_nits >= 80.0);

        // Uniformity 9-pt & 25-pt chart
        let snap = ctrl.dispatch(UiCommand::SetUniformityGridSize { side: 5 });
        assert_eq!(snap.uniformity_side, 5);
        let demo = ctrl.dispatch(UiCommand::UniformityPopulateDemo);
        assert!(!demo.uniformity_passed);
        assert_eq!(demo.uniformity_status, demo.strings["uniformity-sample"]);
        let u_dl = ctrl.build_chart(ChartKind::DisplayUniformity, 320.0, 260.0);
        assert!(!u_dl.ops.is_empty());

        // 3D LUT .cube export
        let lut_path = tmp.join("test_display.cube");
        let snap = ctrl.dispatch(UiCommand::SetLutGridSize { size: 17 });
        assert_eq!(snap.lut_grid_size, 17);
        let _ = ctrl.dispatch(UiCommand::ExportCubeLut {
            path: lut_path.display().to_string(),
        });
        let cube_text = std::fs::read_to_string(&lut_path).unwrap();
        assert!(cube_text.contains("LUT_3D_SIZE 17"));

        let _ = std::fs::remove_dir_all(&tmp);
    }
}
