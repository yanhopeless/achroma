//! Spectral Power Distribution (380-730 nm) plot generator with wavelength-colored
//! rainbow spectrum bars, adaptive Light/Dark theme, and 400/500/600/700 nm ticks.

use crate::draw_list::{ChartTheme, DrawList, DrawOp, Rgba8, TextAlign};

#[derive(Debug, Clone, Copy)]
pub struct SpdSample {
    pub wavelength_nm: f32,
    pub relative_power: f32,
}

pub fn build_spd_plot(width: f32, height: f32, samples: &[SpdSample]) -> DrawList {
    build_spd_plot_themed(width, height, samples, ChartTheme::Dark)
}

pub fn build_spd_plot_themed(
    width: f32,
    height: f32,
    samples: &[SpdSample],
    theme: ChartTheme,
) -> DrawList {
    let pal = theme.palette();
    let mut dl = DrawList::new(width, height);
    let pad_l = 16.0_f32;
    let pad_r = 14.0_f32;
    let pad_t = 14.0_f32;
    let pad_b = 22.0_f32;
    let pw = (width - pad_l - pad_r).max(1.0);
    let ph = (height - pad_t - pad_b).max(1.0);

    dl.fill_background(pal);

    // Wavelength vertical grid & ticks (400, 500, 600, 700 nm)
    for nm in [400.0_f32, 500.0, 600.0, 700.0] {
        let t = (nm - 380.0) / (730.0 - 380.0);
        let gx = pad_l + t * pw;
        dl.push(DrawOp::StrokePolyline {
            points: vec![(gx, pad_t), (gx, height - pad_b)],
            closed: false,
            width: 1.0,
            color: pal.grid,
        });
        dl.push(DrawOp::DrawText {
            x: gx,
            y: height - 6.0,
            text: format!("{}nm", nm as u32),
            size: 9.5,
            color: pal.text_muted,
            align: TextAlign::Center,
        });
    }

    if samples.len() < 2 {
        return dl;
    }

    let max_power = samples
        .iter()
        .map(|s| s.relative_power)
        .fold(1e-6_f32, f32::max);

    // Interpolate 48 narrow visible-spectrum rainbow columns under the SPD curve
    let base_y = height - pad_b;
    let cols = 48_usize;
    let col_w = pw / cols as f32;
    for i in 0..cols {
        let t = (i as f32 + 0.5) / cols as f32;
        let nm = 380.0 + t * (730.0 - 380.0);
        let p = sample_spd_linear(samples, nm) / max_power;
        let bar_h = (p.clamp(0.0, 1.0) * ph).max(1.0);
        let c = wavelength_to_rgba(
            nm,
            if theme == ChartTheme::Light {
                0x88
            } else {
                0xAA
            },
        );
        dl.push(DrawOp::FillRect {
            x: pad_l + i as f32 * col_w,
            y: base_y - bar_h,
            w: (col_w + 0.5).max(1.0),
            h: bar_h,
            color: c,
        });
    }

    let pts: Vec<(f32, f32)> = samples
        .iter()
        .map(|s| {
            let t = ((s.wavelength_nm - 380.0) / (730.0 - 380.0)).clamp(0.0, 1.0);
            let x = pad_l + t * pw;
            let y = base_y - (s.relative_power / max_power).clamp(0.0, 1.0) * ph;
            (x, y)
        })
        .collect();

    dl.push(DrawOp::StrokePolyline {
        points: pts,
        closed: false,
        width: 1.8,
        color: pal.primary_stroke,
    });
    dl
}

fn sample_spd_linear(samples: &[SpdSample], nm: f32) -> f32 {
    if nm <= samples[0].wavelength_nm {
        return samples[0].relative_power;
    }
    for win in samples.windows(2) {
        let a = win[0];
        let b = win[1];
        if nm >= a.wavelength_nm && nm <= b.wavelength_nm {
            let span = (b.wavelength_nm - a.wavelength_nm).max(1e-3);
            let f = (nm - a.wavelength_nm) / span;
            return a.relative_power + (b.relative_power - a.relative_power) * f;
        }
    }
    samples.last().map(|s| s.relative_power).unwrap_or(0.0)
}

/// Bruton's visible wavelength (380–730 nm) approximate sRGB mapping.
fn wavelength_to_rgba(wl: f32, alpha: u8) -> Rgba8 {
    let (r, g, b) = if wl < 440.0 {
        (-(wl - 440.0) / (440.0 - 380.0), 0.0, 1.0)
    } else if wl < 490.0 {
        (0.0, (wl - 440.0) / (490.0 - 440.0), 1.0)
    } else if wl < 510.0 {
        (0.0, 1.0, -(wl - 510.0) / (510.0 - 490.0))
    } else if wl < 580.0 {
        ((wl - 510.0) / (580.0 - 510.0), 1.0, 0.0)
    } else if wl < 645.0 {
        (1.0, -(wl - 645.0) / (645.0 - 580.0), 0.0)
    } else {
        (1.0, 0.0, 0.0)
    };
    let factor = if wl < 420.0 {
        0.35 + 0.65 * (wl - 380.0) / 40.0
    } else if wl > 680.0 {
        0.35 + 0.65 * (730.0 - wl) / 50.0
    } else {
        1.0
    };
    let to_u8 = |v: f32| ((v * factor).clamp(0.0, 1.0).powf(0.8) * 255.0).round() as u8;
    Rgba8::new(to_u8(r), to_u8(g), to_u8(b), alpha)
}
