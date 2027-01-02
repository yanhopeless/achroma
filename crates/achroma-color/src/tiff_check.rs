//! Pre-flight image quality checks, 16-bit RGB decoding with mipmap pyramid,
//! memory-bounded guards, and projective quad rectification for `scanin`.

use crate::target_cht::Homography2D;
use serde::{Deserialize, Serialize};
use std::io::Cursor;
use thiserror::Error;
use tiff::decoder::{Decoder, DecodingResult};
use tiff::encoder::TiffEncoder;
use tiff::encoder::colortype::RGB16;
use tiff::tags::Tag;

/// Maximum input TIFF file size accepted (128 MiB) to prevent OOM on adversarial inputs.
pub const MAX_TIFF_INPUT_BYTES: usize = 128 * 1024 * 1024;
/// Maximum decoded pixel count accepted (64 megapixels).
pub const MAX_TIFF_PIXELS: u64 = 64_000_000;

#[derive(Debug, Error)]
pub enum TiffAuditError {
    #[error("TIFF decode failed: {0}")]
    Decode(#[from] tiff::TiffError),
    #[error("unsupported pixel layout")]
    UnsupportedLayout,
    #[error("TIFF exceeds safety cap ({0})")]
    ImageTooLarge(String),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScannerImageAudit {
    pub width: u32,
    pub height: u32,
    pub bits_per_sample: u8,
    pub has_embedded_icc: bool,
    pub clipped_highlight_pixels: u64,
    pub crushed_shadow_pixels: u64,
    pub total_pixels: u64,
}

impl ScannerImageAudit {
    pub fn is_16bit(&self) -> bool {
        self.bits_per_sample == 16
    }

    pub fn highlight_clip_ratio(&self) -> f64 {
        if self.total_pixels == 0 {
            0.0
        } else {
            self.clipped_highlight_pixels as f64 / self.total_pixels as f64
        }
    }
}

/// Decoded 16-bit RGB image with a precomputed 1/4-resolution mip level for instant interactive zoom/pan.
#[derive(Debug, Clone)]
pub struct Decoded16BitImage {
    pub label: String,
    pub width: u32,
    pub height: u32,
    pub rgb16: Vec<u16>,
    pub mip_width: u32,
    pub mip_height: u32,
    pub mip_rgb16: Vec<u16>,
    pub audit: ScannerImageAudit,
}

impl Decoded16BitImage {
    pub fn from_rgb16(
        label: String,
        width: u32,
        height: u32,
        rgb16: Vec<u16>,
        audit: ScannerImageAudit,
    ) -> Self {
        let (mip_w, mip_h, mip_rgb16) = build_quarter_mip(&rgb16, width, height);
        Self {
            label,
            width,
            height,
            rgb16,
            mip_width: mip_w,
            mip_height: mip_h,
            mip_rgb16,
            audit,
        }
    }
}

fn build_quarter_mip(src: &[u16], w: u32, h: u32) -> (u32, u32, Vec<u16>) {
    if w <= 640 && h <= 640 {
        return (w, h, src.to_vec());
    }
    let mw = (w / 4).max(1);
    let mh = (h / 4).max(1);
    let mut out = vec![0_u16; (mw as usize) * (mh as usize) * 3];
    for my in 0..mh {
        let sy = (my * 4).min(h - 1);
        for mx in 0..mw {
            let sx = (mx * 4).min(w - 1);
            let s_idx = ((sy as usize) * (w as usize) + (sx as usize)) * 3;
            let d_idx = ((my as usize) * (mw as usize) + (mx as usize)) * 3;
            if s_idx + 2 < src.len() {
                out[d_idx] = src[s_idx];
                out[d_idx + 1] = src[s_idx + 1];
                out[d_idx + 2] = src[s_idx + 2];
            }
        }
    }
    (mw, mh, out)
}

/// Decodes a 16-bit or 8-bit RGB/RGBA/Gray TIFF into normalized 16-bit RGB plus pre-flight audit.
pub fn decode_16bit_tiff_bytes(
    label: impl Into<String>,
    bytes: &[u8],
) -> Result<Decoded16BitImage, TiffAuditError> {
    use tiff::ColorType;
    if bytes.len() > MAX_TIFF_INPUT_BYTES {
        return Err(TiffAuditError::ImageTooLarge(format!(
            "{} bytes > {} MiB limit",
            bytes.len(),
            MAX_TIFF_INPUT_BYTES / (1024 * 1024)
        )));
    }
    let mut decoder = Decoder::new(Cursor::new(bytes))?;
    let (width, height) = decoder.dimensions()?;
    let pixel_count_u64 = u64::from(width).saturating_mul(u64::from(height));
    if pixel_count_u64 == 0 || pixel_count_u64 > MAX_TIFF_PIXELS {
        return Err(TiffAuditError::ImageTooLarge(format!(
            "{width}x{height} ({pixel_count_u64} px > {MAX_TIFF_PIXELS} px limit)"
        )));
    }
    let color_type = decoder.colortype()?;
    let has_embedded_icc = decoder.find_tag(Tag::Unknown(34675))?.is_some();
    let channels: usize = match color_type {
        ColorType::RGB(_) => 3,
        ColorType::RGBA(_) => 4,
        ColorType::Gray(_) => 1,
        ColorType::GrayA(_) => 2,
        _ => return Err(TiffAuditError::UnsupportedLayout),
    };
    let pixel_count = (width as usize)
        .checked_mul(height as usize)
        .ok_or(TiffAuditError::UnsupportedLayout)?;

    let (bits_per_sample, rgb16, clipped, crushed) = match decoder.read_image()? {
        DecodingResult::U16(buf) => {
            let mut out = Vec::with_capacity(pixel_count * 3);
            let mut clipped = 0_u64;
            let mut crushed = 0_u64;
            for px in buf.chunks_exact(channels).take(pixel_count) {
                let (r, g, b) = match channels {
                    1 | 2 => (px[0], px[0], px[0]),
                    _ => (px[0], px[1], px[2]),
                };
                if r >= 65500 && g >= 65500 && b >= 65500 {
                    clipped += 1;
                }
                if r <= 16 && g <= 16 && b <= 16 {
                    crushed += 1;
                }
                out.push(r);
                out.push(g);
                out.push(b);
            }
            (16_u8, out, clipped, crushed)
        }
        DecodingResult::U8(buf) => {
            let mut out = Vec::with_capacity(pixel_count * 3);
            let mut clipped = 0_u64;
            let mut crushed = 0_u64;
            for px in buf.chunks_exact(channels).take(pixel_count) {
                let (r8, g8, b8) = match channels {
                    1 | 2 => (px[0], px[0], px[0]),
                    _ => (px[0], px[1], px[2]),
                };
                if r8 >= 254 && g8 >= 254 && b8 >= 254 {
                    clipped += 1;
                }
                if r8 <= 1 && g8 <= 1 && b8 <= 1 {
                    crushed += 1;
                }
                out.push(u16::from(r8) * 257);
                out.push(u16::from(g8) * 257);
                out.push(u16::from(b8) * 257);
            }
            (8_u8, out, clipped, crushed)
        }
        _ => return Err(TiffAuditError::UnsupportedLayout),
    };

    let audit = ScannerImageAudit {
        width,
        height,
        bits_per_sample,
        has_embedded_icc,
        clipped_highlight_pixels: clipped,
        crushed_shadow_pixels: crushed,
        total_pixels: u64::from(width) * u64::from(height),
    };
    Ok(Decoded16BitImage::from_rgb16(
        label.into(),
        width,
        height,
        rgb16,
        audit,
    ))
}

/// Inspects a TIFF scan for bit depth, unexpected embedded ICC tag (34675), and clipping.
pub fn audit_tiff_bytes(bytes: &[u8]) -> Result<ScannerImageAudit, TiffAuditError> {
    Ok(decode_16bit_tiff_bytes("scan.tif", bytes)?.audit)
}

/// Perspective-rectifies the user-aligned 4-corner fiducial quad `[TL, TR, BR, BL]` into a
/// clean untagged 16-bit RGB TIFF (with small border margin for Argyll `scanin` fiducial lock).
pub fn rectify_quad_to_16bit_tiff(
    img: &Decoded16BitImage,
    corners_norm: [(f32, f32); 4],
    margin_ratio: f32,
) -> Result<Vec<u8>, TiffAuditError> {
    let homography =
        Homography2D::unit_square_to_quad(corners_norm).ok_or(TiffAuditError::UnsupportedLayout)?;
    // Preserve native crop resolution while keeping output bounded for fast scanin processing
    let est_w = (((corners_norm[1].0 - corners_norm[0].0)
        .hypot(corners_norm[1].1 - corners_norm[0].1))
        * img.width as f32)
        .round()
        .clamp(400.0, 4096.0) as u32;
    let est_h = (((corners_norm[3].0 - corners_norm[0].0)
        .hypot(corners_norm[3].1 - corners_norm[0].1))
        * img.height as f32)
        .round()
        .clamp(300.0, 4096.0) as u32;
    let m = margin_ratio.clamp(0.0, 0.15);
    let mut out = vec![0_u16; (est_w as usize) * (est_h as usize) * 3];
    let sw = img.width.saturating_sub(1) as f32;
    let sh = img.height.saturating_sub(1) as f32;
    let denom_w = est_w.saturating_sub(1).max(1) as f32;
    let denom_h = est_h.saturating_sub(1).max(1) as f32;

    for y in 0..est_h {
        let v = -m + (1.0 + 2.0 * m) * (y as f32 / denom_h);
        for x in 0..est_w {
            let u = -m + (1.0 + 2.0 * m) * (x as f32 / denom_w);
            let (pu, pv) = homography.project(u, v);
            let fx = (pu * sw).clamp(0.0, sw);
            let fy = (pv * sh).clamp(0.0, sh);
            let x0 = fx.floor() as u32;
            let y0 = fy.floor() as u32;
            let x1 = (x0 + 1).min(img.width - 1);
            let y1 = (y0 + 1).min(img.height - 1);
            let tx = fx - x0 as f32;
            let ty = fy - y0 as f32;

            let i00 = ((y0 as usize) * (img.width as usize) + (x0 as usize)) * 3;
            let i10 = ((y0 as usize) * (img.width as usize) + (x1 as usize)) * 3;
            let i01 = ((y1 as usize) * (img.width as usize) + (x0 as usize)) * 3;
            let i11 = ((y1 as usize) * (img.width as usize) + (x1 as usize)) * 3;
            let dst = ((y as usize) * (est_w as usize) + (x as usize)) * 3;
            for ch in 0..3 {
                let top = f32::from(img.rgb16[i00 + ch]) * (1.0 - tx)
                    + f32::from(img.rgb16[i10 + ch]) * tx;
                let bot = f32::from(img.rgb16[i01 + ch]) * (1.0 - tx)
                    + f32::from(img.rgb16[i11 + ch]) * tx;
                out[dst + ch] = (top * (1.0 - ty) + bot * ty).round().clamp(0.0, 65535.0) as u16;
            }
        }
    }

    let mut encoded = Vec::new();
    let mut enc = TiffEncoder::new(Cursor::new(&mut encoded))?;
    enc.write_image::<RGB16>(est_w, est_h, &out)?;
    Ok(encoded)
}

/// Synthesizes a clean 16-bit IT8-like reference target in memory so the interactive
/// viewport, 4-corner drag, and 2.5x loupe work immediately before a user opens a disk TIFF.
pub fn synthesize_demo_target_16bit(width: u32, height: u32) -> Decoded16BitImage {
    let w = width.max(240);
    let h = height.max(160);
    let mut rgb16 = vec![6200_u16; (w as usize) * (h as usize) * 3];

    let cols = 12_u32;
    let rows = 8_u32;
    let margin_x = w / 16;
    let margin_y = h / 14;
    let inner_w = w - margin_x * 2;
    let inner_h = h - margin_y * 2;
    let cw = (inner_w / cols).max(4);
    let ch = (inner_h / rows).max(4);

    for r in 0..rows {
        for c in 0..cols {
            let (pr, pg, pb) = if r == rows - 1 {
                // Bottom grayscale ramp (GS01..GS12)
                let g = ((c * 58000) / cols.saturating_sub(1).max(1) + 4000) as u16;
                (g, g, g)
            } else {
                let red = ((c * 52000) / cols.saturating_sub(1).max(1) + 7000) as u16;
                let green = ((r * 48000) / rows.saturating_sub(1).max(1) + 8000) as u16;
                let blue = ((((cols - 1 - c) + r) * 38000) / (cols + rows) + 9000) as u16;
                (red, green, blue)
            };

            let x0 = margin_x + c * cw + 2;
            let y0 = margin_y + r * ch + 2;
            let x1 = (margin_x + (c + 1) * cw).saturating_sub(2).min(w);
            let y1 = (margin_y + (r + 1) * ch).saturating_sub(2).min(h);
            for y in y0..y1 {
                for x in x0..x1 {
                    let idx = ((y as usize) * (w as usize) + (x as usize)) * 3;
                    rgb16[idx] = pr;
                    rgb16[idx + 1] = pg;
                    rgb16[idx + 2] = pb;
                }
            }
        }
    }

    // Draw high-contrast white fiducial crosshairs near the 4 target corners for loupe alignment
    let corners = [
        (margin_x, margin_y),
        (w - margin_x, margin_y),
        (w - margin_x, h - margin_y),
        (margin_x, h - margin_y),
    ];
    for (cx, cy) in corners {
        for d in -8_i32..=8 {
            let x = (cx as i32 + d).clamp(0, w as i32 - 1) as u32;
            let y = (cy as i32 + d).clamp(0, h as i32 - 1) as u32;
            let idx_h = ((cy as usize) * (w as usize) + (x as usize)) * 3;
            let idx_v = ((y as usize) * (w as usize) + (cx as usize)) * 3;
            for idx in [idx_h, idx_v] {
                rgb16[idx] = 61000;
                rgb16[idx + 1] = 61000;
                rgb16[idx + 2] = 61000;
            }
        }
    }

    let audit = ScannerImageAudit {
        width: w,
        height: h,
        bits_per_sample: 16,
        has_embedded_icc: false,
        clipped_highlight_pixels: 0,
        crushed_shadow_pixels: 0,
        total_pixels: u64::from(w) * u64::from(h),
    };
    Decoded16BitImage::from_rgb16("Sample_IT8_16bit_Linear.tif".to_owned(), w, h, rgb16, audit)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tiff::encoder::TiffEncoder;
    use tiff::encoder::colortype::RGB16;

    #[test]
    fn audits_and_decodes_16bit_rgb_tiff_and_detects_clipping() {
        let mut raw = Vec::new();
        {
            let mut enc = TiffEncoder::new(Cursor::new(&mut raw)).unwrap();
            let pixels: [u16; 12] = [
                65535, 65535, 65535, // clipped
                32000, 31000, 30000, // normal
                12000, 12500, 13000, // normal
                0, 0, 0, // crushed
            ];
            enc.write_image::<RGB16>(2, 2, &pixels).unwrap();
        }

        let decoded = decode_16bit_tiff_bytes("clip_test.tif", &raw).unwrap();
        assert_eq!(decoded.width, 2);
        assert_eq!(decoded.height, 2);
        assert!(decoded.audit.is_16bit());
        assert!(!decoded.audit.has_embedded_icc);
        assert_eq!(decoded.audit.clipped_highlight_pixels, 1);
        assert_eq!(decoded.audit.crushed_shadow_pixels, 1);
    }

    #[test]
    fn synthesizes_demo_16bit_target() {
        let img = synthesize_demo_target_16bit(720, 480);
        assert_eq!(img.rgb16.len(), 720 * 480 * 3);
        assert!(img.audit.is_16bit());

        // Perspective-rectify a slight skewed quad and ensure valid 16-bit RGB TIFF is produced
        let rect_bytes = rectify_quad_to_16bit_tiff(
            &img,
            [(0.06, 0.08), (0.94, 0.07), (0.93, 0.92), (0.07, 0.93)],
            0.03,
        )
        .unwrap();
        let decoded = decode_16bit_tiff_bytes("rectified.tif", &rect_bytes).unwrap();
        assert!(decoded.audit.is_16bit());
        assert!(!decoded.audit.has_embedded_icc);
        assert!(decoded.width >= 400 && decoded.height >= 300);
    }
}
