//! Spectral Power Distribution (380-730 nm) plot generator for spectrophotometers.

use crate::draw_list::{DrawList, DrawOp, Rgba8};

#[derive(Debug, Clone, Copy)]
pub struct SpdSample {
    pub wavelength_nm: f32,
    pub relative_power: f32,
}

pub fn build_spd_plot(width: f32, height: f32, samples: &[SpdSample]) -> DrawList {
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

    let max_power = samples
        .iter()
        .map(|s| s.relative_power)
        .fold(1e-6_f32, f32::max);

    let pts: Vec<(f32, f32)> = samples
        .iter()
        .map(|s| {
            let t = ((s.wavelength_nm - 380.0) / (730.0 - 380.0)).clamp(0.0, 1.0);
            let x = pad + t * pw;
            let y = height - pad - (s.relative_power / max_power).clamp(0.0, 1.0) * ph;
            (x, y)
        })
        .collect();

    if pts.len() >= 2 {
        dl.push(DrawOp::StrokePolyline {
            points: pts,
            closed: false,
            width: 1.75,
            color: Rgba8::NEUTRAL_TEXT,
        });
    }
    dl
}
