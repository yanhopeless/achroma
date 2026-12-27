//! Unified FFI & in-process native shell controller (`AchromaController`),
//! C-ABI (`achroma_ffi.dll` / `libachroma_ffi.a`), and Android JNI bridge.

pub mod c_api;
pub mod controller;

#[cfg(target_os = "android")]
pub mod android_jni;

pub use achroma_core::ThemeMode;
pub use controller::{AchromaController, ChartKind, UiCommand, UiSnapshot};
