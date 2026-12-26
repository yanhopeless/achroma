//! ICC v2/v4 inspection using `moxcms` plus raw binary tag extraction for `vcgt` and `MHC2`.

use moxcms::{ColorProfile, DataColorSpace, ProfileClass};
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum IccError {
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

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IccSummary {
    pub description: String,
    pub profile_class: String,
    pub color_space: String,
    pub has_vcgt: bool,
    pub has_mhc2: bool,
    pub has_embedded_target: bool,
    pub tag_signatures: Vec<String>,
    pub vcgt: Option<VcgtCurve>,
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

    let description = profile
        .description
        .as_ref()
        .map(|d| format!("{d:?}"))
        .unwrap_or_else(|| "Unnamed Profile".to_owned());

    Ok(IccSummary {
        description,
        profile_class: format_profile_class(profile.profile_class),
        color_space: format_color_space(profile.color_space),
        has_vcgt: vcgt.is_some() || tags.iter().any(|t| t.signature == "vcgt"),
        has_mhc2,
        has_embedded_target,
        tag_signatures,
        vcgt,
    })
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
    fn parses_moxcms_generated_srgb_and_vcgt_helper() {
        let srgb = ColorProfile::new_srgb();
        let encoded = srgb.encode().unwrap();
        let summary = inspect_icc_bytes(&encoded).unwrap();
        assert_eq!(summary.profile_class, "Display");
        assert_eq!(summary.color_space, "Rgb");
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
    }
}
