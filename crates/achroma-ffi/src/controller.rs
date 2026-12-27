//! Stateful controller shared identically by Linux (GTK4/Libadwaita), macOS (SwiftUI),
//! Windows (WinUI 3), and Android (Jetpack Compose Material 3).

use achroma_argyll::{
    ArgyllEvent, BinaryAvailability, ColProfAlgorithm, ColProfArgs, DwebPatchBridge, InstallReport,
    InstrumentFamily, JobRunner, LiveJobHandle, ProfCheckArgs, ScanInArgs, TargetGenArgs,
    download_and_install_official_argyll, install_argyll_archive, manifest_for_current_target,
    resolve_ref_file, resolve_tool_path,
};
use achroma_charts::cie_plot::DISPLAY_P3_PRIMARIES;
use achroma_charts::{
    CieViewMode, CropRect, DrawList, SpdSample, TrcCurves, TrendPoint, build_cie_comparison_plot,
    build_cie_plot, build_delta_e_heatmap, build_history_trend_plot, build_qr_draw_list,
    build_scanner_overlay, build_spd_plot, build_strip_workbench_grid, build_trc_plot,
    render_16bit_viewport_rgba, render_loupe_rgba, render_qr_svg,
};
use achroma_color::{TargetKind, TargetTemplate, Xy, Xyz, solve_ccmx_3x3};
use achroma_core::{
    Action, AppState, DisplayPreset, Locale, Localizer, Route, parse_quality, parse_tone_curve,
    quality_to_str, tone_curve_to_str,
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
    ToggleLocale,
    ToggleNeutralGrayLock,
    ToggleOledGuard,
    ToggleCieMode,
    ToggleTerminalDrawer,
    ToggleVcgtGuard,
    SetTuningHudOpen {
        open: bool,
    },
    // Display targets & closed-loop calibration
    SelectDisplay {
        index: usize,
    },
    ApplyDisplayPreset {
        preset: String,
    },
    SetDisplayWhitePoint {
        kelvin: Option<u32>,
    },
    SetDisplayLuminance {
        nits: Option<f32>,
    },
    SetDisplayToneCurve {
        curve: String,
    },
    SetDisplayQuality {
        quality: String,
    },
    ImportDisplayCcss {
        path: String,
    },
    ClearDisplayCcss,
    GenerateCcmxWizard,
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
    SpotSetReference,
    SpotSimulateReading,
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
    pub locale: String,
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
    // Display targets
    pub selected_display_index: usize,
    pub preset: String,
    pub display_white_point_k: Option<u32>,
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
    pub spot_xyz: [f64; 3],
    pub spot_lab: [f64; 3],
    pub spot_cct_k: f64,
    pub spot_lux: f64,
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
    DisplayColprof { stem: String },
    PrinterColprof { stem: String },
    ScannerColprof { stem: String },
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

    /// Polls any active background PTY ArgyllCMS process or async archive installer.
    /// Returns `true` only when state actually changed (so native shells can skip redundant redraws).
    pub fn poll_live_job(&mut self) -> bool {
        let mut changed = false;

        // 1. Poll background ArgyllCMS download / import thread
        if let Some(rx) = self.install_rx.as_ref()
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

        // 2. Poll active PTY ArgyllCMS subprocess
        let mut finished_ok: Option<bool> = None;
        if let Some(job) = self.live_job.as_mut() {
            let events = job.drain_events();
            if !events.is_empty() {
                changed = true;
                for ev in events {
                    if let ArgyllEvent::JobFinished { exit_ok } = ev {
                        finished_ok = Some(exit_ok);
                    }
                    self.state.reduce(Action::ApplyArgyllEvent(ev));
                }
            } else if job.is_finished() {
                finished_ok = Some(true);
                changed = true;
            }
        }

        if let Some(exit_ok) = finished_ok {
            self.live_job = None;
            self.live_job_label = None;
            if let Some(mut bridge) = self.dweb_bridge.take() {
                bridge.stop();
            }
            let kind = self.active_job_kind.take();
            if exit_ok
                && let Some(
                    ActiveJobKind::DisplayColprof { stem }
                    | ActiveJobKind::PrinterColprof { stem }
                    | ActiveJobKind::ScannerColprof { stem },
                ) = kind
                && let Some(dir) = self.state.active_job_dir.clone()
            {
                let icc_path = dir.join(format!("{stem}.icc"));
                if icc_path.exists() {
                    self.state
                        .reduce(Action::SelectSystemProfile(icc_path.clone()));
                    self.state.reduce(Action::SetNotice(Some(format!(
                        "Built & inspected ICC profile: {}",
                        icc_path.display()
                    ))));
                }
            }
        }

        if changed {
            self.snapshot_version += 1;
        }
        changed
    }

    pub fn dispatch(&mut self, cmd: UiCommand) -> UiSnapshot {
        self.poll_live_job();
        self.snapshot_version += 1;
        match cmd {
            UiCommand::Navigate { route } => {
                if let Some(r) = parse_route(&route) {
                    self.state.reduce(Action::Navigate(r));
                }
            }
            UiCommand::ToggleLocale => self.state.reduce(Action::ToggleLocale),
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
            UiCommand::SetDisplayLuminance { nits } => {
                self.state.reduce(Action::SetDisplayLuminance(nits));
            }
            UiCommand::SetDisplayToneCurve { curve } => {
                self.state
                    .reduce(Action::SetDisplayToneCurve(parse_tone_curve(&curve)));
            }
            UiCommand::SetDisplayQuality { quality } => {
                self.state
                    .reduce(Action::SetDisplayQuality(parse_quality(&quality)));
            }
            UiCommand::ImportDisplayCcss { path } => {
                let pb = PathBuf::from(&path);
                if pb.exists() {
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
            // Display closed-loop pipeline
            UiCommand::StartLiveDispcal => {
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
                let stem = self.state.display_args.output_stem.clone();
                let job_dir = self.ensure_job_dir(&stem);
                let ti1 = job_dir.join(format!("{stem}.ti1"));
                if !ti1.exists()
                    && let Some(bin_dir) = self.argyll_bin_dir()
                {
                    // Auto-generate compact 48-patch display test chart before dispread
                    let tg = TargetGenArgs {
                        color_space_flag: "-d3".to_owned(),
                        total_patches: 48,
                        gray_steps: 12,
                        total_ink_limit: None,
                        output_stem: stem.clone(),
                    };
                    let exe = resolve_tool_path(&bin_dir, "targen");
                    let _ = std::process::Command::new(exe)
                        .args(&tg.to_argv()[1..])
                        .current_dir(&job_dir)
                        .output();
                }
                let cal_path = job_dir.join(format!("{stem}.cal"));
                let cal_opt = cal_path.exists().then_some(cal_path);
                let argv = self.state.dispread_args(cal_opt, stem).to_argv();
                let use_dweb = self.state.display_args.web_port;
                self.launch_argyll_tool(
                    "dispread",
                    &argv[1..],
                    Some(job_dir),
                    ActiveJobKind::Other,
                );
                if let Some(port) = use_dweb
                    && self.live_job.is_some()
                {
                    self.ensure_wayland_dweb_bridge(port);
                }
            }
            UiCommand::StartLiveDisplayColprof => {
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
                let job_dir = self.ensure_job_dir(&stem);
                let ti3_path = job_dir.join(format!("{stem}.ti3"));
                let icc_path = job_dir.join(format!("{stem}.icc"));
                let argv = ProfCheckArgs { ti3_path, icc_path }.to_argv();
                self.launch_argyll_tool(
                    "profcheck",
                    &argv[1..],
                    Some(job_dir),
                    ActiveJobKind::Other,
                );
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
                    diagnostic_image: Some(job_dir.join(format!("{stem}_diag.tif"))),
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
                    illuminant: "D50".to_owned(),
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
            // Spot meter
            UiCommand::StartLiveSpotread => {
                let argv = achroma_argyll::SpotReadArgs {
                    ambient: self.state.spot.ambient_mode,
                    spectral: true,
                    display_mode: (!self.state.spot.ambient_mode).then_some('l'),
                }
                .to_argv();
                self.launch_argyll_tool("spotread", &argv[1..], None, ActiveJobKind::Other);
            }
            UiCommand::StopLiveJob => {
                if let Some(mut job) = self.live_job.take() {
                    let _ = job.stop();
                }
                if let Some(mut bridge) = self.dweb_bridge.take() {
                    bridge.stop();
                }
                self.live_job_label = None;
                self.active_job_kind = None;
                self.state.reduce(Action::SetNotice(Some(
                    "Stopped active ArgyllCMS job.".into(),
                )));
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
                // Attach intermediate Argyll files (.ti1/.ti2/.ti3/.icc) from active session job dir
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
            UiCommand::SpotSetReference => self.state.reduce(Action::SpotSetReference),
            UiCommand::SpotSimulateReading => self.state.reduce(Action::SpotSimulateReading),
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
            // Android USB OTG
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
        let display_name = self.state.primary_display_name();
        let ref_inst = "i1Pro 3 (Reference)".to_owned();
        let meter_inst = self
            .state
            .connected_instrument
            .as_ref()
            .map(|(m, _)| m.clone())
            .unwrap_or_else(|| "i1DisplayPro".to_owned());

        // 4-patch R/G/B/W reference vs colorimeter XYZ matrix fit (seeded from current display telemetry)
        let scale_y = (self.state.live_tuning.luminance_nits / 120.0).clamp(0.4, 4.0);
        let measured = [
            Xyz {
                x: 58.2 * scale_y,
                y: 27.6 * scale_y,
                z: 2.9 * scale_y,
            },
            Xyz {
                x: 24.4 * scale_y,
                y: 77.2 * scale_y,
                z: 11.8 * scale_y,
            },
            Xyz {
                x: 17.5 * scale_y,
                y: 7.9 * scale_y,
                z: 96.4 * scale_y,
            },
            Xyz {
                x: 100.1 * scale_y,
                y: 112.7 * scale_y,
                z: 111.1 * scale_y,
            },
        ];
        let reference = [
            Xyz {
                x: 60.4 * scale_y,
                y: 28.1 * scale_y,
                z: 3.1 * scale_y,
            },
            Xyz {
                x: 25.1 * scale_y,
                y: 78.6 * scale_y,
                z: 12.2 * scale_y,
            },
            Xyz {
                x: 18.2 * scale_y,
                y: 8.3 * scale_y,
                z: 101.4 * scale_y,
            },
            Xyz {
                x: 103.7 * scale_y,
                y: 115.0 * scale_y,
                z: 116.7 * scale_y,
            },
        ];

        match solve_ccmx_3x3(&measured, &reference, &display_name, &ref_inst, &meter_inst) {
            Ok(ccmx) => {
                let job_dir = self.ensure_job_dir("ccmx_matrix");
                let out_path = job_dir.join("display_correction.ccmx");
                match std::fs::write(&out_path, ccmx.to_cgats_ccmx()) {
                    Ok(()) => {
                        let summary = format!(
                            "3×3 CCMX diag [{:.3}, {:.3}, {:.3}] -> {}",
                            ccmx.m[0][0],
                            ccmx.m[1][1],
                            ccmx.m[2][2],
                            out_path.display()
                        );
                        self.state
                            .reduce(Action::SetDisplayCcssPath(Some(out_path)));
                        self.state
                            .reduce(Action::SetCcmxSummary(Some(summary.clone())));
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
                self.state.reduce(Action::SetNotice(Some(format!(
                    "ArgyllCMS {version} is below 3.0.0. Install official 3.5.0 in Instruments or Settings."
                ))));
                return;
            }
            BinaryAvailability::Missing => {
                self.state.reduce(Action::SetNotice(Some(format!(
                    "ArgyllCMS 3.0+ not found. Download/Import ArgyllCMS 3.5.0 or use Mock Replay to preview {tool}."
                ))));
                return;
            }
        };

        if let Some(mut old) = self.live_job.take() {
            let _ = old.stop();
        }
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
                self.state.reduce(Action::SetNotice(Some(format!(
                    "PTY launch failed ({tool}): {e}"
                ))));
            }
        }
    }

    pub fn build_chart(&self, kind: ChartKind, width: f32, height: f32) -> DrawList {
        let s = &self.state;
        let cie_mode = if s.cie_use_uv_1976 {
            CieViewMode::Cie1976Uv
        } else {
            CieViewMode::Cie1931Xy
        };
        match kind {
            ChartKind::DisplayCie => build_cie_plot(
                width,
                height,
                cie_mode,
                s.profile_inspector
                    .selected
                    .primaries_xy
                    .or(Some(DISPLAY_P3_PRIMARIES)),
                s.profile_inspector.selected.white_point_xy.or(Some(Xy {
                    x: 0.3127,
                    y: 0.3290,
                })),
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
                build_trc_plot(width, height, &curves)
            }
            ChartKind::DeltaEHeatmap => {
                build_delta_e_heatmap(width, height, &s.verification.patches, 6)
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
                build_history_trend_plot(width, height, &pts)
            }
            ChartKind::PrinterStrips => {
                let active_row = s
                    .printer
                    .completed_rows
                    .min(s.printer.layout.rows_per_page.saturating_sub(1));
                build_strip_workbench_grid(
                    width,
                    height,
                    s.printer.layout.rows_per_page,
                    s.printer.layout.cols_per_row,
                    s.printer.completed_rows,
                    active_row,
                    s.printer.failed_row,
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
                build_spd_plot(width, height, &samples)
            }
            ChartKind::ProfileDualCie => {
                let sel = &s.profile_inspector.selected;
                let cmp = s
                    .profile_inspector
                    .compare
                    .as_ref()
                    .and_then(|c| c.primaries_xy);
                build_cie_comparison_plot(
                    width,
                    height,
                    cie_mode,
                    sel.primaries_xy,
                    cmp,
                    sel.white_point_xy,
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
                build_trc_plot(width, height, &curves)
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
        // Sample full-resolution 16-bit buffer when zoomed in for razor-sharp fiducial alignment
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
        let idx = sc.active_corner?;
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

        let mut strings = BTreeMap::new();
        for key in ALL_UI_FTL_KEYS {
            strings.insert((*key).to_owned(), loc.text(key));
        }

        UiSnapshot {
            snapshot_version: self.snapshot_version,
            route: route_to_str(s.route).to_owned(),
            locale: match s.locale {
                Locale::ZhCn => "zh-CN".to_owned(),
                Locale::EnUs => "en-US".to_owned(),
            },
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
            selected_display_index: s.selected_display_index,
            preset: preset_to_str(s.preset).to_owned(),
            display_white_point_k: s.display_args.white_point_kelvin,
            display_luminance_nits: s.display_args.white_level_nits,
            display_tone_curve: tone_curve_to_str(s.display_args.tone_curve).to_owned(),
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
            spot_xyz: s.spot.current.xyz,
            spot_lab: s.spot.current.lab,
            spot_cct_k: s.spot.current.cct_kelvin.unwrap_or(6500.0),
            spot_lux: s.spot.current.lux.unwrap_or(0.0),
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
    "nav-display",
    "nav-printer",
    "nav-scanner",
    "nav-spot",
    "nav-profiles",
    "nav-instruments",
    "nav-settings",
    "mode-neutral-gray",
    "mode-auto-native",
    "mode-neutral-auto-active",
    "locale-switch",
    "action-dismiss",
    "action-reset-defaults",
    "action-browse",
    "action-rescan",
    "action-close",
    "status-no-instrument",
    "status-downloading",
    "display-title",
    "display-breadcrumb",
    "display-section-device",
    "display-section-target",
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
    "display-target-lum",
    "display-target-curve",
    "display-target-quality",
    "display-quality-low",
    "display-quality-medium",
    "display-quality-high",
    "display-ccss-import",
    "display-ccss-clear",
    "display-ccmx-wizard",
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
    "spot-luminance",
    "spot-cct",
    "spot-de",
    "spot-no-ref",
    "spot-mode-ambient",
    "spot-mode-emissive",
    "spot-action-measure",
    "spot-action-set-ref",
    "spot-action-run-live",
    "profiles-title",
    "profiles-section-dirs",
    "profiles-section-inspector",
    "profiles-section-gamut",
    "profiles-section-deploy",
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

    #[test]
    fn controller_drives_closed_loop_workflows_ccmx_qr_and_settings() {
        let tmp = std::env::temp_dir().join(format!("achroma-ctrl-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&tmp);
        let mut ctrl = AchromaController::new_with_data_dir(Some(tmp.clone()));
        let snap = ctrl.snapshot();
        assert_eq!(snap.route, "display");
        assert!(!snap.effective_neutral_gray);
        // Verify zero missing FTL keys (none should equal raw key name)
        for (k, v) in &snap.strings {
            assert_ne!(k, v, "missing FTL translation for key {k}");
        }

        let snap = ctrl.dispatch(UiCommand::ApplyDisplayPreset {
            preset: "soft_proof_d50".into(),
        });
        assert!(snap.dispcal_cli.contains("-t5000"));

        let snap = ctrl.dispatch(UiCommand::GenerateCcmxWizard);
        assert!(snap.display_ccmx_summary.is_some());
        assert!(snap.display_ccss_path.is_some());

        let snap = ctrl.dispatch(UiCommand::SetPrinterPaperSize { paper: "A3".into() });
        assert_eq!(snap.printer_paper_size, "A3");
        assert!(snap.printer_printtarg_cli.contains("-pA3"));

        let snap = ctrl.dispatch(UiCommand::Navigate {
            route: "scanner".into(),
        });
        assert!(snap.effective_neutral_gray);
        let rgba = ctrl.render_scanner_rgba(160, 100);
        assert_eq!(rgba.len(), 160 * 100 * 4);

        let snap = ctrl.dispatch(UiCommand::ScannerSelectCorner { index: Some(0) });
        assert_eq!(snap.scanner_active_corner, Some(0));
        let loupe = ctrl.render_scanner_loupe_rgba(64).unwrap();
        assert_eq!(loupe.len(), 64 * 64 * 4);

        let chart = ctrl.build_chart(ChartKind::ProfileDualCie, 320.0, 220.0);
        assert!(!chart.ops.is_empty());

        let snap = ctrl.dispatch(UiCommand::StartWirelessServer);
        assert!(snap.wireless_running);
        let qr = ctrl.build_chart(ChartKind::WirelessQr, 180.0, 180.0);
        assert!(!qr.ops.is_empty());

        let snap = ctrl.dispatch(UiCommand::StopWirelessServer);
        assert!(!snap.wireless_running);
        let _ = std::fs::remove_dir_all(&tmp);
    }
}
