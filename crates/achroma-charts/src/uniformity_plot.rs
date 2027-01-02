//! 3x3 (9-point) & 5x5 (25-point) Display Uniformity Heatmap DrawList.

use crate::draw_list::{ChartTheme, DrawList, DrawOp, Rgba8, TextAlign};
use achroma_color::UniformityGrid;

pub fn build_uniformity_plot(
    width: f32,
    height: f32,
    grid: &UniformityGrid,
    theme: ChartTheme,
) -> DrawList {
    let pal = theme.palette();
    let mut dl = DrawList::new(width, height);
    dl.fill_background(pal);

    let side = grid.side.max(3) as usize;
    let pad = 12.0_f32;
    let gap = 6.0_f32;
    let cw = ((width - pad * 2.0 - gap * (side - 1) as f32) / side as f32).max(20.0);
    let ch = ((height - pad * 2.0 - gap * (side - 1) as f32) / side as f32).max(20.0);

    for cell in &grid.cells {
        let r = cell.row as usize;
        let c = cell.col as usize;
        let x = pad + c as f32 * (cw + gap);
        let y = pad + r as f32 * (ch + gap);
        let is_selected = cell.row == grid.selected_row && cell.col == grid.selected_col;

        let fill = if !cell.measured {
            pal.cell_pending
        } else {
            let abs_lum = cell.luminance_delta_pct.abs();
            let de = cell.delta_e_to_center;
            if abs_lum <= 5.0 && de <= 1.5 {
                if theme == ChartTheme::Light {
                    Rgba8::new(0xD6, 0xF0, 0xDC, 0xFF)
                } else {
                    Rgba8::new(0x23, 0x3D, 0x2B, 0xFF)
                }
            } else if abs_lum <= 10.0 && de <= 3.0 {
                if theme == ChartTheme::Light {
                    Rgba8::new(0xFA, 0xEB, 0xC8, 0xFF)
                } else {
                    Rgba8::new(0x46, 0x38, 0x1E, 0xFF)
                }
            } else if theme == ChartTheme::Light {
                Rgba8::new(0xF8, 0xD2, 0xD2, 0xFF)
            } else {
                Rgba8::new(0x4A, 0x24, 0x24, 0xFF)
            }
        };

        dl.push(DrawOp::FillRect {
            x,
            y,
            w: cw,
            h: ch,
            color: fill,
        });

        let stroke = if is_selected {
            Rgba8::BLUE_CH
        } else {
            pal.panel_border
        };
        dl.push(DrawOp::StrokePolyline {
            points: vec![(x, y), (x + cw, y), (x + cw, y + ch), (x, y + ch)],
            closed: true,
            width: if is_selected { 2.0 } else { 1.0 },
            color: stroke,
        });

        if cell.measured {
            dl.push(DrawOp::DrawText {
                x: x + cw * 0.5,
                y: y + ch * 0.42,
                text: format!("{:+.1}%", cell.luminance_delta_pct),
                size: if side == 3 { 12.0 } else { 9.5 },
                color: pal.text,
                align: TextAlign::Center,
            });
            dl.push(DrawOp::DrawText {
                x: x + cw * 0.5,
                y: y + ch * 0.72,
                text: format!(
                    "{:.0} cd · ΔE {:.1}",
                    cell.luminance_nits, cell.delta_e_to_center
                ),
                size: if side == 3 { 9.5 } else { 8.0 },
                color: pal.text_muted,
                align: TextAlign::Center,
            });
        } else {
            dl.push(DrawOp::DrawText {
                x: x + cw * 0.5,
                y: y + ch * 0.55,
                text: format!("{},{}", r + 1, c + 1),
                size: 10.0,
                color: pal.text_muted,
                align: TextAlign::Center,
            });
        }
    }

    dl
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_9pt_and_25pt_uniformity_grids() {
        let mut grid3 = UniformityGrid::new(3);
        let unmeasured = build_uniformity_plot(320.0, 260.0, &grid3, ChartTheme::Dark);
        assert!(unmeasured.ops.len() >= 27);

        grid3.populate_reference_sample(120.0, 6500.0);
        let measured = build_uniformity_plot(320.0, 260.0, &grid3, ChartTheme::Light);
        assert!(measured.ops.len() > unmeasured.ops.len());

        let grid5 = UniformityGrid::new(5);
        let dl5 = build_uniformity_plot(420.0, 320.0, &grid5, ChartTheme::Dark);
        assert!(dl5.ops.len() >= 75);
    }
}
