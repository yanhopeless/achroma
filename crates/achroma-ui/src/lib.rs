//! Pure-Rust `longbridge/nsh` UI layer:
//! - 4 genuinely platform-native Shells (`shells/windows`, `macos`, `linux`, `android`)
//! - Platform-matched SVG icon families (`icons`) & adaptive controls (`widgets`)
//! - Shared responsive business views (`views`) & NSH Canvas / QR bridges (`charts`)

pub mod charts;
pub mod hud;
pub mod icons;
pub mod shells;
pub mod tokens;
pub mod views;
pub mod widgets;

pub use hud::render_achroma_root;
pub use tokens::{DialogButtonOrder, PlatformKind, PlatformTokens};
