//! Calibration drift trend plot (mean ΔE2000 & white point CCT over historical runs).

use crate::draw_list::{DrawList, DrawOp, Rgba8};

#[derive(Debug, Clone, Copy)]
pub struct TrendPoint {
    pub mean_de2000: f32,
    pub max_de2000: f32,
    pub cct_kelvin: f32,
}

/// Plots historical calibration stability: mean ΔE2000 (green) & max ΔE2000 (amber) against a 2.0 threshold line.
pub fn build_history_trend_plot(width: f32, height: f32, points: &[TrendPoint]) -> DrawList {
    let mut dl = DrawList::new(width, height);
    let pad = 14.0_f32;
    let pw = (width - pad * 2.0).max(1.0);
    let ph = (height - pad * 2.0).max(1.0);

    dl.push(DrawOp::FillRect {
        x: 0.0,
        y: 0.0,
        w: width,
        h: height,
        color: Rgba8::NEUTRAL_BG,
    });

    // Horizontal reference grid (0..3.0 ΔE2000, highlight 1.0 & 2.0)
    let y_max = 3.0_f32;
    for level in [1.0_f32, 2.0_f32] {
        let gy = height - pad - (level / y_max) * ph;
        dl.push(DrawOp::StrokePolyline {
            points: vec![(pad, gy), (width - pad, gy)],
            closed: false,
            width: 1.0,
            color: Rgba8::NEUTRAL_GRID,
        });
    }

    if points.is_empty() {
        return dl;
    }

    let denom = points.len().saturating_sub(1).max(1) as f32;
    let map_series = |extract: fn(&TrendPoint) -> f32| -> Vec<(f32, f32)> {
        points
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let x = if points.len() == 1 {
                    pad + pw * 0.5
                } else {
                    pad + (i as f32 / denom) * pw
                };
                let y = height - pad - (extract(p).clamp(0.0, y_max) / y_max) * ph;
                (x, y)
            })
            .collect()
    };

    let max_pts = map_series(|p| p.max_de2000);
    let mean_pts = map_series(|p| p.mean_de2000);

    if max_pts.len() >= 2 {
        dl.push(DrawOp::StrokePolyline {
            points: max_pts.clone(),
            closed: false,
            width: 1.4,
            color: Rgba8::new(0xD9, 0xA8, 0x4E, 0xDD),
        });
    }
    if mean_pts.len() >= 2 {
        dl.push(DrawOp::StrokePolyline {
            points: mean_pts.clone(),
            closed: false,
            width: 1.9,
            color: Rgba8::GREEN_CH,
        });
    }

    for &(cx, cy) in &mean_pts {
        dl.push(DrawOp::FillCircle {
            cx,
            cy,
            radius: 3.0,
            color: Rgba8::GREEN_CH,
        });
    }
    for &(cx, cy) in &max_pts {
        dl.push(DrawOp::FillCircle {
            cx,
            cy,
            radius: 2.5,
            color: Rgba8::new(0xD9, 0xA8, 0x4E, 0xFF),
        });
    }

    dl
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_multi_point_history_trend() {
        let pts = [
            TrendPoint {
                mean_de2000: 0.45,
                max_de2000: 1.25,
                cct_kelvin: 6515.0,
            },
            TrendPoint {
                mean_de2000: 0.39,
                max_de2000: 1.08,
                cct_kelvin: 6508.0,
            },
            TrendPoint {
                mean_de2000: 0.27,
                max_de2000: 0.72,
                cct_kelvin: 6502.0,
            },
        ];
        let dl = build_history_trend_plot(320.0, 120.0, &pts);
        assert!(dl.ops.len() >= 10);
    }
}
