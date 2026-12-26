//! Pure-Rust colorimetry, gamut coverage, CCMX solver, CGATS, ICC inspection,
//! verification statistics, target `.cht` templates, and 16-bit TIFF auditing.

pub mod ccmx;
pub mod cgats;
pub mod cie;
pub mod gamut;
pub mod icc;
pub mod target_cht;
pub mod tiff_check;
pub mod verify;

pub use ccmx::{CcmxMatrix, solve_ccmx_3x3};
pub use cgats::{CgatsDocument, CgatsError};
pub use cie::{
    D50_XYZ, D65_XYZ, Lab, Xy, Xyz, cie_1931_xy_to_1976_uv, correlated_color_temp, delta_e_2000,
};
pub use gamut::{
    ADOBE_RGB_PRIMARIES, DISPLAY_P3_PRIMARIES, GamutMetrics, SRGB_PRIMARIES, compute_gamut_metrics,
    polygon_area,
};
pub use icc::{IccSummary, VcgtCurve, inspect_icc_bytes};
pub use target_cht::{PatchBox, TargetKind, TargetTemplate, detect_patch_outliers};
pub use tiff_check::{ScannerImageAudit, audit_tiff_bytes};
pub use verify::{
    PatchVerification, VerificationReport, VerificationSample, evaluate_verification,
};
