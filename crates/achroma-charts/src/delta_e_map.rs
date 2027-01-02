//! ΔE2000 heatmap grid DrawList with Light/Dark theme and inline ΔE labels.

use crate::draw_list::{ChartTheme, DrawList, DrawOp, Rgba8, TextAlign};
use achroma_color::PatchVerification;

pub fn build_delta_e_heatmap(
    width: f32,
    height: f32,
    patches: &[PatchVerification],
    cols: usize,
) -> DrawList {
    build_delta_e_heatmap_themed(width, height, patches, cols, ChartTheme::Dark)
}

pub fn build_delta_e_heatmap_themed(
    width: f32,
    height: f32,
    patches: &[PatchVerification],
    cols: usize,
    theme: ChartTheme,
) -> DrawList {
    let pal = theme.palette();
    let mut dl = DrawList::new(width, height);
    dl.fill_background(pal);
    if patches.is_empty() {
        return dl;
    }

    let cols = cols.max(1);
    let rows = patches.len().div_ceil(cols).max(1);
    let pad = 8.0_f32;
    let gap = 4.0_f32;
    let cw = ((width - pad * 2.0 - gap * (cols - 1) as f32) / cols as f32).max(10.0);
    let ch = ((height - pad * 2.0 - gap * (rows - 1) as f32) / rows as f32).max(12.0);

    for (idx, p) in patches.iter().enumerate() {
        let r = idx / cols;
        let c = idx % cols;
        let x = pad + c as f32 * (cw + gap);
        let y = pad + r as f32 * (ch + gap);

        // Left half: target color, right half: measured color
        dl.push(DrawOp::FillRect {
            x,
            y,
            w: cw * 0.5,
            h: ch - 4.0,
            color: Rgba8::new(p.target_rgb[0], p.target_rgb[1], p.target_rgb[2], 0xFF),
        });
        dl.push(DrawOp::FillRect {
            x: x + cw * 0.5,
            y,
            w: cw * 0.5,
            h: ch - 4.0,
            color: Rgba8::new(
                p.measured_rgb[0],
                p.measured_rgb[1],
                p.measured_rgb[2],
                0xFF,
            ),
        });

        let bar_color = if p.delta_e_2000 <= 1.0 {
            Rgba8::GREEN_CH
        } else if p.delta_e_2000 <= 2.5 {
            Rgba8::AMBER
        } else {
            Rgba8::RED_CH
        };
        dl.push(DrawOp::FillRect {
            x,
            y: y + ch - 4.0,
            w: cw,
            h: 4.0,
            color: bar_color,
        });

        // Contrasting ΔE label centered inside patch when cell is large enough
        if cw >= 36.0 && ch >= 24.0 {
            let luma = 0.299 * f32::from(p.target_rgb[0])
                + 0.587 * f32::from(p.target_rgb[1])
                + 0.114 * f32::from(p.target_rgb[2]);
            let txt_col = if luma > 135.0 {
                Rgba8::new(0x18, 0x18, 0x1C, 0xEE)
            } else {
                Rgba8::new(0xF5, 0xF5, 0xF7, 0xEE)
            };
            dl.push(DrawOp::DrawText {
                x: x + cw * 0.5,
                y: y + (ch - 4.0) * 0.5 + 3.0,
                text: format!("{:.2}", p.delta_e_2000),
                size: 9.0,
                color: txt_col,
                align: TextAlign::Center,
            });
        }
    }

    dl
}

#[cfg(test)]
mod tests {
    use super::*;
    use achroma_color::Lab;

    #[test]
    fn renders_delta_e_heatmap_with_pass_warn_fail_bars() {
        let lab = Lab {
            l: 50.0,
            a: 0.0,
            b: 0.0,
        };
        let patches = vec![
            PatchVerification {
                id: "A1".into(),
                delta_e_2000: 0.4,
                target_rgb: [240, 240, 240],
                measured_rgb: [239, 240, 240],
                target_lab: lab,
                measured_lab: lab,
            },
            PatchVerification {
                id: "A2".into(),
                delta_e_2000: 1.8,
                target_rgb: [120, 120, 120],
                measured_rgb: [124, 118, 120],
                target_lab: lab,
                measured_lab: lab,
            },
            PatchVerification {
                id: "A3".into(),
                delta_e_2000: 3.6,
                target_rgb: [20, 20, 20],
                measured_rgb: [35, 20, 22],
                target_lab: lab,
                measured_lab: lab,
            },
        ];
        let dark = build_delta_e_heatmap(360.0, 120.0, &patches, 3);
        let light = build_delta_e_heatmap_themed(360.0, 120.0, &patches, 3, ChartTheme::Light);
        assert!(dark.ops.len() >= 12);
        assert_eq!(dark.ops.len(), light.ops.len());
        let empty = build_delta_e_heatmap(360.0, 120.0, &[], 3);
        assert_eq!(empty.ops.len(), 2);
    }
}
