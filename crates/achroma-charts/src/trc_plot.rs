//! 1D VCGT / Tone Response Curve (TRC) plot generator.

use crate::draw_list::{DrawList, DrawOp, Rgba8};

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
    let mut dl = DrawList::new(width, height);
    let pad = 16.0_f32;
    let pw = (width - pad * 2.0).max(1.0);
    let ph = (height - pad * 2.0).max(1.0);

    dl.push(DrawOp::FillRect {
        x: 0.0,
        y: 0.0,
        w: width,
        h: height,
        color: Rgba8::NEUTRAL_BG,
    });

    // Identity diagonal reference
    dl.push(DrawOp::StrokePolyline {
        points: vec![(pad, height - pad), (width - pad, pad)],
        closed: false,
        width: 1.0,
        color: Rgba8::NEUTRAL_GRID,
    });

    let plot_channel = |vals: &[f32], color: Rgba8| {
        let denom = vals.len().saturating_sub(1).max(1) as f32;
        let pts = vals
            .iter()
            .enumerate()
            .map(|(i, &v)| {
                let x = pad + (i as f32 / denom) * pw;
                let y = height - pad - v.clamp(0.0, 1.0) * ph;
                (x, y)
            })
            .collect();
        DrawOp::StrokePolyline {
            points: pts,
            closed: false,
            width: 1.75,
            color,
        }
    };

    dl.push(plot_channel(&curves.red, Rgba8::RED_CH));
    dl.push(plot_channel(&curves.green, Rgba8::GREEN_CH));
    dl.push(plot_channel(&curves.blue, Rgba8::BLUE_CH));
    dl
}
