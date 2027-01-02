//! 2D Printer Strip Workbench layout calculator & Light/Dark adaptive strip grid with row labels.

use crate::draw_list::{ChartTheme, DrawList, DrawOp, Rgba8, TextAlign};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct SheetLayoutSpec {
    pub pages: u32,
    pub rows_per_page: u32,
    pub cols_per_row: u32,
    pub total_patches: u32,
}

pub fn compute_sheet_layout(
    instrument_code: &str,
    paper_size: &str,
    requested_patches: u32,
) -> SheetLayoutSpec {
    let (base_rows, base_cols) = match (instrument_code, paper_size) {
        ("i1", "A3") => (32, 30),
        ("i1", _) => (22, 24),
        ("CM", "A3") => (26, 24),
        ("CM", _) => (18, 16),
        ("SP", _) => (16, 14),
        _ => (20, 20),
    };
    let per_page = (base_rows * base_cols).max(1);
    let pages = requested_patches.div_ceil(per_page).max(1);
    let rows_needed = if pages == 1 {
        requested_patches.div_ceil(base_cols).clamp(1, base_rows)
    } else {
        base_rows
    };
    SheetLayoutSpec {
        pages,
        rows_per_page: rows_needed,
        cols_per_row: base_cols,
        total_patches: requested_patches,
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StripCellState {
    Completed { target: Rgba8, measured: Rgba8 },
    Active,
    Failed,
    Pending,
}

pub fn build_strip_workbench_grid(
    width: f32,
    height: f32,
    rows: u32,
    cols: u32,
    completed_rows: u32,
    active_row: u32,
    failed_row: Option<u32>,
) -> DrawList {
    build_strip_workbench_grid_themed(
        width,
        height,
        rows,
        cols,
        completed_rows,
        active_row,
        failed_row,
        ChartTheme::Dark,
    )
}

#[allow(clippy::too_many_arguments)]
pub fn build_strip_workbench_grid_themed(
    width: f32,
    height: f32,
    rows: u32,
    cols: u32,
    completed_rows: u32,
    active_row: u32,
    failed_row: Option<u32>,
    theme: ChartTheme,
) -> DrawList {
    let pal = theme.palette();
    let mut dl = DrawList::new(width, height);
    dl.fill_background(pal);

    let rows = rows.clamp(1, 40);
    let cols = cols.clamp(1, 40);
    let pad_l = 24.0_f32;
    let pad = 10.0_f32;
    let gap = 2.0_f32;
    let cell_w = ((width - pad_l - pad - gap * (cols - 1) as f32) / cols as f32).max(3.0);
    let cell_h = ((height - pad * 2.0 - gap * (rows - 1) as f32) / rows as f32).max(3.0);

    for r in 0..rows {
        let y = pad + r as f32 * (cell_h + gap);
        let is_active = r == active_row;
        let is_failed = failed_row == Some(r);

        // Bijective base-26 row label (A..Z, AA..AN)
        let letter = if r < 26 {
            ((b'A' + r as u8) as char).to_string()
        } else {
            format!("A{}", (b'A' + ((r - 26) % 26) as u8) as char)
        };
        let near_active = r.abs_diff(active_row) == 1;
        let show_label = if cell_h >= 11.5 {
            true
        } else {
            is_active || is_failed || (r % 2 == 0 && !near_active)
        };
        if show_label {
            dl.push(DrawOp::DrawText {
                x: pad_l - 6.0,
                y: y + cell_h * 0.5 + 3.0,
                text: letter,
                size: 8.5,
                color: if is_failed {
                    Rgba8::RED_CH
                } else if is_active {
                    pal.primary_stroke
                } else {
                    pal.text_muted
                },
                align: TextAlign::Right,
            });
        }

        for c in 0..cols {
            let x = pad_l + c as f32 * (cell_w + gap);
            let fill = if is_failed {
                Rgba8::new(0xB8, 0x3B, 0x3B, 0xFF)
            } else if r < completed_rows {
                let cr = ((c * 220) / cols.max(1) + 25) as u8;
                let cg = ((r * 210) / rows.max(1) + 25) as u8;
                let cb = ((((rows - 1 - r) + c) * 180) / (rows + cols) + 35) as u8;
                Rgba8::new(cr, cg, cb, 0xFF)
            } else if is_active {
                pal.cell_active
            } else {
                pal.cell_pending
            };

            dl.push(DrawOp::FillRect {
                x,
                y,
                w: cell_w,
                h: cell_h,
                color: fill,
            });
        }

        if is_active || is_failed {
            let border_color = if is_failed {
                Rgba8::RED_CH
            } else {
                pal.primary_stroke
            };
            let row_w = cols as f32 * cell_w + (cols - 1) as f32 * gap;
            dl.push(DrawOp::StrokePolyline {
                points: vec![
                    (pad_l - 2.0, y - 1.5),
                    (pad_l + row_w + 2.0, y - 1.5),
                    (pad_l + row_w + 2.0, y + cell_h + 1.5),
                    (pad_l - 2.0, y + cell_h + 1.5),
                ],
                closed: true,
                width: 1.5,
                color: border_color,
            });
        }
    }

    dl
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_sheet_pages_for_i1pro_a4() {
        let layout = compute_sheet_layout("i1", "A4", 960);
        assert_eq!(layout.pages, 2);
        assert_eq!(layout.rows_per_page, 22);
        assert_eq!(layout.cols_per_row, 24);
    }

    #[test]
    fn builds_strip_workbench_draw_list() {
        let dl =
            build_strip_workbench_grid_themed(420.0, 220.0, 10, 12, 4, 4, None, ChartTheme::Light);
        assert!(dl.ops.len() >= 120);
    }
}
