//! 1D VCGT / Tone Response Curve (TRC) plot generator with Light/Dark theme & axis labels.

use crate::draw_list::{ChartTheme, DrawList, DrawOp, Rgba8, TextAlign};

#[derive(Debug, Clone)]
pub struct TrcCurves {
    pub red: Vec<f32>,
    pub green: Vec<f32>,
    pub blue: Vec<f32>,
}

impl TrcCurves {
    pub fn identity(samples: usize) -> Self {
        let ramp: Vec<f32> = (0..samples)
            .map(|i| i as f32 / (samples.saturating_sub(1).max(1)) as f32)
            .collect();
        Self {
            red: ramp.clone(),
            green: ramp.clone(),
            blue: ramp,
        }
    }
}

pub fn build_trc_plot(width: f32, height: f32, curves: &TrcCurves) -> DrawList {
    build_trc_plot_themed(width, height, curves, ChartTheme::Dark)
}

pub fn build_trc_plot_themed(
    width: f32,
    height: f32,
    curves: &TrcCurves,
    theme: ChartTheme,
) -> DrawList {
    let pal = theme.palette();
    let mut dl = DrawList::new(width, height);
    let pad_l = 28.0_f32;
    let pad_r = 12.0_f32;
    let pad_t = 14.0_f32;
    let pad_b = 20.0_f32;
    let pw = (width - pad_l - pad_r).max(1.0);
    let ph = (height - pad_t - pad_b).max(1.0);

    dl.fill_background(pal);

    // 25% / 50% / 75% / 100% grid & labels
    for i in 0..=4 {
        let t = i as f32 / 4.0;
        let gx = pad_l + t * pw;
        let gy = height - pad_b - t * ph;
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
        if i == 2 || i == 4 {
            let lbl = format!("{}%", i * 25);
            dl.push(DrawOp::DrawText {
                x: gx,
                y: height - 5.0,
                text: lbl.clone(),
                size: 9.0,
                color: pal.text_muted,
                align: TextAlign::Center,
            });
            dl.push(DrawOp::DrawText {
                x: pad_l - 4.0,
                y: gy + 3.0,
                text: lbl,
                size: 9.0,
                color: pal.text_muted,
                align: TextAlign::Right,
            });
        }
    }

    // Identity diagonal reference
    dl.push(DrawOp::StrokePolyline {
        points: vec![(pad_l, height - pad_b), (width - pad_r, pad_t)],
        closed: false,
        width: 1.0,
        color: pal.axis,
    });

    let plot_channel = |vals: &[f32], color: Rgba8| {
        let denom = vals.len().saturating_sub(1).max(1) as f32;
        let pts = vals
            .iter()
            .enumerate()
            .map(|(i, &v)| {
                let x = pad_l + (i as f32 / denom) * pw;
                let y = height - pad_b - v.clamp(0.0, 1.0) * ph;
                (x, y)
            })
            .collect();
        DrawOp::StrokePolyline {
            points: pts,
            closed: false,
            width: 1.85,
            color,
        }
    };

    dl.push(plot_channel(&curves.red, Rgba8::RED_CH));
    dl.push(plot_channel(&curves.green, Rgba8::GREEN_CH));
    dl.push(plot_channel(&curves.blue, Rgba8::BLUE_CH));

    dl.push(DrawOp::DrawText {
        x: pad_l + 6.0,
        y: pad_t + 10.0,
        text: "R / G / B TRC".to_owned(),
        size: 9.5,
        color: pal.text_muted,
        align: TextAlign::Left,
    });
    dl
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_rgb_trc_curves_for_light_and_dark_themes() {
        let curves = TrcCurves::identity(64);
        let dark = build_trc_plot(400.0, 220.0, &curves);
        let light = build_trc_plot_themed(400.0, 220.0, &curves, ChartTheme::Light);
        assert_eq!(dark.ops.len(), light.ops.len());
        let polylines = dark
            .ops
            .iter()
            .filter(|op| matches!(op, DrawOp::StrokePolyline { points, .. } if points.len() == 64))
            .count();
        assert_eq!(polylines, 3);
    }
}
