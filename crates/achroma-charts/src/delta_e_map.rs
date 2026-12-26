//! ΔE2000 heatmap grid DrawList shared by Display verification and Scanner `profcheck`.

use crate::draw_list::{DrawList, DrawOp, Rgba8};
use achroma_color::PatchVerification;

pub fn build_delta_e_heatmap(
    width: f32,
    height: f32,
    patches: &[PatchVerification],
    cols: usize,
) -> DrawList {
    let mut dl = DrawList::new(width, height);
    dl.push(DrawOp::FillRect {
        x: 0.0,
        y: 0.0,
        w: width,
        h: height,
        color: Rgba8::NEUTRAL_BG,
    });
    if patches.is_empty() {
        return dl;
    }

    let cols = cols.max(1);
    let rows = patches.len().div_ceil(cols).max(1);
    let pad = 8.0_f32;
    let gap = 3.0_f32;
    let cw = ((width - pad * 2.0 - gap * (cols - 1) as f32) / cols as f32).max(6.0);
    let ch = ((height - pad * 2.0 - gap * (rows - 1) as f32) / rows as f32).max(6.0);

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
            h: ch - 3.0,
            color: Rgba8::new(p.target_rgb[0], p.target_rgb[1], p.target_rgb[2], 0xFF),
        });
        dl.push(DrawOp::FillRect {
            x: x + cw * 0.5,
            y,
            w: cw * 0.5,
            h: ch - 3.0,
            color: Rgba8::new(
                p.measured_rgb[0],
                p.measured_rgb[1],
                p.measured_rgb[2],
                0xFF,
            ),
        });

        // Bottom 3px ΔE severity bar: <=1.0 neutral/green, <=2.5 amber, >2.5 red
        let bar_color = if p.delta_e_2000 <= 1.0 {
            Rgba8::GREEN_CH
        } else if p.delta_e_2000 <= 2.5 {
            Rgba8::new(0xD9, 0xA8, 0x4E, 0xFF)
        } else {
            Rgba8::RED_CH
        };
        dl.push(DrawOp::FillRect {
            x,
            y: y + ch - 3.0,
            w: cw,
            h: 3.0,
            color: bar_color,
        });
    }

    dl
}
