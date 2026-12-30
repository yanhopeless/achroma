//! Platform hardware, EDID display enumeration, native Wayland `wp_color_manager_v1`
//! color management & test patch window, USB permission probes, ICC profile discovery,
//! and unmanaged printing bridges.

pub mod wayland;

pub use wayland::{
    CompositorDeployOutcome, CompositorDeployPlan, WaylandCapabilities, WaylandCompositorKind,
    WaylandOutputColorInfo, WaylandPatchConfig, WaylandPatchHandle, WaylandPatchStatus,
    build_deploy_plan, build_deploy_plan_for_display, deploy_icc_profile,
    deploy_icc_profile_for_display, detect_compositor_from_env, pack_xrgb8888, pack_xrgb2101010,
    probe_wayland_capabilities,
};

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HostPlatform {
    Windows,
    MacOs,
    Linux,
    Android,
    Ios,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DisplayPipelineStatus {
    FullVcgtAndIcc,
    WaylandColorManagementV1,
    WaylandCompositorIccOnly,
    MacOsXdrReferenceLocked,
    AndroidVerifyAndExportOnly,
    IosVerifyAndExportOnly,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DisplayDescriptor {
    pub index: u8,
    pub connector: String,
    pub model_name: String,
    pub active_icc: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum UsbAccessState {
    Accessible,
    PermissionDenied,
    DriverSwitchNeeded,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DetectedUsbInstrument {
    pub vid: u16,
    pub pid: u16,
    pub vendor_name: String,
    pub device_path: String,
    pub access: UsbAccessState,
    pub remediation_hint: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PreFlightCheck {
    pub id: String,
    pub ok: bool,
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PlatformCapabilities {
    pub platform: HostPlatform,
    pub display_pipeline: DisplayPipelineStatus,
    pub supports_vcgt_tray_guard: bool,
    pub unmanaged_print_channel: String,
    pub profile_install_dir: PathBuf,
    pub profile_search_dirs: Vec<PathBuf>,
    pub displays: Vec<DisplayDescriptor>,
    pub usb_instruments: Vec<DetectedUsbInstrument>,
    pub preflight_checks: Vec<PreFlightCheck>,
    pub wayland: WaylandCapabilities,
}

/// Known USB vendor IDs for ArgyllCMS-supported colorimeters & spectrophotometers.
pub const KNOWN_INSTRUMENT_VIDS: &[(u16, &str)] = &[
    (0x0765, "X-Rite / Calibrite"),
    (0x0971, "GretagMacbeth / X-Rite"),
    (0x085c, "Datacolor Spyder"),
    (0x0403, "Klein / JETI (FTDI)"),
];

/// Parses the 13-byte ASCII monitor name descriptor (tag `0xFC`) from raw EDID bytes.
pub fn parse_edid_monitor_name(edid: &[u8]) -> Option<String> {
    if edid.len() < 128 || &edid[0..8] != b"\x00\xff\xff\xff\xff\xff\xff\x00" {
        return None;
    }
    for block in 0..4 {
        let base = 54 + block * 18;
        if base + 18 <= edid.len()
            && edid[base] == 0
            && edid[base + 1] == 0
            && edid[base + 3] == 0xFC
        {
            let raw = &edid[base + 5..base + 18];
            let name = String::from_utf8_lossy(raw)
                .trim_matches(|c: char| c == '\n' || c == '\r' || c == '\0' || c.is_whitespace())
                .to_owned();
            if !name.is_empty() {
                return Some(name);
            }
        }
    }
    None
}

/// Lists `.icc` / `.icm` profile paths found across the OS search directories.
pub fn scan_installed_profiles(dirs: &[PathBuf]) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for dir in dirs {
        if let Ok(entries) = std::fs::read_dir(dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if let Some(ext) = path.extension().and_then(|e| e.to_str())
                    && (ext.eq_ignore_ascii_case("icc") || ext.eq_ignore_ascii_case("icm"))
                {
                    found.push(path);
                }
            }
        }
    }
    found.sort();
    found
}

#[cfg(target_os = "linux")]
fn probe_linux_edid_displays() -> Vec<DisplayDescriptor> {
    let mut out = Vec::new();
    let drm = Path::new("/sys/class/drm");
    let Ok(entries) = std::fs::read_dir(drm) else {
        return out;
    };
    let mut idx = 1_u8;
    for entry in entries.flatten() {
        let path = entry.path();
        let status_path = path.join("status");
        let Ok(status) = std::fs::read_to_string(&status_path) else {
            continue;
        };
        if status.trim() != "connected" {
            continue;
        }
        let connector = entry.file_name().to_string_lossy().into_owned();
        let model_name = std::fs::read(path.join("edid"))
            .ok()
            .and_then(|b| parse_edid_monitor_name(&b))
            .unwrap_or_else(|| connector.clone());
        out.push(DisplayDescriptor {
            index: idx,
            connector,
            model_name,
            active_icc: None,
        });
        idx = idx.saturating_add(1);
    }
    out
}

#[cfg(target_os = "linux")]
fn probe_linux_usb_instruments() -> Vec<DetectedUsbInstrument> {
    use std::fs::{self, OpenOptions};
    let mut out = Vec::new();
    let usb_sys = Path::new("/sys/bus/usb/devices");
    let Ok(entries) = fs::read_dir(usb_sys) else {
        return out;
    };
    for entry in entries.flatten() {
        let p = entry.path();
        let (Ok(vid_s), Ok(pid_s)) = (
            fs::read_to_string(p.join("idVendor")),
            fs::read_to_string(p.join("idProduct")),
        ) else {
            continue;
        };
        let (Ok(vid), Ok(pid)) = (
            u16::from_str_radix(vid_s.trim(), 16),
            u16::from_str_radix(pid_s.trim(), 16),
        ) else {
            continue;
        };
        let Some(&(_, vendor_name)) = KNOWN_INSTRUMENT_VIDS.iter().find(|&&(v, _)| v == vid) else {
            continue;
        };
        let bus = fs::read_to_string(p.join("busnum"))
            .ok()
            .and_then(|s| s.trim().parse::<u32>().ok());
        let dev = fs::read_to_string(p.join("devnum"))
            .ok()
            .and_then(|s| s.trim().parse::<u32>().ok());
        let dev_path = match (bus, dev) {
            (Some(b), Some(d)) => format!("/dev/bus/usb/{b:03}/{d:03}"),
            _ => p.display().to_string(),
        };
        let (access, hint) = if dev_path.starts_with("/dev/bus/usb/") {
            match OpenOptions::new().read(true).write(true).open(&dev_path) {
                Ok(_) => (UsbAccessState::Accessible, None),
                Err(e) if e.kind() == std::io::ErrorKind::PermissionDenied => (
                    UsbAccessState::PermissionDenied,
                    Some(
                        "sudo cp assets/rules/55-Argyll.rules /etc/udev/rules.d/ && sudo udevadm control --reload-rules && sudo udevadm trigger".into(),
                    ),
                ),
                Err(_) => (UsbAccessState::Unknown, None),
            }
        } else {
            (UsbAccessState::Unknown, None)
        };
        out.push(DetectedUsbInstrument {
            vid,
            pid,
            vendor_name: vendor_name.to_owned(),
            device_path: dev_path,
            access,
            remediation_hint: hint,
        });
    }
    out
}

pub fn detect_platform_capabilities() -> PlatformCapabilities {
    #[cfg(target_os = "windows")]
    {
        let mut dir =
            PathBuf::from(std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".into()));
        dir.push("System32\\spool\\drivers\\color");
        PlatformCapabilities {
            platform: HostPlatform::Windows,
            display_pipeline: DisplayPipelineStatus::FullVcgtAndIcc,
            supports_vcgt_tray_guard: true,
            unmanaged_print_channel: "Windows ICM-Bypass Print Bridge + Untagged TIFF".into(),
            profile_search_dirs: vec![dir.clone()],
            profile_install_dir: dir,
            displays: vec![DisplayDescriptor {
                index: 1,
                connector: "DISPLAY1".into(),
                model_name: "Primary Display".into(),
                active_icc: None,
            }],
            usb_instruments: Vec::new(),
            preflight_checks: vec![PreFlightCheck {
                id: "win-wcs".into(),
                ok: true,
                detail: "WCS / ACM / Night Light probe ready; optional Tray VCGT guard enabled"
                    .into(),
            }],
            wayland: WaylandCapabilities::default(),
        }
    }

    #[cfg(target_os = "macos")]
    {
        let mut user_dir = PathBuf::from(std::env::var("HOME").unwrap_or_default());
        user_dir.push("Library/ColorSync/Profiles");
        let sys_dir = PathBuf::from("/Library/ColorSync/Profiles");
        PlatformCapabilities {
            platform: HostPlatform::MacOs,
            display_pipeline: DisplayPipelineStatus::FullVcgtAndIcc,
            supports_vcgt_tray_guard: false,
            unmanaged_print_channel: "ColorSync Utility (Print as Color Target) + Untagged TIFF"
                .into(),
            profile_search_dirs: vec![user_dir.clone(), sys_dir],
            profile_install_dir: user_dir,
            displays: vec![DisplayDescriptor {
                index: 1,
                connector: "Main".into(),
                model_name: "Primary Display".into(),
                active_icc: None,
            }],
            usb_instruments: Vec::new(),
            preflight_checks: vec![PreFlightCheck {
                id: "macos-colorsync".into(),
                ok: true,
                detail: "ColorSync native VCGT active; verify True Tone / Night Shift / XDR Reference Mode".into(),
            }],
            wayland: WaylandCapabilities::default(),
        }
    }

    #[cfg(target_os = "android")]
    {
        let dir = std::env::var("ACHROMA_DATA_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|_| PathBuf::from("."))
            .join("profiles");
        PlatformCapabilities {
            platform: HostPlatform::Android,
            display_pipeline: DisplayPipelineStatus::AndroidVerifyAndExportOnly,
            supports_vcgt_tray_guard: false,
            unmanaged_print_channel: "SAF .colproj & Untagged TIFF Export".into(),
            profile_search_dirs: vec![dir.clone()],
            profile_install_dir: dir,
            displays: vec![DisplayDescriptor {
                index: 1,
                connector: "Internal".into(),
                model_name: "Android Display (Verify Only)".into(),
                active_icc: None,
            }],
            usb_instruments: Vec::new(),
            preflight_checks: vec![PreFlightCheck {
                id: "android-usb-otg".into(),
                ok: true,
                detail: "Android UsbManager OTG FD bridge via Kotlin JNI".into(),
            }],
            wayland: WaylandCapabilities::default(),
        }
    }

    #[cfg(target_os = "ios")]
    {
        let dir = std::env::var("ACHROMA_DATA_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|_| PathBuf::from("."))
            .join("profiles");
        PlatformCapabilities {
            platform: HostPlatform::Ios,
            display_pipeline: DisplayPipelineStatus::IosVerifyAndExportOnly,
            supports_vcgt_tray_guard: false,
            unmanaged_print_channel: "Files App .colproj, 3D LUT (.cube) & Untagged TIFF Export".into(),
            profile_search_dirs: vec![dir.clone()],
            profile_install_dir: dir,
            displays: vec![DisplayDescriptor {
                index: 1,
                connector: "Internal".into(),
                model_name: "iOS Display (Verify & Wireless Patch)".into(),
                active_icc: None,
            }],
            usb_instruments: Vec::new(),
            preflight_checks: vec![PreFlightCheck {
                id: "ios-display".into(),
                ok: true,
                detail: "iOS SwiftUI native shell · Wireless Patch Receiver & offline ICC/3D LUT workbench".into(),
            }],
            wayland: WaylandCapabilities::default(),
        }
    }

    #[cfg(not(any(
        target_os = "windows",
        target_os = "macos",
        target_os = "android",
        target_os = "ios"
    )))]
    {
        let wayland = probe_wayland_capabilities();
        let is_wayland = wayland.active;

        let mut user_dir = PathBuf::from(std::env::var("HOME").unwrap_or_default());
        user_dir.push(".local/share/icc");
        let search_dirs = vec![
            user_dir.clone(),
            PathBuf::from("/usr/share/color/icc"),
            PathBuf::from("/usr/local/share/color/icc"),
        ];

        let pipeline = if is_wayland {
            if wayland.has_color_management_v1 {
                DisplayPipelineStatus::WaylandColorManagementV1
            } else {
                DisplayPipelineStatus::WaylandCompositorIccOnly
            }
        } else {
            DisplayPipelineStatus::FullVcgtAndIcc
        };

        let mut displays = if !wayland.outputs.is_empty() {
            wayland
                .outputs
                .iter()
                .enumerate()
                .map(|(i, o)| {
                    let model_name = if !o.description.is_empty() {
                        o.description.clone()
                    } else if !o.model.is_empty() {
                        format!("{} {}", o.make, o.model).trim().to_owned()
                    } else {
                        o.connector.clone()
                    };
                    let active_icc = if o.has_icc_file {
                        Some(format!(
                            "Compositor ICC ({} B)",
                            o.icc_size_bytes.unwrap_or(0)
                        ))
                    } else {
                        o.primaries_named.clone()
                    };
                    DisplayDescriptor {
                        index: (i + 1) as u8,
                        connector: o.connector.clone(),
                        model_name,
                        active_icc,
                    }
                })
                .collect()
        } else {
            probe_linux_edid_displays()
        };
        if displays.is_empty() {
            displays.push(DisplayDescriptor {
                index: 1,
                connector: "Display-1".into(),
                model_name: "Primary Display (No DRM EDID in TTY)".into(),
                active_icc: None,
            });
        }
        let usb_instruments = probe_linux_usb_instruments();

        let session_detail = if is_wayland {
            if wayland.has_color_management_v1 {
                format!(
                    "Native Wayland ({}) · wp_color_manager_v1 v{} · {} · -dweb identity patch ready",
                    wayland.compositor_label,
                    wayland.color_management_version,
                    if wayland.supports_10bit_shm {
                        "10-bit XRGB2101010 SHM"
                    } else {
                        "8-bit XRGB8888 SHM"
                    }
                )
            } else {
                format!(
                    "Native Wayland ({}) · compositor/colord ICC path · -dweb native patch window",
                    wayland.compositor_label
                )
            }
        } else {
            "X11 / TTY session detected (full dispcal + dispwin VCGT path)".into()
        };

        PlatformCapabilities {
            platform: HostPlatform::Linux,
            display_pipeline: pipeline,
            supports_vcgt_tray_guard: !is_wayland,
            unmanaged_print_channel: "CUPS Raw / Unmanaged Queue + Untagged TIFF".into(),
            profile_search_dirs: search_dirs,
            profile_install_dir: user_dir,
            displays,
            usb_instruments,
            preflight_checks: vec![PreFlightCheck {
                id: "linux-session".into(),
                ok: true,
                detail: session_detail,
            }],
            wayland,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_monitor_name_from_edid_block() {
        let mut edid = [0_u8; 128];
        edid[0..8].copy_from_slice(b"\x00\xff\xff\xff\xff\xff\xff\x00");
        // Descriptor 0 at offset 54: monitor name tag 0xFC
        edid[54 + 3] = 0xFC;
        edid[54 + 5..54 + 17].copy_from_slice(b"DELL U2723QE");
        assert_eq!(
            parse_edid_monitor_name(&edid).as_deref(),
            Some("DELL U2723QE")
        );
    }

    #[test]
    fn detects_capabilities_without_panic() {
        let caps = detect_platform_capabilities();
        assert!(!caps.displays.is_empty());
        assert!(!caps.profile_search_dirs.is_empty());
    }
}
