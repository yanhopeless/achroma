//! Pure-Rust 3D LUT (`.cube`) generator compatible with DaVinci Resolve, madVR, OBS, and ReShade.
//! Uses `moxcms` ICC transforms when a display profile is loaded, with exact matrix/TRC fallback.

use crate::cie::Xy;
use crate::gamut::{ADOBE_RGB_PRIMARIES, DISPLAY_P3_PRIMARIES, REC2020_PRIMARIES, SRGB_PRIMARIES};
use crate::icc::inspect_icc_bytes;
use moxcms::{
    CicpColorPrimaries, CicpProfile, ColorProfile, Layout, MatrixCoefficients, RenderingIntent,
    ToneReprCurve, TransferCharacteristics, TransformOptions,
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LutSourceSpace {
    Rec709,
    Srgb,
    DisplayP3,
    AdobeRgb,
    Rec2020,
    Rec2020Pq,
}

impl LutSourceSpace {
    pub fn parse_str(s: &str) -> Self {
        match s.to_ascii_lowercase().as_str() {
            "srgb" => Self::Srgb,
            "display_p3" | "p3" => Self::DisplayP3,
            "adobe_rgb" | "adobergb" => Self::AdobeRgb,
            "rec2020" | "bt2020" => Self::Rec2020,
            "rec2020_pq" | "pq" | "hdr10" => Self::Rec2020Pq,
            _ => Self::Rec709,
        }
    }

    pub fn slug(&self) -> &'static str {
        match self {
            Self::Rec709 => "rec709",
            Self::Srgb => "srgb",
            Self::DisplayP3 => "display_p3",
            Self::AdobeRgb => "adobe_rgb",
            Self::Rec2020 => "rec2020",
            Self::Rec2020Pq => "rec2020_pq",
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::Rec709 => "Rec.709 (BT.1886 γ2.4)",
            Self::Srgb => "sRGB",
            Self::DisplayP3 => "Display P3",
            Self::AdobeRgb => "Adobe RGB (1998)",
            Self::Rec2020 => "Rec.2020 (SDR)",
            Self::Rec2020Pq => "Rec.2020 PQ (HDR10)",
        }
    }

    pub fn moxcms_profile(&self) -> ColorProfile {
        match self {
            Self::Rec709 => {
                // True Rec.709 studio display reference EOTF: BT.1886 (gamma 2.4), NOT camera OETF.
                let mut p = ColorProfile::new_srgb();
                p.cicp = None;
                let g24 = ToneReprCurve::Parametric(vec![2.4]);
                p.red_trc = Some(g24.clone());
                p.green_trc = Some(g24.clone());
                p.blue_trc = Some(g24);
                p
            }
            Self::Srgb => ColorProfile::new_srgb(),
            Self::DisplayP3 => ColorProfile::new_display_p3(),
            Self::AdobeRgb => ColorProfile::new_adobe_rgb(),
            Self::Rec2020 => ColorProfile::new_bt2020(),
            Self::Rec2020Pq => ColorProfile::new_from_cicp(CicpProfile {
                color_primaries: CicpColorPrimaries::Bt2020,
                transfer_characteristics: TransferCharacteristics::Smpte2084,
                matrix_coefficients: MatrixCoefficients::Bt2020Ncl,
                full_range: true,
            }),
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

/// Generates an Adobe/Resolve `.cube` 3D LUT mapping `spec.source_space -> dst_icc_bytes`,
/// baking destination `vcgt` calibration curves when present. Fails explicitly on corrupt ICC
/// or transform failure instead of silently emitting an identity LUT.
pub fn try_generate_cube_lut(
    spec: &Lut3dSpec,
    dst_icc_bytes: Option<&[u8]>,
) -> Result<String, String> {
    let n = (spec.grid_size as usize).clamp(5, 65);
    let src_prof = spec.source_space.moxcms_profile();
    let (dst_prof, vcgt) = match dst_icc_bytes {
        Some(bytes) => {
            let prof = ColorProfile::new_from_slice(bytes)
                .map_err(|e| format!("Invalid destination ICC profile: {e:?}"))?;
            let vcgt = inspect_icc_bytes(bytes).ok().and_then(|s| s.vcgt);
            (prof, vcgt)
        }
        None => (ColorProfile::new_display_p3(), None),
    };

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

    let tx = src_prof
        .create_transform_f32(Layout::Rgb, &dst_prof, Layout::Rgb, opts)
        .map_err(|e| format!("ICC transform setup failed: {e:?}"))?;
    tx.transform(&src_f32, &mut dst_f32)
        .map_err(|e| format!("ICC transform execution failed: {e:?}"))?;

    let mut out = String::with_capacity(total * 28 + 320);
    out.push_str(&format!(
        "# Generated by Achroma v{} (pure-Rust moxcms 3D LUT{})\n",
        env!("CARGO_PKG_VERSION"),
        if vcgt.is_some() { " + baked VCGT" } else { "" }
    ));
    out.push_str(&format!("TITLE \"{}\"\n", spec.title.replace('"', "")));
    out.push_str(&format!("LUT_3D_SIZE {n}\n"));
    out.push_str("DOMAIN_MIN 0.000000 0.000000 0.000000\n");
    out.push_str("DOMAIN_MAX 1.000000 1.000000 1.000000\n");

    for chunk in dst_f32.as_chunks::<3>().0 {
        let raw = [
            chunk[0].clamp(0.0, 1.0),
            chunk[1].clamp(0.0, 1.0),
            chunk[2].clamp(0.0, 1.0),
        ];
        let [r, g, b] = match &vcgt {
            Some(v) => v.evaluate_rgb(raw),
            None => raw,
        };
        out.push_str(&format!("{r:.6} {g:.6} {b:.6}\n"));
    }
    Ok(out)
}

/// Compatibility wrapper around [`try_generate_cube_lut`].
pub fn generate_cube_lut(spec: &Lut3dSpec, dst_icc_bytes: Option<&[u8]>) -> String {
    try_generate_cube_lut(spec, dst_icc_bytes)
        .unwrap_or_else(|_| try_generate_cube_lut(spec, None).unwrap_or_default())
}

/// Reference primaries helper for source space previewing.
pub fn source_space_primaries(space: LutSourceSpace) -> [Xy; 3] {
    match space {
        LutSourceSpace::DisplayP3 => DISPLAY_P3_PRIMARIES,
        LutSourceSpace::AdobeRgb => ADOBE_RGB_PRIMARIES,
        LutSourceSpace::Rec2020 | LutSourceSpace::Rec2020Pq => REC2020_PRIMARIES,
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
        assert!(try_generate_cube_lut(&spec, Some(b"not an icc")).is_err());

        // Rec.709 (BT.1886 gamma 2.4) mapped to sRGB (~2.2) should darken mid-gray vs identity
        let rec709 = Lut3dSpec {
            title: "Rec709_BT1886".into(),
            source_space: LutSourceSpace::Rec709,
            grid_size: 5,
            intent: LutIntent::RelativeColorimetric,
        };
        let srgb_bytes = ColorProfile::new_srgb().encode().unwrap();
        let lut_txt = try_generate_cube_lut(&rec709, Some(&srgb_bytes)).unwrap();
        let mid_line = lut_txt
            .lines()
            .filter(|l| l.chars().next().is_some_and(|c| c.is_ascii_digit()))
            .nth(2 + 2 * 5 + 2 * 25)
            .unwrap();
        let mid_r: f32 = mid_line.split_whitespace().next().unwrap().parse().unwrap();
        assert!(
            mid_r < 0.49,
            "BT.1886 γ2.4 mid-gray mapped to sRGB should be < 0.49, got {mid_r}"
        );
    }
}
