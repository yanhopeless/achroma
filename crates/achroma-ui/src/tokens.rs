//! Four-platform native Design Tokens + automatic achromatic Neutral Gray measurement override.

use achroma_core::ShellOverride;
use nsh_core::platform::{Os, SizeClass};
use nsh_core::prelude::{Rgba, rgb, rgba};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlatformKind {
    WindowsFluent2,
    MacOsHig,
    LinuxLibadwaita,
    AndroidPhoneM3,
    AndroidTabletM3,
}

impl PlatformKind {
    pub fn resolve(override_mode: ShellOverride, host_os: Os, h_size: SizeClass) -> Self {
        match override_mode {
            ShellOverride::WindowsFluent2 => Self::WindowsFluent2,
            ShellOverride::MacOsHig => Self::MacOsHig,
            ShellOverride::LinuxLibadwaita => Self::LinuxLibadwaita,
            ShellOverride::AndroidPhone => Self::AndroidPhoneM3,
            ShellOverride::AndroidTablet => Self::AndroidTabletM3,
            ShellOverride::Auto => match host_os {
                Os::Windows => Self::WindowsFluent2,
                Os::MacOs => Self::MacOsHig,
                Os::Android | Os::Ios => match h_size {
                    SizeClass::Compact => Self::AndroidPhoneM3,
                    SizeClass::Regular => Self::AndroidTabletM3,
                },
                Os::Linux | Os::Web => Self::LinuxLibadwaita,
            },
        }
    }

    pub fn is_android(self) -> bool {
        matches!(self, Self::AndroidPhoneM3 | Self::AndroidTabletM3)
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
    pub neutral_gray_active: bool,
    pub dark_mode: bool,
    pub window_bg: Rgba,
    pub sidebar_bg: Rgba,
    pub card_bg: Rgba,
    pub control_bg: Rgba,
    pub border: Rgba,
    pub text_primary: Rgba,
    pub text_secondary: Rgba,
    pub text_primary_hex: &'static str,
    pub text_secondary_hex: &'static str,
    pub accent: Rgba,
    pub accent_soft: Rgba,
    pub accent_fg: Rgba,
    pub accent_fg_hex: &'static str,
    pub warn_bg: Rgba,
    pub warn_fg: Rgba,
    pub title_bar_height: f32,
    pub sidebar_width: f32,
    pub card_radius: f32,
    pub control_radius: f32,
    pub primary_button_radius: f32,
    pub row_min_height: f32,
    pub dialog_order: DialogButtonOrder,
    pub use_macos_vibrancy: bool,
    pub use_windows_backdrop: bool,
}

impl PlatformTokens {
    pub fn resolve(platform: PlatformKind, dark_mode: bool, neutral_gray: bool) -> Self {
        let (
            title_bar_height,
            sidebar_width,
            card_radius,
            control_radius,
            primary_button_radius,
            row_min_height,
            dialog_order,
        ) = match platform {
            PlatformKind::WindowsFluent2 => (
                38.0,
                236.0,
                8.0,
                4.0,
                4.0,
                40.0,
                DialogButtonOrder::ConfirmLeft,
            ),
            PlatformKind::MacOsHig => (
                50.0,
                224.0,
                10.0,
                6.0,
                6.0,
                32.0,
                DialogButtonOrder::CancelLeft,
            ),
            PlatformKind::LinuxLibadwaita => (
                46.0,
                252.0,
                12.0,
                8.0,
                999.0,
                48.0,
                DialogButtonOrder::CancelLeft,
            ),
            PlatformKind::AndroidPhoneM3 => (
                58.0,
                80.0,
                16.0,
                12.0,
                20.0,
                50.0,
                DialogButtonOrder::CancelLeft,
            ),
            PlatformKind::AndroidTabletM3 => (
                58.0,
                84.0,
                16.0,
                12.0,
                20.0,
                48.0,
                DialogButtonOrder::CancelLeft,
            ),
        };

        if neutral_gray {
            // Strict zero-chroma achromatic surfaces to avoid color-cast contamination.
            return Self {
                platform,
                neutral_gray_active: true,
                dark_mode: true,
                window_bg: rgb(0x1C1C1C),
                sidebar_bg: rgb(0x222222),
                card_bg: rgb(0x262626),
                control_bg: rgb(0x2E2E2E),
                border: rgb(0x383838),
                text_primary: rgb(0xDCDCDC),
                text_secondary: rgb(0x9E9E9E),
                text_primary_hex: "#DCDCDC",
                text_secondary_hex: "#9E9E9E",
                accent: rgb(0x4C4C4C),
                accent_soft: rgb(0x333333),
                accent_fg: rgb(0xF2F2F2),
                accent_fg_hex: "#F2F2F2",
                warn_bg: rgb(0x2D2A24),
                warn_fg: rgb(0xDCDCDC),
                title_bar_height,
                sidebar_width,
                card_radius,
                control_radius,
                primary_button_radius,
                row_min_height,
                dialog_order,
                use_macos_vibrancy: false,
                use_windows_backdrop: false,
            };
        }

        if dark_mode {
            let (
                window_bg,
                sidebar_bg,
                card_bg,
                control_bg,
                border,
                accent,
                accent_soft,
                accent_fg,
                accent_fg_hex,
            ) = match platform {
                PlatformKind::WindowsFluent2 => (
                    rgb(0x202020),
                    rgba(0x1E1E1ED8),
                    rgb(0x2B2B2B),
                    rgb(0x323232),
                    rgb(0x3D3D3D),
                    rgb(0x60CDFF),
                    rgba(0x60CDFF26),
                    rgb(0x101010),
                    "#101010",
                ),
                PlatformKind::MacOsHig => (
                    rgb(0x1E1E1E),
                    rgba(0x262626B8),
                    rgb(0x282828),
                    rgb(0x323232),
                    rgb(0x3B3B3B),
                    rgb(0x0A84FF),
                    rgba(0x0A84FF2C),
                    rgb(0xFFFFFF),
                    "#FFFFFF",
                ),
                PlatformKind::LinuxLibadwaita => (
                    rgb(0x242424),
                    rgb(0x303030),
                    rgb(0x303030),
                    rgb(0x3A3A3A),
                    rgb(0x424242),
                    rgb(0x3584E4),
                    rgba(0x3584E42E),
                    rgb(0xFFFFFF),
                    "#FFFFFF",
                ),
                PlatformKind::AndroidPhoneM3 | PlatformKind::AndroidTabletM3 => (
                    rgb(0x141416),
                    rgb(0x1D1E22),
                    rgb(0x222429),
                    rgb(0x2B2E35),
                    rgb(0x3D414A),
                    rgb(0xA8C7FA),
                    rgb(0x2A3B54),
                    rgb(0x062E6F),
                    "#062E6F",
                ),
            };

            Self {
                platform,
                neutral_gray_active: false,
                dark_mode: true,
                window_bg,
                sidebar_bg,
                card_bg,
                control_bg,
                border,
                text_primary: rgb(0xF0F0F0),
                text_secondary: rgb(0xA8A8A8),
                text_primary_hex: "#F0F0F0",
                text_secondary_hex: "#A8A8A8",
                accent,
                accent_soft,
                accent_fg,
                accent_fg_hex,
                warn_bg: rgb(0x3A301D),
                warn_fg: rgb(0xF3D08A),
                title_bar_height,
                sidebar_width,
                card_radius,
                control_radius,
                primary_button_radius,
                row_min_height,
                dialog_order,
                use_macos_vibrancy: platform == PlatformKind::MacOsHig,
                use_windows_backdrop: platform == PlatformKind::WindowsFluent2,
            }
        } else {
            let (
                window_bg,
                sidebar_bg,
                card_bg,
                control_bg,
                border,
                accent,
                accent_soft,
                accent_fg,
                accent_fg_hex,
            ) = match platform {
                PlatformKind::WindowsFluent2 => (
                    rgb(0xF3F3F3),
                    rgba(0xEFEFEFD8),
                    rgb(0xFFFFFF),
                    rgb(0xFBFBFB),
                    rgb(0xE0E0E0),
                    rgb(0x0067C0),
                    rgba(0x0067C01C),
                    rgb(0xFFFFFF),
                    "#FFFFFF",
                ),
                PlatformKind::MacOsHig => (
                    rgb(0xF6F6F6),
                    rgba(0xEAEAEAB8),
                    rgb(0xFFFFFF),
                    rgb(0xF2F2F2),
                    rgb(0xDEDEDE),
                    rgb(0x007AFF),
                    rgba(0x007AFF1E),
                    rgb(0xFFFFFF),
                    "#FFFFFF",
                ),
                PlatformKind::LinuxLibadwaita => (
                    rgb(0xFAFAFA),
                    rgb(0xEBEBEB),
                    rgb(0xFFFFFF),
                    rgb(0xF2F2F2),
                    rgb(0xDCDCDC),
                    rgb(0x1C71D8),
                    rgba(0x1C71D81E),
                    rgb(0xFFFFFF),
                    "#FFFFFF",
                ),
                PlatformKind::AndroidPhoneM3 | PlatformKind::AndroidTabletM3 => (
                    rgb(0xF8F9FC),
                    rgb(0xEEF1F7),
                    rgb(0xFFFFFF),
                    rgb(0xE8ECF4),
                    rgb(0xD3D9E4),
                    rgb(0x0B57D0),
                    rgb(0xD3E3FD),
                    rgb(0xFFFFFF),
                    "#FFFFFF",
                ),
            };

            Self {
                platform,
                neutral_gray_active: false,
                dark_mode: false,
                window_bg,
                sidebar_bg,
                card_bg,
                control_bg,
                border,
                text_primary: rgb(0x1A1A1A),
                text_secondary: rgb(0x5C5C5C),
                text_primary_hex: "#1A1A1A",
                text_secondary_hex: "#5C5C5C",
                accent,
                accent_soft,
                accent_fg,
                accent_fg_hex,
                warn_bg: rgb(0xFFF4CE),
                warn_fg: rgb(0x4D3800),
                title_bar_height,
                sidebar_width,
                card_radius,
                control_radius,
                primary_button_radius,
                row_min_height,
                dialog_order,
                use_macos_vibrancy: platform == PlatformKind::MacOsHig,
                use_windows_backdrop: platform == PlatformKind::WindowsFluent2,
            }
        }
    }
}
