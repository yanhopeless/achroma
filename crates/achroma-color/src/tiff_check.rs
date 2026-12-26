//! Pre-flight image quality checks for 16-bit scanner / camera target captures.

use serde::{Deserialize, Serialize};
use std::io::Cursor;
use thiserror::Error;
use tiff::decoder::{Decoder, DecodingResult};
use tiff::tags::Tag;

#[derive(Debug, Error)]
pub enum TiffAuditError {
    #[error("TIFF decode failed: {0}")]
    Decode(#[from] tiff::TiffError),
    #[error("unsupported pixel layout")]
    UnsupportedLayout,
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

/// Inspects a TIFF scan for bit depth, unexpected embedded ICC tag (34675), and clipping.
pub fn audit_tiff_bytes(bytes: &[u8]) -> Result<ScannerImageAudit, TiffAuditError> {
    let mut decoder = Decoder::new(Cursor::new(bytes))?;
    let (width, height) = decoder.dimensions()?;
    let has_embedded_icc = decoder.find_tag(Tag::Unknown(34675))?.is_some();

    let (bits_per_sample, clipped, crushed) = match decoder.read_image()? {
        DecodingResult::U16(buf) => {
            let mut clipped = 0_u64;
            let mut crushed = 0_u64;
            for px in buf.as_chunks::<3>().0 {
                if px[0] >= 65500 && px[1] >= 65500 && px[2] >= 65500 {
                    clipped += 1;
                }
                if px[0] <= 16 && px[1] <= 16 && px[2] <= 16 {
                    crushed += 1;
                }
            }
            (16, clipped, crushed)
        }
        DecodingResult::U8(buf) => {
            let mut clipped = 0_u64;
            let mut crushed = 0_u64;
            for px in buf.as_chunks::<3>().0 {
                if px[0] >= 254 && px[1] >= 254 && px[2] >= 254 {
                    clipped += 1;
                }
                if px[0] <= 1 && px[1] <= 1 && px[2] <= 1 {
                    crushed += 1;
                }
            }
            (8, clipped, crushed)
        }
        _ => return Err(TiffAuditError::UnsupportedLayout),
    };

    Ok(ScannerImageAudit {
        width,
        height,
        bits_per_sample,
        has_embedded_icc,
        clipped_highlight_pixels: clipped,
        crushed_shadow_pixels: crushed,
        total_pixels: u64::from(width) * u64::from(height),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use tiff::encoder::TiffEncoder;
    use tiff::encoder::colortype::RGB16;

    #[test]
    fn audits_16bit_rgb_tiff_and_detects_clipping() {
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

        let audit = audit_tiff_bytes(&raw).unwrap();
        assert_eq!(audit.width, 2);
        assert_eq!(audit.height, 2);
        assert!(audit.is_16bit());
        assert!(!audit.has_embedded_icc);
        assert_eq!(audit.clipped_highlight_pixels, 1);
        assert_eq!(audit.crushed_shadow_pixels, 1);
    }
}
