//! Platform-matched embedded SVG icon families (Fluent 2 / Apple SF geometry / Adwaita Symbolic / Material 3)
//! rendered via `ImageSrc::svg_markup` with zero external font fallback risk.

use crate::tokens::PlatformKind;
use nsh_core::element::ImageSrc;
use nsh_core::prelude::*;

const ACHROMA_MARK_SVG: &str = include_str!("../../../assets/icons/achroma.svg");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IconId {
    Display,
    Printer,
    Scanner,
    Spot,
    Profiles,
    Instruments,
    Settings,
    Inspector,
    Menu,
    Collapse,
    NeutralGray,
    Locale,
    Wifi,
    Folder,
    Save,
    Hud,
    Terminal,
}

/// Renders the Achroma calibrated optical emblem at `size` points.
pub fn brand_logo(size: f32) -> impl IntoElement {
    svg(ImageSrc::svg_markup(ACHROMA_MARK_SVG))
        .w(px(size))
        .h(px(size))
}

/// Renders an icon styled with the active platform's stroke weight and cap/join language.
pub fn platform_icon(
    id: IconId,
    platform: PlatformKind,
    color_hex: &str,
    size: f32,
) -> impl IntoElement {
    let (stroke_w, cap, join) = match platform {
        PlatformKind::MacOsHig => ("1.35", "round", "round"),
        PlatformKind::WindowsFluent2 => ("1.5", "round", "miter"),
        PlatformKind::LinuxLibadwaita => ("1.75", "square", "miter"),
        PlatformKind::AndroidPhoneM3 | PlatformKind::AndroidTabletM3 => ("1.85", "round", "round"),
    };

    let body = match id {
        IconId::Display => {
            r#"<rect x="2.5" y="3.5" width="15" height="10.5" rx="1.5"/><path d="M7 16.5h6M10 14v2.5"/>"#
        }
        IconId::Printer => {
            r#"<path d="M5.5 7V3h9v4"/><rect x="2.5" y="7" width="15" height="6.5" rx="1.5"/><rect x="5.5" y="11.5" width="9" height="5.5"/>"#
        }
        IconId::Scanner => {
            r#"<rect x="3" y="3" width="14" height="14" rx="1.5"/><path d="M5.5 10h9M6.5 6.5h2M11.5 6.5h2M6.5 13.5h2M11.5 13.5h2"/>"#
        }
        IconId::Spot => {
            r#"<circle cx="10" cy="10" r="6"/><circle cx="10" cy="10" r="2"/><path d="M10 2v2.5M10 15.5V18M2 10h2.5M15.5 10H18"/>"#
        }
        IconId::Profiles => {
            r#"<polygon points="10,3 17,15.5 3,15.5"/><circle cx="10" cy="11.5" r="1.5"/>"#
        }
        IconId::Instruments => {
            r#"<path d="M7 3v4M13 3v4M5 7h10v3.5a5 5 0 0 1-10 0V7zM10 15.5V18"/>"#
        }
        IconId::Settings => {
            r#"<circle cx="10" cy="10" r="2.7"/><path d="M10 2.5v2M10 15.5v2M2.5 10h2M15.5 10h2M4.7 4.7l1.4 1.4M13.9 13.9l1.4 1.4M15.3 4.7l-1.4 1.4M6.1 13.9l-1.4 1.4"/>"#
        }
        IconId::Inspector => {
            r#"<rect x="2.5" y="3.5" width="15" height="13" rx="1.5"/><path d="M12.5 3.5v13"/>"#
        }
        IconId::Menu => r#"<path d="M3 5.5h14M3 10h14M3 14.5h14"/>"#,
        IconId::Collapse => {
            r#"<rect x="2.5" y="3.5" width="15" height="13" rx="1.5"/><path d="M7.5 3.5v13"/>"#
        }
        IconId::NeutralGray => r#"<circle cx="10" cy="10" r="6.5"/><path d="M10 3.5v13"/>"#,
        IconId::Locale => {
            r#"<circle cx="10" cy="10" r="6.5"/><path d="M3.5 10h13M10 3.5c2 2 2 11 0 13M10 3.5c-2 2-2 11 0 13"/>"#
        }
        IconId::Wifi => {
            r#"<path d="M3.5 8a9 9 0 0 1 13 0M6.2 11a5.5 5.5 0 0 1 7.6 0M9 14.2a1.4 1.4 0 0 1 2 0"/>"#
        }
        IconId::Folder => r#"<path d="M2.5 5.5h5l1.6 1.8h8.4v8.2h-15z"/>"#,
        IconId::Save => {
            r#"<path d="M4 3.5h9.5l2.5 2.5v10.5H4z"/><path d="M6.5 3.5v4.5h6V3.5M6.5 16.5v-5h7v5"/>"#
        }
        IconId::Hud => {
            r#"<rect x="2.5" y="4.5" width="15" height="11" rx="1.5"/><path d="M6 10h8M10 7.5v5"/>"#
        }
        IconId::Terminal => {
            r#"<rect x="2.5" y="3.5" width="15" height="13" rx="1.5"/><path d="M6 8l2.5 2L6 12M10.5 12H14"/>"#
        }
    };

    let markup = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 20 20\" width=\"20\" height=\"20\" fill=\"none\" stroke=\"{color_hex}\" stroke-width=\"{stroke_w}\" stroke-linecap=\"{cap}\" stroke-linejoin=\"{join}\">{body}</svg>"
    );
    svg(ImageSrc::svg_markup(&markup)).w(px(size)).h(px(size))
}
