//! Unidirectional application state machine (Crux-style) and unified Fluent i18n.

pub mod i18n;
pub mod state;

pub use i18n::{Locale, Localizer};
pub use state::{
    Action, AppState, DisplayPreset, ProfileInspectorState, Route, ScannerCanvasState, SettingsTab,
    ShellOverride, WaylandPatchUiState, WirelessPatchUiState,
};
