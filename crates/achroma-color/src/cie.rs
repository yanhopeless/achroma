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

/// Multiplies a 3x3 row-major matrix by a 3-vector.
pub fn mat3_mul_vec3(m: [[f64; 3]; 3], v: [f64; 3]) -> [f64; 3] {
    [
        m[0][0] * v[0] + m[0][1] * v[1] + m[0][2] * v[2],
        m[1][0] * v[0] + m[1][1] * v[1] + m[1][2] * v[2],
        m[2][0] * v[0] + m[2][1] * v[1] + m[2][2] * v[2],
    ]
}

/// Multiplies two 3x3 row-major matrices.
pub fn mat3_mul(a: [[f64; 3]; 3], b: [[f64; 3]; 3]) -> [[f64; 3]; 3] {
    let mut out = [[0.0_f64; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            out[i][j] = a[i][0] * b[0][j] + a[i][1] * b[1][j] + a[i][2] * b[2][j];
        }
    }
    out
}

/// Inverts a 3x3 row-major matrix; returns `None` if singular.
pub fn invert_3x3(a: [[f64; 3]; 3]) -> Option<[[f64; 3]; 3]> {
    let c00 = a[1][1] * a[2][2] - a[1][2] * a[2][1];
    let c01 = -(a[1][0] * a[2][2] - a[1][2] * a[2][0]);
    let c02 = a[1][0] * a[2][1] - a[1][1] * a[2][0];
    let det = a[0][0] * c00 + a[0][1] * c01 + a[0][2] * c02;
    if det.abs() <= 1e-12 || !det.is_finite() {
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

const BRADFORD_M: [[f64; 3]; 3] = [
    [0.8951, 0.2664, -0.1614],
    [-0.7502, 1.7135, 0.0367],
    [0.0389, -0.0685, 1.0296],
];

const BRADFORD_M_INV: [[f64; 3]; 3] = [
    [0.9869929, -0.1470543, 0.1599627],
    [0.4323053, 0.5183603, 0.0492912],
    [-0.0085287, 0.0400428, 0.9684867],
];

/// Performs Bradford chromatic adaptation of `xyz` from `src_white` to `dst_white`.
pub fn bradford_adapt(xyz: Xyz, src_white: Xyz, dst_white: Xyz) -> Xyz {
    let s = mat3_mul_vec3(BRADFORD_M, [src_white.x, src_white.y, src_white.z]);
    let d = mat3_mul_vec3(BRADFORD_M, [dst_white.x, dst_white.y, dst_white.z]);
    let scale = [
        [if s[0].abs() > 1e-12 { d[0] / s[0] } else { 1.0 }, 0.0, 0.0],
        [0.0, if s[1].abs() > 1e-12 { d[1] / s[1] } else { 1.0 }, 0.0],
        [0.0, 0.0, if s[2].abs() > 1e-12 { d[2] / s[2] } else { 1.0 }],
    ];
    let adapt = mat3_mul(BRADFORD_M_INV, mat3_mul(scale, BRADFORD_M));
    let out = mat3_mul_vec3(adapt, [xyz.x, xyz.y, xyz.z]);
    Xyz {
        x: out[0],
        y: out[1],
        z: out[2],
    }
}

/// Converts CIE 1931 (x, y) chromaticity to CIE 1976 UCS (u', v').
pub fn cie_1931_xy_to_1976_uv(xy: Xy) -> (f64, f64) {
    let denom = -2.0 * xy.x + 12.0 * xy.y + 3.0;
    if denom.abs() <= 1e-12 {
        return (0.0, 0.0);
    }
    ((4.0 * xy.x) / denom, (9.0 * xy.y) / denom)
}

/// Converts CIE 1931 (x, y) chromaticity to CIE 1960 UCS (u, v).
pub fn cie_1931_xy_to_1960_uv(xy: Xy) -> (f64, f64) {
    let denom = -2.0 * xy.x + 12.0 * xy.y + 3.0;
    if denom.abs() <= 1e-12 {
        return (0.0, 0.0);
    }
    ((4.0 * xy.x) / denom, (6.0 * xy.y) / denom)
}

/// McCamy's cubic approximation for correlated color temperature (Kelvin).
pub fn correlated_color_temp(xy: Xy) -> f64 {
    let denom = 0.1858 - xy.y;
    if denom.abs() <= 1e-9 {
        return 6500.0;
    }
    let n = (xy.x - 0.3320) / denom;
    (449.0 * n.powi(3) + 3525.0 * n.powi(2) + 6823.3 * n + 5520.33).clamp(1000.0, 25000.0)
}

/// Signed distance `Duv` from the Planckian locus in CIE 1960 UCS (Ohno 2014 approximation).
pub fn planckian_duv(xy: Xy) -> f64 {
    let (u, v) = cie_1931_xy_to_1960_uv(xy);
    let lfp = ((u - 0.292).powi(2) + (v - 0.24).powi(2)).sqrt();
    let a = ((u - 0.292) / lfp.max(1e-12)).clamp(-1.0, 1.0).acos();
    let lbb = -0.00616793 * a.powi(6) + 0.0893944 * a.powi(5) - 0.5179722 * a.powi(4)
        + 1.5317403 * a.powi(3)
        - 2.4243787 * a.powi(2)
        + 1.925865 * a
        - 0.471106;
    lfp - lbb
}

/// Converts CIE L*a*b* (D50 ICC/Argyll PCS) to displayable 8-bit sRGB `[r, g, b]`
/// via Bradford D50 -> D65 chromatic adaptation.
pub fn lab_to_srgb_u8(lab: Lab) -> [u8; 3] {
    let fy = (lab.l + 16.0) / 116.0;
    let fx = lab.a / 500.0 + fy;
    let fz = fy - lab.b / 200.0;
    let inv_f = |t: f64| {
        const DELTA: f64 = 6.0 / 29.0;
        if t > DELTA {
            t * t * t
        } else {
            3.0 * DELTA * DELTA * (t - 4.0 / 29.0)
        }
    };
    let xyz_d50 = Xyz {
        x: D50_XYZ.x * inv_f(fx),
        y: D50_XYZ.y * inv_f(fy),
        z: D50_XYZ.z * inv_f(fz),
    };
    let xyz_d65 = bradford_adapt(xyz_d50, D50_XYZ, D65_XYZ);

    let lin_r = 3.2406 * xyz_d65.x - 1.5372 * xyz_d65.y - 0.4986 * xyz_d65.z;
    let lin_g = -0.9689 * xyz_d65.x + 1.8758 * xyz_d65.y + 0.0415 * xyz_d65.z;
    let lin_b = 0.0557 * xyz_d65.x - 0.2040 * xyz_d65.y + 1.0570 * xyz_d65.z;

    let enc = |v: f64| -> u8 {
        let c = v.clamp(0.0, 1.0);
        let s = if c <= 0.0031308 {
            12.92 * c
        } else {
            1.055 * c.powf(1.0 / 2.4) - 0.055
        };
        (s.clamp(0.0, 1.0) * 255.0).round() as u8
    };
    [enc(lin_r), enc(lin_g), enc(lin_b)]
}

// CIE 1931 2-degree Color Matching Functions (380..=730 nm, 10 nm step, 36 bands)
const CIE_WL_START: f64 = 380.0;
const CIE_WL_STEP: f64 = 10.0;
const CIE_BANDS: usize = 36;

const CMF_X: [f64; CIE_BANDS] = [
    0.0014, 0.0042, 0.0143, 0.0435, 0.1344, 0.2839, 0.3483, 0.3362, 0.2908, 0.1954, 0.0956, 0.0320,
    0.0049, 0.0093, 0.0633, 0.1655, 0.2904, 0.4334, 0.5945, 0.7621, 0.9163, 1.0263, 1.0622, 1.0026,
    0.8544, 0.6424, 0.4479, 0.2835, 0.1649, 0.0874, 0.0468, 0.0227, 0.0114, 0.0058, 0.0029, 0.0014,
];
const CMF_Y: [f64; CIE_BANDS] = [
    0.0000, 0.0001, 0.0004, 0.0012, 0.0040, 0.0116, 0.0230, 0.0380, 0.0600, 0.0910, 0.1390, 0.2080,
    0.3230, 0.5030, 0.7100, 0.8620, 0.9540, 0.9950, 0.9950, 0.9520, 0.8700, 0.7570, 0.6310, 0.5030,
    0.3810, 0.2650, 0.1750, 0.1070, 0.0610, 0.0320, 0.0170, 0.0082, 0.0041, 0.0021, 0.0010, 0.0005,
];
const CMF_Z: [f64; CIE_BANDS] = [
    0.0065, 0.0201, 0.0679, 0.2074, 0.6456, 1.3856, 1.7471, 1.7721, 1.6692, 1.2876, 0.8130, 0.4652,
    0.2720, 0.1582, 0.0782, 0.0422, 0.0203, 0.0087, 0.0039, 0.0021, 0.0017, 0.0011, 0.0008, 0.0003,
    0.0002, 0.0000, 0.0000, 0.0000, 0.0000, 0.0000, 0.0000, 0.0000, 0.0000, 0.0000, 0.0000, 0.0000,
];

// CIE Daylight basis vectors S0, S1, S2 (380..=730 nm, 10 nm step)
const CIE_S0: [f64; CIE_BANDS] = [
    63.4, 65.8, 94.8, 104.8, 105.9, 96.8, 113.9, 125.6, 125.5, 121.3, 121.3, 113.5, 113.1, 110.8,
    106.5, 108.8, 105.3, 104.4, 100.0, 96.0, 95.1, 89.1, 90.5, 90.3, 88.4, 84.0, 85.1, 81.9, 82.6,
    84.9, 81.3, 71.9, 74.3, 76.4, 63.3, 71.7,
];
const CIE_S1: [f64; CIE_BANDS] = [
    38.5, 35.0, 43.4, 46.3, 43.9, 37.1, 36.7, 35.9, 32.6, 27.9, 24.3, 20.1, 16.2, 13.2, 8.6, 6.1,
    4.2, 1.9, 0.0, -1.6, -3.5, -3.5, -5.8, -7.2, -8.6, -9.5, -10.9, -10.7, -12.0, -14.0, -13.6,
    -12.0, -13.3, -12.9, -10.6, -11.6,
];
const CIE_S2: [f64; CIE_BANDS] = [
    3.0, 1.2, -1.1, -0.5, -0.7, -1.2, -2.6, -2.9, -2.8, -2.6, -2.6, -1.8, -1.5, -1.3, -1.2, -1.0,
    -0.5, -0.3, 0.0, 0.2, 0.5, 2.1, 3.2, 4.1, 4.7, 5.1, 6.7, 7.3, 8.6, 9.8, 10.2, 8.3, 9.6, 8.5,
    7.0, 7.6,
];

// CIE 13.3 Test Color Samples TCS01..TCS09 spectral reflectance factors (380..=730 nm, 10 nm step)
#[allow(clippy::approx_constant)]
const TCS: [[f64; CIE_BANDS]; 9] = [
    // TCS01: Light greyish red
    [
        0.219, 0.252, 0.256, 0.252, 0.244, 0.237, 0.230, 0.225, 0.220, 0.216, 0.214, 0.214, 0.223,
        0.233, 0.238, 0.236, 0.233, 0.244, 0.272, 0.325, 0.388, 0.427, 0.440, 0.444, 0.448, 0.453,
        0.458, 0.463, 0.468, 0.473, 0.478, 0.483, 0.488, 0.493, 0.498, 0.503,
    ],
    // TCS02: Dark greyish yellow
    [
        0.070, 0.091, 0.111, 0.116, 0.116, 0.116, 0.118, 0.120, 0.125, 0.130, 0.138, 0.150, 0.168,
        0.194, 0.227, 0.266, 0.304, 0.335, 0.353, 0.360, 0.364, 0.367, 0.369, 0.371, 0.372, 0.373,
        0.374, 0.375, 0.376, 0.378, 0.380, 0.383, 0.386, 0.389, 0.393, 0.397,
    ],
    // TCS03: Strong yellow green
    [
        0.065, 0.070, 0.073, 0.074, 0.074, 0.073, 0.073, 0.076, 0.081, 0.092, 0.112, 0.145, 0.198,
        0.264, 0.325, 0.368, 0.391, 0.395, 0.380, 0.356, 0.334, 0.317, 0.306, 0.299, 0.295, 0.292,
        0.291, 0.290, 0.290, 0.291, 0.293, 0.296, 0.300, 0.305, 0.311, 0.318,
    ],
    // TCS04: Moderate yellowish green
    [
        0.074, 0.091, 0.110, 0.124, 0.131, 0.135, 0.140, 0.148, 0.163, 0.186, 0.220, 0.265, 0.314,
        0.352, 0.367, 0.358, 0.330, 0.289, 0.244, 0.203, 0.172, 0.152, 0.140, 0.134, 0.131, 0.130,
        0.130, 0.131, 0.132, 0.134, 0.137, 0.141, 0.146, 0.152, 0.159, 0.167,
    ],
    // TCS05: Light bluish green
    [
        0.186, 0.246, 0.313, 0.354, 0.371, 0.382, 0.391, 0.399, 0.408, 0.415, 0.419, 0.414, 0.395,
        0.365, 0.329, 0.292, 0.258, 0.228, 0.204, 0.185, 0.172, 0.164, 0.160, 0.159, 0.159, 0.160,
        0.162, 0.165, 0.168, 0.172, 0.177, 0.183, 0.190, 0.198, 0.207, 0.217,
    ],
    // TCS06: Light blue
    [
        0.205, 0.296, 0.413, 0.487, 0.525, 0.538, 0.531, 0.506, 0.468, 0.422, 0.372, 0.324, 0.280,
        0.243, 0.214, 0.193, 0.179, 0.170, 0.166, 0.166, 0.169, 0.174, 0.181, 0.189, 0.198, 0.208,
        0.219, 0.231, 0.244, 0.258, 0.273, 0.289, 0.306, 0.324, 0.343, 0.363,
    ],
    // TCS07: Light violet
    [
        0.295, 0.412, 0.509, 0.537, 0.526, 0.491, 0.443, 0.391, 0.341, 0.298, 0.264, 0.240, 0.226,
        0.222, 0.225, 0.233, 0.246, 0.264, 0.288, 0.318, 0.354, 0.394, 0.435, 0.473, 0.505, 0.530,
        0.548, 0.561, 0.571, 0.579, 0.586, 0.592, 0.598, 0.604, 0.610, 0.616,
    ],
    // TCS08: Light reddish purple
    [
        0.278, 0.372, 0.445, 0.463, 0.446, 0.410, 0.369, 0.330, 0.296, 0.268, 0.247, 0.233, 0.227,
        0.230, 0.240, 0.255, 0.275, 0.303, 0.344, 0.402, 0.472, 0.541, 0.598, 0.638, 0.664, 0.681,
        0.692, 0.700, 0.706, 0.711, 0.716, 0.720, 0.724, 0.728, 0.732, 0.736,
    ],
    // TCS09: Strong red (R9)
    [
        0.066, 0.067, 0.066, 0.062, 0.056, 0.051, 0.047, 0.044, 0.042, 0.040, 0.039, 0.039, 0.040,
        0.041, 0.042, 0.044, 0.047, 0.053, 0.066, 0.095, 0.163, 0.300, 0.475, 0.610, 0.692, 0.734,
        0.755, 0.766, 0.773, 0.778, 0.782, 0.785, 0.788, 0.791, 0.794, 0.797,
    ],
];

fn resample_spd_10nm(spectrum: &[(f32, f32)]) -> [f64; CIE_BANDS] {
    let mut sorted: Vec<(f64, f64)> = spectrum
        .iter()
        .filter(|(wl, p)| wl.is_finite() && p.is_finite())
        .map(|&(wl, p)| (f64::from(wl), f64::from(p).max(0.0)))
        .collect();
    sorted.sort_by(|a, b| a.0.total_cmp(&b.0));

    let mut out = [0.0_f64; CIE_BANDS];
    if sorted.is_empty() {
        return out;
    }
    for (i, slot) in out.iter_mut().enumerate() {
        let wl = CIE_WL_START + i as f64 * CIE_WL_STEP;
        if wl <= sorted[0].0 {
            *slot = sorted[0].1;
        } else if wl >= sorted[sorted.len() - 1].0 {
            *slot = sorted[sorted.len() - 1].1;
        } else {
            let pos = sorted.partition_point(|&(w, _)| w < wl);
            let (w0, p0) = sorted[pos - 1];
            let (w1, p1) = sorted[pos];
            let t = if (w1 - w0).abs() > 1e-9 {
                (wl - w0) / (w1 - w0)
            } else {
                0.0
            };
            *slot = p0 + (p1 - p0) * t;
        }
    }
    out
}

fn reference_illuminant_spd(cct_k: f64) -> [f64; CIE_BANDS] {
    let t = cct_k.clamp(2000.0, 25000.0);
    let mut out = [0.0_f64; CIE_BANDS];
    if t < 5000.0 {
        // CIE 13.3 Planckian radiator below 5000 K
        let c2 = 1.4388e-2;
        for (i, slot) in out.iter_mut().enumerate() {
            let lm = (CIE_WL_START + i as f64 * CIE_WL_STEP) * 1e-9;
            let num = (560e-9 / lm).powi(5) * ((c2 / (560e-9 * t)).exp() - 1.0);
            let den = (c2 / (lm * t)).exp() - 1.0;
            *slot = if den > 1e-12 { num / den } else { 1.0 };
        }
    } else {
        // CIE 13.3 D-illuminant series for >= 5000 K
        let xd = if t <= 7000.0 {
            -4.6070e9 / t.powi(3) + 2.9678e6 / t.powi(2) + 0.09911e3 / t + 0.244063
        } else {
            -2.0064e9 / t.powi(3) + 1.9018e6 / t.powi(2) + 0.24748e3 / t + 0.237040
        };
        let yd = -3.000 * xd * xd + 2.870 * xd - 0.275;
        let denom = 0.0241 + 0.2562 * xd - 0.7341 * yd;
        let m1 = (-1.3515 - 1.7703 * xd + 5.9114 * yd) / denom;
        let m2 = (0.0300 - 31.4424 * xd + 30.0717 * yd) / denom;
        for i in 0..CIE_BANDS {
            out[i] = (CIE_S0[i] + m1 * CIE_S1[i] + m2 * CIE_S2[i]).max(0.0);
        }
    }
    out
}

fn spd_to_xyz(spd: &[f64; CIE_BANDS], refl: Option<&[f64; CIE_BANDS]>) -> Xyz {
    let mut x = 0.0;
    let mut y = 0.0;
    let mut z = 0.0;
    let mut y_ref = 0.0;
    for i in 0..CIE_BANDS {
        let r = refl.map_or(1.0, |t| t[i]);
        let p = spd[i] * r;
        x += p * CMF_X[i];
        y += p * CMF_Y[i];
        z += p * CMF_Z[i];
        y_ref += spd[i] * CMF_Y[i];
    }
    let k = if y_ref > 1e-12 { 100.0 / y_ref } else { 1.0 };
    Xyz {
        x: x * k,
        y: y * k,
        z: z * k,
    }
}

fn cie_13_3_cd(u: f64, v: f64) -> (f64, f64) {
    let c = (4.0 - u - 10.0 * v) / v.max(1e-12);
    let d = (1.708 * v + 0.404 - 1.481 * u) / v.max(1e-12);
    (c, d)
}

/// Computes CIE 13.3-1995 Color Rendering Index `Ra` (mean of TCS01..TCS08) and deep-red `R9` (TCS09)
/// from a measured SPD. Returns `None` when fewer than 4 spectral bands are available.
pub fn compute_cri_ra_r9(spectrum: &[(f32, f32)], cct_hint_k: f64) -> Option<(f64, f64)> {
    if spectrum.len() < 4 {
        return None;
    }
    let test_spd = resample_spd_10nm(spectrum);
    let test_white = spd_to_xyz(&test_spd, None);
    let test_xy = test_white.to_xy()?;
    let cct = if cct_hint_k.is_finite() && (2000.0..=25000.0).contains(&cct_hint_k) {
        cct_hint_k
    } else {
        correlated_color_temp(test_xy)
    };
    let ref_spd = reference_illuminant_spd(cct);
    let ref_white = spd_to_xyz(&ref_spd, None);
    let ref_xy = ref_white.to_xy()?;

    let (uk, vk) = cie_1931_xy_to_1960_uv(test_xy);
    let (ur, vr) = cie_1931_xy_to_1960_uv(ref_xy);
    let (ck, dk) = cie_13_3_cd(uk, vk);
    let (cr, dr) = cie_13_3_cd(ur, vr);

    let mut ri = [0.0_f64; 9];
    for (idx, tcs) in TCS.iter().enumerate() {
        let t_xyz = spd_to_xyz(&test_spd, Some(tcs));
        let r_xyz = spd_to_xyz(&ref_spd, Some(tcs));
        let t_xy = t_xyz.to_xy()?;
        let r_xy = r_xyz.to_xy()?;
        let (uki, vki) = cie_1931_xy_to_1960_uv(t_xy);
        let (uri, vri) = cie_1931_xy_to_1960_uv(r_xy);
        // CIE 13.3 von Kries chromatic adaptation in CIE 1960 UCS
        let (cki, dki) = cie_13_3_cd(uki, vki);
        let c_scaled = (cr / ck.max(1e-12)) * cki;
        let d_scaled = (dr / dk.max(1e-12)) * dki;
        let denom = 16.518 + 1.481 * c_scaled - d_scaled;
        let uki_p = (10.872 + 0.404 * c_scaled - 4.0 * d_scaled) / denom.max(1e-12);
        let vki_p = 5.520 / denom.max(1e-12);

        // CIE 1964 U*V*W* uniform color space
        let wr = 25.0 * r_xyz.y.max(0.0).cbrt() - 17.0;
        let ur_star = 13.0 * wr * (uri - ur);
        let vr_star = 13.0 * wr * (vri - vr);

        let wk = 25.0 * t_xyz.y.max(0.0).cbrt() - 17.0;
        let uk_star = 13.0 * wk * (uki_p - ur);
        let vk_star = 13.0 * wk * (vki_p - vr);

        let de =
            ((wr - wk).powi(2) + (ur_star - uk_star).powi(2) + (vr_star - vk_star).powi(2)).sqrt();
        ri[idx] = (100.0 - 4.6 * de).clamp(-100.0, 100.0);
    }

    let ra = (ri[..8].iter().sum::<f64>() / 8.0).clamp(0.0, 100.0);
    let r9 = ri[8].clamp(-100.0, 100.0);
    Some((ra, r9))
}

/// Computes CIE 13.3 CRI `Ra` and deep-red `R9` from normalized SPD pairs `(wavelength_nm, power)`.
/// Returns `(0.0, 0.0)` if the spectrum is too sparse (`< 4` bands).
pub fn estimate_cri_ra_r9(spectrum: &[(f32, f32)], cct_k: f64) -> (f64, f64) {
    compute_cri_ra_r9(spectrum, cct_k).unwrap_or((0.0, 0.0))
}

/// Classic CIE76 ΔE*ab.
pub fn delta_e_76(sample: Lab, reference: Lab) -> f64 {
    ((sample.l - reference.l).powi(2)
        + (sample.a - reference.a).powi(2)
        + (sample.b - reference.b).powi(2))
    .sqrt()
}

/// Chromaticity-only CIEDE2000 (equalizes `L*` to isolate tint/color-cast error from luminance falloff).
pub fn delta_c_2000(sample: Lab, reference: Lab) -> f64 {
    delta_e_2000(
        Lab {
            l: reference.l,
            a: sample.a,
            b: sample.b,
        },
        reference,
    )
}

/// ISO 12646 / practical studio recommendation mapping ambient illuminance (Lux) -> target monitor cd/m².
pub fn recommended_nits_for_ambient_lux(lux: f64) -> f32 {
    if lux <= 32.0 {
        80.0
    } else if lux <= 80.0 {
        100.0
    } else if lux <= 200.0 {
        120.0
    } else if lux <= 450.0 {
        140.0
    } else {
        160.0
    }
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

    #[test]
    fn cie_13_3_cri_is_100_for_d65_and_low_for_narrow_spike() {
        let d65_spd: Vec<(f32, f32)> = reference_illuminant_spd(6504.0)
            .iter()
            .enumerate()
            .map(|(i, &v)| ((380 + i * 10) as f32, v as f32))
            .collect();
        let (ra, r9) = compute_cri_ra_r9(&d65_spd, 6504.0).unwrap();
        assert!(ra > 99.0, "D65 Ra should be ~100, got {ra}");
        assert!(r9 > 99.0, "D65 R9 should be ~100, got {r9}");

        // Narrow RGB spike without deep red (660 nm+) should have much lower R9
        let spike: Vec<(f32, f32)> = (0..36)
            .map(|i| {
                let wl = (380 + i * 10) as f32;
                let p = if (wl - 450.0).abs() <= 10.0 {
                    1.0
                } else if (wl - 540.0).abs() <= 10.0 {
                    0.9
                } else if (wl - 610.0).abs() <= 10.0 {
                    0.8
                } else {
                    0.02
                };
                (wl, p)
            })
            .collect();
        let (ra_s, r9_s) = compute_cri_ra_r9(&spike, 6500.0).unwrap();
        assert!(ra_s < 85.0, "Narrow spike Ra should be < 85, got {ra_s}");
        assert!(r9_s < 50.0, "Narrow spike R9 should be < 50, got {r9_s}");
        assert!(compute_cri_ra_r9(&[(450.0, 1.0)], 6500.0).is_none());
    }

    #[test]
    fn lab_to_srgb_preserves_neutral_gray_under_d50_adaptation() {
        let rgb = lab_to_srgb_u8(Lab {
            l: 50.0,
            a: 0.0,
            b: 0.0,
        });
        assert!((rgb[0] as i32 - rgb[1] as i32).abs() <= 1);
        assert!((rgb[1] as i32 - rgb[2] as i32).abs() <= 1);
    }
}
