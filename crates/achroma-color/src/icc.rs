//! ICC v2/v4 inspection using `moxcms` plus raw binary tag extraction for `vcgt` and `MHC2`,
//! real RGB chromaticity primaries, white point CCT, gamut coverage, and sampled TRC curves.

use crate::cie::{Xy, Xyz, correlated_color_temp};
use crate::gamut::{GamutMetrics, compute_gamut_metrics};
use moxcms::{ColorProfile, DataColorSpace, ProfileClass, ToneReprCurve};
use serde::{Deserialize, Serialize};
use std::path::Path;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum IccError {
    #[error("I/O error reading ICC file: {0}")]
    Io(#[from] std::io::Error),
    #[error("ICC profile header truncated (need at least 132 bytes)")]
    Truncated,
    #[error("moxcms failed to parse ICC profile: {0}")]
    MoxCms(String),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum VcgtCurve {
    /// 3-channel 1D lookup table normalized into `[0.0, 1.0]`.
    Table {
        red: Vec<f32>,
        green: Vec<f32>,
        blue: Vec<f32>,
    },
    /// Parametric gamma/min/max formula per channel.
    Formula {
        gamma: [f32; 3],
        min: [f32; 3],
        max: [f32; 3],
    },
}

impl VcgtCurve {
    /// Samples the VCGT curve into 3 channels of `samples` points for 1D TRC plotting.
    pub fn sample_channels(&self, samples: usize) -> [Vec<f32>; 3] {
        let n = samples.max(2);
        match self {
            Self::Table { red, green, blue } => [
                resample_vec(red, n),
                resample_vec(green, n),
                resample_vec(blue, n),
            ],
            Self::Formula { gamma, min, max } => {
                let eval = |ch: usize| -> Vec<f32> {
                    (0..n)
                        .map(|i| {
                            let x = i as f32 / (n - 1) as f32;
                            (min[ch] + (max[ch] - min[ch]) * x.powf(gamma[ch].max(0.1)))
                                .clamp(0.0, 1.0)
                        })
                        .collect()
                };
                [eval(0), eval(1), eval(2)]
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IccSummary {
    pub description: String,
    pub profile_class: String,
    pub color_space: String,
    pub file_size_bytes: usize,
    pub has_vcgt: bool,
    pub has_mhc2: bool,
    pub has_embedded_target: bool,
    pub primaries_xy: Option<[Xy; 3]>,
    pub white_point_xy: Option<Xy>,
    pub cct_kelvin: Option<f64>,
    pub gamut: Option<GamutMetrics>,
    pub trc_curves: Option<[Vec<f32>; 3]>,
    pub tag_signatures: Vec<String>,
    pub vcgt: Option<VcgtCurve>,
}

pub fn inspect_icc_file(path: &Path) -> Result<IccSummary, IccError> {
    let bytes = std::fs::read(path)?;
    inspect_icc_bytes(&bytes)
}

pub fn inspect_icc_bytes(bytes: &[u8]) -> Result<IccSummary, IccError> {
    if bytes.len() < 132 {
        return Err(IccError::Truncated);
    }

    let profile =
        ColorProfile::new_from_slice(bytes).map_err(|e| IccError::MoxCms(format!("{e:?}")))?;

    let tags = scan_raw_tag_table(bytes);
    let tag_signatures: Vec<String> = tags.iter().map(|t| t.signature.clone()).collect();
    let has_mhc2 = tags.iter().any(|t| t.signature == "MHC2");
    let has_embedded_target =
        profile.char_target.is_some() || tags.iter().any(|t| t.signature == "targ");

    let vcgt = tags
        .iter()
        .find(|t| t.signature == "vcgt")
        .and_then(|t| parse_vcgt_tag(bytes, t.offset, t.size));

    let description = extract_profile_description(&profile);

    // Extract RGB primaries chromaticity when colorants are populated (non-zero matrix profiles)
    let r_xy = Xyz {
        x: profile.red_colorant.x,
        y: profile.red_colorant.y,
        z: profile.red_colorant.z,
    }
    .to_xy();
    let g_xy = Xyz {
        x: profile.green_colorant.x,
        y: profile.green_colorant.y,
        z: profile.green_colorant.z,
    }
    .to_xy();
    let b_xy = Xyz {
        x: profile.blue_colorant.x,
        y: profile.blue_colorant.y,
        z: profile.blue_colorant.z,
    }
    .to_xy();

    let primaries_xy = match (r_xy, g_xy, b_xy) {
        (Some(r), Some(g), Some(b))
            if r.x > 0.01 && g.y > 0.01 && b.y > 0.001 && (r.x - b.x).abs() > 0.05 =>
        {
            Some([r, g, b])
        }
        _ => None,
    };

    let wp_src = profile.media_white_point.unwrap_or(profile.white_point);
    let white_point_xy = Xyz {
        x: wp_src.x,
        y: wp_src.y,
        z: wp_src.z,
    }
    .to_xy();
    let cct_kelvin = white_point_xy.map(correlated_color_temp);
    let gamut = primaries_xy.as_ref().map(|p| compute_gamut_metrics(p));

    let trc_curves = if let Some(v) = &vcgt {
        Some(v.sample_channels(64))
    } else if let (Some(rt), Some(gt), Some(bt)) =
        (&profile.red_trc, &profile.green_trc, &profile.blue_trc)
    {
        Some([sample_trc(rt, 64), sample_trc(gt, 64), sample_trc(bt, 64)])
    } else {
        None
    };

    Ok(IccSummary {
        description,
        profile_class: format_profile_class(profile.profile_class),
        color_space: format_color_space(profile.color_space),
        file_size_bytes: bytes.len(),
        has_vcgt: vcgt.is_some() || tags.iter().any(|t| t.signature == "vcgt"),
        has_mhc2,
        has_embedded_target,
        primaries_xy,
        white_point_xy,
        cct_kelvin,
        gamut,
        trc_curves,
        tag_signatures,
        vcgt,
    })
}

fn extract_profile_description(profile: &ColorProfile) -> String {
    match &profile.description {
        Some(moxcms::ProfileText::PlainString(s)) => s.trim().to_owned(),
        Some(moxcms::ProfileText::Localizable(items)) => items
            .first()
            .map(|l| l.value.trim().to_owned())
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| "Unnamed Profile".to_owned()),
        Some(moxcms::ProfileText::Description(d)) => {
            if !d.ascii_string.trim().is_empty() {
                d.ascii_string.trim().to_owned()
            } else {
                d.unicode_string.trim().to_owned()
            }
        }
        None => "Unnamed Profile".to_owned(),
    }
}

fn sample_trc(trc: &ToneReprCurve, samples: usize) -> Vec<f32> {
    let n = samples.max(2);
    match trc {
        ToneReprCurve::Lut(table) if table.len() >= 2 => {
            let norm: Vec<f32> = table.iter().map(|&v| f32::from(v) / 65535.0).collect();
            resample_vec(&norm, n)
        }
        ToneReprCurve::Lut(table) if table.len() == 1 => {
            let gamma = f32::from(table[0]) / 256.0;
            (0..n)
                .map(|i| (i as f32 / (n - 1) as f32).powf(gamma.max(0.1)))
                .collect()
        }
        ToneReprCurve::Parametric(params) if !params.is_empty() => (0..n)
            .map(|i| {
                let x = i as f32 / (n - 1) as f32;
                eval_icc_parametric(params, x).clamp(0.0, 1.0)
            })
            .collect(),
        _ => (0..n).map(|i| i as f32 / (n - 1) as f32).collect(),
    }
}

/// Evaluates ICC v4 parametric curve types 0–4 (`params` length 1, 3, 4, 5, or 7).
fn eval_icc_parametric(p: &[f32], x: f32) -> f32 {
    match p.len() {
        1 => x.max(0.0).powf(p[0].max(0.05)),
        3 => {
            let (g, a, b) = (p[0], p[1], p[2]);
            let thresh = if a.abs() > 1e-6 { -b / a } else { 0.0 };
            if x >= thresh {
                (a * x + b).max(0.0).powf(g.max(0.05))
            } else {
                0.0
            }
        }
        4 => {
            let (g, a, b, c) = (p[0], p[1], p[2], p[3]);
            let thresh = if a.abs() > 1e-6 { -b / a } else { 0.0 };
            if x >= thresh {
                (a * x + b).max(0.0).powf(g.max(0.05)) + c
            } else {
                c
            }
        }
        5 => {
            let (g, a, b, c, d) = (p[0], p[1], p[2], p[3], p[4]);
            if x >= d {
                (a * x + b).max(0.0).powf(g.max(0.05))
            } else {
                c * x
            }
        }
        7.. => {
            let (g, a, b, c, d, e, f) = (p[0], p[1], p[2], p[3], p[4], p[5], p[6]);
            if x >= d {
                (a * x + b).max(0.0).powf(g.max(0.05)) + e
            } else {
                c * x + f
            }
        }
        _ => x,
    }
}

fn resample_vec(src: &[f32], target_len: usize) -> Vec<f32> {
    if src.is_empty() {
        return (0..target_len)
            .map(|i| i as f32 / target_len.saturating_sub(1).max(1) as f32)
            .collect();
    }
    if src.len() == 1 {
        return vec![src[0]; target_len];
    }
    let max_idx = (src.len() - 1) as f32;
    (0..target_len)
        .map(|i| {
            let pos = (i as f32 / target_len.saturating_sub(1).max(1) as f32) * max_idx;
            let lo = (pos.floor() as usize).min(src.len() - 1);
            let hi = (lo + 1).min(src.len() - 1);
            let frac = pos - lo as f32;
            src[lo] * (1.0 - frac) + src[hi] * frac
        })
        .collect()
}

struct RawTagEntry {
    signature: String,
    offset: usize,
    size: usize,
}

fn scan_raw_tag_table(bytes: &[u8]) -> Vec<RawTagEntry> {
    if bytes.len() < 132 {
        return Vec::new();
    }
    let count = u32::from_be_bytes([bytes[128], bytes[129], bytes[130], bytes[131]]) as usize;
    let mut out = Vec::with_capacity(count.min(256));
    for i in 0..count.min(256) {
        let base = 132 + i * 12;
        if base + 12 > bytes.len() {
            break;
        }
        let sig = String::from_utf8_lossy(&bytes[base..base + 4]).into_owned();
        let offset = u32::from_be_bytes([
            bytes[base + 4],
            bytes[base + 5],
            bytes[base + 6],
            bytes[base + 7],
        ]) as usize;
        let size = u32::from_be_bytes([
            bytes[base + 8],
            bytes[base + 9],
            bytes[base + 10],
            bytes[base + 11],
        ]) as usize;
        out.push(RawTagEntry {
            signature: sig,
            offset,
            size,
        });
    }
    out
}

fn parse_vcgt_tag(bytes: &[u8], offset: usize, size: usize) -> Option<VcgtCurve> {
    if offset.checked_add(size)? > bytes.len() || size < 18 {
        return None;
    }
    let data = &bytes[offset..offset + size];
    if &data[0..4] != b"vcgt" {
        return None;
    }
    let vcgt_type = u32::from_be_bytes([data[8], data[9], data[10], data[11]]);
    match vcgt_type {
        // Table type (0)
        0 => {
            let channels = u16::from_be_bytes([data[12], data[13]]) as usize;
            let entries = u16::from_be_bytes([data[14], data[15]]) as usize;
            let entry_size = u16::from_be_bytes([data[16], data[17]]) as usize;
            if channels != 3 || entries == 0 || !matches!(entry_size, 1 | 2) {
                return None;
            }
            let needed = 18 + channels * entries * entry_size;
            if data.len() < needed {
                return None;
            }
            let mut ch_vecs = [
                Vec::with_capacity(entries),
                Vec::with_capacity(entries),
                Vec::with_capacity(entries),
            ];
            let mut cursor = 18;
            for ch in &mut ch_vecs {
                for _ in 0..entries {
                    let norm = if entry_size == 2 {
                        let v = u16::from_be_bytes([data[cursor], data[cursor + 1]]);
                        cursor += 2;
                        f32::from(v) / 65535.0
                    } else {
                        let v = data[cursor];
                        cursor += 1;
                        f32::from(v) / 255.0
                    };
                    ch.push(norm);
                }
            }
            let [red, green, blue] = ch_vecs;
            Some(VcgtCurve::Table { red, green, blue })
        }
        // Formula type (1): 9 s15Fixed16 values (36 bytes after header 12)
        1 if data.len() >= 48 => {
            let read_fixed = |i: usize| -> f32 {
                let b = 12 + i * 4;
                let raw = i32::from_be_bytes([data[b], data[b + 1], data[b + 2], data[b + 3]]);
                raw as f32 / 65536.0
            };
            Some(VcgtCurve::Formula {
                gamma: [read_fixed(0), read_fixed(3), read_fixed(6)],
                min: [read_fixed(1), read_fixed(4), read_fixed(7)],
                max: [read_fixed(2), read_fixed(5), read_fixed(8)],
            })
        }
        _ => None,
    }
}

fn format_profile_class(c: ProfileClass) -> String {
    match c {
        ProfileClass::InputDevice => "Input (Scanner/Camera)".to_owned(),
        ProfileClass::DisplayDevice => "Display".to_owned(),
        ProfileClass::OutputDevice => "Output (Printer)".to_owned(),
        ProfileClass::DeviceLink => "DeviceLink".to_owned(),
        ProfileClass::ColorSpace => "ColorSpace".to_owned(),
        ProfileClass::Abstract => "Abstract".to_owned(),
        ProfileClass::Named => "NamedColor".to_owned(),
    }
}

fn format_color_space(cs: DataColorSpace) -> String {
    format!("{cs:?}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_moxcms_generated_srgb_p3_and_vcgt_helper() {
        let srgb = ColorProfile::new_srgb();
        let encoded = srgb.encode().unwrap();
        let summary = inspect_icc_bytes(&encoded).unwrap();
        assert_eq!(summary.profile_class, "Display");
        assert_eq!(summary.color_space, "Rgb");
        assert!(summary.primaries_xy.is_some());
        assert!(summary.gamut.is_some());
        assert!(summary.trc_curves.is_some());
        assert!(!summary.has_vcgt);
        assert!(!summary.tag_signatures.is_empty());

        // Verify VCGT 16-bit table parser directly
        let mut vcgt_tag = Vec::new();
        vcgt_tag.extend_from_slice(b"vcgt");
        vcgt_tag.extend_from_slice(&0_u32.to_be_bytes());
        vcgt_tag.extend_from_slice(&0_u32.to_be_bytes()); // table
        vcgt_tag.extend_from_slice(&3_u16.to_be_bytes()); // 3 channels
        vcgt_tag.extend_from_slice(&2_u16.to_be_bytes()); // 2 entries
        vcgt_tag.extend_from_slice(&2_u16.to_be_bytes()); // 16-bit
        for _ in 0..3 {
            vcgt_tag.extend_from_slice(&0_u16.to_be_bytes());
            vcgt_tag.extend_from_slice(&65535_u16.to_be_bytes());
        }
        let parsed = parse_vcgt_tag(&vcgt_tag, 0, vcgt_tag.len()).unwrap();
        assert_eq!(
            parsed,
            VcgtCurve::Table {
                red: vec![0.0, 1.0],
                green: vec![0.0, 1.0],
                blue: vec![0.0, 1.0],
            }
        );
        let sampled = parsed.sample_channels(16);
        assert_eq!(sampled[0].len(), 16);
    }
}
