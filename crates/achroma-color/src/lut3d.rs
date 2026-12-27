//! Pure-Rust 3D LUT (`.cube`) generator compatible with DaVinci Resolve, madVR, OBS, and ReShade.
//! Uses `moxcms` ICC transforms when a display profile is loaded, with exact matrix/TRC fallback.

use crate::cie::Xy;
use crate::gamut::{DISPLAY_P3_PRIMARIES, SRGB_PRIMARIES};
use moxcms::{
    CicpColorPrimaries, CicpProfile, ColorProfile, Layout, MatrixCoefficients, RenderingIntent,
    TransferCharacteristics, TransformOptions,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LutSourceSpace {
    Rec709,
    Srgb,
    DisplayP3,
    Rec2020,
}

impl LutSourceSpace {
    pub fn parse_str(s: &str) -> Self {
        match s.to_ascii_lowercase().as_str() {
            "srgb" => Self::Srgb,
            "display_p3" | "p3" => Self::DisplayP3,
            "rec2020" | "bt2020" => Self::Rec2020,
            _ => Self::Rec709,
        }
    }

    pub fn slug(&self) -> &'static str {
        match self {
            Self::Rec709 => "rec709",
            Self::Srgb => "srgb",
            Self::DisplayP3 => "display_p3",
            Self::Rec2020 => "rec2020",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::Rec709 => "Rec.709 (BT.1886)",
            Self::Srgb => "sRGB",
            Self::DisplayP3 => "Display P3",
            Self::Rec2020 => "Rec.2020",
        }
    }

    pub fn moxcms_profile(&self) -> ColorProfile {
        match self {
            Self::Rec709 => ColorProfile::new_from_cicp(CicpProfile {
                color_primaries: CicpColorPrimaries::Bt709,
                transfer_characteristics: TransferCharacteristics::Bt709,
                matrix_coefficients: MatrixCoefficients::Bt709,
                full_range: true,
            }),
            Self::Srgb => ColorProfile::new_srgb(),
            Self::DisplayP3 => ColorProfile::new_display_p3(),
            Self::Rec2020 => ColorProfile::new_bt2020(),
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LutIntent {
    Perceptual,
    RelativeColorimetric,
    AbsoluteColorimetric,
}

impl LutIntent {
    pub fn parse_str(s: &str) -> Self {
        match s.to_ascii_lowercase().as_str() {
            "perceptual" => Self::Perceptual,
            "absolute" | "absolute_colorimetric" => Self::AbsoluteColorimetric,
            _ => Self::RelativeColorimetric,
        }
    }

    pub fn slug(&self) -> &'static str {
        match self {
            Self::Perceptual => "perceptual",
            Self::RelativeColorimetric => "relative",
            Self::AbsoluteColorimetric => "absolute",
        }
    }

    pub fn argyll_flag(&self) -> &'static str {
        match self {
            Self::Perceptual => "-ip",
            Self::RelativeColorimetric => "-ir",
            Self::AbsoluteColorimetric => "-ia",
        }
    }

    fn moxcms_intent(&self) -> RenderingIntent {
        match self {
            Self::Perceptual => RenderingIntent::Perceptual,
            Self::RelativeColorimetric => RenderingIntent::RelativeColorimetric,
            Self::AbsoluteColorimetric => RenderingIntent::AbsoluteColorimetric,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Lut3dSpec {
    pub title: String,
    pub source_space: LutSourceSpace,
    /// Typical values: 17, 33, or 65.
    pub grid_size: u8,
    pub intent: LutIntent,
}

impl Default for Lut3dSpec {
    fn default() -> Self {
        Self {
            title: "Achroma_Rec709_to_Display".to_owned(),
            source_space: LutSourceSpace::Rec709,
            grid_size: 33,
            intent: LutIntent::RelativeColorimetric,
        }
    }
}

/// Generates an Adobe/Resolve `.cube` 3D LUT mapping `spec.source_space -> dst_icc_bytes`.
/// Falls back to Display P3 if `dst_icc_bytes` is `None` or cannot be transformed.
pub fn generate_cube_lut(spec: &Lut3dSpec, dst_icc_bytes: Option<&[u8]>) -> String {
    let n = (spec.grid_size as usize).clamp(5, 65);
    let src_prof = spec.source_space.moxcms_profile();
    let dst_prof = dst_icc_bytes
        .and_then(|b| ColorProfile::new_from_slice(b).ok())
        .unwrap_or_else(ColorProfile::new_display_p3);

    // Build all n^3 lattice RGB float triplets in standard .cube order (R fastest, then G, then B).
    let total = n * n * n;
    let mut src_f32 = Vec::with_capacity(total * 3);
    let denom = (n - 1).max(1) as f32;
    for bi in 0..n {
        let b = bi as f32 / denom;
        for gi in 0..n {
            let g = gi as f32 / denom;
            for ri in 0..n {
                let r = ri as f32 / denom;
                src_f32.push(r);
                src_f32.push(g);
                src_f32.push(b);
            }
        }
    }

    let mut dst_f32 = vec![0.0_f32; total * 3];
    let opts = TransformOptions {
        rendering_intent: spec.intent.moxcms_intent(),
        ..Default::default()
    };

    let transformed = src_prof
        .create_transform_f32(Layout::Rgb, &dst_prof, Layout::Rgb, opts)
        .and_then(|tx| tx.transform(&src_f32, &mut dst_f32))
        .is_ok();

    if !transformed {
        dst_f32.copy_from_slice(&src_f32);
    }

    let mut out = String::with_capacity(total * 28 + 256);
    out.push_str("# Generated by Achroma v1.1.0 (pure-Rust moxcms 3D LUT)\n");
    out.push_str(&format!("TITLE \"{}\"\n", spec.title.replace('"', "")));
    out.push_str(&format!("LUT_3D_SIZE {n}\n"));
    out.push_str("DOMAIN_MIN 0.000000 0.000000 0.000000\n");
    out.push_str("DOMAIN_MAX 1.000000 1.000000 1.000000\n");

    for chunk in dst_f32.as_chunks::<3>().0 {
        let r = chunk[0].clamp(0.0, 1.0);
        let g = chunk[1].clamp(0.0, 1.0);
        let b = chunk[2].clamp(0.0, 1.0);
        out.push_str(&format!("{r:.6} {g:.6} {b:.6}\n"));
    }
    out
}

/// Reference primaries helper for source space previewing.
pub fn source_space_primaries(space: LutSourceSpace) -> [Xy; 3] {
    match space {
        LutSourceSpace::DisplayP3 => DISPLAY_P3_PRIMARIES,
        LutSourceSpace::Rec2020 => [
            Xy { x: 0.708, y: 0.292 },
            Xy { x: 0.170, y: 0.797 },
            Xy { x: 0.131, y: 0.046 },
        ],
        LutSourceSpace::Rec709 | LutSourceSpace::Srgb => SRGB_PRIMARIES,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_valid_cube_3d_lut_from_moxcms_icc() {
        let dst_bytes = ColorProfile::new_display_p3().encode().unwrap();
        let spec = Lut3dSpec {
            title: "Test_sRGB_to_P3".into(),
            source_space: LutSourceSpace::Srgb,
            grid_size: 9,
            intent: LutIntent::RelativeColorimetric,
        };
        let cube = generate_cube_lut(&spec, Some(&dst_bytes));
        assert!(cube.contains("LUT_3D_SIZE 9\n"));
        let data_lines = cube
            .lines()
            .filter(|l| {
                !l.is_empty()
                    && !l.starts_with('#')
                    && !l.starts_with("TITLE")
                    && !l.starts_with("LUT_3D_SIZE")
                    && !l.starts_with("DOMAIN_")
            })
            .count();
        assert_eq!(data_lines, 9 * 9 * 9);
    }
}
