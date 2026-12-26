//! Framework-independent pure-Rust scientific chart DrawList & 16-bit scanner viewport engine.

pub mod cie_plot;
pub mod draw_list;
pub mod scanner_viewport;
pub mod spd_plot;
pub mod trc_plot;

pub use cie_plot::{CieViewMode, build_cie_plot};
pub use draw_list::{DrawList, DrawOp, Rgba8};
pub use scanner_viewport::{
    CornerQuad, ViewportTile, project_unit_to_quad, render_16bit_viewport_rgba,
};
pub use spd_plot::{SpdSample, build_spd_plot};
pub use trc_plot::{TrcCurves, build_trc_plot};
