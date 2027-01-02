//! Scanner & camera target layout templates (IT8.7/2, IT8.7/1, ColorChecker 24/SG),
//! `.cht` box parser, projective homography mapping, and per-patch variance / dust outlier checks.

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
            Self::It872Reflective => "IT8.7/2 (Reflective, 288 patches)",
            Self::It871Transmissive => "IT8.7/1 (Transmissive Film, 288 patches)",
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
    /// Generates normalized sampling boxes with configurable inner shrink ratio (`0.45..0.95`).
    pub fn build(kind: TargetKind, inner_shrink: f32) -> Self {
        let shrink = inner_shrink.clamp(0.45, 0.95);
        let inset = 0.5 * (1.0 - shrink);
        match kind {
            TargetKind::It872Reflective | TargetKind::It871Transmissive => {
                // IT8.7: 12 rows x 22 cols (upper 84% height) + 24-step grayscale ramp (bottom 12%)
                let cols = 22;
                let rows = 12;
                let mut boxes = Vec::with_capacity(cols * rows + 24);
                let upper_h = 0.84_f32;
                for r in 0..rows {
                    let row_ch = (b'A' + r as u8) as char;
                    for c in 0..cols {
                        let u0 = (c as f32 + inset) / cols as f32;
                        let u1 = (c as f32 + 1.0 - inset) / cols as f32;
                        let v0 = ((r as f32 + inset) / rows as f32) * upper_h;
                        let v1 = ((r as f32 + 1.0 - inset) / rows as f32) * upper_h;
                        boxes.push(PatchBox {
                            id: format!("{row_ch}{:02}", c + 1),
                            u0,
                            v0,
                            u1,
                            v1,
                        });
                    }
                }
                let gs_v0 = 0.88 + 0.12 * inset;
                let gs_v1 = 1.0 - 0.12 * inset;
                for c in 0..24 {
                    let u0 = (c as f32 + inset) / 24.0;
                    let u1 = (c as f32 + 1.0 - inset) / 24.0;
                    boxes.push(PatchBox {
                        id: format!("GS{:02}", c + 1),
                        u0,
                        v0: gs_v0,
                        u1,
                        v1: gs_v1,
                    });
                }
                Self {
                    kind,
                    cols,
                    rows: rows + 1,
                    boxes,
                }
            }
            TargetKind::ColorChecker24 | TargetKind::ColorCheckerSg => {
                let (cols, rows) = match kind {
                    TargetKind::ColorChecker24 => (6, 4),
                    _ => (14, 10),
                };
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
    }

    /// Parses patch box definitions from an ArgyllCMS `.cht` chart description file.
    pub fn from_cht_text(kind: TargetKind, cht_text: &str, inner_shrink: f32) -> Option<Self> {
        let mut expected_w = 0.0_f32;
        let mut expected_h = 0.0_f32;
        let mut raw_boxes: Vec<(String, f32, f32, f32, f32)> = Vec::new();
        let mut in_boxes = false;
        for line in cht_text.lines().map(str::trim) {
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if line.starts_with("EXPECTED ") {
                let nums: Vec<f32> = line
                    .split_whitespace()
                    .skip(1)
                    .filter_map(|t| t.parse::<f32>().ok())
                    .collect();
                if nums.len() >= 4 {
                    expected_w = nums[2].max(1.0);
                    expected_h = nums[3].max(1.0);
                }
            } else if line.starts_with("BOXES ") {
                in_boxes = true;
            } else if in_boxes {
                let parts: Vec<&str> = line.split_whitespace().collect();
                if parts.len() >= 5
                    && let (Ok(x), Ok(y), Ok(w), Ok(h)) = (
                        parts[1].parse::<f32>(),
                        parts[2].parse::<f32>(),
                        parts[3].parse::<f32>(),
                        parts[4].parse::<f32>(),
                    )
                {
                    raw_boxes.push((parts[0].to_owned(), x, y, w, h));
                    expected_w = expected_w.max(x + w);
                    expected_h = expected_h.max(y + h);
                }
            }
        }
        if raw_boxes.is_empty() || expected_w <= 0.0 || expected_h <= 0.0 {
            return None;
        }
        let shrink = inner_shrink.clamp(0.45, 0.95);
        let boxes: Vec<PatchBox> = raw_boxes
            .into_iter()
            .map(|(id, x, y, w, h)| {
                let cx = (x + w * 0.5) / expected_w;
                let cy = (y + h * 0.5) / expected_h;
                let hw = (w * 0.5 * shrink) / expected_w;
                let hh = (h * 0.5 * shrink) / expected_h;
                PatchBox {
                    id,
                    u0: (cx - hw).clamp(0.0, 1.0),
                    v0: (cy - hh).clamp(0.0, 1.0),
                    u1: (cx + hw).clamp(0.0, 1.0),
                    v1: (cy + hh).clamp(0.0, 1.0),
                }
            })
            .collect();
        let n = boxes.len();
        Some(Self {
            kind,
            cols: n,
            rows: 1,
            boxes,
        })
    }
}

/// 3x3 projective homography mapping unit square `(0,0),(1,0),(1,1),(0,1)` to arbitrary quad.
#[derive(Debug, Clone, Copy)]
pub struct Homography2D {
    pub h: [f64; 9],
}

impl Homography2D {
    /// Solves the exact projective transform mapping unit square `[TL, TR, BR, BL]` to `quad`.
    pub fn unit_square_to_quad(quad: [(f32, f32); 4]) -> Option<Self> {
        let (x0, y0) = (f64::from(quad[0].0), f64::from(quad[0].1));
        let (x1, y1) = (f64::from(quad[1].0), f64::from(quad[1].1));
        let (x2, y2) = (f64::from(quad[2].0), f64::from(quad[2].1));
        let (x3, y3) = (f64::from(quad[3].0), f64::from(quad[3].1));

        let dx1 = x1 - x2;
        let dx2 = x3 - x2;
        let dx3 = x0 - x1 + x2 - x3;
        let dy1 = y1 - y2;
        let dy2 = y3 - y2;
        let dy3 = y0 - y1 + y2 - y3;

        let denom = dx1 * dy2 - dx2 * dy1;
        if denom.abs() <= 1e-12 {
            return None;
        }
        let g = (dx3 * dy2 - dx2 * dy3) / denom;
        let h_val = (dx1 * dy3 - dx3 * dy1) / denom;
        let a = x1 - x0 + g * x1;
        let b = x3 - x0 + h_val * x3;
        let c = x0;
        let d = y1 - y0 + g * y1;
        let e = y3 - y0 + h_val * y3;
        let f = y0;
        Some(Self {
            h: [a, b, c, d, e, f, g, h_val, 1.0],
        })
    }

    pub fn project(&self, u: f32, v: f32) -> (f32, f32) {
        let (u, v) = (f64::from(u), f64::from(v));
        let w = self.h[6] * u + self.h[7] * v + self.h[8];
        if w.abs() <= 1e-12 {
            return (0.0, 0.0);
        }
        let x = (self.h[0] * u + self.h[1] * v + self.h[2]) / w;
        let y = (self.h[3] * u + self.h[4] * v + self.h[5]) / w;
        (x as f32, y as f32)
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
    detect_patch_outliers_in_quad(
        template,
        [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)],
        rgb16,
        img_w,
        img_h,
        variance_threshold_pct,
    )
}

/// Checks sampled inner boxes projected through the user-aligned 4-corner fiducial quad `[TL, TR, BR, BL]`
/// using exact projective homography (falls back to bilinear only if degenerate).
pub fn detect_patch_outliers_in_quad(
    template: &TargetTemplate,
    corners_norm: [(f32, f32); 4],
    rgb16: &[u16],
    img_w: u32,
    img_h: u32,
    variance_threshold_pct: f32,
) -> Vec<PatchOutlier> {
    let mut outliers = Vec::new();
    if img_w == 0 || img_h == 0 || rgb16.len() < (img_w as usize * img_h as usize * 3) {
        return outliers;
    }

    let homography = Homography2D::unit_square_to_quad(corners_norm);
    let proj = |u: f32, v: f32| -> (f32, f32) {
        if let Some(h) = &homography {
            h.project(u, v)
        } else {
            let top_x = corners_norm[0].0 + (corners_norm[1].0 - corners_norm[0].0) * u;
            let top_y = corners_norm[0].1 + (corners_norm[1].1 - corners_norm[0].1) * u;
            let bot_x = corners_norm[3].0 + (corners_norm[2].0 - corners_norm[3].0) * u;
            let bot_y = corners_norm[3].1 + (corners_norm[2].1 - corners_norm[3].1) * u;
            (top_x + (bot_x - top_x) * v, top_y + (bot_y - top_y) * v)
        }
    };

    for b in &template.boxes {
        let mut count = 0_u64;
        let mut sum = 0.0_f64;
        let mut sum_sq = 0.0_f64;
        let mut clipped = false;

        let samples = 6_u32;
        for sy in 0..samples {
            let fv = b.v0 + (b.v1 - b.v0) * ((sy as f32 + 0.5) / samples as f32);
            for sx in 0..samples {
                let fu = b.u0 + (b.u1 - b.u0) * ((sx as f32 + 0.5) / samples as f32);
                let (pu, pv) = proj(fu, fv);
                let px = ((pu.clamp(0.0, 1.0) * (img_w - 1) as f32).round() as u32).min(img_w - 1);
                let py = ((pv.clamp(0.0, 1.0) * (img_h - 1) as f32).round() as u32).min(img_h - 1);
                let idx = ((py as usize) * (img_w as usize) + (px as usize)) * 3;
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
            }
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
