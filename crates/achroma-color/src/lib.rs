//! Pure-Rust colorimetry, CGATS parsing, ICC tag inspection, and 16-bit scanner TIFF checks.

pub mod cgats;
pub mod cie;
pub mod icc;
pub mod tiff_check;

pub use cgats::{CgatsDocument, CgatsError};
pub use cie::{Lab, Xy, Xyz, cie_1931_xy_to_1976_uv, correlated_color_temp, delta_e_2000};
pub use icc::{IccSummary, VcgtCurve, inspect_icc_bytes};
pub use tiff_check::{ScannerImageAudit, audit_tiff_bytes};
