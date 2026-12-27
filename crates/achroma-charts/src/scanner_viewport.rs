//! Offscreen 16-bit scanner image viewport downsampler, 2.5x touch magnifier loupe,
//! and 4-corner `.cht` sampling box DrawList overlay.

use crate::draw_list::{DrawList, DrawOp, Rgba8};
use achroma_color::TargetTemplate;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct CornerQuad {
    pub top_left: (f32, f32),
    pub top_right: (f32, f32),
    pub bottom_right: (f32, f32),
    pub bottom_left: (f32, f32),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ViewportTile {
    pub width: u32,
    pub height: u32,
    /// Packed RGBA8 preview pixels for feeding a lightweight UI image surface.
    pub rgba8: Vec<u8>,
}

/// Bilinear interpolation mapping normalized target coords `(u, v)` in `[0, 1]^2`
/// to canvas coordinates inside the user-aligned 4-corner fiducial quad.
pub fn project_unit_to_quad(quad: CornerQuad, u: f32, v: f32) -> (f32, f32) {
    let top_x = quad.top_left.0 + (quad.top_right.0 - quad.top_left.0) * u;
    let top_y = quad.top_left.1 + (quad.top_right.1 - quad.top_left.1) * u;
    let bot_x = quad.bottom_left.0 + (quad.bottom_right.0 - quad.bottom_left.0) * u;
    let bot_y = quad.bottom_left.1 + (quad.bottom_right.1 - quad.bottom_left.1) * u;
    (top_x + (bot_x - top_x) * v, top_y + (bot_y - top_y) * v)
}

/// Builds the transparent top Canvas overlay drawing the 4 fiducial handles and `.cht` sampling boxes
/// directly over the 16-bit RGBA image surface (no opaque fill so pixels remain visible).
pub fn build_scanner_overlay(
    width: f32,
    height: f32,
    quad: CornerQuad,
    template: &TargetTemplate,
    flagged_ids: &[String],
    active_corner: Option<usize>,
) -> DrawList {
    let mut dl = DrawList::new(width, height);

    // Outer target boundary
    dl.push(DrawOp::StrokePolyline {
        points: vec![
            quad.top_left,
            quad.top_right,
            quad.bottom_right,
            quad.bottom_left,
        ],
        closed: true,
        width: 1.6,
        color: Rgba8::NEUTRAL_TEXT,
    });

    // Inner sampling boxes from `.cht` template
    for b in &template.boxes {
        let p0 = project_unit_to_quad(quad, b.u0, b.v0);
        let p1 = project_unit_to_quad(quad, b.u1, b.v0);
        let p2 = project_unit_to_quad(quad, b.u1, b.v1);
        let p3 = project_unit_to_quad(quad, b.u0, b.v1);
        let flagged = flagged_ids.iter().any(|id| id == &b.id);
        dl.push(DrawOp::StrokePolyline {
            points: vec![p0, p1, p2, p3],
            closed: true,
            width: if flagged { 1.8 } else { 0.85 },
            color: if flagged {
                Rgba8::RED_CH
            } else {
                Rgba8::new(0x78, 0xC6, 0x79, 0xCC)
            },
        });
    }

    // Four draggable corner fiducial handles (highlight active handle)
    let handles = [
        quad.top_left,
        quad.top_right,
        quad.bottom_right,
        quad.bottom_left,
    ];
    for (idx, (cx, cy)) in handles.into_iter().enumerate() {
        let is_active = active_corner == Some(idx);
        dl.push(DrawOp::FillCircle {
            cx,
            cy,
            radius: if is_active { 8.0 } else { 6.0 },
            color: if is_active {
                Rgba8::new(0xE0, 0xA8, 0x4E, 0xFF)
            } else {
                Rgba8::BLUE_CH
            },
        });
        dl.push(DrawOp::FillCircle {
            cx,
            cy,
            radius: 2.2,
            color: Rgba8::NEUTRAL_TEXT,
        });
    }

    dl
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct CropRect {
    pub x: u32,
    pub y: u32,
    pub width: u32,
    pub height: u32,
}

/// Crops and downsamples a 16-bit RGB image buffer into an RGBA8 preview tile matching the UI viewport.
pub fn render_16bit_viewport_rgba(
    src_rgb16: &[u16],
    src_size: (u32, u32),
    crop: CropRect,
    out_size: (u32, u32),
) -> ViewportTile {
    let (src_w, src_h) = src_size;
    let (out_w, out_h) = (out_size.0.max(1), out_size.1.max(1));
    let mut rgba8 = vec![0_u8; (out_w as usize) * (out_h as usize) * 4];

    if src_w == 0 || src_h == 0 || crop.width == 0 || crop.height == 0 {
        return ViewportTile {
            width: out_w,
            height: out_h,
            rgba8,
        };
    }

    for oy in 0..out_h {
        let sy = (crop.y + (oy * crop.height) / out_h).min(src_h - 1);
        for ox in 0..out_w {
            let sx = (crop.x + (ox * crop.width) / out_w).min(src_w - 1);
            let s_idx = ((sy as usize) * (src_w as usize) + (sx as usize)) * 3;
            let d_idx = ((oy as usize) * (out_w as usize) + (ox as usize)) * 4;
            if s_idx + 2 < src_rgb16.len() {
                rgba8[d_idx] = (src_rgb16[s_idx] >> 8) as u8;
                rgba8[d_idx + 1] = (src_rgb16[s_idx + 1] >> 8) as u8;
                rgba8[d_idx + 2] = (src_rgb16[s_idx + 2] >> 8) as u8;
                rgba8[d_idx + 3] = 0xFF;
            }
        }
    }

    ViewportTile {
        width: out_w,
        height: out_h,
        rgba8,
    }
}

/// Renders a 2.5x touch magnifier loupe centered on `(center_x, center_y)` for Android corner dragging.
pub fn render_loupe_rgba(
    src_rgb16: &[u16],
    src_w: u32,
    src_h: u32,
    center_x: u32,
    center_y: u32,
    loupe_px: u32,
) -> ViewportTile {
    let crop_side = ((loupe_px as f32) / 2.5).round().max(16.0) as u32;
    let half = crop_side / 2;
    let cx = center_x
        .saturating_sub(half)
        .min(src_w.saturating_sub(crop_side));
    let cy = center_y
        .saturating_sub(half)
        .min(src_h.saturating_sub(crop_side));
    render_16bit_viewport_rgba(
        src_rgb16,
        (src_w, src_h),
        CropRect {
            x: cx,
            y: cy,
            width: crop_side,
            height: crop_side,
        },
        (loupe_px, loupe_px),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use achroma_color::TargetKind;

    #[test]
    fn downsamples_16bit_crop_and_loupe_fast() {
        let src_w = 512;
        let src_h = 512;
        let buf = vec![32768_u16; (src_w * src_h * 3) as usize];
        let tile = render_16bit_viewport_rgba(
            &buf,
            (src_w, src_h),
            CropRect {
                x: 0,
                y: 0,
                width: src_w,
                height: src_h,
            },
            (128, 128),
        );
        assert_eq!(tile.rgba8.len(), 128 * 128 * 4);
        assert_eq!(tile.rgba8[0], 128);

        let loupe = render_loupe_rgba(&buf, src_w, src_h, 256, 256, 96);
        assert_eq!(loupe.width, 96);
        assert_eq!(loupe.rgba8.len(), 96 * 96 * 4);
    }

    #[test]
    fn builds_scanner_cht_overlay_with_flagged_outliers() {
        let q = CornerQuad {
            top_left: (20.0, 20.0),
            top_right: (340.0, 24.0),
            bottom_right: (336.0, 220.0),
            bottom_left: (18.0, 216.0),
        };
        let tmpl = TargetTemplate::build(TargetKind::ColorChecker24, 0.8);
        let dl = build_scanner_overlay(360.0, 240.0, q, &tmpl, &["A01".into()], Some(0));
        // 1 outer border + 24 sampling boxes + 8 corner circles (outer + center) = 33 ops
        assert_eq!(dl.ops.len(), 33);
    }
}
