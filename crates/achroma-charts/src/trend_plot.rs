//! Calibration drift trend plot (mean ΔE2000 & max ΔE2000 over historical runs)
//! with adaptive Light/Dark theme, axis labels, and legend.

use crate::draw_list::{ChartTheme, DrawList, DrawOp, Rgba8, TextAlign};

#[derive(Debug, Clone, Copy)]
pub struct TrendPoint {
    pub mean_de2000: f32,
    pub max_de2000: f32,
    pub cct_kelvin: f32,
}

pub fn build_history_trend_plot(width: f32, height: f32, points: &[TrendPoint]) -> DrawList {
    build_history_trend_plot_themed(width, height, points, ChartTheme::Dark)
}

pub fn build_history_trend_plot_themed(
    width: f32,
    height: f32,
    points: &[TrendPoint],
    theme: ChartTheme,
) -> DrawList {
    let pal = theme.palette();
    let mut dl = DrawList::new(width, height);
    let pad_l = 32.0_f32;
    let pad_r = 14.0_f32;
    let pad_t = 16.0_f32;
    let pad_b = 14.0_f32;
    let pw = (width - pad_l - pad_r).max(1.0);
    let ph = (height - pad_t - pad_b).max(1.0);

    dl.fill_background(pal);

    // Dynamic Y scale so failed runs (> 3.0 ΔE) are never clipped flat against the top axis.
    let peak_de = points
        .iter()
        .map(|p| p.max_de2000.max(p.mean_de2000))
        .fold(0.0_f32, f32::max);
    let y_max = (peak_de * 1.15).ceil().max(3.0);
    let step = if y_max <= 4.0 {
        1.0
    } else if y_max <= 10.0 {
        2.0
    } else {
        (y_max / 4.0).ceil()
    };
    let mut level = step;
    while level <= y_max + 1e-3 {
        let gy = height - pad_b - (level / y_max) * ph;
        dl.push(DrawOp::StrokePolyline {
            points: vec![(pad_l, gy), (width - pad_r, gy)],
            closed: false,
            width: 1.0,
            color: pal.grid,
        });
        dl.push(DrawOp::DrawText {
            x: pad_l - 4.0,
            y: gy + 3.0,
            text: format!("{level:.0}"),
            size: 9.0,
            color: pal.text_muted,
            align: TextAlign::Right,
        });
        level += step;
    }

    dl.push(DrawOp::DrawText {
        x: width - pad_r - 2.0,
        y: pad_t - 4.0,
        text: "Mean ΔE (Green) · Max ΔE (Amber)".to_owned(),
        size: 9.0,
        color: pal.text_muted,
        align: TextAlign::Right,
    });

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
                    pad_l + pw * 0.5
                } else {
                    pad_l + (i as f32 / denom) * pw
                };
                let y = height - pad_b - (extract(p).clamp(0.0, y_max) / y_max) * ph;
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
            width: 1.5,
            color: Rgba8::AMBER,
        });
    }
    if mean_pts.len() >= 2 {
        dl.push(DrawOp::StrokePolyline {
            points: mean_pts.clone(),
            closed: false,
            width: 2.0,
            color: Rgba8::GREEN_CH,
        });
    }

    for &(cx, cy) in &mean_pts {
        dl.push(DrawOp::FillCircle {
            cx,
            cy,
            radius: 3.2,
            color: Rgba8::GREEN_CH,
        });
    }
    for &(cx, cy) in &max_pts {
        dl.push(DrawOp::FillCircle {
            cx,
            cy,
            radius: 2.6,
            color: Rgba8::AMBER,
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
        let dl = build_history_trend_plot_themed(320.0, 120.0, &pts, ChartTheme::Light);
        assert!(dl.ops.len() >= 10);
    }
}
