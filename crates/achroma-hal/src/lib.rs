//! Platform hardware, EDID display enumeration, native Wayland `wp_color_manager_v1`
//! color management & test patch window, USB permission probes, ICC profile discovery,
//! and unmanaged printing bridges.

pub mod vcgt_guard;
pub mod wayland;

pub use vcgt_guard::{VcgtGuardHandle, install_vcgt_autostart, reapply_vcgt_once};
pub use wayland::{
    CalibrationBypassOutcome, CompositorDeployOutcome, CompositorDeployPlan, WaylandCapabilities,
    WaylandCompositorKind, WaylandOutputColorInfo, WaylandPatchConfig, WaylandPatchHandle,
    WaylandPatchStatus, build_deploy_plan, build_deploy_plan_for_display,
    bypass_display_calibration, deploy_icc_profile, deploy_icc_profile_for_display,
    detect_compositor_from_env, pack_xrgb8888, pack_xrgb2101010, probe_wayland_capabilities,
};

use serde::{Deserialize, Serialize};
#[cfg(target_os = "linux")]
use std::path::Path;
use std::path::PathBuf;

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
    (0x273f, "Hughski ColorHug"),
    (0x132b, "Konica Minolta / Myiro"),
    (0x1b6d, "Techkon SpectroDens"),
    (0x0670, "Sequel / Monaco Optix"),
    (0x0403, "Klein / JETI (FTDI)"),
];

/// Filters out generic FTDI USB-serial adapters (Arduinos, serial consoles) unless the USB
/// product/manufacturer string identifies a colorimeter/spectrometer (Klein, JETI, Specbos, CR).
pub fn is_known_instrument_usb(vid: u16, product_hint: &str) -> Option<&'static str> {
    let &(_, vendor_name) = KNOWN_INSTRUMENT_VIDS.iter().find(|&&(v, _)| v == vid)?;
    if vid == 0x0403 {
        let low = product_hint.to_ascii_lowercase();
        let is_meter = low.contains("klein")
            || low.contains("jeti")
            || low.contains("specbos")
            || low.contains("color")
            || low.contains("spectr")
            || low.contains("cr-100")
            || low.contains("cr-250");
        return is_meter.then_some(vendor_name);
    }
    Some(vendor_name)
}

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

/// Lists `.icc` / `.icm` profile paths found across the OS search directories,
/// preserving directory priority order while sorting alphabetically within each directory.
pub fn scan_installed_profiles(dirs: &[PathBuf]) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for dir in dirs {
        let mut dir_profiles = Vec::new();
        if let Ok(entries) = std::fs::read_dir(dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if let Some(ext) = path.extension().and_then(|e| e.to_str())
                    && (ext.eq_ignore_ascii_case("icc") || ext.eq_ignore_ascii_case("icm"))
                {
                    dir_profiles.push(path);
                }
            }
        }
        dir_profiles.sort();
        found.extend(dir_profiles);
    }
    found
}

#[cfg(target_os = "linux")]
fn probe_linux_edid_displays() -> Vec<DisplayDescriptor> {
    let mut raw = Vec::new();
    let drm = Path::new("/sys/class/drm");
    let Ok(entries) = std::fs::read_dir(drm) else {
        return Vec::new();
    };
    let mut paths: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
    // Sort deterministically by DRM connector path so display indices remain stable across scans.
    paths.sort();
    for path in paths {
        let status_path = path.join("status");
        let Ok(status) = std::fs::read_to_string(&status_path) else {
            continue;
        };
        if status.trim() != "connected" {
            continue;
        }
        let connector = path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        let model_name = std::fs::read(path.join("edid"))
            .ok()
            .and_then(|b| parse_edid_monitor_name(&b))
            .unwrap_or_else(|| connector.clone());
        raw.push((connector, model_name));
    }
    raw.into_iter()
        .enumerate()
        .map(|(i, (connector, model_name))| DisplayDescriptor {
            index: (i + 1) as u8,
            connector,
            model_name,
            active_icc: None,
        })
        .collect()
}

#[cfg(target_os = "linux")]
fn resolve_udev_rules_hint() -> String {
    let mut candidates = Vec::new();
    if let Ok(exe) = std::env::current_exe()
        && let Some(dir) = exe.parent()
    {
        candidates.push(dir.join("udev/55-Argyll.rules"));
        candidates.push(dir.join("../udev/55-Argyll.rules"));
        candidates.push(dir.join("../share/achroma/55-Argyll.rules"));
    }
    candidates.push(PathBuf::from("udev/55-Argyll.rules"));
    candidates.push(PathBuf::from("assets/rules/55-Argyll.rules"));
    let src = candidates
        .into_iter()
        .find(|p| p.is_file())
        .map(|p| p.display().to_string())
        .unwrap_or_else(|| "/path/to/55-Argyll.rules".to_owned());
    format!(
        "sudo cp \"{src}\" /etc/udev/rules.d/ && sudo udevadm control --reload-rules && sudo udevadm trigger"
    )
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
        let prod_str = format!(
            "{} {}",
            fs::read_to_string(p.join("manufacturer")).unwrap_or_default(),
            fs::read_to_string(p.join("product")).unwrap_or_default()
        );
        let Some(vendor_name) = is_known_instrument_usb(vid, &prod_str) else {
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
                    Some(resolve_udev_rules_hint()),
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

#[cfg(target_os = "windows")]
fn probe_windows_displays() -> Vec<DisplayDescriptor> {
    let ps = "Get-CimInstance -Namespace root\\wmi -ClassName WmiMonitorID -ErrorAction SilentlyContinue | ForEach-Object { $n = ($_.UserFriendlyName | Where-Object {$_ -ne 0} | ForEach-Object {[char]$_}) -join ''; [PSCustomObject]@{ Instance=$_.InstanceName; Name=$n } } | ConvertTo-Json -Compress";
    let mut out = Vec::new();
    if let Ok(res) = std::process::Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", ps])
        .output()
        && res.status.success()
        && let Ok(val) = serde_json::from_slice::<serde_json::Value>(&res.stdout)
    {
        let items: Vec<&serde_json::Value> = match &val {
            serde_json::Value::Array(arr) => arr.iter().collect(),
            serde_json::Value::Object(_) => vec![&val],
            _ => Vec::new(),
        };
        for (i, item) in items.into_iter().enumerate() {
            let inst = item
                .get("Instance")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim();
            let name = item
                .get("Name")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .trim();
            let connector = format!("DISPLAY{}", i + 1);
            let model_name = if !name.is_empty() {
                name.to_owned()
            } else if !inst.is_empty() {
                inst.to_owned()
            } else {
                format!("Display {}", i + 1)
            };
            out.push(DisplayDescriptor {
                index: (i + 1) as u8,
                connector,
                model_name,
                active_icc: None,
            });
        }
    }
    if out.is_empty() {
        out.push(DisplayDescriptor {
            index: 1,
            connector: "DISPLAY1".into(),
            model_name: "Primary Display".into(),
            active_icc: None,
        });
    }
    out
}

#[cfg(target_os = "windows")]
fn probe_windows_usb_instruments() -> Vec<DetectedUsbInstrument> {
    let ps = "Get-PnpDevice -PresentOnly -ErrorAction SilentlyContinue | Where-Object { $_.InstanceId -match 'VID_[0-9A-F]{4}&PID_[0-9A-F]{4}' } | Select-Object InstanceId,FriendlyName,Status | ConvertTo-Json -Compress";
    let mut out = Vec::new();
    let Ok(res) = std::process::Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-Command", ps])
        .output()
    else {
        return out;
    };
    if !res.status.success() {
        return out;
    }
    let Ok(val) = serde_json::from_slice::<serde_json::Value>(&res.stdout) else {
        return out;
    };
    let items: Vec<&serde_json::Value> = match &val {
        serde_json::Value::Array(arr) => arr.iter().collect(),
        serde_json::Value::Object(_) => vec![&val],
        _ => Vec::new(),
    };
    for item in items {
        let id = item
            .get("InstanceId")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        let friendly = item
            .get("FriendlyName")
            .and_then(|v| v.as_str())
            .unwrap_or("");
        let status = item
            .get("Status")
            .and_then(|v| v.as_str())
            .unwrap_or("Unknown");
        let upper = id.to_ascii_uppercase();
        let Some(v_idx) = upper.find("VID_") else {
            continue;
        };
        let Some(p_idx) = upper.find("PID_") else {
            continue;
        };
        let (Ok(vid), Ok(pid)) = (
            u16::from_str_radix(upper.get(v_idx + 4..v_idx + 8).unwrap_or(""), 16),
            u16::from_str_radix(upper.get(p_idx + 4..p_idx + 8).unwrap_or(""), 16),
        ) else {
            continue;
        };
        let Some(vendor_name) = is_known_instrument_usb(vid, friendly) else {
            continue;
        };
        let (access, hint) = if status.eq_ignore_ascii_case("OK") {
            (UsbAccessState::Accessible, None)
        } else {
            (
                UsbAccessState::DriverSwitchNeeded,
                Some(
                    "Install ArgyllCMS WinUSB driver from usb/ArgyllCMS.inf via Device Manager."
                        .into(),
                ),
            )
        };
        out.push(DetectedUsbInstrument {
            vid,
            pid,
            vendor_name: if friendly.is_empty() {
                vendor_name.to_owned()
            } else {
                friendly.to_owned()
            },
            device_path: id.to_owned(),
            access,
            remediation_hint: hint,
        });
    }
    out
}

#[cfg(target_os = "macos")]
fn probe_macos_displays() -> (Vec<DisplayDescriptor>, bool) {
    let mut out = Vec::new();
    let mut xdr_locked = false;
    if let Ok(res) = std::process::Command::new("system_profiler")
        .args(["SPDisplaysDataType", "-json"])
        .output()
        && res.status.success()
        && let Ok(val) = serde_json::from_slice::<serde_json::Value>(&res.stdout)
        && let Some(gpus) = val.get("SPDisplaysDataType").and_then(|v| v.as_array())
    {
        for gpu in gpus {
            if let Some(ndrvs) = gpu.get("spdisplays_ndrvs").and_then(|v| v.as_array()) {
                for drv in ndrvs {
                    let idx = (out.len() + 1) as u8;
                    let name = drv
                        .get("_name")
                        .and_then(|v| v.as_str())
                        .unwrap_or("Display")
                        .to_owned();
                    let preset = drv
                        .get("spdisplays_display_type")
                        .or_else(|| drv.get("spdisplays_preset_name"))
                        .and_then(|v| v.as_str())
                        .map(str::to_owned);
                    if preset
                        .as_deref()
                        .is_some_and(|p| p.to_ascii_lowercase().contains("reference"))
                    {
                        xdr_locked = true;
                    }
                    let connector = drv
                        .get("_spdisplays_displayID")
                        .and_then(|v| v.as_str())
                        .map(|id| format!("CG-{id}"))
                        .unwrap_or_else(|| format!("Display-{idx}"));
                    out.push(DisplayDescriptor {
                        index: idx,
                        connector,
                        model_name: name,
                        active_icc: preset,
                    });
                }
            }
        }
    }
    if out.is_empty() {
        out.push(DisplayDescriptor {
            index: 1,
            connector: "Main".into(),
            model_name: "Primary Display".into(),
            active_icc: None,
        });
    }
    (out, xdr_locked)
}

#[cfg(target_os = "macos")]
fn probe_macos_usb_instruments() -> Vec<DetectedUsbInstrument> {
    let mut out = Vec::new();
    let Ok(res) = std::process::Command::new("ioreg")
        .args(["-p", "IOUSB", "-w0", "-l"])
        .output()
    else {
        return out;
    };
    if !res.status.success() {
        return out;
    }
    let text = String::from_utf8_lossy(&res.stdout);
    let mut cur_name = String::new();
    let mut cur_vid: Option<u16> = None;
    let mut cur_pid: Option<u16> = None;
    let flush = |out: &mut Vec<DetectedUsbInstrument>,
                 name: &mut String,
                 vid: &mut Option<u16>,
                 pid: &mut Option<u16>| {
        if let (Some(v), Some(p)) = (vid.take(), pid.take())
            && let Some(vendor) = is_known_instrument_usb(v, name)
        {
            out.push(DetectedUsbInstrument {
                vid: v,
                pid: p,
                vendor_name: if name.is_empty() {
                    vendor.to_owned()
                } else {
                    name.clone()
                },
                device_path: format!("IOUSB:{v:04x}:{p:04x}"),
                access: UsbAccessState::Accessible,
                remediation_hint: None,
            });
        }
        name.clear();
    };
    for line in text.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("+-o ") {
            flush(&mut out, &mut cur_name, &mut cur_vid, &mut cur_pid);
        } else if let Some(rest) = trimmed.strip_prefix("\"USB Product Name\" = ") {
            cur_name = rest.trim().trim_matches('"').to_owned();
        } else if let Some(rest) = trimmed.strip_prefix("\"idVendor\" = ") {
            cur_vid = rest.trim().parse::<u16>().ok();
        } else if let Some(rest) = trimmed.strip_prefix("\"idProduct\" = ") {
            cur_pid = rest.trim().parse::<u16>().ok();
        }
    }
    flush(&mut out, &mut cur_name, &mut cur_vid, &mut cur_pid);
    out
}

pub fn detect_platform_capabilities() -> PlatformCapabilities {
    #[cfg(target_os = "windows")]
    {
        let mut dir =
            PathBuf::from(std::env::var("WINDIR").unwrap_or_else(|_| "C:\\Windows".into()));
        dir.push("System32\\spool\\drivers\\color");
        let displays = probe_windows_displays();
        let usb_instruments = probe_windows_usb_instruments();
        PlatformCapabilities {
            platform: HostPlatform::Windows,
            display_pipeline: DisplayPipelineStatus::FullVcgtAndIcc,
            supports_vcgt_tray_guard: true,
            unmanaged_print_channel: "Windows ICM-Bypass Print Bridge + Untagged TIFF".into(),
            profile_search_dirs: vec![dir.clone()],
            profile_install_dir: dir,
            displays,
            usb_instruments,
            preflight_checks: vec![PreFlightCheck {
                id: "win-wcs".into(),
                ok: true,
                detail: "Windows WCS / dispwin VCGT active; disable Night Light & Auto Color Management before profiling"
                    .into(),
            }],
            wayland: WaylandCapabilities::default(),
        }
    }

    #[cfg(target_os = "macos")]
    {
        let mut user_dir = PathBuf::from(std::env::var("HOME").unwrap_or_default());
        user_dir.push("Library/ColorSync/Profiles");
        let displays_dir = PathBuf::from("/Library/ColorSync/Profiles/Displays");
        let sys_dir = PathBuf::from("/Library/ColorSync/Profiles");
        let (displays, xdr_locked) = probe_macos_displays();
        let usb_instruments = probe_macos_usb_instruments();
        PlatformCapabilities {
            platform: HostPlatform::MacOs,
            display_pipeline: if xdr_locked {
                DisplayPipelineStatus::MacOsXdrReferenceLocked
            } else {
                DisplayPipelineStatus::FullVcgtAndIcc
            },
            supports_vcgt_tray_guard: false,
            unmanaged_print_channel: "ColorSync Utility (Print as Color Target) + Untagged TIFF"
                .into(),
            profile_search_dirs: vec![user_dir.clone(), displays_dir, sys_dir],
            profile_install_dir: user_dir,
            displays,
            usb_instruments,
            preflight_checks: vec![PreFlightCheck {
                id: "macos-colorsync".into(),
                ok: !xdr_locked,
                detail: if xdr_locked {
                    "macOS XDR Reference Mode detected — switch out of locked Reference Mode to calibrate VCGT".into()
                } else {
                    "ColorSync native VCGT active; disable True Tone & Night Shift before calibration".into()
                },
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
        assert!(is_known_instrument_usb(0x0765, "i1DisplayPro").is_some());
        assert!(is_known_instrument_usb(0x273f, "ColorHug2").is_some());
        assert!(is_known_instrument_usb(0x0403, "FT232R USB UART").is_none());
        assert!(is_known_instrument_usb(0x0403, "Klein K-10A Colorimeter").is_some());
    }
}
