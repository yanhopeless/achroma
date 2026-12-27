//! Framework-independent pure-Rust scientific chart DrawLists, QR SVG/DrawList encoder,
//! trend plots, display uniformity maps, and 16-bit scanner viewport/loupe renderer.

pub mod cie_plot;
pub mod delta_e_map;
pub mod draw_list;
pub mod qr_svg;
pub mod scanner_viewport;
pub mod spd_plot;
pub mod strip_grid;
pub mod trc_plot;
pub mod trend_plot;
pub mod uniformity_plot;

pub use cie_plot::{
    CieViewMode, build_cie_comparison_plot, build_cie_comparison_plot_themed, build_cie_plot,
};
pub use delta_e_map::{build_delta_e_heatmap, build_delta_e_heatmap_themed};
pub use draw_list::{ChartPalette, ChartTheme, DrawList, DrawOp, Rgba8, TextAlign};
pub use qr_svg::{build_qr_draw_list, render_qr_svg};
pub use scanner_viewport::{
    CornerQuad, CropRect, ViewportTile, build_scanner_overlay, project_unit_to_quad,
    render_16bit_viewport_rgba, render_loupe_rgba,
};
pub use spd_plot::{SpdSample, build_spd_plot, build_spd_plot_themed};
pub use strip_grid::{
    SheetLayoutSpec, StripCellState, build_strip_workbench_grid, build_strip_workbench_grid_themed,
    compute_sheet_layout,
};
pub use trc_plot::{TrcCurves, build_trc_plot, build_trc_plot_themed};
pub use trend_plot::{TrendPoint, build_history_trend_plot, build_history_trend_plot_themed};
pub use uniformity_plot::build_uniformity_plot;
