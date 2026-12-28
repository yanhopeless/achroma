//! CIE 1931 xy / CIE 1976 u'v' chromaticity plot generator with adaptive Light/Dark theme,
//! translucent spectral locus polygon, axis labels, and gamut legend.

use crate::draw_list::{ChartTheme, DrawList, DrawOp, Rgba8, TextAlign};
use achroma_color::{Xy, cie_1931_xy_to_1976_uv};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CieViewMode {
    Cie1931Xy,
    Cie1976Uv,
}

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
    build_cie_comparison_plot_themed(
        width,
        height,
        mode,
        measured_primaries,
        None,
        measured_white,
        ChartTheme::Dark,
    )
}

pub fn build_cie_comparison_plot(
    width: f32,
    height: f32,
    mode: CieViewMode,
    primary_gamut: Option<[Xy; 3]>,
    secondary_gamut: Option<[Xy; 3]>,
    measured_white: Option<Xy>,
) -> DrawList {
    build_cie_comparison_plot_themed(
        width,
        height,
        mode,
        primary_gamut,
        secondary_gamut,
        measured_white,
        ChartTheme::Dark,
    )
}

pub fn build_cie_comparison_plot_themed(
    width: f32,
    height: f32,
    mode: CieViewMode,
    primary_gamut: Option<[Xy; 3]>,
    secondary_gamut: Option<[Xy; 3]>,
    measured_white: Option<Xy>,
    theme: ChartTheme,
) -> DrawList {
    let pal = theme.palette();
    let mut dl = DrawList::new(width, height);
    let pad_l = 28.0_f32;
    let pad_r = 12.0_f32;
    let pad_t = 14.0_f32;
    let pad_b = 22.0_f32;
    let plot_w = (width - pad_l - pad_r).max(1.0);
    let plot_h = (height - pad_t - pad_b).max(1.0);

    dl.fill_background(pal);

    let (max_x, max_y) = match mode {
        CieViewMode::Cie1931Xy => (0.8_f64, 0.9_f64),
        CieViewMode::Cie1976Uv => (0.65_f64, 0.65_f64),
    };

    let map_xy = |xy: Xy| -> (f32, f32) {
        let (cx, cy) = match mode {
            CieViewMode::Cie1931Xy => (xy.x, xy.y),
            CieViewMode::Cie1976Uv => cie_1931_xy_to_1976_uv(xy),
        };
        let px = pad_l + ((cx / max_x) as f32) * plot_w;
        let py = height - pad_b - ((cy / max_y) as f32) * plot_h;
        (px, py)
    };

    // Gridlines + numeric axis ticks
    for i in 0..=4 {
        let t = i as f32 / 4.0;
        let gx = pad_l + t * plot_w;
        let gy = height - pad_b - t * plot_h;
        dl.push(DrawOp::StrokePolyline {
            points: vec![(gx, pad_t), (gx, height - pad_b)],
            closed: false,
            width: 1.0,
            color: pal.grid,
        });
        dl.push(DrawOp::StrokePolyline {
            points: vec![(pad_l, gy), (width - pad_r, gy)],
            closed: false,
            width: 1.0,
            color: pal.grid,
        });
        if i > 0 {
            dl.push(DrawOp::DrawText {
                x: if i == 4 { width - pad_r } else { gx },
                y: height - 6.0,
                text: format!("{:.1}", (t as f64) * max_x),
                size: 9.5,
                color: pal.text_muted,
                align: if i == 4 {
                    TextAlign::Right
                } else {
                    TextAlign::Center
                },
            });
            dl.push(DrawOp::DrawText {
                x: pad_l - 4.0,
                y: gy + 3.0,
                text: format!("{:.1}", (t as f64) * max_y),
                size: 9.5,
                color: pal.text_muted,
                align: TextAlign::Right,
            });
        }
    }

    // Translucent CIE horseshoe fill + subtle chromatic corner tints + spectral locus outline
    let locus_pts: Vec<(f32, f32)> = SPECTRAL_LOCUS_XY
        .iter()
        .map(|&(x, y)| map_xy(Xy { x, y }))
        .collect();
    dl.push(DrawOp::FillPolygon {
        points: locus_pts.clone(),
        color: pal.locus_fill,
    });
    // Subtle R/G/B vertex glow circles inside the locus to orient color regions visually
    let (rx, ry) = map_xy(Xy { x: 0.64, y: 0.33 });
    let (gx, gy) = map_xy(Xy { x: 0.24, y: 0.64 });
    let (bx, by) = map_xy(Xy { x: 0.16, y: 0.08 });
    dl.push(DrawOp::FillCircle {
        cx: rx,
        cy: ry,
        radius: 16.0,
        color: Rgba8::new(0xE0, 0x48, 0x48, 0x26),
    });
    dl.push(DrawOp::FillCircle {
        cx: gx,
        cy: gy,
        radius: 18.0,
        color: Rgba8::new(0x46, 0xC0, 0x62, 0x26),
    });
    dl.push(DrawOp::FillCircle {
        cx: bx,
        cy: by,
        radius: 14.0,
        color: Rgba8::new(0x3E, 0x80, 0xE8, 0x28),
    });
    dl.push(DrawOp::StrokePolyline {
        points: locus_pts,
        closed: true,
        width: 1.4,
        color: pal.axis,
    });

    // Reference sRGB triangle
    dl.push(DrawOp::StrokePolyline {
        points: SRGB_PRIMARIES.into_iter().map(map_xy).collect(),
        closed: true,
        width: 1.2,
        color: pal.srgb_stroke,
    });

    // Reference Display P3 triangle
    dl.push(DrawOp::StrokePolyline {
        points: DISPLAY_P3_PRIMARIES.into_iter().map(map_xy).collect(),
        closed: true,
        width: 1.3,
        color: pal.p3_stroke,
    });

    // Primary measured / selected ICC triangle
    if let Some(primaries) = primary_gamut {
        let pts: Vec<(f32, f32)> = primaries.into_iter().map(map_xy).collect();
        dl.push(DrawOp::FillPolygon {
            points: pts.clone(),
            color: Rgba8::new(pal.p3_stroke.r, pal.p3_stroke.g, pal.p3_stroke.b, 0x1A),
        });
        dl.push(DrawOp::StrokePolyline {
            points: pts,
            closed: true,
            width: 2.0,
            color: pal.primary_stroke,
        });
    }

    // Optional secondary comparison ICC triangle
    if let Some(compare) = secondary_gamut {
        dl.push(DrawOp::StrokePolyline {
            points: compare.into_iter().map(map_xy).collect(),
            closed: true,
            width: 1.8,
            color: pal.compare_stroke,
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
        color: pal.axis,
    });
    if let Some(wp) = measured_white {
        let (wx, wy) = map_xy(wp);
        dl.push(DrawOp::FillCircle {
            cx: wx,
            cy: wy,
            radius: 3.5,
            color: pal.primary_stroke,
        });
    }
    dl.push(DrawOp::DrawText {
        x: d65_x + 6.0,
        y: d65_y + 3.0,
        text: "D65".to_owned(),
        size: 9.0,
        color: pal.text_muted,
        align: TextAlign::Left,
    });

    // Crisp top-right legend
    let mode_lbl = match mode {
        CieViewMode::Cie1931Xy => "CIE 1931 xy",
        CieViewMode::Cie1976Uv => "CIE 1976 u'v'",
    };
    dl.push(DrawOp::DrawText {
        x: width - pad_r - 2.0,
        y: pad_t + 9.0,
        text: mode_lbl.to_owned(),
        size: 9.5,
        color: pal.text,
        align: TextAlign::Right,
    });

    let mut ly = pad_t + 22.0;
    let mut legend_item = |label: &str, color: Rgba8| {
        dl.push(DrawOp::FillRect {
            x: width - pad_r - 58.0,
            y: ly - 4.0,
            w: 10.0,
            h: 2.5,
            color,
        });
        dl.push(DrawOp::DrawText {
            x: width - pad_r - 44.0,
            y: ly,
            text: label.to_owned(),
            size: 9.0,
            color: pal.text_muted,
            align: TextAlign::Left,
        });
        ly += 12.0;
    };
    legend_item("sRGB", pal.srgb_stroke);
    legend_item("P3", pal.p3_stroke);
    if primary_gamut.is_some() {
        legend_item("Target", pal.primary_stroke);
    }
    if secondary_gamut.is_some() {
        legend_item("Compare", pal.compare_stroke);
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
        let dl_uv = build_cie_comparison_plot_themed(
            320.0,
            260.0,
            CieViewMode::Cie1976Uv,
            Some(DISPLAY_P3_PRIMARIES),
            Some(SRGB_PRIMARIES),
            None,
            ChartTheme::Light,
        );
        assert!(dl_xy.ops.len() > 20);
        assert!(dl_uv.ops.len() > 20);
    }
}
