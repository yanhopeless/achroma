//! CIE 1931 xy / CIE 1976 u'v' chromaticity plot generator.

use crate::draw_list::{DrawList, DrawOp, Rgba8};
use achroma_color::{Xy, cie_1931_xy_to_1976_uv};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CieViewMode {
    Cie1931Xy,
    Cie1976Uv,
}

/// Simplified CIE 1931 2-degree spectral locus boundary (380nm..700nm).
const SPECTRAL_LOCUS_XY: &[(f64, f64)] = &[
    (0.1741, 0.0050),
    (0.1738, 0.0049),
    (0.1714, 0.0051),
    (0.1644, 0.0109),
    (0.1440, 0.0297),
    (0.1241, 0.0578),
    (0.0913, 0.1327),
    (0.0454, 0.2950),
    (0.0082, 0.5384),
    (0.0139, 0.7502),
    (0.0743, 0.8338),
    (0.1547, 0.8059),
    (0.2296, 0.7543),
    (0.3016, 0.6923),
    (0.3731, 0.6245),
    (0.4441, 0.5547),
    (0.5125, 0.4866),
    (0.5752, 0.4242),
    (0.6270, 0.3725),
    (0.6658, 0.3340),
    (0.6915, 0.3083),
    (0.7079, 0.2920),
    (0.7260, 0.2740),
    (0.7347, 0.2653),
];

pub const SRGB_PRIMARIES: [Xy; 3] = [
    Xy {
        x: 0.6400,
        y: 0.3300,
    },
    Xy {
        x: 0.3000,
        y: 0.6000,
    },
    Xy {
        x: 0.1500,
        y: 0.0600,
    },
];

pub const DISPLAY_P3_PRIMARIES: [Xy; 3] = [
    Xy {
        x: 0.6800,
        y: 0.3200,
    },
    Xy {
        x: 0.2650,
        y: 0.6900,
    },
    Xy {
        x: 0.1500,
        y: 0.0600,
    },
];

pub fn build_cie_plot(
    width: f32,
    height: f32,
    mode: CieViewMode,
    measured_primaries: Option<[Xy; 3]>,
    measured_white: Option<Xy>,
) -> DrawList {
    build_cie_comparison_plot(
        width,
        height,
        mode,
        measured_primaries,
        None,
        measured_white,
    )
}

/// Plots primary device gamut plus an optional second ICC profile overlay for side-by-side gamut diffing.
pub fn build_cie_comparison_plot(
    width: f32,
    height: f32,
    mode: CieViewMode,
    primary_gamut: Option<[Xy; 3]>,
    secondary_gamut: Option<[Xy; 3]>,
    measured_white: Option<Xy>,
) -> DrawList {
    let mut dl = DrawList::new(width, height);
    let pad = 16.0_f32;
    let plot_w = (width - pad * 2.0).max(1.0);
    let plot_h = (height - pad * 2.0).max(1.0);

    dl.push(DrawOp::FillRect {
        x: 0.0,
        y: 0.0,
        w: width,
        h: height,
        color: Rgba8::NEUTRAL_BG,
    });

    let (max_x, max_y) = match mode {
        CieViewMode::Cie1931Xy => (0.8_f64, 0.9_f64),
        CieViewMode::Cie1976Uv => (0.65_f64, 0.65_f64),
    };

    let map_xy = |xy: Xy| -> (f32, f32) {
        let (cx, cy) = match mode {
            CieViewMode::Cie1931Xy => (xy.x, xy.y),
            CieViewMode::Cie1976Uv => cie_1931_xy_to_1976_uv(xy),
        };
        let px = pad + ((cx / max_x) as f32) * plot_w;
        let py = height - pad - ((cy / max_y) as f32) * plot_h;
        (px, py)
    };

    // Subtle neutral grid lines
    for i in 1..=8 {
        let t = i as f32 / 8.0;
        let gx = pad + t * plot_w;
        let gy = pad + t * plot_h;
        dl.push(DrawOp::StrokePolyline {
            points: vec![(gx, pad), (gx, height - pad)],
            closed: false,
            width: 1.0,
            color: Rgba8::NEUTRAL_GRID,
        });
        dl.push(DrawOp::StrokePolyline {
            points: vec![(pad, gy), (width - pad, gy)],
            closed: false,
            width: 1.0,
            color: Rgba8::NEUTRAL_GRID,
        });
    }

    // Spectral locus outline
    let locus_pts: Vec<(f32, f32)> = SPECTRAL_LOCUS_XY
        .iter()
        .map(|&(x, y)| map_xy(Xy { x, y }))
        .collect();
    dl.push(DrawOp::StrokePolyline {
        points: locus_pts,
        closed: true,
        width: 1.5,
        color: Rgba8::NEUTRAL_AXIS,
    });

    // Reference sRGB triangle
    dl.push(DrawOp::StrokePolyline {
        points: SRGB_PRIMARIES.into_iter().map(map_xy).collect(),
        closed: true,
        width: 1.25,
        color: Rgba8::new(0x88, 0x88, 0x88, 0xFF),
    });

    // Reference Display P3 triangle
    dl.push(DrawOp::StrokePolyline {
        points: DISPLAY_P3_PRIMARIES.into_iter().map(map_xy).collect(),
        closed: true,
        width: 1.25,
        color: Rgba8::new(0x5E, 0x9E, 0xC9, 0xCC),
    });

    // Primary measured / selected ICC triangle
    if let Some(primaries) = primary_gamut {
        dl.push(DrawOp::StrokePolyline {
            points: primaries.into_iter().map(map_xy).collect(),
            closed: true,
            width: 2.0,
            color: Rgba8::NEUTRAL_TEXT,
        });
    }

    // Optional secondary comparison ICC triangle (amber highlight)
    if let Some(compare) = secondary_gamut {
        dl.push(DrawOp::StrokePolyline {
            points: compare.into_iter().map(map_xy).collect(),
            closed: true,
            width: 1.8,
            color: Rgba8::new(0xE0, 0xA8, 0x4E, 0xEE),
        });
    }

    // D65 target dot + measured white point dot
    let (d65_x, d65_y) = map_xy(Xy {
        x: 0.3127,
        y: 0.3290,
    });
    dl.push(DrawOp::FillCircle {
        cx: d65_x,
        cy: d65_y,
        radius: 3.0,
        color: Rgba8::NEUTRAL_AXIS,
    });

    if let Some(wp) = measured_white {
        let (wx, wy) = map_xy(wp);
        dl.push(DrawOp::FillCircle {
            cx: wx,
            cy: wy,
            radius: 3.5,
            color: Rgba8::NEUTRAL_TEXT,
        });
    }

    dl
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_cie_plot_for_both_modes() {
        let dl_xy = build_cie_plot(
            320.0,
            260.0,
            CieViewMode::Cie1931Xy,
            Some(SRGB_PRIMARIES),
            None,
        );
        let dl_uv = build_cie_plot(
            320.0,
            260.0,
            CieViewMode::Cie1976Uv,
            Some(DISPLAY_P3_PRIMARIES),
            None,
        );
        assert!(dl_xy.ops.len() > 15);
        assert!(dl_uv.ops.len() > 15);
    }
}
