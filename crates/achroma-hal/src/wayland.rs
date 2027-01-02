//! Pure-Rust native Wayland color management (`wp_color_manager_v1`), native 10-bit/8-bit
//! identity-passthrough calibration patch window (`wl_shm` + `xdg_shell` +
//! `wp_color_management_surface_v1`), and compositor ICC deployment plans.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum WaylandCompositorKind {
    KWin,
    Mutter,
    Hyprland,
    Sway,
    Cosmic,
    Niri,
    Unknown,
}

impl WaylandCompositorKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::KWin => "KDE KWin (Plasma)",
            Self::Mutter => "GNOME Mutter",
            Self::Hyprland => "Hyprland",
            Self::Sway => "Sway / wlroots",
            Self::Cosmic => "COSMIC (Smithay)",
            Self::Niri => "Niri (Smithay)",
            Self::Unknown => "Wayland Compositor",
        }
    }
}

/// Live output colorimetry reported by the Wayland compositor via `wl_output` +
/// `wp_color_management_output_v1` -> `wp_image_description_info_v1`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WaylandOutputColorInfo {
    pub connector: String,
    pub make: String,
    pub model: String,
    pub description: String,
    pub width: i32,
    pub height: i32,
    pub scale: i32,
    pub has_icc_file: bool,
    pub icc_size_bytes: Option<u32>,
    /// CIE 1931 xy chromaticities `[R, G, B, W]` from compositor image description.
    pub primaries_xy: Option<[(f64, f64); 4]>,
    pub primaries_named: Option<String>,
    pub transfer_function: Option<String>,
    pub min_luminance_nits: Option<f64>,
    pub max_luminance_nits: Option<f64>,
    pub reference_luminance_nits: Option<f64>,
}

/// Probed capabilities of the active native Wayland session.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct WaylandCapabilities {
    pub active: bool,
    pub display_name: Option<String>,
    pub compositor: WaylandCompositorKind,
    pub compositor_label: String,
    pub has_color_management_v1: bool,
    pub color_management_version: u32,
    pub has_color_representation_v1: bool,
    pub has_xx_color_management_v4: bool,
    pub supports_icc_v2_v4: bool,
    pub supports_parametric: bool,
    pub supports_luminances: bool,
    pub supports_10bit_shm: bool,
    pub supported_intents: Vec<String>,
    pub supported_tfs: Vec<String>,
    pub supported_primaries: Vec<String>,
    pub outputs: Vec<WaylandOutputColorInfo>,
}

impl Default for WaylandCapabilities {
    fn default() -> Self {
        Self {
            active: false,
            display_name: None,
            compositor: WaylandCompositorKind::Unknown,
            compositor_label: "Not active".to_owned(),
            has_color_management_v1: false,
            color_management_version: 0,
            has_color_representation_v1: false,
            has_xx_color_management_v4: false,
            supports_icc_v2_v4: false,
            supports_parametric: false,
            supports_luminances: false,
            supports_10bit_shm: false,
            supported_intents: Vec::new(),
            supported_tfs: Vec::new(),
            supported_primaries: Vec::new(),
            outputs: Vec::new(),
        }
    }
}

/// Configuration for launching a native Wayland test patch window.
#[derive(Debug, Clone, PartialEq)]
pub struct WaylandPatchConfig {
    pub target_connector: Option<String>,
    pub fullscreen: bool,
    pub width: u32,
    pub height: u32,
    pub initial_r: f32,
    pub initial_g: f32,
    pub initial_b: f32,
    pub window_scale: f32,
    pub bg_gray: f32,
}

impl Default for WaylandPatchConfig {
    fn default() -> Self {
        Self {
            target_connector: None,
            fullscreen: false,
            width: 720,
            height: 540,
            initial_r: 0.85,
            initial_g: 0.85,
            initial_b: 0.85,
            window_scale: 0.35,
            bg_gray: 0.0,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct WaylandPatchStatus {
    pub open: bool,
    pub ten_bit_active: bool,
    pub cm_identity_active: bool,
    pub output_connector: String,
    pub summary: String,
}

/// Compositor/OS-native ICC profile deployment plan (replaces X11 `dispwin` on Wayland).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CompositorDeployPlan {
    pub backend_label: String,
    pub install_target_path: PathBuf,
    pub apply_command_preview: String,
    pub bypass_command_preview: String,
    pub notes: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompositorDeployOutcome {
    pub ok: bool,
    pub installed_path: PathBuf,
    pub command_executed: String,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CalibrationBypassOutcome {
    pub ok: bool,
    pub command_executed: String,
    pub message: String,
}

/// Validates that an ICC filename cannot inject commas, newlines, or directives into compositor commands.
fn sanitize_icc_filename(raw: &str) -> String {
    let cleaned: String = raw
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-' | ' ') {
                c
            } else {
                '_'
            }
        })
        .take(128)
        .collect();
    if cleaned.trim().is_empty() || cleaned.starts_with('.') {
        "calibrated_display.icc".to_owned()
    } else {
        cleaned
    }
}

/// Packs normalized RGB `[0.0, 1.0]` into little-endian `XRGB2101010` (true 10-bit/channel).
pub fn pack_xrgb2101010(r: f32, g: f32, b: f32) -> u32 {
    let r10 = (r.clamp(0.0, 1.0) * 1023.0).round() as u32;
    let g10 = (g.clamp(0.0, 1.0) * 1023.0).round() as u32;
    let b10 = (b.clamp(0.0, 1.0) * 1023.0).round() as u32;
    (0x3_u32 << 30) | ((r10 & 0x3FF) << 20) | ((g10 & 0x3FF) << 10) | (b10 & 0x3FF)
}

/// Packs normalized RGB `[0.0, 1.0]` into little-endian `XRGB8888`.
pub fn pack_xrgb8888(r: f32, g: f32, b: f32) -> u32 {
    let r8 = (r.clamp(0.0, 1.0) * 255.0).round() as u32;
    let g8 = (g.clamp(0.0, 1.0) * 255.0).round() as u32;
    let b8 = (b.clamp(0.0, 1.0) * 255.0).round() as u32;
    (0xFF_u32 << 24) | (r8 << 16) | (g8 << 8) | b8
}

/// Detects the Linux Wayland compositor family from standard session environment variables.
pub fn detect_compositor_from_env() -> WaylandCompositorKind {
    if std::env::var_os("HYPRLAND_INSTANCE_SIGNATURE").is_some() {
        return WaylandCompositorKind::Hyprland;
    }
    if std::env::var_os("SWAYSOCK").is_some() {
        return WaylandCompositorKind::Sway;
    }
    if std::env::var_os("NIRI_SOCKET").is_some() {
        return WaylandCompositorKind::Niri;
    }
    let desktop = std::env::var("XDG_CURRENT_DESKTOP")
        .unwrap_or_default()
        .to_ascii_lowercase();
    if desktop.contains("kde") || desktop.contains("plasma") {
        WaylandCompositorKind::KWin
    } else if desktop.contains("gnome") || desktop.contains("ubuntu") {
        WaylandCompositorKind::Mutter
    } else if desktop.contains("hyprland") {
        WaylandCompositorKind::Hyprland
    } else if desktop.contains("sway") {
        WaylandCompositorKind::Sway
    } else if desktop.contains("cosmic") {
        WaylandCompositorKind::Cosmic
    } else if desktop.contains("niri") {
        WaylandCompositorKind::Niri
    } else {
        WaylandCompositorKind::Unknown
    }
}

/// Builds the exact platform/compositor-native ICC deployment & calibration bypass plan.
pub fn build_deploy_plan(
    icc_source: &Path,
    connector: &str,
    install_dir: &Path,
    wayland: &WaylandCapabilities,
) -> CompositorDeployPlan {
    build_deploy_plan_for_display(
        icc_source,
        connector,
        install_dir,
        wayland,
        1,
        Path::new("dispwin"),
    )
}

pub fn build_deploy_plan_for_display(
    icc_source: &Path,
    connector: &str,
    install_dir: &Path,
    wayland: &WaylandCapabilities,
    display_index: u8,
    dispwin: &Path,
) -> CompositorDeployPlan {
    let raw_file_name = icc_source
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("calibrated_display.icc");
    let file_name = sanitize_icc_filename(raw_file_name);
    let target = install_dir.join(file_name);
    let target_str = target.display();
    let conn = if connector.is_empty() {
        "DP-1"
    } else {
        connector
    };

    if !wayland.active {
        let exe = if dispwin == Path::new("dispwin") {
            "dispwin".to_owned()
        } else {
            format!("\"{}\"", dispwin.display())
        };
        if cfg!(target_os = "macos") {
            return CompositorDeployPlan {
                backend_label: "macOS ColorSync".to_owned(),
                install_target_path: target.clone(),
                apply_command_preview: format!(
                    "cp \"{}\" \"{}\" && {exe} -d{display_index} -I \"{}\"",
                    icc_source.display(),
                    target_str,
                    target_str
                ),
                bypass_command_preview: format!("{exe} -d{display_index} -c"),
                notes:
                    "Installs into ~/Library/ColorSync/Profiles and assigns via ColorSync/dispwin."
                        .to_owned(),
            };
        }

        if cfg!(target_os = "windows") {
            return CompositorDeployPlan {
                backend_label: "Windows WCS / Color Management".to_owned(),
                install_target_path: target.clone(),
                apply_command_preview: format!("{exe} -d{display_index} -I \"{}\"", target_str),
                bypass_command_preview: format!("{exe} -d{display_index} -c"),
                notes: "Installs into System32\\spool\\drivers\\color and registers VCGT."
                    .to_owned(),
            };
        }

        if cfg!(target_os = "ios") || cfg!(target_os = "android") {
            return CompositorDeployPlan {
                backend_label: if cfg!(target_os = "ios") {
                    "iOS Files / App Sandbox".to_owned()
                } else {
                    "Android SAF / App Sandbox".to_owned()
                },
                install_target_path: target.clone(),
                apply_command_preview: format!("Export ICC / 3D LUT -> {}", target_str),
                bypass_command_preview: "Mobile OS color management is sandboxed; use Wireless Patch Receiver for verification.".to_owned(),
                notes: "Verify screen accuracy or export ICC / .cube 3D LUT via the native system share/files sheet.".to_owned(),
            };
        }

        return CompositorDeployPlan {
            backend_label: "Linux X11 (XRandR + dispwin)".to_owned(),
            install_target_path: target.clone(),
            apply_command_preview: format!("{exe} -d{display_index} -I \"{}\"", target_str),
            bypass_command_preview: format!("{exe} -d{display_index} -c"),
            notes: "Direct XRandR VCGT gamma ramp + _ICC_PROFILE atom.".to_owned(),
        };
    }

    match wayland.compositor {
        WaylandCompositorKind::KWin => CompositorDeployPlan {
            backend_label: "KDE Plasma 6 KWin (Native Wayland)".to_owned(),
            install_target_path: target.clone(),
            apply_command_preview: format!(
                "kscreen-doctor output.{conn}.iccprofile.\"{target_str}\" output.{conn}.colorProfileSource.ICC"
            ),
            bypass_command_preview: format!("kscreen-doctor output.{conn}.colorProfileSource.EDID"),
            notes: "KWin natively applies ICC matrix + VCGT curves per DRM output.".to_owned(),
        },
        WaylandCompositorKind::Mutter => CompositorDeployPlan {
            backend_label: "GNOME Mutter / colord (Native Wayland)".to_owned(),
            install_target_path: target.clone(),
            apply_command_preview: format!(
                "colormgr import-profile \"{target_str}\" && colormgr device-make-profile-default <display-id> <profile-id>"
            ),
            bypass_command_preview: "colormgr device-inhibit <display-id> 1800".to_owned(),
            notes: "GNOME Shell / Mutter reads colord default profile and applies VCGT.".to_owned(),
        },
        WaylandCompositorKind::Hyprland => CompositorDeployPlan {
            backend_label: "Hyprland (Native Wayland)".to_owned(),
            install_target_path: target.clone(),
            apply_command_preview: format!(
                "hyprctl keyword monitor \"{conn},preferred,auto,auto,icc:{target_str}\""
            ),
            bypass_command_preview: format!(
                "hyprctl keyword monitor \"{conn},preferred,auto,auto\""
            ),
            notes: format!(
                "Persistent config: monitor = {conn}, preferred, auto, 1, icc:{target_str}"
            ),
        },
        _ => CompositorDeployPlan {
            backend_label: format!("{} (Native Wayland)", wayland.compositor.label()),
            install_target_path: target.clone(),
            apply_command_preview: format!(
                "cp \"{}\" \"{target_str}\" && colormgr import-profile \"{target_str}\"",
                icc_source.display()
            ),
            bypass_command_preview: "Switch output to native / uncalibrated mode before reading"
                .to_owned(),
            notes: "Installs ICC into ~/.local/share/icc for compositor color management."
                .to_owned(),
        },
    }
}

/// Copies the ICC profile to the platform profile directory and invokes the native
/// compositor/OS deployment command when available.
pub fn deploy_icc_profile(
    icc_source: &Path,
    connector: &str,
    install_dir: &Path,
    wayland: &WaylandCapabilities,
) -> CompositorDeployOutcome {
    deploy_icc_profile_for_display(
        icc_source,
        connector,
        install_dir,
        wayland,
        1,
        Path::new("dispwin"),
    )
}

pub fn deploy_icc_profile_for_display(
    icc_source: &Path,
    connector: &str,
    install_dir: &Path,
    wayland: &WaylandCapabilities,
    display_index: u8,
    dispwin: &Path,
) -> CompositorDeployOutcome {
    let plan = build_deploy_plan_for_display(
        icc_source,
        connector,
        install_dir,
        wayland,
        display_index,
        dispwin,
    );
    if !icc_source.exists() {
        return CompositorDeployOutcome {
            ok: false,
            installed_path: plan.install_target_path,
            command_executed: plan.apply_command_preview,
            message: format!("ICC file not found: {}", icc_source.display()),
        };
    }

    if let Err(err) = std::fs::create_dir_all(install_dir) {
        return CompositorDeployOutcome {
            ok: false,
            installed_path: plan.install_target_path,
            command_executed: plan.apply_command_preview,
            message: format!("Failed to create profile directory: {err}"),
        };
    }

    let same_file = icc_source == plan.install_target_path
        || std::fs::canonicalize(icc_source).is_ok_and(|src| {
            std::fs::canonicalize(&plan.install_target_path).is_ok_and(|dst| src == dst)
        });
    if !same_file && let Err(err) = std::fs::copy(icc_source, &plan.install_target_path) {
        return CompositorDeployOutcome {
            ok: false,
            installed_path: plan.install_target_path,
            command_executed: plan.apply_command_preview,
            message: format!("Failed to copy ICC profile: {err}"),
        };
    }

    let target_str = plan.install_target_path.to_string_lossy().into_owned();
    let conn = if connector.is_empty() {
        "DP-1"
    } else {
        connector
    };

    #[cfg(target_os = "linux")]
    if wayland.active {
        use std::process::Command;
        match wayland.compositor {
            WaylandCompositorKind::KWin => {
                let res = Command::new("kscreen-doctor")
                    .arg(format!("output.{conn}.iccprofile.{target_str}"))
                    .arg(format!("output.{conn}.colorProfileSource.ICC"))
                    .output();
                return match res {
                    Ok(out) if out.status.success() => CompositorDeployOutcome {
                        ok: true,
                        installed_path: plan.install_target_path,
                        command_executed: plan.apply_command_preview,
                        message: format!("KWin ICC profile applied on output {conn}."),
                    },
                    Ok(out) => CompositorDeployOutcome {
                        ok: false,
                        installed_path: plan.install_target_path,
                        command_executed: plan.apply_command_preview,
                        message: format!(
                            "Copied to {}, kscreen-doctor returned: {}",
                            target_str,
                            String::from_utf8_lossy(&out.stderr).trim()
                        ),
                    },
                    Err(e) => CompositorDeployOutcome {
                        ok: false,
                        installed_path: plan.install_target_path,
                        command_executed: plan.apply_command_preview,
                        message: format!(
                            "Copied ICC to {target_str}, but kscreen-doctor could not be run: {e}."
                        ),
                    },
                };
            }
            WaylandCompositorKind::Mutter => {
                // 1. Import profile into colord
                let imp = Command::new("colormgr")
                    .arg("import-profile")
                    .arg(&target_str)
                    .output();
                let imp_out = match imp {
                    Ok(o) if o.status.success() => o,
                    Ok(o) => {
                        return CompositorDeployOutcome {
                            ok: false,
                            installed_path: plan.install_target_path,
                            command_executed: plan.apply_command_preview,
                            message: format!(
                                "Copied ICC to {target_str}, but colormgr import failed: {}",
                                String::from_utf8_lossy(&o.stderr).trim()
                            ),
                        };
                    }
                    Err(e) => {
                        return CompositorDeployOutcome {
                            ok: false,
                            installed_path: plan.install_target_path,
                            command_executed: plan.apply_command_preview,
                            message: format!(
                                "Copied ICC to {target_str}, but colormgr is unavailable: {e}."
                            ),
                        };
                    }
                };
                // 2. Resolve profile-id & display device-id and bind as default profile
                let profile_id =
                    parse_colormgr_field(&String::from_utf8_lossy(&imp_out.stdout), "Profile ID:")
                        .or_else(|| {
                            Command::new("colormgr")
                                .args(["find-profile-by-filename", &target_str])
                                .output()
                                .ok()
                                .filter(|o| o.status.success())
                                .and_then(|o| {
                                    parse_colormgr_field(
                                        &String::from_utf8_lossy(&o.stdout),
                                        "Profile ID:",
                                    )
                                })
                        });
                let device_id = find_colord_display_device(conn);
                if let (Some(dev), Some(prof)) = (device_id, profile_id) {
                    let _ = Command::new("colormgr")
                        .args(["device-add-profile", &dev, &prof])
                        .output();
                    let make_def = Command::new("colormgr")
                        .args(["device-make-profile-default", &dev, &prof])
                        .output();
                    if make_def.as_ref().is_ok_and(|o| o.status.success()) {
                        return CompositorDeployOutcome {
                            ok: true,
                            installed_path: plan.install_target_path,
                            command_executed: format!(
                                "colormgr device-make-profile-default {dev} {prof}"
                            ),
                            message: format!(
                                "GNOME colord activated ICC profile on output {conn}."
                            ),
                        };
                    }
                }
                return CompositorDeployOutcome {
                    ok: true,
                    installed_path: plan.install_target_path,
                    command_executed: plan.apply_command_preview,
                    message: format!(
                        "Imported ICC into colord ({target_str}); verify active output in GNOME Color."
                    ),
                };
            }
            WaylandCompositorKind::Hyprland => {
                // Query existing monitor resolution/position/scale via `hyprctl monitors -j` so we
                // never clobber the user's layout with `preferred,auto,auto`.
                let rule = build_hyprland_monitor_rule(conn, Some(&target_str));
                let res = Command::new("hyprctl")
                    .args(["keyword", "monitor", &rule])
                    .output();
                return match res {
                    Ok(out) if out.status.success() => CompositorDeployOutcome {
                        ok: true,
                        installed_path: plan.install_target_path,
                        command_executed: format!("hyprctl keyword monitor \"{rule}\""),
                        message: format!("Hyprland monitor {conn} updated with ICC {target_str}."),
                    },
                    Ok(out) => CompositorDeployOutcome {
                        ok: false,
                        installed_path: plan.install_target_path,
                        command_executed: format!("hyprctl keyword monitor \"{rule}\""),
                        message: format!(
                            "Copied to {target_str}; hyprctl returned: {}",
                            String::from_utf8_lossy(&out.stderr).trim()
                        ),
                    },
                    Err(e) => CompositorDeployOutcome {
                        ok: false,
                        installed_path: plan.install_target_path,
                        command_executed: format!("hyprctl keyword monitor \"{rule}\""),
                        message: format!(
                            "Copied ICC to {target_str}, but hyprctl is unavailable: {e}."
                        ),
                    },
                };
            }
            _ => {
                return CompositorDeployOutcome {
                    ok: true,
                    installed_path: plan.install_target_path,
                    command_executed: plan.apply_command_preview,
                    message: format!("Installed ICC profile to {target_str}."),
                };
            }
        }
    }

    // Mobile OSes are sandboxed; never attempt to run desktop `dispwin`.
    #[cfg(any(target_os = "android", target_os = "ios"))]
    {
        let _ = (conn, display_index, dispwin);
        return CompositorDeployOutcome {
            ok: true,
            installed_path: plan.install_target_path,
            command_executed: plan.apply_command_preview,
            message: format!("Saved ICC profile into app sandbox ({target_str})."),
        };
    }

    // X11 / Windows / macOS: apply and activate the profile on the target display via `dispwin -I`.
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    {
        let _ = conn;
        match std::process::Command::new(dispwin)
            .arg(format!("-d{display_index}"))
            .args(["-I", &target_str])
            .output()
        {
            Ok(out) if out.status.success() => CompositorDeployOutcome {
                ok: true,
                installed_path: plan.install_target_path,
                command_executed: plan.apply_command_preview,
                message: format!("Installed & activated ICC via dispwin ({target_str})."),
            },
            Ok(out) => CompositorDeployOutcome {
                ok: false,
                installed_path: plan.install_target_path,
                command_executed: plan.apply_command_preview,
                message: format!(
                    "Copied ICC to {target_str}, but dispwin failed: {}",
                    String::from_utf8_lossy(&out.stderr).trim()
                ),
            },
            Err(err) => CompositorDeployOutcome {
                ok: false,
                installed_path: plan.install_target_path,
                command_executed: plan.apply_command_preview,
                message: format!("Copied ICC to {target_str}, but could not run dispwin: {err}."),
            },
        }
    }
}

/// Executes OS/compositor-native calibration bypass before measuring patches so existing
/// ICC/VCGT transforms do not double-profile the display.
pub fn bypass_display_calibration(
    connector: &str,
    wayland: &WaylandCapabilities,
    display_index: u8,
    dispwin: &Path,
) -> CalibrationBypassOutcome {
    let conn = if connector.is_empty() {
        "DP-1"
    } else {
        connector
    };

    #[cfg(target_os = "linux")]
    if wayland.active {
        use std::process::Command;
        return match wayland.compositor {
            WaylandCompositorKind::KWin => {
                let arg = format!("output.{conn}.colorProfileSource.EDID");
                match Command::new("kscreen-doctor").arg(&arg).output() {
                    Ok(o) if o.status.success() => CalibrationBypassOutcome {
                        ok: true,
                        command_executed: format!("kscreen-doctor {arg}"),
                        message: format!("KWin output {conn} switched to native EDID bypass."),
                    },
                    Ok(o) => CalibrationBypassOutcome {
                        ok: false,
                        command_executed: format!("kscreen-doctor {arg}"),
                        message: format!(
                            "kscreen-doctor bypass failed: {}",
                            String::from_utf8_lossy(&o.stderr).trim()
                        ),
                    },
                    Err(e) => CalibrationBypassOutcome {
                        ok: false,
                        command_executed: format!("kscreen-doctor {arg}"),
                        message: format!("kscreen-doctor unavailable: {e}"),
                    },
                }
            }
            WaylandCompositorKind::Mutter => {
                if let Some(dev) = find_colord_display_device(conn) {
                    match Command::new("colormgr")
                        .args(["device-inhibit", &dev, "1800"])
                        .output()
                    {
                        Ok(o) if o.status.success() => CalibrationBypassOutcome {
                            ok: true,
                            command_executed: format!("colormgr device-inhibit {dev} 1800"),
                            message: format!("Inhibited GNOME colord profile on {conn} for 30m."),
                        },
                        Ok(o) => CalibrationBypassOutcome {
                            ok: false,
                            command_executed: format!("colormgr device-inhibit {dev} 1800"),
                            message: format!(
                                "colormgr inhibit failed: {}",
                                String::from_utf8_lossy(&o.stderr).trim()
                            ),
                        },
                        Err(e) => CalibrationBypassOutcome {
                            ok: false,
                            command_executed: format!("colormgr device-inhibit {dev} 1800"),
                            message: format!("colormgr unavailable: {e}"),
                        },
                    }
                } else {
                    CalibrationBypassOutcome {
                        ok: false,
                        command_executed: "colormgr device-inhibit".to_owned(),
                        message: "Could not resolve colord display device ID for bypass."
                            .to_owned(),
                    }
                }
            }
            WaylandCompositorKind::Hyprland => {
                let rule = build_hyprland_monitor_rule(conn, None);
                match Command::new("hyprctl")
                    .args(["keyword", "monitor", &rule])
                    .output()
                {
                    Ok(o) if o.status.success() => CalibrationBypassOutcome {
                        ok: true,
                        command_executed: format!("hyprctl keyword monitor \"{rule}\""),
                        message: format!(
                            "Cleared Hyprland ICC on {conn} for uncalibrated reading."
                        ),
                    },
                    Ok(o) => CalibrationBypassOutcome {
                        ok: false,
                        command_executed: format!("hyprctl keyword monitor \"{rule}\""),
                        message: format!(
                            "hyprctl bypass failed: {}",
                            String::from_utf8_lossy(&o.stderr).trim()
                        ),
                    },
                    Err(e) => CalibrationBypassOutcome {
                        ok: false,
                        command_executed: format!("hyprctl keyword monitor \"{rule}\""),
                        message: format!("hyprctl unavailable: {e}"),
                    },
                }
            }
            _ => CalibrationBypassOutcome {
                ok: true,
                command_executed: "wayland-identity-surface".to_owned(),
                message: "Relying on wp_color_management_surface_v1 identity passthrough."
                    .to_owned(),
            },
        };
    }

    #[cfg(any(target_os = "android", target_os = "ios"))]
    {
        let _ = (conn, wayland, display_index, dispwin);
        return CalibrationBypassOutcome {
            ok: true,
            command_executed: "mobile-sandbox".to_owned(),
            message: "Mobile OS color pipeline cannot be bypassed; verify in native color mode."
                .to_owned(),
        };
    }

    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    {
        let _ = (conn, wayland);
        let cmd_str = format!("{} -d{display_index} -c", dispwin.display());
        match std::process::Command::new(dispwin)
            .arg(format!("-d{display_index}"))
            .arg("-c")
            .output()
        {
            Ok(o) if o.status.success() => CalibrationBypassOutcome {
                ok: true,
                command_executed: cmd_str,
                message: format!("Cleared VCGT gamma ramp on display {display_index}."),
            },
            Ok(o) => CalibrationBypassOutcome {
                ok: false,
                command_executed: cmd_str,
                message: format!(
                    "dispwin -c failed: {}",
                    String::from_utf8_lossy(&o.stderr).trim()
                ),
            },
            Err(e) => CalibrationBypassOutcome {
                ok: false,
                command_executed: cmd_str,
                message: format!("Could not invoke dispwin -c: {e}"),
            },
        }
    }
}

#[cfg(target_os = "linux")]
fn parse_colormgr_field(stdout: &str, key: &str) -> Option<String> {
    for line in stdout.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix(key) {
            let val = rest.trim();
            if !val.is_empty() {
                return Some(val.to_owned());
            }
        }
    }
    None
}

#[cfg(target_os = "linux")]
fn find_colord_display_device(connector: &str) -> Option<String> {
    let out = std::process::Command::new("colormgr")
        .args(["get-devices-by-kind", "display"])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let mut first_dev: Option<String> = None;
    let mut current_dev: Option<String> = None;
    let conn_lower = connector.to_ascii_lowercase();
    for line in text.lines() {
        let trimmed = line.trim();
        if let Some(rest) = trimmed.strip_prefix("Device ID:") {
            let id = rest.trim().to_owned();
            if first_dev.is_none() {
                first_dev = Some(id.clone());
            }
            if !conn_lower.is_empty() && id.to_ascii_lowercase().contains(&conn_lower) {
                return Some(id);
            }
            current_dev = Some(id);
        } else if !conn_lower.is_empty()
            && trimmed.to_ascii_lowercase().contains(&conn_lower)
            && let Some(id) = &current_dev
        {
            return Some(id.clone());
        }
    }
    first_dev
}

#[cfg(target_os = "linux")]
fn build_hyprland_monitor_rule(connector: &str, icc_path: Option<&str>) -> String {
    let base = std::process::Command::new("hyprctl")
        .args(["monitors", "-j"])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .and_then(|o| serde_json::from_slice::<serde_json::Value>(&o.stdout).ok())
        .and_then(|v| {
            let arr = v.as_array()?;
            let mon = arr
                .iter()
                .find(|m| m.get("name").and_then(|n| n.as_str()) == Some(connector))?;
            let w = mon.get("width")?.as_i64()?;
            let h = mon.get("height")?.as_i64()?;
            let hz = mon.get("refreshRate")?.as_f64()?;
            let x = mon.get("x")?.as_i64()?;
            let y = mon.get("y")?.as_i64()?;
            let scale = mon.get("scale")?.as_f64()?;
            Some(format!("{connector},{w}x{h}@{hz:.2},{x}x{y},{scale:.4}"))
        })
        .unwrap_or_else(|| format!("{connector},preferred,auto,auto"));

    match icc_path {
        Some(path) => format!("{base},icc:{path}"),
        None => base,
    }
}

#[cfg(target_os = "linux")]
mod linux_impl {
    use super::*;
    use std::fs::{File, OpenOptions};
    use std::io::{Seek, SeekFrom, Write};
    use std::os::fd::AsFd;
    use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
    use std::sync::{Arc, Mutex};
    use std::thread::{self, JoinHandle};
    use std::time::{Duration, SystemTime, UNIX_EPOCH};
    use wayland_client::backend::WaylandError;
    use wayland_client::protocol::{
        wl_buffer, wl_compositor, wl_output, wl_registry, wl_shm, wl_shm_pool, wl_surface,
    };
    use wayland_client::{Connection, Dispatch, QueueHandle, WEnum};
    use wayland_protocols::wp::color_management::v1::client::{
        wp_color_management_output_v1, wp_color_management_surface_feedback_v1,
        wp_color_management_surface_v1, wp_color_manager_v1, wp_image_description_info_v1,
        wp_image_description_v1,
    };
    use wayland_protocols::xdg::shell::client::{xdg_surface, xdg_toplevel, xdg_wm_base};

    // -----------------------------------------------------------------------
    // 1. Live Wayland Registry + wp_color_manager_v1 Capability Probe
    // -----------------------------------------------------------------------

    struct ProbeState {
        caps: WaylandCapabilities,
        cm: Option<wp_color_manager_v1::WpColorManagerV1>,
        bound_outputs: Vec<wl_output::WlOutput>,
        cm_outputs: Vec<wp_color_management_output_v1::WpColorManagementOutputV1>,
        img_descs: Vec<wp_image_description_v1::WpImageDescriptionV1>,
        img_infos: Vec<wp_image_description_info_v1::WpImageDescriptionInfoV1>,
    }

    impl Dispatch<wl_registry::WlRegistry, ()> for ProbeState {
        fn event(
            state: &mut Self,
            registry: &wl_registry::WlRegistry,
            event: wl_registry::Event,
            _: &(),
            _: &Connection,
            qh: &QueueHandle<Self>,
        ) {
            if let wl_registry::Event::Global {
                name,
                interface,
                version,
            } = event
            {
                match interface.as_str() {
                    "wp_color_manager_v1" => {
                        let v = version.min(3);
                        let mgr = registry.bind::<wp_color_manager_v1::WpColorManagerV1, _, _>(
                            name,
                            v,
                            qh,
                            (),
                        );
                        state.caps.has_color_management_v1 = true;
                        state.caps.color_management_version = v;
                        state.cm = Some(mgr);
                    }
                    "wp_color_representation_manager_v1" => {
                        state.caps.has_color_representation_v1 = true;
                    }
                    "xx_color_manager_v4" => {
                        state.caps.has_xx_color_management_v4 = true;
                    }
                    "wl_shm" => {
                        registry.bind::<wl_shm::WlShm, _, _>(name, version.min(1), qh, ());
                    }
                    "wl_output" => {
                        let idx = state.caps.outputs.len();
                        state.caps.outputs.push(WaylandOutputColorInfo {
                            connector: format!("WL-{}", idx + 1),
                            make: String::new(),
                            model: String::new(),
                            description: String::new(),
                            width: 0,
                            height: 0,
                            scale: 1,
                            has_icc_file: false,
                            icc_size_bytes: None,
                            primaries_xy: None,
                            primaries_named: None,
                            transfer_function: None,
                            min_luminance_nits: None,
                            max_luminance_nits: None,
                            reference_luminance_nits: None,
                        });
                        let out = registry.bind::<wl_output::WlOutput, _, _>(
                            name,
                            version.min(4),
                            qh,
                            idx,
                        );
                        state.bound_outputs.push(out);
                    }
                    _ => {}
                }
            }
        }
    }

    impl Dispatch<wl_shm::WlShm, ()> for ProbeState {
        fn event(
            state: &mut Self,
            _: &wl_shm::WlShm,
            event: wl_shm::Event,
            _: &(),
            _: &Connection,
            _: &QueueHandle<Self>,
        ) {
            if let wl_shm::Event::Format {
                format: WEnum::Value(wl_shm::Format::Xrgb2101010),
            } = event
            {
                state.caps.supports_10bit_shm = true;
            }
        }
    }

    impl Dispatch<wl_output::WlOutput, usize> for ProbeState {
        fn event(
            state: &mut Self,
            _: &wl_output::WlOutput,
            event: wl_output::Event,
            idx: &usize,
            _: &Connection,
            _: &QueueHandle<Self>,
        ) {
            let Some(out) = state.caps.outputs.get_mut(*idx) else {
                return;
            };
            match event {
                wl_output::Event::Geometry { make, model, .. } => {
                    out.make = make;
                    out.model = model;
                }
                wl_output::Event::Mode {
                    flags,
                    width,
                    height,
                    ..
                } => {
                    if let WEnum::Value(f) = flags
                        && f.contains(wl_output::Mode::Current)
                    {
                        out.width = width;
                        out.height = height;
                    }
                }
                wl_output::Event::Scale { factor } => {
                    out.scale = factor;
                }
                wl_output::Event::Name { name } => {
                    if !name.is_empty() {
                        out.connector = name;
                    }
                }
                wl_output::Event::Description { description } => {
                    out.description = description;
                }
                _ => {}
            }
        }
    }

    impl Dispatch<wp_color_manager_v1::WpColorManagerV1, ()> for ProbeState {
        fn event(
            state: &mut Self,
            _: &wp_color_manager_v1::WpColorManagerV1,
            event: wp_color_manager_v1::Event,
            _: &(),
            _: &Connection,
            _: &QueueHandle<Self>,
        ) {
            match event {
                wp_color_manager_v1::Event::SupportedFeature {
                    feature: WEnum::Value(f),
                } => match f {
                    wp_color_manager_v1::Feature::IccV2V4 => state.caps.supports_icc_v2_v4 = true,
                    wp_color_manager_v1::Feature::Parametric => {
                        state.caps.supports_parametric = true
                    }
                    wp_color_manager_v1::Feature::SetLuminances => {
                        state.caps.supports_luminances = true
                    }
                    _ => {}
                },
                wp_color_manager_v1::Event::SupportedIntent {
                    render_intent: WEnum::Value(i),
                } => {
                    let label = format!("{i:?}");
                    if !state.caps.supported_intents.contains(&label) {
                        state.caps.supported_intents.push(label);
                    }
                }
                wp_color_manager_v1::Event::SupportedTfNamed {
                    tf: WEnum::Value(tf),
                } => {
                    let label = format!("{tf:?}");
                    if !state.caps.supported_tfs.contains(&label) {
                        state.caps.supported_tfs.push(label);
                    }
                }
                wp_color_manager_v1::Event::SupportedPrimariesNamed {
                    primaries: WEnum::Value(p),
                } => {
                    let label = format!("{p:?}");
                    if !state.caps.supported_primaries.contains(&label) {
                        state.caps.supported_primaries.push(label);
                    }
                }
                _ => {}
            }
        }
    }

    impl Dispatch<wp_color_management_output_v1::WpColorManagementOutputV1, usize> for ProbeState {
        fn event(
            _: &mut Self,
            _: &wp_color_management_output_v1::WpColorManagementOutputV1,
            _: wp_color_management_output_v1::Event,
            _: &usize,
            _: &Connection,
            _: &QueueHandle<Self>,
        ) {
        }
    }

    impl Dispatch<wp_image_description_v1::WpImageDescriptionV1, usize> for ProbeState {
        fn event(
            state: &mut Self,
            proxy: &wp_image_description_v1::WpImageDescriptionV1,
            event: wp_image_description_v1::Event,
            idx: &usize,
            _: &Connection,
            qh: &QueueHandle<Self>,
        ) {
            match event {
                wp_image_description_v1::Event::Ready { .. }
                | wp_image_description_v1::Event::Ready2 { .. } => {
                    let info = proxy.get_information(qh, *idx);
                    state.img_infos.push(info);
                }
                wp_image_description_v1::Event::Failed { .. } => {}
                _ => {}
            }
        }
    }

    impl Dispatch<wp_image_description_info_v1::WpImageDescriptionInfoV1, usize> for ProbeState {
        fn event(
            state: &mut Self,
            _: &wp_image_description_info_v1::WpImageDescriptionInfoV1,
            event: wp_image_description_info_v1::Event,
            idx: &usize,
            _: &Connection,
            _: &QueueHandle<Self>,
        ) {
            let Some(out) = state.caps.outputs.get_mut(*idx) else {
                return;
            };
            match event {
                wp_image_description_info_v1::Event::IccFile { icc: _fd, icc_size } => {
                    out.has_icc_file = true;
                    out.icc_size_bytes = Some(icc_size);
                }
                wp_image_description_info_v1::Event::Primaries {
                    r_x,
                    r_y,
                    g_x,
                    g_y,
                    b_x,
                    b_y,
                    w_x,
                    w_y,
                } => {
                    let s = 1_000_000.0_f64;
                    out.primaries_xy = Some([
                        (f64::from(r_x) / s, f64::from(r_y) / s),
                        (f64::from(g_x) / s, f64::from(g_y) / s),
                        (f64::from(b_x) / s, f64::from(b_y) / s),
                        (f64::from(w_x) / s, f64::from(w_y) / s),
                    ]);
                }
                wp_image_description_info_v1::Event::PrimariesNamed {
                    primaries: WEnum::Value(p),
                } => {
                    out.primaries_named = Some(format!("{p:?}"));
                }
                wp_image_description_info_v1::Event::TfNamed {
                    tf: WEnum::Value(tf),
                } => {
                    out.transfer_function = Some(format!("{tf:?}"));
                }
                wp_image_description_info_v1::Event::TfPower { eexp } => {
                    out.transfer_function = Some(format!("Gamma {:.2}", f64::from(eexp) / 10000.0));
                }
                wp_image_description_info_v1::Event::Luminances {
                    min_lum,
                    max_lum,
                    reference_lum,
                } => {
                    out.min_luminance_nits = Some(f64::from(min_lum) / 10000.0);
                    out.max_luminance_nits = Some(f64::from(max_lum));
                    out.reference_luminance_nits = Some(f64::from(reference_lum));
                }
                _ => {}
            }
        }
    }

    pub fn probe_wayland_capabilities() -> WaylandCapabilities {
        let env_wayland = std::env::var("XDG_SESSION_TYPE")
            .map(|v| v.eq_ignore_ascii_case("wayland"))
            .unwrap_or(false)
            || std::env::var_os("WAYLAND_DISPLAY").is_some();

        let compositor = detect_compositor_from_env();
        let display_name = std::env::var("WAYLAND_DISPLAY").ok();

        if !env_wayland {
            return WaylandCapabilities::default();
        }

        let Ok(conn) = Connection::connect_to_env() else {
            return WaylandCapabilities {
                active: true,
                display_name,
                compositor,
                compositor_label: compositor.label().to_owned(),
                ..Default::default()
            };
        };

        let mut queue = conn.new_event_queue::<ProbeState>();
        let qh = queue.handle();
        let display = conn.display();
        let _registry = display.get_registry(&qh, ());

        let mut state = ProbeState {
            caps: WaylandCapabilities {
                active: true,
                display_name,
                compositor,
                compositor_label: compositor.label().to_owned(),
                ..Default::default()
            },
            cm: None,
            bound_outputs: Vec::new(),
            cm_outputs: Vec::new(),
            img_descs: Vec::new(),
            img_infos: Vec::new(),
        };

        // Roundtrip 1: collect registry globals
        let _ = queue.roundtrip(&mut state);
        // Roundtrip 2: receive wl_output geometry/name/description + wp_color_manager capabilities
        let _ = queue.roundtrip(&mut state);

        // Request live image description for every Wayland output when wp_color_manager_v1 is present
        if let Some(cm) = state.cm.clone() {
            for (idx, out) in state.bound_outputs.iter().enumerate() {
                let cm_out = cm.get_output(out, &qh, idx);
                let desc = cm_out.get_image_description(&qh, idx);
                state.cm_outputs.push(cm_out);
                state.img_descs.push(desc);
            }
            // Roundtrip 3: receive ready/ready2 -> triggers get_information()
            let _ = queue.roundtrip(&mut state);
            // Roundtrip 4: receive wp_image_description_info_v1 chromaticities & luminances
            let _ = queue.roundtrip(&mut state);
        }

        for desc in state.img_descs {
            desc.destroy();
        }
        for cm_out in state.cm_outputs {
            cm_out.destroy();
        }
        if let Some(cm) = state.cm {
            cm.destroy();
        }

        state.caps
    }

    // -----------------------------------------------------------------------
    // 2. Native Pure-Rust Wayland Calibration Patch Window (10-bit/8-bit SHM
    //    + wp_color_management_surface_v1 Identity Passthrough)
    // -----------------------------------------------------------------------

    #[derive(Debug, Clone)]
    enum PatchCmd {
        Update {
            r: f32,
            g: f32,
            b: f32,
            window_scale: f32,
            bg_gray: f32,
        },
        Close,
    }

    struct PatchWindowState {
        compositor: Option<wl_compositor::WlCompositor>,
        compositor_version: u32,
        shm: Option<wl_shm::WlShm>,
        wm_base: Option<xdg_wm_base::XdgWmBase>,
        cm: Option<wp_color_manager_v1::WpColorManagerV1>,
        outputs: Vec<(String, wl_output::WlOutput)>,
        supports_10bit: bool,
        supports_relative_intent: bool,
        surface: Option<wl_surface::WlSurface>,
        cm_surface: Option<wp_color_management_surface_v1::WpColorManagementSurfaceV1>,
        cm_feedback:
            Option<wp_color_management_surface_feedback_v1::WpColorManagementSurfaceFeedbackV1>,
        pending_desc: Option<wp_image_description_v1::WpImageDescriptionV1>,
        cm_identity_active: bool,
        width: u32,
        height: u32,
        r: f32,
        g: f32,
        b: f32,
        window_scale: f32,
        bg_gray: f32,
        configured: bool,
        dirty: bool,
        closed: bool,
        shm_file: Option<File>,
        pool: Option<wl_shm_pool::WlShmPool>,
        buffers: [Option<wl_buffer::WlBuffer>; 2],
        buffer_busy: [bool; 2],
        next_slot: usize,
        slot_size: usize,
        status: Arc<Mutex<WaylandPatchStatus>>,
    }

    impl PatchWindowState {
        fn sync_status(&self, connector: &str) {
            if let Ok(mut st) = self.status.lock() {
                st.open = !self.closed;
                st.ten_bit_active = self.supports_10bit;
                st.cm_identity_active = self.cm_identity_active;
                st.output_connector = connector.to_owned();
                st.summary = format!(
                    "Wayland Native · {} · {} · {}x{}",
                    if self.cm_identity_active {
                        "wp_color_management_v1 identity"
                    } else {
                        "unmanaged surface"
                    },
                    if self.supports_10bit {
                        "10-bit XRGB2101010"
                    } else {
                        "8-bit XRGB8888"
                    },
                    self.width,
                    self.height
                );
            }
        }

        fn redraw_and_commit(&mut self, qh: &QueueHandle<Self>) {
            let (Some(shm), Some(surface)) = (self.shm.as_ref(), self.surface.as_ref()) else {
                return;
            };
            let w = self.width.max(64) as usize;
            let h = self.height.max(64) as usize;
            let stride = w * 4;
            let size = stride * h;

            // Double-buffered SHM pool (`size * 2`) prevents overwriting an in-flight compositor scanout buffer.
            if self.shm_file.is_none() || self.slot_size < size {
                for slot in &mut self.buffers {
                    if let Some(old_buf) = slot.take() {
                        old_buf.destroy();
                    }
                }
                self.buffer_busy = [false, false];
                if let Some(old_pool) = self.pool.take() {
                    old_pool.destroy();
                }
                let total_pool = size * 2;
                let Ok(file) = create_unlinked_shm_file(total_pool) else {
                    return;
                };
                let pool = shm.create_pool(file.as_fd(), total_pool as i32, qh, ());
                self.shm_file = Some(file);
                self.pool = Some(pool);
                self.slot_size = size;
            }

            let slot = if !self.buffer_busy[self.next_slot] {
                self.next_slot
            } else if !self.buffer_busy[1 - self.next_slot] {
                1 - self.next_slot
            } else {
                // Both slots still held by compositor; wait for next Release event.
                return;
            };
            self.next_slot = 1 - slot;

            let Some(file) = self.shm_file.as_mut() else {
                return;
            };
            let Some(pool) = self.pool.as_ref() else {
                return;
            };

            let bg_px = if self.supports_10bit {
                pack_xrgb2101010(self.bg_gray, self.bg_gray, self.bg_gray)
            } else {
                pack_xrgb8888(self.bg_gray, self.bg_gray, self.bg_gray)
            };
            let patch_px = if self.supports_10bit {
                pack_xrgb2101010(self.r, self.g, self.b)
            } else {
                pack_xrgb8888(self.r, self.g, self.b)
            };
            let guide_px = if self.supports_10bit {
                pack_xrgb2101010(0.32, 0.32, 0.32)
            } else {
                pack_xrgb8888(0.32, 0.32, 0.32)
            };

            let scale = self.window_scale.clamp(0.05, 1.0);
            let pw = ((w as f32 * scale).round() as usize).clamp(32, w);
            let ph = ((h as f32 * scale).round() as usize).clamp(32, h);
            let x0 = (w - pw) / 2;
            let y0 = (h - ph) / 2;
            let x1 = x0 + pw;
            let y1 = y0 + ph;

            // Stream row-by-row via a single reusable scanline buffer (~15 KB instead of 33 MB at 4K)
            let byte_offset = slot * self.slot_size;
            if file.seek(SeekFrom::Start(byte_offset as u64)).is_err() {
                return;
            }
            let mut writer = std::io::BufWriter::with_capacity(stride.min(65536), file);
            let mut row_buf = vec![0_u8; stride];
            for y in 0..h {
                let inside_y = y >= y0 && y < y1;
                let border_y = y == y0.saturating_sub(1) || y == y1;
                for x in 0..w {
                    let px = if inside_y && x >= x0 && x < x1 {
                        patch_px
                    } else if (border_y && x >= x0.saturating_sub(1) && x <= x1)
                        || (inside_y && (x == x0.saturating_sub(1) || x == x1))
                    {
                        guide_px
                    } else {
                        bg_px
                    };
                    let off = x * 4;
                    row_buf[off..off + 4].copy_from_slice(&px.to_le_bytes());
                }
                if writer.write_all(&row_buf).is_err() {
                    return;
                }
            }
            if writer.flush().is_err() {
                return;
            }

            if let Some(old_buf) = self.buffers[slot].take() {
                old_buf.destroy();
            }
            let fmt = if self.supports_10bit {
                wl_shm::Format::Xrgb2101010
            } else {
                wl_shm::Format::Xrgb8888
            };
            let buf = pool.create_buffer(
                byte_offset as i32,
                w as i32,
                h as i32,
                stride as i32,
                fmt,
                qh,
                slot,
            );
            surface.attach(Some(&buf), 0, 0);
            if self.compositor_version >= 4 {
                surface.damage_buffer(0, 0, w as i32, h as i32);
            } else {
                surface.damage(0, 0, w as i32, h as i32);
            }
            surface.commit();
            self.buffers[slot] = Some(buf);
            self.buffer_busy[slot] = true;
            self.dirty = false;
        }
    }

    fn create_unlinked_shm_file(size: usize) -> std::io::Result<File> {
        let dir = std::env::var("XDG_RUNTIME_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|_| std::env::temp_dir());
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let path = dir.join(format!("achroma-wl-shm-{}-{nanos}", std::process::id()));
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create_new(true)
            .open(&path)?;
        let _ = std::fs::remove_file(&path);
        file.set_len(size as u64)?;
        Ok(file)
    }

    impl Dispatch<wl_registry::WlRegistry, ()> for PatchWindowState {
        fn event(
            state: &mut Self,
            registry: &wl_registry::WlRegistry,
            event: wl_registry::Event,
            _: &(),
            _: &Connection,
            qh: &QueueHandle<Self>,
        ) {
            if let wl_registry::Event::Global {
                name,
                interface,
                version,
            } = event
            {
                match interface.as_str() {
                    "wl_compositor" => {
                        let ver = version.min(6);
                        state.compositor_version = ver;
                        state.compositor = Some(
                            registry.bind::<wl_compositor::WlCompositor, _, _>(name, ver, qh, ()),
                        );
                    }
                    "wl_shm" => {
                        state.shm = Some(registry.bind::<wl_shm::WlShm, _, _>(
                            name,
                            version.min(1),
                            qh,
                            (),
                        ));
                    }
                    "xdg_wm_base" => {
                        state.wm_base = Some(registry.bind::<xdg_wm_base::XdgWmBase, _, _>(
                            name,
                            version.min(6),
                            qh,
                            (),
                        ));
                    }
                    "wp_color_manager_v1" => {
                        state.cm = Some(
                            registry.bind::<wp_color_manager_v1::WpColorManagerV1, _, _>(
                                name,
                                version.min(3),
                                qh,
                                (),
                            ),
                        );
                    }
                    "wl_output" => {
                        let idx = state.outputs.len();
                        let out = registry.bind::<wl_output::WlOutput, _, _>(
                            name,
                            version.min(4),
                            qh,
                            idx,
                        );
                        state.outputs.push((format!("WL-{}", idx + 1), out));
                    }
                    _ => {}
                }
            }
        }
    }

    impl Dispatch<wl_compositor::WlCompositor, ()> for PatchWindowState {
        fn event(
            _: &mut Self,
            _: &wl_compositor::WlCompositor,
            _: wl_compositor::Event,
            _: &(),
            _: &Connection,
            _: &QueueHandle<Self>,
        ) {
        }
    }

    impl Dispatch<wl_shm::WlShm, ()> for PatchWindowState {
        fn event(
            state: &mut Self,
            _: &wl_shm::WlShm,
            event: wl_shm::Event,
            _: &(),
            _: &Connection,
            _: &QueueHandle<Self>,
        ) {
            if let wl_shm::Event::Format {
                format: WEnum::Value(wl_shm::Format::Xrgb2101010),
            } = event
            {
                state.supports_10bit = true;
            }
        }
    }

    impl Dispatch<wl_shm_pool::WlShmPool, ()> for PatchWindowState {
        fn event(
            _: &mut Self,
            _: &wl_shm_pool::WlShmPool,
            _: wl_shm_pool::Event,
            _: &(),
            _: &Connection,
            _: &QueueHandle<Self>,
        ) {
        }
    }

    impl Dispatch<wl_buffer::WlBuffer, usize> for PatchWindowState {
        fn event(
            state: &mut Self,
            _: &wl_buffer::WlBuffer,
            event: wl_buffer::Event,
            slot: &usize,
            _: &Connection,
            _: &QueueHandle<Self>,
        ) {
            if let wl_buffer::Event::Release = event
                && let Some(flag) = state.buffer_busy.get_mut(*slot)
            {
                *flag = false;
            }
        }
    }

    impl Dispatch<wl_surface::WlSurface, ()> for PatchWindowState {
        fn event(
            _: &mut Self,
            _: &wl_surface::WlSurface,
            _: wl_surface::Event,
            _: &(),
            _: &Connection,
            _: &QueueHandle<Self>,
        ) {
        }
    }

    impl Dispatch<wl_output::WlOutput, usize> for PatchWindowState {
        fn event(
            state: &mut Self,
            _: &wl_output::WlOutput,
            event: wl_output::Event,
            idx: &usize,
            _: &Connection,
            _: &QueueHandle<Self>,
        ) {
            if let wl_output::Event::Name { name } = event
                && let Some(entry) = state.outputs.get_mut(*idx)
                && !name.is_empty()
            {
                entry.0 = name;
            }
        }
    }

    impl Dispatch<xdg_wm_base::XdgWmBase, ()> for PatchWindowState {
        fn event(
            _: &mut Self,
            wm: &xdg_wm_base::XdgWmBase,
            event: xdg_wm_base::Event,
            _: &(),
            _: &Connection,
            _: &QueueHandle<Self>,
        ) {
            if let xdg_wm_base::Event::Ping { serial } = event {
                wm.pong(serial);
            }
        }
    }

    impl Dispatch<xdg_surface::XdgSurface, ()> for PatchWindowState {
        fn event(
            state: &mut Self,
            xdg_surf: &xdg_surface::XdgSurface,
            event: xdg_surface::Event,
            _: &(),
            _: &Connection,
            _: &QueueHandle<Self>,
        ) {
            if let xdg_surface::Event::Configure { serial } = event {
                xdg_surf.ack_configure(serial);
                state.configured = true;
                state.dirty = true;
            }
        }
    }

    impl Dispatch<xdg_toplevel::XdgToplevel, ()> for PatchWindowState {
        fn event(
            state: &mut Self,
            _: &xdg_toplevel::XdgToplevel,
            event: xdg_toplevel::Event,
            _: &(),
            _: &Connection,
            _: &QueueHandle<Self>,
        ) {
            match event {
                xdg_toplevel::Event::Configure { width, height, .. } => {
                    if width > 0 && height > 0 {
                        state.width = width as u32;
                        state.height = height as u32;
                        state.dirty = true;
                    }
                }
                xdg_toplevel::Event::Close => {
                    state.closed = true;
                }
                _ => {}
            }
        }
    }

    impl Dispatch<wp_color_manager_v1::WpColorManagerV1, ()> for PatchWindowState {
        fn event(
            state: &mut Self,
            _: &wp_color_manager_v1::WpColorManagerV1,
            event: wp_color_manager_v1::Event,
            _: &(),
            _: &Connection,
            _: &QueueHandle<Self>,
        ) {
            if let wp_color_manager_v1::Event::SupportedIntent {
                render_intent: WEnum::Value(wp_color_manager_v1::RenderIntent::Relative),
            } = event
            {
                state.supports_relative_intent = true;
            }
        }
    }

    impl Dispatch<wp_color_management_surface_v1::WpColorManagementSurfaceV1, ()> for PatchWindowState {
        fn event(
            _: &mut Self,
            _: &wp_color_management_surface_v1::WpColorManagementSurfaceV1,
            _: wp_color_management_surface_v1::Event,
            _: &(),
            _: &Connection,
            _: &QueueHandle<Self>,
        ) {
        }
    }

    impl Dispatch<wp_color_management_surface_feedback_v1::WpColorManagementSurfaceFeedbackV1, ()>
        for PatchWindowState
    {
        fn event(
            state: &mut Self,
            fb: &wp_color_management_surface_feedback_v1::WpColorManagementSurfaceFeedbackV1,
            event: wp_color_management_surface_feedback_v1::Event,
            _: &(),
            _: &Connection,
            qh: &QueueHandle<Self>,
        ) {
            match event {
                wp_color_management_surface_feedback_v1::Event::PreferredChanged { .. }
                | wp_color_management_surface_feedback_v1::Event::PreferredChanged2 { .. } => {
                    if let Some(old) = state.pending_desc.take() {
                        old.destroy();
                    }
                    state.pending_desc = Some(fb.get_preferred(qh, ()));
                }
                _ => {}
            }
        }
    }

    impl Dispatch<wp_image_description_v1::WpImageDescriptionV1, ()> for PatchWindowState {
        fn event(
            state: &mut Self,
            proxy: &wp_image_description_v1::WpImageDescriptionV1,
            event: wp_image_description_v1::Event,
            _: &(),
            _: &Connection,
            _: &QueueHandle<Self>,
        ) {
            match event {
                wp_image_description_v1::Event::Ready { .. }
                | wp_image_description_v1::Event::Ready2 { .. } => {
                    if let Some(cm_surf) = state.cm_surface.as_ref() {
                        let intent = if state.supports_relative_intent {
                            wp_color_manager_v1::RenderIntent::Relative
                        } else {
                            wp_color_manager_v1::RenderIntent::Perceptual
                        };
                        cm_surf.set_image_description(proxy, intent);
                        state.cm_identity_active = true;
                        state.dirty = true;
                    }
                }
                wp_image_description_v1::Event::Failed { .. } => {
                    state.cm_identity_active = false;
                }
                _ => {}
            }
        }
    }

    /// Live handle to a native pure-Rust Wayland calibration patch window.
    pub struct WaylandPatchHandle {
        tx: Sender<PatchCmd>,
        status: Arc<Mutex<WaylandPatchStatus>>,
        thread: Option<JoinHandle<()>>,
    }

    impl WaylandPatchHandle {
        pub fn spawn(config: WaylandPatchConfig) -> Result<Self, String> {
            let conn = Connection::connect_to_env()
                .map_err(|e| format!("Wayland connection unavailable: {e}"))?;
            let (tx, rx) = mpsc::channel::<PatchCmd>();
            let status = Arc::new(Mutex::new(WaylandPatchStatus {
                open: true,
                ten_bit_active: false,
                cm_identity_active: false,
                output_connector: config
                    .target_connector
                    .clone()
                    .unwrap_or_else(|| "Auto".to_owned()),
                summary: "Initializing native Wayland surface...".to_owned(),
            }));
            let status_bg = Arc::clone(&status);
            let (ready_tx, ready_rx) = mpsc::channel::<Result<(), String>>();

            let handle = thread::Builder::new()
                .name("achroma-wayland-patch".to_owned())
                .spawn(move || {
                    run_wayland_patch_loop(conn, config, rx, status_bg, ready_tx);
                })
                .map_err(|e| format!("Failed to spawn Wayland patch thread: {e}"))?;

            match ready_rx.recv_timeout(Duration::from_secs(3)) {
                Ok(Ok(())) => Ok(Self {
                    tx,
                    status,
                    thread: Some(handle),
                }),
                Ok(Err(err)) => {
                    let _ = handle.join();
                    Err(err)
                }
                Err(_) => {
                    let _ = tx.send(PatchCmd::Close);
                    let _ = handle.join();
                    Err("Timed out initializing Wayland patch window".to_owned())
                }
            }
        }

        pub fn set_patch(&self, r: f32, g: f32, b: f32, window_scale: f32, bg_gray: f32) {
            let _ = self.tx.send(PatchCmd::Update {
                r,
                g,
                b,
                window_scale,
                bg_gray,
            });
        }

        pub fn status(&self) -> WaylandPatchStatus {
            self.status
                .lock()
                .map(|g| g.clone())
                .unwrap_or(WaylandPatchStatus {
                    open: false,
                    ten_bit_active: false,
                    cm_identity_active: false,
                    output_connector: String::new(),
                    summary: "Closed".to_owned(),
                })
        }

        pub fn close(&mut self) {
            let _ = self.tx.send(PatchCmd::Close);
            if let Some(h) = self.thread.take() {
                let _ = h.join();
            }
        }
    }

    impl Drop for WaylandPatchHandle {
        fn drop(&mut self) {
            self.close();
        }
    }

    fn run_wayland_patch_loop(
        conn: Connection,
        config: WaylandPatchConfig,
        rx: Receiver<PatchCmd>,
        status: Arc<Mutex<WaylandPatchStatus>>,
        ready_tx: Sender<Result<(), String>>,
    ) {
        let mut queue = conn.new_event_queue::<PatchWindowState>();
        let qh = queue.handle();
        let display = conn.display();
        let _registry = display.get_registry(&qh, ());

        let mut state = PatchWindowState {
            compositor: None,
            compositor_version: 1,
            shm: None,
            wm_base: None,
            cm: None,
            outputs: Vec::new(),
            supports_10bit: false,
            supports_relative_intent: false,
            surface: None,
            cm_surface: None,
            cm_feedback: None,
            pending_desc: None,
            cm_identity_active: false,
            width: config.width,
            height: config.height,
            r: config.initial_r,
            g: config.initial_g,
            b: config.initial_b,
            window_scale: config.window_scale,
            bg_gray: config.bg_gray,
            configured: false,
            dirty: true,
            closed: false,
            shm_file: None,
            pool: None,
            buffers: [None, None],
            buffer_busy: [false, false],
            next_slot: 0,
            slot_size: 0,
            status,
        };

        let _ = queue.roundtrip(&mut state);
        let _ = queue.roundtrip(&mut state);

        let (Some(compositor), Some(_shm), Some(wm_base)) = (
            state.compositor.clone(),
            state.shm.clone(),
            state.wm_base.clone(),
        ) else {
            let _ = ready_tx.send(Err(
                "Wayland compositor missing wl_compositor, wl_shm, or xdg_wm_base".to_owned(),
            ));
            return;
        };

        let surface = compositor.create_surface(&qh, ());
        let xdg_surf = wm_base.get_xdg_surface(&surface, &qh, ());
        let toplevel = xdg_surf.get_toplevel(&qh, ());
        toplevel.set_app_id("dev.achroma.app".to_owned());
        toplevel.set_title("Achroma Wayland Calibration Patch".to_owned());

        let selected_conn = if let Some(want) = &config.target_connector {
            state
                .outputs
                .iter()
                .find(|(name, _)| name == want)
                .map(|(n, o)| (n.clone(), o.clone()))
        } else {
            state.outputs.first().cloned()
        };

        if config.fullscreen {
            toplevel.set_fullscreen(selected_conn.as_ref().map(|(_, o)| o));
        }

        // Attach wp_color_management_surface_v1 + feedback for exact identity passthrough
        if let Some(cm) = state.cm.clone() {
            let cm_surf = cm.get_surface(&surface, &qh, ());
            let fb = cm.get_surface_feedback(&surface, &qh, ());
            let desc = fb.get_preferred(&qh, ());
            state.cm_surface = Some(cm_surf);
            state.cm_feedback = Some(fb);
            state.pending_desc = Some(desc);
        }

        surface.commit();
        state.surface = Some(surface);
        let _ = queue.roundtrip(&mut state);

        let conn_name = selected_conn
            .as_ref()
            .map(|(n, _)| n.as_str())
            .unwrap_or("Auto");
        state.sync_status(conn_name);
        let _ = ready_tx.send(Ok(()));

        while !state.closed {
            if state.configured && state.dirty {
                state.redraw_and_commit(&qh);
                state.sync_status(conn_name);
            }
            let _ = conn.flush();
            let _ = queue.dispatch_pending(&mut state);

            // Non-blocking poll on the Wayland socket fd so `Close` and `Update` never deadlock!
            if let Some(guard) = queue.prepare_read() {
                let fd = guard.connection_fd();
                let mut fds = [rustix::event::PollFd::new(
                    &fd,
                    rustix::event::PollFlags::IN | rustix::event::PollFlags::ERR,
                )];
                let ts = rustix::event::Timespec {
                    tv_sec: 0,
                    tv_nsec: 12_000_000, // 12 ms
                };
                match rustix::event::poll(&mut fds, Some(&ts)) {
                    Ok(n) if n > 0 => match guard.read() {
                        Ok(_) => {
                            let _ = queue.dispatch_pending(&mut state);
                        }
                        Err(WaylandError::Io(e)) if e.kind() == std::io::ErrorKind::WouldBlock => {}
                        Err(_) => break,
                    },
                    _ => {
                        drop(guard);
                    }
                }
            }

            // Drain all queued patch updates immediately
            while let Ok(cmd) = rx.try_recv() {
                match cmd {
                    PatchCmd::Update {
                        r,
                        g,
                        b,
                        window_scale,
                        bg_gray,
                    } => {
                        state.r = r;
                        state.g = g;
                        state.b = b;
                        state.window_scale = window_scale;
                        state.bg_gray = bg_gray;
                        state.dirty = true;
                    }
                    PatchCmd::Close => {
                        state.closed = true;
                        break;
                    }
                }
            }
            if !state.closed {
                match rx.recv_timeout(Duration::from_millis(4)) {
                    Ok(PatchCmd::Update {
                        r,
                        g,
                        b,
                        window_scale,
                        bg_gray,
                    }) => {
                        state.r = r;
                        state.g = g;
                        state.b = b;
                        state.window_scale = window_scale;
                        state.bg_gray = bg_gray;
                        state.dirty = true;
                    }
                    Ok(PatchCmd::Close) | Err(RecvTimeoutError::Disconnected) => {
                        state.closed = true;
                    }
                    Err(RecvTimeoutError::Timeout) => {}
                }
            }
        }

        state.closed = true;
        state.sync_status(conn_name);
        if let Some(desc) = state.pending_desc.take() {
            desc.destroy();
        }
        if let Some(fb) = state.cm_feedback.take() {
            fb.destroy();
        }
        if let Some(cm_surf) = state.cm_surface.take() {
            cm_surf.destroy();
        }
        for slot in &mut state.buffers {
            if let Some(buf) = slot.take() {
                buf.destroy();
            }
        }
        if let Some(pool) = state.pool.take() {
            pool.destroy();
        }
        toplevel.destroy();
        xdg_surf.destroy();
        if let Some(surf) = state.surface.take() {
            surf.destroy();
        }
        let _ = conn.flush();
    }
}

#[cfg(not(target_os = "linux"))]
mod fallback_impl {
    use super::*;

    pub fn probe_wayland_capabilities() -> WaylandCapabilities {
        WaylandCapabilities::default()
    }

    pub struct WaylandPatchHandle;

    impl WaylandPatchHandle {
        pub fn spawn(_config: WaylandPatchConfig) -> Result<Self, String> {
            Err(
                "Native Wayland patch window is available on Linux Wayland sessions only."
                    .to_owned(),
            )
        }

        pub fn set_patch(&self, _r: f32, _g: f32, _b: f32, _window_scale: f32, _bg_gray: f32) {}

        pub fn status(&self) -> WaylandPatchStatus {
            WaylandPatchStatus {
                open: false,
                ten_bit_active: false,
                cm_identity_active: false,
                output_connector: String::new(),
                summary: "Unavailable on this OS".to_owned(),
            }
        }

        pub fn close(&mut self) {}
    }
}

#[cfg(target_os = "linux")]
pub use linux_impl::{WaylandPatchHandle, probe_wayland_capabilities};

#[cfg(not(target_os = "linux"))]
pub use fallback_impl::{WaylandPatchHandle, probe_wayland_capabilities};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packs_10bit_and_8bit_shm_pixels_accurately() {
        assert_eq!(pack_xrgb2101010(0.0, 0.0, 0.0), 0xC000_0000);
        assert_eq!(pack_xrgb2101010(1.0, 1.0, 1.0), 0xFFFF_FFFF);
        assert_eq!(pack_xrgb2101010(1.0, 0.0, 0.0), 0xFFF0_0000);
        assert_eq!(pack_xrgb8888(1.0, 0.5, 0.0), 0xFFFF_8000);
    }

    #[test]
    fn builds_compositor_specific_wayland_deploy_plans() {
        let icc = PathBuf::from("/tmp/U2723QE_D65.icc");
        let dir = PathBuf::from("/home/user/.local/share/icc");

        let kwin = WaylandCapabilities {
            active: true,
            compositor: WaylandCompositorKind::KWin,
            compositor_label: WaylandCompositorKind::KWin.label().to_owned(),
            has_color_management_v1: true,
            ..Default::default()
        };
        let kplan = build_deploy_plan(&icc, "DP-1", &dir, &kwin);
        assert!(kplan.apply_command_preview.contains("kscreen-doctor"));
        assert!(
            kplan
                .apply_command_preview
                .contains("colorProfileSource.ICC")
        );
        assert!(
            kplan
                .bypass_command_preview
                .contains("colorProfileSource.EDID")
        );

        let mutter = WaylandCapabilities {
            active: true,
            compositor: WaylandCompositorKind::Mutter,
            compositor_label: WaylandCompositorKind::Mutter.label().to_owned(),
            ..Default::default()
        };
        let mplan = build_deploy_plan(&icc, "eDP-1", &dir, &mutter);
        assert!(mplan.apply_command_preview.contains("colormgr"));
        assert!(mplan.bypass_command_preview.contains("device-inhibit"));

        let hypr = WaylandCapabilities {
            active: true,
            compositor: WaylandCompositorKind::Hyprland,
            compositor_label: WaylandCompositorKind::Hyprland.label().to_owned(),
            ..Default::default()
        };
        let hplan = build_deploy_plan(&icc, "DP-2", &dir, &hypr);
        assert!(
            hplan
                .apply_command_preview
                .contains("hyprctl keyword monitor")
        );

        // Verify ICC filename sanitization strips comma injection characters
        let evil = PathBuf::from("/tmp/bad,exec,rm.icc");
        let safe_plan = build_deploy_plan(&evil, "DP-1", &dir, &hypr);
        assert!(
            !safe_plan
                .install_target_path
                .to_string_lossy()
                .contains(',')
        );
    }
}
