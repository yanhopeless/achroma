//! Four-platform native Design Tokens + achromatic Neutral Gray measurement override.

use nsh_core::platform::Os;
use nsh_core::prelude::{Rgba, rgb};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlatformKind {
    WindowsFluent2,
    MacOsHig,
    LinuxLibadwaita,
    AndroidMaterial3,
}

impl PlatformKind {
    pub fn from_nsh_os(os: Os) -> Self {
        match os {
            Os::Windows => Self::WindowsFluent2,
            Os::MacOs => Self::MacOsHig,
            Os::Android | Os::Ios => Self::AndroidMaterial3,
            Os::Linux | Os::Web => Self::LinuxLibadwaita,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DialogButtonOrder {
    /// Windows Fluent 2 standard: `[Confirm] [Cancel]`
    ConfirmLeft,
    /// macOS / GNOME / Android Material 3 standard: `[Cancel] [Confirm]`
    CancelLeft,
}

#[derive(Debug, Clone, Copy)]
pub struct PlatformTokens {
    pub platform: PlatformKind,
    pub window_bg: Rgba,
    pub sidebar_bg: Rgba,
    pub card_bg: Rgba,
    pub border: Rgba,
    pub text_primary: Rgba,
    pub text_secondary: Rgba,
    pub accent: Rgba,
    pub accent_fg: Rgba,
    pub warn_bg: Rgba,
    pub warn_fg: Rgba,
    pub title_bar_height: f32,
    pub sidebar_width: f32,
    pub card_radius: f32,
    pub control_radius: f32,
    pub dialog_order: DialogButtonOrder,
    pub standalone_settings_window: bool,
}

impl PlatformTokens {
    pub fn resolve(platform: PlatformKind, dark_mode: bool, neutral_gray: bool) -> Self {
        let (
            title_bar_height,
            sidebar_width,
            card_radius,
            control_radius,
            dialog_order,
            standalone_settings_window,
        ) = match platform {
            PlatformKind::WindowsFluent2 => {
                (36.0, 232.0, 8.0, 4.0, DialogButtonOrder::ConfirmLeft, false)
            }
            PlatformKind::MacOsHig => (48.0, 220.0, 10.0, 6.0, DialogButtonOrder::CancelLeft, true),
            PlatformKind::LinuxLibadwaita => {
                (46.0, 248.0, 12.0, 8.0, DialogButtonOrder::CancelLeft, false)
            }
            PlatformKind::AndroidMaterial3 => {
                (56.0, 84.0, 16.0, 20.0, DialogButtonOrder::CancelLeft, false)
            }
        };

        if neutral_gray {
            // Strict achromatic surfaces (zero chroma) to prevent ambient contamination during calibration.
            return Self {
                platform,
                window_bg: rgb(0x1C1C1C),
                sidebar_bg: rgb(0x222222),
                card_bg: rgb(0x262626),
                border: rgb(0x383838),
                text_primary: rgb(0xDCDCDC),
                text_secondary: rgb(0x9E9E9E),
                accent: rgb(0x4A4A4A),
                accent_fg: rgb(0xF0F0F0),
                warn_bg: rgb(0x2E2B24),
                warn_fg: rgb(0xDCDCDC),
                title_bar_height,
                sidebar_width,
                card_radius,
                control_radius,
                dialog_order,
                standalone_settings_window,
            };
        }

        if dark_mode {
            let accent = match platform {
                PlatformKind::WindowsFluent2 => rgb(0x60CDFF),
                PlatformKind::MacOsHig => rgb(0x0A84FF),
                PlatformKind::LinuxLibadwaita => rgb(0x3584E4),
                PlatformKind::AndroidMaterial3 => rgb(0xA8C7FA),
            };
            let accent_fg = match platform {
                PlatformKind::WindowsFluent2 | PlatformKind::AndroidMaterial3 => rgb(0x101010),
                PlatformKind::MacOsHig | PlatformKind::LinuxLibadwaita => rgb(0xFFFFFF),
            };
            Self {
                platform,
                window_bg: rgb(0x1E1E1E),
                sidebar_bg: rgb(0x242424),
                card_bg: rgb(0x2B2B2B),
                border: rgb(0x3D3D3D),
                text_primary: rgb(0xEFEFEF),
                text_secondary: rgb(0xA6A6A6),
                accent,
                accent_fg,
                warn_bg: rgb(0x3B301E),
                warn_fg: rgb(0xF5D28B),
                title_bar_height,
                sidebar_width,
                card_radius,
                control_radius,
                dialog_order,
                standalone_settings_window,
            }
        } else {
            let accent = match platform {
                PlatformKind::WindowsFluent2 => rgb(0x0067C0),
                PlatformKind::MacOsHig => rgb(0x007AFF),
                PlatformKind::LinuxLibadwaita => rgb(0x1C71D8),
                PlatformKind::AndroidMaterial3 => rgb(0x0B57D0),
            };
            Self {
                platform,
                window_bg: rgb(0xF6F6F6),
                sidebar_bg: rgb(0xECECEC),
                card_bg: rgb(0xFFFFFF),
                border: rgb(0xDCDCDC),
                text_primary: rgb(0x1B1B1B),
                text_secondary: rgb(0x5E5E5E),
                accent,
                accent_fg: rgb(0xFFFFFF),
                warn_bg: rgb(0xFFF4CE),
                warn_fg: rgb(0x4D3800),
                title_bar_height,
                sidebar_width,
                card_radius,
                control_radius,
                dialog_order,
                standalone_settings_window,
            }
        }
    }
}
