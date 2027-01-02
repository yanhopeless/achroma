//! 2D chromaticity gamut coverage and volume ratio via Sutherland-Hodgman clipping.

use crate::cie::Xy;
use serde::{Deserialize, Serialize};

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

pub const ADOBE_RGB_PRIMARIES: [Xy; 3] = [
    Xy {
        x: 0.6400,
        y: 0.3300,
    },
    Xy {
        x: 0.2100,
        y: 0.7100,
    },
    Xy {
        x: 0.1500,
        y: 0.0600,
    },
];

pub const REC2020_PRIMARIES: [Xy; 3] = [
    Xy {
        x: 0.7080,
        y: 0.2920,
    },
    Xy {
        x: 0.1700,
        y: 0.7970,
    },
    Xy {
        x: 0.1310,
        y: 0.0460,
    },
];

pub const DCI_P3_PRIMARIES: [Xy; 3] = DISPLAY_P3_PRIMARIES;

/// 2D CIE 1931 xy chromaticity gamut coverage and area ratio (`*_volume_pct` holds the 2D xy area ratio).
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct GamutMetrics {
    pub srgb_coverage_pct: f64,
    pub srgb_volume_pct: f64,
    pub p3_coverage_pct: f64,
    pub p3_volume_pct: f64,
    pub adobe_rgb_coverage_pct: f64,
    pub adobe_rgb_volume_pct: f64,
    #[serde(default)]
    pub rec2020_coverage_pct: f64,
}

/// Computes unsigned area of a simple polygon using the shoelace formula.
pub fn polygon_area(pts: &[Xy]) -> f64 {
    if pts.len() < 3 {
        return 0.0;
    }
    let mut sum = 0.0;
    for i in 0..pts.len() {
        let a = pts[i];
        let b = pts[(i + 1) % pts.len()];
        sum += a.x * b.y - b.x * a.y;
    }
    0.5 * sum.abs()
}

/// Clips `subject` polygon against a convex counter-clockwise `clip` polygon.
pub fn clip_convex_polygon(subject: &[Xy], clip: &[Xy]) -> Vec<Xy> {
    let mut output = subject.to_vec();
    let clip_ccw = ensure_ccw(clip);

    for i in 0..clip_ccw.len() {
        let edge_start = clip_ccw[i];
        let edge_end = clip_ccw[(i + 1) % clip_ccw.len()];
        let input = std::mem::take(&mut output);
        if input.is_empty() {
            break;
        }
        let mut s = *input.last().unwrap();
        for &e in &input {
            let e_in = is_left_or_on(edge_start, edge_end, e);
            let s_in = is_left_or_on(edge_start, edge_end, s);
            if e_in {
                if !s_in && let Some(inter) = line_intersection(s, e, edge_start, edge_end) {
                    output.push(inter);
                }
                output.push(e);
            } else if s_in && let Some(inter) = line_intersection(s, e, edge_start, edge_end) {
                output.push(inter);
            }
            s = e;
        }
    }
    output
}

pub fn compute_gamut_metrics(device_polygon: &[Xy]) -> GamutMetrics {
    let dev_ccw = ensure_ccw(device_polygon);
    let dev_area = polygon_area(&dev_ccw);

    let pair = |ref_tri: &[Xy; 3]| -> (f64, f64) {
        let ref_area = polygon_area(ref_tri);
        if ref_area <= 1e-12 {
            return (0.0, 0.0);
        }
        let inter_area = polygon_area(&clip_convex_polygon(&dev_ccw, ref_tri));
        (
            (inter_area / ref_area * 100.0).min(100.0),
            dev_area / ref_area * 100.0,
        )
    };

    let (srgb_cov, srgb_vol) = pair(&SRGB_PRIMARIES);
    let (p3_cov, p3_vol) = pair(&DISPLAY_P3_PRIMARIES);
    let (adobe_cov, adobe_vol) = pair(&ADOBE_RGB_PRIMARIES);
    let (rec2020_cov, _) = pair(&REC2020_PRIMARIES);

    GamutMetrics {
        srgb_coverage_pct: srgb_cov,
        srgb_volume_pct: srgb_vol,
        p3_coverage_pct: p3_cov,
        p3_volume_pct: p3_vol,
        adobe_rgb_coverage_pct: adobe_cov,
        adobe_rgb_volume_pct: adobe_vol,
        rec2020_coverage_pct: rec2020_cov,
    }
}

fn signed_area(pts: &[Xy]) -> f64 {
    if pts.len() < 3 {
        return 0.0;
    }
    let mut sum = 0.0;
    for i in 0..pts.len() {
        let a = pts[i];
        let b = pts[(i + 1) % pts.len()];
        sum += a.x * b.y - b.x * a.y;
    }
    0.5 * sum
}

fn ensure_ccw(pts: &[Xy]) -> Vec<Xy> {
    let mut v = pts.to_vec();
    if signed_area(&v) < 0.0 {
        v.reverse();
    }
    v
}

fn is_left_or_on(a: Xy, b: Xy, p: Xy) -> bool {
    (b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x) >= -1e-12
}

fn line_intersection(p1: Xy, p2: Xy, p3: Xy, p4: Xy) -> Option<Xy> {
    let x1 = p1.x;
    let y1 = p1.y;
    let x2 = p2.x;
    let y2 = p2.y;
    let x3 = p3.x;
    let y3 = p3.y;
    let x4 = p4.x;
    let y4 = p4.y;
    let denom = (x1 - x2) * (y3 - y4) - (y1 - y2) * (x3 - x4);
    if denom.abs() <= 1e-12 {
        return None;
    }
    let det1 = x1 * y2 - y1 * x2;
    let det2 = x3 * y4 - y3 * x4;
    Some(Xy {
        x: (det1 * (x3 - x4) - (x1 - x2) * det2) / denom,
        y: (det1 * (y3 - y4) - (y1 - y2) * det2) / denom,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn srgb_triangle_covers_100_percent_srgb() {
        let m = compute_gamut_metrics(&SRGB_PRIMARIES);
        assert!((m.srgb_coverage_pct - 100.0).abs() < 1e-6);
        assert!((m.srgb_volume_pct - 100.0).abs() < 1e-6);
        assert!(m.p3_coverage_pct < 85.0);
    }

    #[test]
    fn display_p3_covers_100_percent_srgb_and_p3() {
        let m = compute_gamut_metrics(&DISPLAY_P3_PRIMARIES);
        assert!((m.srgb_coverage_pct - 100.0).abs() < 0.2);
        assert!((m.p3_coverage_pct - 100.0).abs() < 1e-6);
        assert!(m.srgb_volume_pct > 120.0);
    }
}
