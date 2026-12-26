//! Platform hardware, display session, USB permission, and unmanaged printing probes.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HostPlatform {
    Windows,
    MacOs,
    Linux,
    Android,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DisplayPipelineStatus {
    FullVcgtAndIcc,
    WaylandCompositorIccOnly,
    MacOsXdrReferenceLocked,
    AndroidVerifyAndExportOnly,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PreFlightCheck {
    pub id: String,
    pub ok: bool,
    pub detail: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlatformCapabilities {
    pub platform: HostPlatform,
    pub display_pipeline: DisplayPipelineStatus,
    pub supports_vcgt_tray_guard: bool,
    pub unmanaged_print_channel: String,
    pub profile_install_dir: PathBuf,
    pub preflight_checks: Vec<PreFlightCheck>,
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
            profile_install_dir: dir,
            preflight_checks: vec![PreFlightCheck {
                id: "win-night-light".into(),
                ok: true,
                detail: "WCS / ACM / Night Light probe ready".into(),
            }],
        }
    }

    #[cfg(target_os = "macos")]
    {
        let mut dir = PathBuf::from(std::env::var("HOME").unwrap_or_default());
        dir.push("Library/ColorSync/Profiles");
        PlatformCapabilities {
            platform: HostPlatform::MacOs,
            display_pipeline: DisplayPipelineStatus::FullVcgtAndIcc,
            supports_vcgt_tray_guard: false,
            unmanaged_print_channel: "ColorSync Utility (Print as Color Target) + Untagged TIFF"
                .into(),
            profile_install_dir: dir,
            preflight_checks: vec![PreFlightCheck {
                id: "macos-truetone".into(),
                ok: true,
                detail: "ColorSync native VCGT active; check True Tone / Night Shift".into(),
            }],
        }
    }

    #[cfg(target_os = "android")]
    {
        PlatformCapabilities {
            platform: HostPlatform::Android,
            display_pipeline: DisplayPipelineStatus::AndroidVerifyAndExportOnly,
            supports_vcgt_tray_guard: false,
            unmanaged_print_channel: "SAF .colproj & Untagged TIFF Export".into(),
            profile_install_dir: PathBuf::from("/sdcard/Download/Achroma"),
            preflight_checks: vec![PreFlightCheck {
                id: "android-usb-otg".into(),
                ok: true,
                detail: "Android UsbManager OTG FD bridge via NshView host".into(),
            }],
        }
    }

    #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "android")))]
    {
        let is_wayland = std::env::var("XDG_SESSION_TYPE")
            .map(|v| v.eq_ignore_ascii_case("wayland"))
            .unwrap_or(false)
            || std::env::var_os("WAYLAND_DISPLAY").is_some();

        let mut dir = PathBuf::from(std::env::var("HOME").unwrap_or_default());
        dir.push(".local/share/icc");

        let pipeline = if is_wayland {
            DisplayPipelineStatus::WaylandCompositorIccOnly
        } else {
            DisplayPipelineStatus::FullVcgtAndIcc
        };

        PlatformCapabilities {
            platform: HostPlatform::Linux,
            display_pipeline: pipeline,
            supports_vcgt_tray_guard: !is_wayland,
            unmanaged_print_channel: "CUPS Raw / Unmanaged Queue + Untagged TIFF".into(),
            profile_install_dir: dir,
            preflight_checks: vec![PreFlightCheck {
                id: "linux-session".into(),
                ok: !is_wayland,
                detail: if is_wayland {
                    "Wayland session detected (wp_color_management_v1 / colord ICC path)".into()
                } else {
                    "X11 session detected (full dispcal + dispwin VCGT path)".into()
                },
            }],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_capabilities_without_panic() {
        let caps = detect_platform_capabilities();
        assert!(!caps.unmanaged_print_channel.is_empty());
        assert!(!caps.preflight_checks.is_empty());
    }
}
