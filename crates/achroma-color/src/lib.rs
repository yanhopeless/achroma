//! Pure-Rust colorimetry, gamut coverage, CCMX solver, CGATS, ICC inspection,
//! 3D LUT `.cube` export, 9/25-point display uniformity, verification statistics,
//! target `.cht` templates, and 16-bit scanner TIFF decoding & pyramid.

pub mod ccmx;
pub mod cgats;
pub mod cie;
pub mod gamut;
pub mod icc;
pub mod lut3d;
pub mod target_cht;
pub mod tiff_check;
pub mod uniformity;
pub mod verify;

pub use ccmx::{CcmxMatrix, solve_ccmx_3x3};
pub use cgats::{CgatsDocument, CgatsError};
pub use cie::{
    D50_XYZ, D65_XYZ, Lab, Xy, Xyz, cie_1931_xy_to_1976_uv, correlated_color_temp, delta_e_2000,
    estimate_cri_ra_r9, lab_to_srgb_u8, recommended_nits_for_ambient_lux,
};
pub use gamut::{
    ADOBE_RGB_PRIMARIES, DISPLAY_P3_PRIMARIES, GamutMetrics, SRGB_PRIMARIES, compute_gamut_metrics,
    polygon_area,
};
pub use icc::{IccSummary, VcgtCurve, inspect_icc_bytes, inspect_icc_file};
pub use lut3d::{Lut3dSpec, LutIntent, LutSourceSpace, generate_cube_lut, source_space_primaries};
pub use target_cht::{
    PatchBox, PatchOutlier, TargetKind, TargetTemplate, detect_patch_outliers,
    detect_patch_outliers_in_quad,
};
pub use tiff_check::{
    Decoded16BitImage, ScannerImageAudit, audit_tiff_bytes, decode_16bit_tiff_bytes,
    synthesize_demo_target_16bit,
};
pub use uniformity::{UniformityCell, UniformityGrid};
pub use verify::{
    PatchVerification, VerificationReport, VerificationSample, evaluate_verification,
};
