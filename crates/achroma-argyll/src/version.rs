//! ArgyllCMS version floor (>= 3.0.0) and pinned official 3.5.x download manifest.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct ArgyllVersion {
    pub major: u16,
    pub minor: u16,
    pub patch: u16,
}

impl ArgyllVersion {
    pub const MIN_SUPPORTED: Self = Self {
        major: 3,
        minor: 0,
        patch: 0,
    };

    /// Parses strings like "Version 3.5.0" or "ArgyllCMS V3.3.0".
    pub fn parse_from_banner(text: &str) -> Option<Self> {
        for token in text.split(|c: char| !(c.is_ascii_digit() || c == '.')) {
            let parts: Vec<&str> = token.split('.').collect();
            if parts.len() == 3
                && let (Ok(major), Ok(minor), Ok(patch)) = (
                    parts[0].parse::<u16>(),
                    parts[1].parse::<u16>(),
                    parts[2].parse::<u16>(),
                )
            {
                return Some(Self {
                    major,
                    minor,
                    patch,
                });
            }
        }
        None
    }
}

impl std::fmt::Display for ArgyllVersion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum BinaryAvailability {
    Ready {
        bin_dir: PathBuf,
        version: ArgyllVersion,
    },
    LegacySystemPackage {
        bin_dir: PathBuf,
        version: ArgyllVersion,
    },
    Missing,
}

pub fn check_version_floor(bin_dir: PathBuf, version: ArgyllVersion) -> BinaryAvailability {
    if version >= ArgyllVersion::MIN_SUPPORTED {
        BinaryAvailability::Ready { bin_dir, version }
    } else {
        BinaryAvailability::LegacySystemPackage { bin_dir, version }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OfficialArchiveEntry {
    pub target_os: &'static str,
    pub target_arch: &'static str,
    pub version: &'static str,
    pub url: &'static str,
    /// Verified SHA-256 hex digest populated before release publishing.
    pub sha256: &'static str,
}

pub const OFFICIAL_3_5_0_MANIFEST: &[OfficialArchiveEntry] = &[
    OfficialArchiveEntry {
        target_os: "linux",
        target_arch: "x86_64",
        version: "3.5.0",
        url: "https://www.argyllcms.com/Argyll_V3.5.0_linux_x86_64_bin.tgz",
        sha256: "pending-release-pin-linux-x86_64",
    },
    OfficialArchiveEntry {
        target_os: "windows",
        target_arch: "x86_64",
        version: "3.5.0",
        url: "https://www.argyllcms.com/Argyll_V3.5.0_win64_exe.zip",
        sha256: "pending-release-pin-win64",
    },
    OfficialArchiveEntry {
        target_os: "macos",
        target_arch: "aarch64",
        version: "3.5.0",
        url: "https://www.argyllcms.com/Argyll_V3.5.0_osxarm_bin.tgz",
        sha256: "pending-release-pin-macos-arm64",
    },
    OfficialArchiveEntry {
        target_os: "macos",
        target_arch: "x86_64",
        version: "3.5.0",
        url: "https://www.argyllcms.com/Argyll_V3.5.0_osx64_bin.tgz",
        sha256: "pending-release-pin-macos-x86_64",
    },
];

pub fn manifest_for_current_target() -> Option<&'static OfficialArchiveEntry> {
    OFFICIAL_3_5_0_MANIFEST
        .iter()
        .find(|e| e.target_os == std::env::consts::OS && e.target_arch == std::env::consts::ARCH)
}

pub fn verify_sha256_hex(bytes: &[u8], expected_hex: &str) -> bool {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    let digest = hasher.finalize();
    let actual: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    actual.eq_ignore_ascii_case(expected_hex.trim())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_version_and_enforces_3_0_floor() {
        let v35 = ArgyllVersion::parse_from_banner("Calibrate a Display, Version 3.5.0").unwrap();
        assert!(matches!(
            check_version_floor(PathBuf::from("/usr/bin"), v35),
            BinaryAvailability::Ready { .. }
        ));

        let v23 = ArgyllVersion::parse_from_banner("ArgyllCMS V2.3.1").unwrap();
        assert!(matches!(
            check_version_floor(PathBuf::from("/usr/bin"), v23),
            BinaryAvailability::LegacySystemPackage { .. }
        ));
    }

    #[test]
    fn verifies_sha256_digest() {
        assert!(verify_sha256_hex(
            b"achroma",
            "1c0f15a9cd9dbc2ed48911d4e467e994111995f1fabe19a283e2650fe84725b4"
        ));
        assert!(!verify_sha256_hex(b"achroma", "0000"));
    }
}
