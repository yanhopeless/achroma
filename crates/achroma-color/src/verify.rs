//! Calibration verification statistics (mean / P95 / RMS / max ΔE2000 & industry standards).

use crate::cie::{Lab, delta_c_2000, delta_e_2000};
use serde::{Deserialize, Serialize};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum VerificationStandard {
    #[default]
    Iso12646,
    Srgb,
    DisplayP3,
    Rec709Bt1886,
    Iso12647Fogra,
}

impl VerificationStandard {
    pub fn parse_str(s: &str) -> Self {
        match s.to_ascii_lowercase().as_str() {
            "srgb" => Self::Srgb,
            "display_p3" | "p3" => Self::DisplayP3,
            "rec709" | "rec709_bt1886" | "bt1886" => Self::Rec709Bt1886,
            "iso12647" | "iso12647_fogra" | "fogra" => Self::Iso12647Fogra,
            _ => Self::Iso12646,
        }
    }

    pub fn slug(self) -> &'static str {
        match self {
            Self::Iso12646 => "iso12646",
            Self::Srgb => "srgb",
            Self::DisplayP3 => "display_p3",
            Self::Rec709Bt1886 => "rec709_bt1886",
            Self::Iso12647Fogra => "iso12647_fogra",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Iso12646 => "ISO 12646 (Display)",
            Self::Srgb => "sRGB Reference",
            Self::DisplayP3 => "Display P3",
            Self::Rec709Bt1886 => "Rec.709 / BT.1886",
            Self::Iso12647Fogra => "ISO 12647-7 / Fogra",
        }
    }

    /// Returns `(mean_de_limit, max_de_limit, gray_max_dc_limit)` for this standard.
    pub fn tolerances(self) -> (f64, f64, f64) {
        match self {
            Self::Iso12646 => (1.5, 3.0, 1.5),
            Self::Srgb => (1.5, 3.0, 1.5),
            Self::DisplayP3 => (1.5, 3.0, 1.5),
            Self::Rec709Bt1886 => (1.0, 2.5, 1.0),
            Self::Iso12647Fogra => (1.5, 4.0, 1.5),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PatchVerification {
    pub id: String,
    pub target_rgb: [u8; 3],
    pub measured_rgb: [u8; 3],
    pub target_lab: Lab,
    pub measured_lab: Lab,
    pub delta_e_2000: f64,
}

#[derive(Debug, Default, Clone, PartialEq, Serialize, Deserialize)]
pub struct VerificationReport {
    pub patches: Vec<PatchVerification>,
    pub mean_de: f64,
    pub p95_de: f64,
    pub max_de: f64,
    #[serde(default)]
    pub rms_de: f64,
    #[serde(default)]
    pub gray_max_dc: f64,
    #[serde(default)]
    pub standard: VerificationStandard,
    pub worst_patch_id: String,
    pub passed: bool,
}

pub type VerificationSample = (String, [u8; 3], [u8; 3], Lab, Lab);

/// Evaluates verification patches against a nominal threshold (default: mean <= 1.5, max <= 3.0).
pub fn evaluate_verification(
    samples: &[VerificationSample],
    mean_limit: f64,
    max_limit: f64,
) -> VerificationReport {
    let patches: Vec<PatchVerification> = samples
        .iter()
        .map(|(id, trgb, mrgb, tlab, mlab)| PatchVerification {
            id: id.clone(),
            target_rgb: *trgb,
            measured_rgb: *mrgb,
            target_lab: *tlab,
            measured_lab: *mlab,
            delta_e_2000: delta_e_2000(*mlab, *tlab),
        })
        .collect();
    summarize_patches(patches, mean_limit, max_limit)
}

/// Evaluates patches against a named industry verification standard.
pub fn summarize_patches_for_standard(
    patches: Vec<PatchVerification>,
    standard: VerificationStandard,
) -> VerificationReport {
    let (mean_limit, max_limit, gray_limit) = standard.tolerances();
    let mut report = summarize_patches(patches, mean_limit, max_limit);
    report.standard = standard;
    report.passed = !report.patches.is_empty()
        && report.mean_de <= mean_limit
        && report.max_de <= max_limit
        && report.gray_max_dc <= gray_limit;
    report
}

/// Retains the original per-patch errors when the measurements came from profcheck.
pub fn summarize_patches(
    mut patches: Vec<PatchVerification>,
    mean_limit: f64,
    max_limit: f64,
) -> VerificationReport {
    if patches.is_empty() {
        return VerificationReport::default();
    }

    let n = patches.len();
    let mean_de = patches.iter().map(|p| p.delta_e_2000).sum::<f64>() / n as f64;
    let rms_de = (patches.iter().map(|p| p.delta_e_2000.powi(2)).sum::<f64>() / n as f64).sqrt();
    let gray_max_dc = patches
        .iter()
        .filter(|p| {
            let c = (p.target_lab.a.powi(2) + p.target_lab.b.powi(2)).sqrt();
            c < 2.5 && p.target_lab.l > 5.0
        })
        .map(|p| delta_c_2000(p.measured_lab, p.target_lab))
        .fold(0.0_f64, f64::max);

    patches.sort_by(|a, b| b.delta_e_2000.total_cmp(&a.delta_e_2000));
    // Exact nearest-rank 95th percentile (computed from ascending rank, mapped to descending index).
    let asc_rank_idx = ((n as f64 * 0.95).ceil() as usize)
        .saturating_sub(1)
        .min(n - 1);
    let desc_idx = (n - 1) - asc_rank_idx;
    let p95_de = patches[desc_idx].delta_e_2000;
    let max_de = patches[0].delta_e_2000;
    let worst_patch_id = patches[0].id.clone();
    let passed = mean_de <= mean_limit && max_de <= max_limit;

    VerificationReport {
        patches,
        mean_de,
        p95_de,
        max_de,
        rms_de,
        gray_max_dc,
        standard: VerificationStandard::Iso12646,
        worst_patch_id,
        passed,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evaluates_verification_percentiles_and_pass_flag() {
        let samples = vec![
            (
                "A01".into(),
                [115, 82, 68],
                [116, 82, 68],
                Lab {
                    l: 38.0,
                    a: 13.5,
                    b: 14.8,
                },
                Lab {
                    l: 38.2,
                    a: 13.7,
                    b: 14.6,
                },
            ),
            (
                "B04".into(),
                [214, 126, 44],
                [210, 126, 48],
                Lab {
                    l: 62.6,
                    a: 36.1,
                    b: 57.1,
                },
                Lab {
                    l: 62.1,
                    a: 34.9,
                    b: 55.2,
                },
            ),
        ];
        let report = evaluate_verification(&samples, 1.5, 3.0);
        assert!(report.passed);
        assert_eq!(report.worst_patch_id, "B04");
        assert!(report.max_de >= report.mean_de);
    }
}
