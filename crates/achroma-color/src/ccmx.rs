//! Least-squares 3x3 Colorimeter Correction Matrix (`.ccmx`) solver and CGATS emitter.

use crate::cie::Xyz;
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum CcmxError {
    #[error("need at least 3 paired XYZ samples to solve a 3x3 CCMX matrix")]
    InsufficientSamples,
    #[error("measured colorimeter samples are linearly dependent (singular normal matrix)")]
    SingularMatrix,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CcmxMatrix {
    /// Row-major 3x3 matrix mapping `XYZ_measured -> XYZ_reference`.
    pub m: [[f64; 3]; 3],
    pub display_name: String,
    pub reference_instrument: String,
    pub colorimeter_instrument: String,
}

impl CcmxMatrix {
    pub fn apply(&self, sample: Xyz) -> Xyz {
        let v = [sample.x, sample.y, sample.z];
        let dot = |row: [f64; 3]| row[0] * v[0] + row[1] * v[1] + row[2] * v[2];
        Xyz {
            x: dot(self.m[0]),
            y: dot(self.m[1]),
            z: dot(self.m[2]),
        }
    }

    /// Formats the correction matrix as an ArgyllCMS-compatible `.ccmx` CGATS file.
    pub fn to_cgats_ccmx(&self) -> String {
        let esc = |s: &str| s.replace(['"', '\r', '\n'], " ");
        format!(
            "CCMX\n\
             DESCRIPTOR \"Achroma Colorimeter Correction Matrix\"\n\
             ORIGINATOR \"Achroma\"\n\
             DISPLAY \"{}\"\n\
             REFERENCE \"{}\"\n\
             INSTRUMENT \"{}\"\n\
             NUMBER_OF_FIELDS 3\n\
             BEGIN_DATA_FORMAT\n\
             XYZ_X XYZ_Y XYZ_Z\n\
             END_DATA_FORMAT\n\
             NUMBER_OF_SETS 3\n\
             BEGIN_DATA\n\
             {:.6} {:.6} {:.6}\n\
             {:.6} {:.6} {:.6}\n\
             {:.6} {:.6} {:.6}\n\
             END_DATA\n",
            esc(&self.display_name),
            esc(&self.reference_instrument),
            esc(&self.colorimeter_instrument),
            self.m[0][0],
            self.m[0][1],
            self.m[0][2],
            self.m[1][0],
            self.m[1][1],
            self.m[1][2],
            self.m[2][0],
            self.m[2][1],
            self.m[2][2],
        )
    }
}

/// Solves `M * measured ≈ reference` in least-squares sense (`M = (R^T * A) * (A^T * A)^-1`).
pub fn solve_ccmx_3x3(
    measured: &[Xyz],
    reference: &[Xyz],
    display_name: impl Into<String>,
    reference_instrument: impl Into<String>,
    colorimeter_instrument: impl Into<String>,
) -> Result<CcmxMatrix, CcmxError> {
    if measured.len() < 3 || measured.len() != reference.len() {
        return Err(CcmxError::InsufficientSamples);
    }

    // Normal matrix G = A^T A (3x3) and cross matrix B = R^T A (3x3)
    let mut g = [[0.0_f64; 3]; 3];
    let mut b = [[0.0_f64; 3]; 3];
    for (m, r) in measured.iter().zip(reference.iter()) {
        let mv = [m.x, m.y, m.z];
        let rv = [r.x, r.y, r.z];
        for i in 0..3 {
            for j in 0..3 {
                g[i][j] += mv[i] * mv[j];
                b[i][j] += rv[i] * mv[j];
            }
        }
    }

    let g_inv = invert_3x3(g).ok_or(CcmxError::SingularMatrix)?;
    let mut mat = [[0.0_f64; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            mat[i][j] = (0..3).map(|k| b[i][k] * g_inv[k][j]).sum();
        }
    }

    Ok(CcmxMatrix {
        m: mat,
        display_name: display_name.into(),
        reference_instrument: reference_instrument.into(),
        colorimeter_instrument: colorimeter_instrument.into(),
    })
}

fn invert_3x3(a: [[f64; 3]; 3]) -> Option<[[f64; 3]; 3]> {
    let c00 = a[1][1] * a[2][2] - a[1][2] * a[2][1];
    let c01 = -(a[1][0] * a[2][2] - a[1][2] * a[2][0]);
    let c02 = a[1][0] * a[2][1] - a[1][1] * a[2][0];
    let det = a[0][0] * c00 + a[0][1] * c01 + a[0][2] * c02;
    if det.abs() <= 1e-12 {
        return None;
    }
    let inv_det = 1.0 / det;
    let c10 = -(a[0][1] * a[2][2] - a[0][2] * a[2][1]);
    let c11 = a[0][0] * a[2][2] - a[0][2] * a[2][0];
    let c12 = -(a[0][0] * a[2][1] - a[0][1] * a[2][0]);
    let c20 = a[0][1] * a[1][2] - a[0][2] * a[1][1];
    let c21 = -(a[0][0] * a[1][2] - a[0][2] * a[1][0]);
    let c22 = a[0][0] * a[1][1] - a[0][1] * a[1][0];
    Some([
        [c00 * inv_det, c10 * inv_det, c20 * inv_det],
        [c01 * inv_det, c11 * inv_det, c21 * inv_det],
        [c02 * inv_det, c12 * inv_det, c22 * inv_det],
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recovers_known_3x3_correction_matrix() {
        let true_m = CcmxMatrix {
            m: [[1.04, -0.02, 0.01], [0.01, 0.98, 0.02], [-0.01, 0.03, 1.05]],
            display_name: "OLED".into(),
            reference_instrument: "i1Pro 3".into(),
            colorimeter_instrument: "i1DisplayPro".into(),
        };
        let measured = vec![
            Xyz {
                x: 60.0,
                y: 28.0,
                z: 3.0,
            },
            Xyz {
                x: 25.0,
                y: 78.0,
                z: 12.0,
            },
            Xyz {
                x: 18.0,
                y: 8.0,
                z: 98.0,
            },
            Xyz {
                x: 103.0,
                y: 114.0,
                z: 113.0,
            },
        ];
        let reference: Vec<Xyz> = measured.iter().map(|&v| true_m.apply(v)).collect();
        let solved =
            solve_ccmx_3x3(&measured, &reference, "OLED", "i1Pro 3", "i1DisplayPro").unwrap();
        for i in 0..3 {
            for j in 0..3 {
                assert!((solved.m[i][j] - true_m.m[i][j]).abs() < 1e-6);
            }
        }
        let cgats = solved.to_cgats_ccmx();
        assert!(cgats.starts_with("CCMX\n"));
        assert!(cgats.contains("BEGIN_DATA"));
    }
}
