//! Scanner & camera target layout templates (IT8.7/2, IT8.7/1, ColorChecker 24/SG)
//! and per-patch variance / dust outlier checks on 16-bit RGB buffers.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TargetKind {
    It872Reflective,
    It871Transmissive,
    ColorChecker24,
    ColorCheckerSg,
}

impl TargetKind {
    pub fn label(self) -> &'static str {
        match self {
            Self::It872Reflective => "IT8.7/2 (Reflective, 264 patches)",
            Self::It871Transmissive => "IT8.7/1 (Transmissive Film, 264 patches)",
            Self::ColorChecker24 => "ColorChecker Classic 24",
            Self::ColorCheckerSg => "ColorChecker Digital SG (140 patches)",
        }
    }

    pub fn cht_filename(self) -> &'static str {
        match self {
            Self::It872Reflective | Self::It871Transmissive => "it8.cht",
            Self::ColorChecker24 => "ColorChecker.cht",
            Self::ColorCheckerSg => "ColorCheckerSG.cht",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PatchBox {
    pub id: String,
    /// Normalized `[0, 1]` rectangle inside the fiducial quad.
    pub u0: f32,
    pub v0: f32,
    pub u1: f32,
    pub v1: f32,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TargetTemplate {
    pub kind: TargetKind,
    pub cols: usize,
    pub rows: usize,
    pub boxes: Vec<PatchBox>,
}

impl TargetTemplate {
    /// Generates normalized sampling boxes with configurable inner shrink ratio (`0.50..0.95`).
    pub fn build(kind: TargetKind, inner_shrink: f32) -> Self {
        let (cols, rows) = match kind {
            TargetKind::It872Reflective | TargetKind::It871Transmissive => (22, 12),
            TargetKind::ColorChecker24 => (6, 4),
            TargetKind::ColorCheckerSg => (14, 10),
        };
        let shrink = inner_shrink.clamp(0.45, 0.95);
        let inset = 0.5 * (1.0 - shrink);
        let mut boxes = Vec::with_capacity(cols * rows);

        for r in 0..rows {
            let row_ch = (b'A' + (r as u8 % 26)) as char;
            for c in 0..cols {
                let u0 = (c as f32 + inset) / cols as f32;
                let u1 = (c as f32 + 1.0 - inset) / cols as f32;
                let v0 = (r as f32 + inset) / rows as f32;
                let v1 = (r as f32 + 1.0 - inset) / rows as f32;
                boxes.push(PatchBox {
                    id: format!("{row_ch}{:02}", c + 1),
                    u0,
                    v0,
                    u1,
                    v1,
                });
            }
        }
        Self {
            kind,
            cols,
            rows,
            boxes,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PatchOutlier {
    pub patch_id: String,
    pub stddev_pct: f32,
    pub clipped: bool,
}

/// Checks sampled inner boxes against a 16-bit RGB image for dust scratches (high variance) or clipping.
pub fn detect_patch_outliers(
    template: &TargetTemplate,
    rgb16: &[u16],
    img_w: u32,
    img_h: u32,
    variance_threshold_pct: f32,
) -> Vec<PatchOutlier> {
    let mut outliers = Vec::new();
    if img_w == 0 || img_h == 0 || rgb16.len() < (img_w as usize * img_h as usize * 3) {
        return outliers;
    }

    for b in &template.boxes {
        let x0 = ((b.u0 * img_w as f32) as u32).min(img_w - 1);
        let x1 = ((b.u1 * img_w as f32) as u32).clamp(x0 + 1, img_w);
        let y0 = ((b.v0 * img_h as f32) as u32).min(img_h - 1);
        let y1 = ((b.v1 * img_h as f32) as u32).clamp(y0 + 1, img_h);

        let mut count = 0_u64;
        let mut sum = 0.0_f64;
        let mut sum_sq = 0.0_f64;
        let mut clipped = false;

        let step_x = ((x1 - x0) / 8).max(1);
        let step_y = ((y1 - y0) / 8).max(1);
        let mut y = y0;
        while y < y1 {
            let mut x = x0;
            while x < x1 {
                let idx = ((y as usize) * (img_w as usize) + (x as usize)) * 3;
                let r = rgb16[idx];
                let g = rgb16[idx + 1];
                let bl = rgb16[idx + 2];
                if r >= 65500 && g >= 65500 && bl >= 65500 {
                    clipped = true;
                }
                let luma = (0.2126 * f64::from(r) + 0.7152 * f64::from(g) + 0.0722 * f64::from(bl))
                    / 65535.0;
                sum += luma;
                sum_sq += luma * luma;
                count += 1;
                x += step_x;
            }
            y += step_y;
        }

        if count > 1 {
            let mean = sum / count as f64;
            let var = (sum_sq / count as f64 - mean * mean).max(0.0);
            let stddev_pct = (var.sqrt() * 100.0) as f32;
            if clipped || stddev_pct >= variance_threshold_pct {
                outliers.push(PatchOutlier {
                    patch_id: b.id.clone(),
                    stddev_pct,
                    clipped,
                });
            }
        }
    }
    outliers
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flags_dust_scratched_patch_on_uniform_16bit_target() {
        let tmpl = TargetTemplate::build(TargetKind::ColorChecker24, 0.8);
        assert_eq!(tmpl.boxes.len(), 24);

        let w = 240_u32;
        let h = 160_u32;
        let mut img = vec![24000_u16; (w * h * 3) as usize];
        // Inject a bright dust streak in patch A01 (top-left cell)
        for y in 10..24 {
            for x in 10..24 {
                let idx = ((y * w + x) * 3) as usize;
                img[idx] = 65535;
                img[idx + 1] = 65535;
                img[idx + 2] = 65535;
            }
        }
        let outliers = detect_patch_outliers(&tmpl, &img, w, h, 3.0);
        assert!(outliers.iter().any(|o| o.patch_id == "A01" && o.clipped));
    }
}
