//! Framework-independent pure-Rust scientific chart DrawLists & 16-bit scanner viewport engine.

pub mod cie_plot;
pub mod delta_e_map;
pub mod draw_list;
pub mod scanner_viewport;
pub mod spd_plot;
pub mod strip_grid;
pub mod trc_plot;

pub use cie_plot::{CieViewMode, build_cie_plot};
pub use delta_e_map::build_delta_e_heatmap;
pub use draw_list::{DrawList, DrawOp, Rgba8};
pub use scanner_viewport::{
    CornerQuad, CropRect, ViewportTile, build_scanner_overlay, project_unit_to_quad,
    render_16bit_viewport_rgba, render_loupe_rgba,
};
pub use spd_plot::{SpdSample, build_spd_plot};
pub use strip_grid::{
    SheetLayoutSpec, StripCellState, build_strip_workbench_grid, compute_sheet_layout,
};
pub use trc_plot::{TrcCurves, build_trc_plot};
