//! CIE XYZ, xy, u'v', Lab, CCT, and CIEDE2000 color difference math.

use serde::{Deserialize, Serialize};
use std::f64::consts::PI;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Xyz {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Xy {
    pub x: f64,
    pub y: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Lab {
    pub l: f64,
    pub a: f64,
    pub b: f64,
}

impl Xyz {
    pub fn to_xy(self) -> Option<Xy> {
        let sum = self.x + self.y + self.z;
        if sum <= 1e-12 {
            return None;
        }
        Some(Xy {
            x: self.x / sum,
            y: self.y / sum,
        })
    }

    /// Converts XYZ (normalized Y=1.0) to CIE L*a*b* under the given reference white.
    pub fn to_lab(self, white: Xyz) -> Lab {
        let f = |t: f64| {
            const EPSILON: f64 = 216.0 / 24389.0;
            const KAPPA: f64 = 24389.0 / 27.0;
            if t > EPSILON {
                t.cbrt()
            } else {
                (KAPPA * t + 16.0) / 116.0
            }
        };
        let fx = f(self.x / white.x);
        let fy = f(self.y / white.y);
        let fz = f(self.z / white.z);
        Lab {
            l: 116.0 * fy - 16.0,
            a: 500.0 * (fx - fy),
            b: 200.0 * (fy - fz),
        }
    }
}

/// D65 2-degree standard illuminant (Y = 1.0).
pub const D65_XYZ: Xyz = Xyz {
    x: 0.95047,
    y: 1.00000,
    z: 1.08883,
};

/// D50 2-degree ICC PCS illuminant (Y = 1.0).
pub const D50_XYZ: Xyz = Xyz {
    x: 0.96422,
    y: 1.00000,
    z: 0.82521,
};

/// Converts CIE 1931 (x, y) chromaticity to CIE 1976 UCS (u', v').
pub fn cie_1931_xy_to_1976_uv(xy: Xy) -> (f64, f64) {
    let denom = -2.0 * xy.x + 12.0 * xy.y + 3.0;
    if denom.abs() <= 1e-12 {
        return (0.0, 0.0);
    }
    ((4.0 * xy.x) / denom, (9.0 * xy.y) / denom)
}

/// McCamy's cubic approximation for correlated color temperature (Kelvin).
pub fn correlated_color_temp(xy: Xy) -> f64 {
    let n = (xy.x - 0.3320) / (0.1858 - xy.y);
    449.0 * n.powi(3) + 3525.0 * n.powi(2) + 6823.3 * n + 5520.33
}

/// Computes CIEDE2000 (kL = kC = kH = 1.0) per Sharma, Wu & Dalal (2005).
pub fn delta_e_2000(sample: Lab, reference: Lab) -> f64 {
    let c1 = (sample.a.powi(2) + sample.b.powi(2)).sqrt();
    let c2 = (reference.a.powi(2) + reference.b.powi(2)).sqrt();
    let c_bar = 0.5 * (c1 + c2);
    let c_bar7 = c_bar.powi(7);
    let g = 0.5 * (1.0 - (c_bar7 / (c_bar7 + 25.0_f64.powi(7))).sqrt());

    let a1_p = (1.0 + g) * sample.a;
    let a2_p = (1.0 + g) * reference.a;
    let c1_p = (a1_p.powi(2) + sample.b.powi(2)).sqrt();
    let c2_p = (a2_p.powi(2) + reference.b.powi(2)).sqrt();

    let hue_deg = |b: f64, a_p: f64| {
        if b.abs() <= 1e-12 && a_p.abs() <= 1e-12 {
            0.0
        } else {
            let deg = b.atan2(a_p).to_degrees();
            if deg >= 0.0 { deg } else { deg + 360.0 }
        }
    };
    let h1_p = hue_deg(sample.b, a1_p);
    let h2_p = hue_deg(reference.b, a2_p);

    let dl_p = reference.l - sample.l;
    let dc_p = c2_p - c1_p;

    let dh_p = if c1_p * c2_p == 0.0 {
        0.0
    } else {
        let diff = h2_p - h1_p;
        if diff.abs() <= 180.0 {
            diff
        } else if diff > 180.0 {
            diff - 360.0
        } else {
            diff + 360.0
        }
    };
    let big_dh_p = 2.0 * (c1_p * c2_p).sqrt() * (dh_p.to_radians() / 2.0).sin();

    let l_bar_p = 0.5 * (sample.l + reference.l);
    let c_bar_p = 0.5 * (c1_p + c2_p);

    let h_bar_p = if c1_p * c2_p == 0.0 {
        h1_p + h2_p
    } else if (h1_p - h2_p).abs() <= 180.0 {
        0.5 * (h1_p + h2_p)
    } else if (h1_p + h2_p) < 360.0 {
        0.5 * (h1_p + h2_p + 360.0)
    } else {
        0.5 * (h1_p + h2_p - 360.0)
    };

    let t = 1.0 - 0.17 * (h_bar_p - 30.0).to_radians().cos()
        + 0.24 * (2.0 * h_bar_p).to_radians().cos()
        + 0.32 * (3.0 * h_bar_p + 6.0).to_radians().cos()
        - 0.20 * (4.0 * h_bar_p - 63.0).to_radians().cos();

    let d_theta = 30.0 * (-(((h_bar_p - 275.0) / 25.0).powi(2))).exp();
    let c_bar_p7 = c_bar_p.powi(7);
    let r_c = 2.0 * (c_bar_p7 / (c_bar_p7 + 25.0_f64.powi(7))).sqrt();

    let l_delta2 = (l_bar_p - 50.0).powi(2);
    let s_l = 1.0 + (0.015 * l_delta2) / (20.0 + l_delta2).sqrt();
    let s_c = 1.0 + 0.045 * c_bar_p;
    let s_h = 1.0 + 0.015 * c_bar_p * t;
    let r_t = -(2.0 * d_theta * PI / 180.0).sin() * r_c;

    let term_l = dl_p / s_l;
    let term_c = dc_p / s_c;
    let term_h = big_dh_p / s_h;

    (term_l.powi(2) + term_c.powi(2) + term_h.powi(2) + r_t * term_c * term_h).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sharma_2005_ciede2000_reference_pairs() {
        // Pair 1 from Sharma, Wu & Dalal (2005), Table 1: expected 2.0425
        let de1 = delta_e_2000(
            Lab {
                l: 50.0,
                a: 2.6772,
                b: -79.7751,
            },
            Lab {
                l: 50.0,
                a: 0.0,
                b: -82.7485,
            },
        );
        assert!((de1 - 2.0425).abs() < 1e-4, "de1 = {de1}");

        // Pair 2 from Sharma, Wu & Dalal (2005), Table 1: expected 2.8615
        let de2 = delta_e_2000(
            Lab {
                l: 50.0,
                a: 3.1571,
                b: -77.2803,
            },
            Lab {
                l: 50.0,
                a: 0.0,
                b: -82.7485,
            },
        );
        assert!((de2 - 2.8615).abs() < 1e-4, "de2 = {de2}");

        // Pair 5 from Sharma, Wu & Dalal (2005), Table 1: expected 1.0000
        let de5 = delta_e_2000(
            Lab {
                l: 50.0,
                a: -1.3802,
                b: -84.2814,
            },
            Lab {
                l: 50.0,
                a: 0.0,
                b: -82.7485,
            },
        );
        assert!((de5 - 1.0000).abs() < 1e-4, "de5 = {de5}");

        // Identical neutral patch must be 0.0
        assert_eq!(
            delta_e_2000(
                Lab {
                    l: 50.0,
                    a: 0.0,
                    b: 0.0
                },
                Lab {
                    l: 50.0,
                    a: 0.0,
                    b: 0.0
                }
            ),
            0.0
        );
    }

    #[test]
    fn d65_cct_is_near_6504k() {
        let xy = D65_XYZ.to_xy().unwrap();
        let cct = correlated_color_temp(xy);
        assert!((cct - 6504.0).abs() < 20.0, "cct = {cct}");
    }
}
