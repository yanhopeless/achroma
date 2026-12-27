//! Unidirectional application state machine (Crux-style) and unified Fluent i18n.

pub mod i18n;
pub mod state;

pub use i18n::{Locale, Localizer};
pub use state::{
    Action, AppState, AutoCalStage, DisplayPreset, ProfileInspectorState, Route,
    ScannerCanvasState, SettingsTab, ShellOverride, ThemeMode, WaylandPatchUiState,
    WirelessPatchUiState, parse_quality, parse_tone_curve, quality_to_str, tone_curve_to_str,
};
