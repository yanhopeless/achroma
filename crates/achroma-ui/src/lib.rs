//! Pure-Rust `longbridge/nsh` UI layer:
//! - 4 platform-native Shells & Design Tokens (`tokens`, `shells`, `hud`)
//! - 1 shared responsive business view layer (`views`)
//! - Dual-path NSH Canvas bridge (`charts`)

pub mod charts;
pub mod hud;
pub mod shells;
pub mod tokens;
pub mod views;

pub use hud::render_achroma_root;
pub use tokens::{DialogButtonOrder, PlatformKind, PlatformTokens};
