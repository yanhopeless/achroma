//! Stateful controller shared identically by Linux (GTK4/Libadwaita), macOS (SwiftUI),
//! Windows (WinUI 3), and Android (Jetpack Compose Material 3).

use achroma_argyll::{
    BinaryAvailability, InstrumentFamily, JobRunner, LiveJobHandle,
    download_and_install_official_argyll, install_argyll_archive, manifest_for_current_target,
    resolve_tool_path,
};
use achroma_charts::cie_plot::DISPLAY_P3_PRIMARIES;
use achroma_charts::{
    CieViewMode, CropRect, DrawList, SpdSample, TrcCurves, TrendPoint, build_cie_comparison_plot,
    build_cie_plot, build_delta_e_heatmap, build_history_trend_plot, build_scanner_overlay,
    build_spd_plot, build_strip_workbench_grid, build_trc_plot, render_16bit_viewport_rgba,
    render_loupe_rgba, render_qr_svg,
};
use achroma_color::{TargetKind, TargetTemplate, Xy};
use achroma_core::{Action, AppState, DisplayPreset, Locale, Localizer, Route};
use achroma_hal::{
    CompositorDeployPlan, UsbAccessState, WaylandCapabilities, WaylandPatchConfig,
    WaylandPatchHandle,
};
use achroma_net::{PatchPayload, WirelessPatchServer};
use achroma_session::{ColProjBundle, PrinterColorSpace, encode_untagged_16bit_chart_tiff};
use fluent_bundle::FluentValue;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;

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
    ApplyDisplayPreset {
        preset: String,
    },
    RescanEnvironment,
    RecordCalibrationSnapshot,
    ClearNotice,
    // Live ArgyllCMS PTY & Installer
    StartLiveDispcal,
    StartLiveSpotread,
    StartLiveChartread,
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
    SetPrinterPatchCount {
        count: u32,
    },
    SetPrinterColorSpace {
        space: String,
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
    // Wireless LAN patch server
    StartWirelessServer,
    StopWirelessServer,
    SetWirelessPatchColor {
        r: f32,
        g: f32,
        b: f32,
    },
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
    pub notice: Option<String>,
    pub preset: String,
    pub dispcal_cli: String,
    pub primary_display: String,
    pub displays: Vec<DisplaySummary>,
    pub connected_instrument: Option<String>,
    pub argyll_status: String,
    pub argyll_ready: bool,
    pub argyll_manifest_summary: String,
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
    // Wireless LAN patch server
    pub wireless_running: bool,
    pub wireless_lan_url: String,
    pub wireless_sequence: u64,
    pub wireless_window_scale: f32,
    pub wireless_qr_svg: Option<String>,
    // USB & PTY
    pub usb_instruments: Vec<UsbInstrumentSummary>,
    pub raw_pty_log: Vec<String>,
    // Pre-localized UI copy dictionary (Mozilla Fluent)
    pub strings: BTreeMap<String, String>,
}

pub struct AchromaController {
    state: AppState,
    live_job: Option<LiveJobHandle>,
    live_job_label: Option<String>,
    wireless: Option<WirelessPatchServer>,
    wayland_patch: Option<WaylandPatchHandle>,
    android_usb_fd: Option<i32>,
}

impl Default for AchromaController {
    fn default() -> Self {
        Self::new()
    }
}

impl AchromaController {
    pub fn new() -> Self {
        Self {
            state: AppState::default(),
            live_job: None,
            live_job_label: None,
            wireless: None,
            wayland_patch: None,
            android_usb_fd: None,
        }
    }

    pub fn state(&self) -> &AppState {
        &self.state
    }

    pub fn route_slug(&self) -> &'static str {
        route_to_str(self.state.route)
    }

    /// Polls any active background PTY ArgyllCMS process and folds parsed events into state.
    pub fn poll_live_job(&mut self) -> bool {
        let Some(job) = self.live_job.as_ref() else {
            return false;
        };
        let events = job.drain_events();
        if events.is_empty() {
            return false;
        }
        for ev in events {
            self.state.reduce(Action::ApplyArgyllEvent(ev));
        }
        true
    }

    pub fn dispatch(&mut self, cmd: UiCommand) -> UiSnapshot {
        self.poll_live_job();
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
            UiCommand::ApplyDisplayPreset { preset } => {
                if let Some(p) = parse_preset(&preset) {
                    self.state.reduce(Action::ApplyDisplayPreset(p));
                }
            }
            UiCommand::RescanEnvironment => self.state.reduce(Action::RescanEnvironment),
            UiCommand::RecordCalibrationSnapshot => {
                self.state.reduce(Action::RecordCalibrationSnapshot);
            }
            UiCommand::ClearNotice => self.state.reduce(Action::SetNotice(None)),
            // Live ArgyllCMS PTY runner
            UiCommand::StartLiveDispcal => {
                let argv = self.state.display_args.to_argv();
                self.launch_argyll_tool("dispcal", &argv[1..]);
            }
            UiCommand::StartLiveSpotread => {
                let argv = achroma_argyll::SpotReadArgs {
                    ambient: self.state.spot.ambient_mode,
                    spectral: true,
                    display_mode: (!self.state.spot.ambient_mode).then_some('l'),
                }
                .to_argv();
                self.launch_argyll_tool("spotread", &argv[1..]);
            }
            UiCommand::StartLiveChartread => {
                let argv = achroma_argyll::ChartReadArgs {
                    resume_partial: self.state.printer.completed_rows > 0,
                    patch_mode: false,
                    stem: self.state.printer.project_name.clone(),
                }
                .to_argv();
                self.launch_argyll_tool("chartread", &argv[1..]);
            }
            UiCommand::StopLiveJob => {
                if let Some(mut job) = self.live_job.take() {
                    let _ = job.stop();
                }
                self.live_job_label = None;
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
                if let Some(entry) = manifest_for_current_target() {
                    match download_and_install_official_argyll(entry, None) {
                        Ok(rep) => {
                            self.state.reduce(Action::RescanEnvironment);
                            self.state.reduce(Action::SetNotice(Some(format!(
                                "Installed {} ArgyllCMS binaries into {}",
                                rep.extracted_count,
                                rep.bin_dir.display()
                            ))));
                        }
                        Err(e) => {
                            self.state
                                .reduce(Action::SetNotice(Some(format!("ArgyllCMS install: {e}"))));
                        }
                    }
                } else {
                    self.state.reduce(Action::SetNotice(Some(
                        "No official ArgyllCMS archive manifest for this CPU/OS target.".into(),
                    )));
                }
            }
            UiCommand::ImportArgyllArchive { path } => {
                let target = achroma_argyll::default_managed_argyll_dir();
                match install_argyll_archive(std::path::Path::new(&path), &target, None) {
                    Ok(rep) => {
                        self.state.reduce(Action::RescanEnvironment);
                        self.state.reduce(Action::SetNotice(Some(format!(
                            "Extracted {} ArgyllCMS binaries into {}",
                            rep.extracted_count,
                            rep.bin_dir.display()
                        ))));
                    }
                    Err(e) => {
                        self.state.reduce(Action::SetNotice(Some(format!(
                            "Archive import failed: {e}"
                        ))));
                    }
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
                        self.wayland_patch = Some(win);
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
            UiCommand::CloseWaylandPatch => {
                if let Some(mut win) = self.wayland_patch.take() {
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
                if let Some(win) = self.wayland_patch.as_ref() {
                    win.set_patch(r, g, b, scale, 0.0);
                }
                self.state.reduce(Action::SetWaylandPatchColor { r, g, b });
            }
            // Printer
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
                let bundle = self.state.printer.to_bundle();
                let msg = match bundle.save_zip(std::path::Path::new(&path)) {
                    Ok(()) => format!("Saved .colproj: {path}"),
                    Err(e) => format!("Failed to save .colproj: {e}"),
                };
                self.state.reduce(Action::SetNotice(Some(msg)));
            }
            UiCommand::ImportColProj { path } => {
                match ColProjBundle::load_zip(std::path::Path::new(&path)) {
                    Ok(bundle) => self
                        .state
                        .reduce(Action::PrinterLoadBundle(Box::new(bundle))),
                    Err(e) => self.state.reduce(Action::SetNotice(Some(format!(
                        "Failed to load .colproj: {e}"
                    )))),
                }
            }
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
                    let label = PathBuf::from(&path)
                        .file_name()
                        .map(|n| n.to_string_lossy().into_owned())
                        .unwrap_or(path);
                    self.state
                        .reduce(Action::ScannerLoadTiffBytes { label, bytes });
                }
                Err(e) => self
                    .state
                    .reduce(Action::SetNotice(Some(format!("TIFF read error: {e}")))),
            },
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
            // Wireless LAN server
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
            // Android USB OTG
            UiCommand::RegisterAndroidUsbFd {
                fd,
                vid,
                pid,
                device_name,
            } => {
                self.android_usb_fd = Some(fd);
                self.state.reduce(Action::ApplyArgyllEvent(
                    achroma_argyll::ArgyllEvent::InstrumentDetected {
                        model: format!("{device_name} ({vid:04x}:{pid:04x} · OTG fd={fd})"),
                        family: InstrumentFamily::Unknown,
                    },
                ));
            }
        }
        self.snapshot()
    }

    fn launch_argyll_tool(&mut self, tool: &str, args: &[String]) {
        let bin_dir = match &self.state.argyll_status {
            BinaryAvailability::Ready { bin_dir, .. } => bin_dir.clone(),
            BinaryAvailability::LegacySystemPackage { version, .. } => {
                self.state.reduce(Action::SetNotice(Some(format!(
                    "ArgyllCMS {version} is below 3.0.0. Install official 3.5.x first."
                ))));
                return;
            }
            BinaryAvailability::Missing => {
                self.state.reduce(Action::SetNotice(Some(format!(
                    "ArgyllCMS 3.0+ not found. Click Download/Import ArgyllCMS or use Mock Replay to preview {tool}."
                ))));
                return;
            }
        };

        if let Some(mut old) = self.live_job.take() {
            let _ = old.stop();
        }
        let exe = resolve_tool_path(&bin_dir, tool);
        match JobRunner::start_pty(&exe, args, None) {
            Ok(handle) => {
                self.live_job = Some(handle);
                self.live_job_label = Some(tool.to_owned());
                self.state.reduce(Action::SetNotice(Some(format!(
                    "Started live ArgyllCMS PTY job: {tool}"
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
                Some(DISPLAY_P3_PRIMARIES),
                Some(Xy {
                    x: 0.3127,
                    y: 0.3290,
                }),
            ),
            ChartKind::DisplayTrc => build_trc_plot(width, height, &TrcCurves::identity(32)),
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
                let samples = [
                    SpdSample {
                        wavelength_nm: 400.0,
                        relative_power: 0.05,
                    },
                    SpdSample {
                        wavelength_nm: 452.0,
                        relative_power: 0.92,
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
        }
    }

    pub fn render_scanner_rgba(&self, width: u32, height: u32) -> Vec<u8> {
        let sc = &self.state.scanner;
        let (u0, v0, su, sv) = sc.viewport_norm_rect();
        let src_w = sc.image.mip_width;
        let src_h = sc.image.mip_height;
        render_16bit_viewport_rgba(
            &sc.image.mip_rgb16,
            (src_w, src_h),
            CropRect {
                x: (u0 * src_w as f32).round() as u32,
                y: (v0 * src_h as f32).round() as u32,
                width: (su * src_w as f32).round().max(1.0) as u32,
                height: (sv * src_h as f32).round().max(1.0) as u32,
            },
            (width.max(16), height.max(16)),
        )
        .rgba8
    }

    pub fn render_scanner_loupe_rgba(&self, size: u32) -> Option<Vec<u8>> {
        let sc = &self.state.scanner;
        let idx = sc.active_corner?;
        let (cu, cv) = sc.corners_norm[idx.min(3)];
        Some(
            render_loupe_rgba(
                &sc.image.rgb16,
                sc.image.width,
                sc.image.height,
                (cu * sc.image.width as f32).round() as u32,
                (cv * sc.image.height as f32).round() as u32,
                size.max(32),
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
            .unwrap_or_else(|| "ArgyllCMS 3.5.0".to_owned());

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
        for key in [
            "app-name",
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
            "display-title",
            "display-section-device",
            "display-section-target",
            "display-section-verify",
            "display-section-history",
            "display-preset-srgb",
            "display-preset-p3",
            "display-preset-softproof",
            "display-preset-native",
            "display-oled-on",
            "display-oled-off",
            "display-action-hud",
            "display-action-terminal",
            "display-action-record-history",
            "display-action-export-html",
            "display-action-export-csv",
            "wayland-section-title",
            "wayland-dweb-title",
            "wayland-dweb-sub",
            "wayland-patch-open",
            "wayland-patch-close",
            "wayland-patch-fullscreen",
            "wayland-patch-windowed",
            "printer-title",
            "printer-section-chart",
            "printer-section-strips",
            "printer-action-save-colproj",
            "printer-action-open-colproj",
            "printer-action-export-tiff",
            "printer-action-next-row",
            "printer-action-sim-speed-err",
            "printer-action-white-tile",
            "scanner-title",
            "scanner-section-target",
            "scanner-section-canvas",
            "scanner-action-import-tiff",
            "scanner-action-reset-view",
            "scanner-loupe-title",
            "spot-title",
            "spot-section-live",
            "spot-action-measure",
            "spot-action-set-ref",
            "spot-mode-emissive",
            "spot-mode-ambient",
            "profiles-title",
            "profiles-section-dirs",
            "profiles-section-inspector",
            "profiles-section-gamut",
            "profiles-section-deploy",
            "profiles-action-import",
            "profiles-action-compare-p3",
            "profiles-action-compare-srgb",
            "profiles-action-clear-compare",
            "profiles-deploy-action",
            "profiles-deploy-bypass",
            "instruments-title",
            "instruments-section-runtime",
            "instruments-section-wireless",
            "instruments-section-usb",
            "wireless-start",
            "wireless-stop",
            "wireless-stopped",
            "wireless-patch-white",
            "wireless-patch-gray",
            "wireless-patch-red",
            "settings-title",
            "action-rescan",
            "action-close",
            "verify-pass",
            "verify-fail",
        ] {
            strings.insert(key.to_owned(), loc.text(key));
        }

        UiSnapshot {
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
            notice: s.last_notice.clone(),
            preset: preset_to_str(s.preset).to_owned(),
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
    fn controller_drives_all_workflows_and_charts_end_to_end() {
        let mut ctrl = AchromaController::new();
        let snap = ctrl.snapshot();
        assert_eq!(snap.route, "display");
        assert!(!snap.effective_neutral_gray);

        let snap = ctrl.dispatch(UiCommand::ApplyDisplayPreset {
            preset: "soft_proof_d50".into(),
        });
        assert!(snap.dispcal_cli.contains("-t5000"));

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
        assert!(
            snap.wireless_qr_svg
                .as_deref()
                .unwrap_or("")
                .contains("<svg")
        );
        let snap = ctrl.dispatch(UiCommand::StopWirelessServer);
        assert!(!snap.wireless_running);
    }
}
