//! Calibration verification statistics (mean / 95th percentile / max ΔE2000 & worst patches).

use crate::cie::{Lab, delta_e_2000};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PatchVerification {
    pub id: String,
    pub target_rgb: [u8; 3],
    pub measured_rgb: [u8; 3],
    pub target_lab: Lab,
    pub measured_lab: Lab,
    pub delta_e_2000: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct VerificationReport {
    pub patches: Vec<PatchVerification>,
    pub mean_de: f64,
    pub p95_de: f64,
    pub max_de: f64,
    pub worst_patch_id: String,
    pub passed: bool,
}

pub type VerificationSample = (String, [u8; 3], [u8; 3], Lab, Lab);

/// Evaluates verification patches against a nominal threshold (default: mean <= 1.0, max <= 3.0).
pub fn evaluate_verification(
    samples: &[VerificationSample],
    mean_limit: f64,
    max_limit: f64,
) -> VerificationReport {
    let mut patches: Vec<PatchVerification> = samples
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

    if patches.is_empty() {
        return VerificationReport {
            patches,
            mean_de: 0.0,
            p95_de: 0.0,
            max_de: 0.0,
            worst_patch_id: String::new(),
            passed: false,
        };
    }

    let mean_de = patches.iter().map(|p| p.delta_e_2000).sum::<f64>() / patches.len() as f64;
    let mut sorted_de: Vec<f64> = patches.iter().map(|p| p.delta_e_2000).collect();
    sorted_de.sort_by(f64::total_cmp);
    let p95_idx = ((sorted_de.len() as f64 * 0.95).ceil() as usize)
        .saturating_sub(1)
        .min(sorted_de.len() - 1);
    let p95_de = sorted_de[p95_idx];

    patches.sort_by(|a, b| b.delta_e_2000.total_cmp(&a.delta_e_2000));
    let max_de = patches[0].delta_e_2000;
    let worst_patch_id = patches[0].id.clone();
    let passed = mean_de <= mean_limit && max_de <= max_limit;

    VerificationReport {
        patches,
        mean_de,
        p95_de,
        max_de,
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
