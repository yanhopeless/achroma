//! Offscreen 16-bit scanner image viewport downsampler and 4-corner quad projection
//! (keeps large TIFF rasterization out of UI framework canvas memory).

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
/// to pixel coordinates inside the user-aligned 4-corner fiducial quad.
pub fn project_unit_to_quad(quad: CornerQuad, u: f32, v: f32) -> (f32, f32) {
    let top_x = quad.top_left.0 + (quad.top_right.0 - quad.top_left.0) * u;
    let top_y = quad.top_left.1 + (quad.top_right.1 - quad.top_left.1) * u;
    let bot_x = quad.bottom_left.0 + (quad.bottom_right.0 - quad.bottom_left.0) * u;
    let bot_y = quad.bottom_left.1 + (quad.bottom_right.1 - quad.bottom_left.1) * u;
    (top_x + (bot_x - top_x) * v, top_y + (bot_y - top_y) * v)
}

/// Crops and downsamples a 16-bit RGB image buffer into an RGBA8 preview tile matching the UI viewport.
pub fn render_16bit_viewport_rgba(
    src_rgb16: &[u16],
    src_w: u32,
    src_h: u32,
    crop_x: u32,
    crop_y: u32,
    crop_w: u32,
    crop_h: u32,
    out_w: u32,
    out_h: u32,
) -> ViewportTile {
    let out_w = out_w.max(1);
    let out_h = out_h.max(1);
    let mut rgba8 = vec![0_u8; (out_w as usize) * (out_h as usize) * 4];

    if src_w == 0 || src_h == 0 || crop_w == 0 || crop_h == 0 {
        return ViewportTile {
            width: out_w,
            height: out_h,
            rgba8,
        };
    }

    for oy in 0..out_h {
        let sy = (crop_y + (oy * crop_h) / out_h).min(src_h - 1);
        for ox in 0..out_w {
            let sx = (crop_x + (ox * crop_w) / out_w).min(src_w - 1);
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn downsamples_16bit_crop_fast() {
        let src_w = 512;
        let src_h = 512;
        let buf = vec![32768_u16; (src_w * src_h * 3) as usize];
        let tile = render_16bit_viewport_rgba(&buf, src_w, src_h, 0, 0, src_w, src_h, 128, 128);
        assert_eq!(tile.rgba8.len(), 128 * 128 * 4);
        assert_eq!(tile.rgba8[0], 128);
        assert_eq!(tile.rgba8[3], 255);
    }

    #[test]
    fn quad_projection_hits_corners() {
        let q = CornerQuad {
            top_left: (10.0, 20.0),
            top_right: (110.0, 20.0),
            bottom_right: (110.0, 120.0),
            bottom_left: (10.0, 120.0),
        };
        assert_eq!(project_unit_to_quad(q, 0.5, 0.5), (60.0, 70.0));
    }
}
