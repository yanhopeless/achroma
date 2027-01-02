//! ArgyllCMS version floor (>= 3.0.0) and verified official 3.5.0 download manifest
//! (matching live argyllcms.com archive names across Windows x64/ARM64, macOS arm64/x64, and Linux x64).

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

    /// Parses strings like "Version 3.5.0" or "ArgyllCMS V3.3.0", preferring anchored version lines.
    pub fn parse_from_banner(text: &str) -> Option<Self> {
        let parse_triple = |segment: &str| -> Option<Self> {
            for token in segment.split(|c: char| !(c.is_ascii_digit() || c == '.')) {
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
        };
        for line in text.lines() {
            let lower = line.to_ascii_lowercase();
            if let Some(idx) = lower.find("version")
                && let Some(v) = parse_triple(&line[idx..])
            {
                return Some(v);
            }
            if let Some(idx) = lower.find("argyll")
                && let Some(v) = parse_triple(&line[idx..])
            {
                return Some(v);
            }
        }
        parse_triple(text)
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
    MissingLibrary {
        library: String,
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
    /// Optional expected SHA-256 hex digest (empty string means verify HTTPS TLS + binary version >= 3.0).
    pub sha256: &'static str,
}

pub const ARGYLL_3_5_0_SRC_URL: &str = "https://www.argyllcms.com/Argyll_V3.5.0_src.zip";

pub const OFFICIAL_3_5_0_MANIFEST: &[OfficialArchiveEntry] = &[
    OfficialArchiveEntry {
        target_os: "linux",
        target_arch: "x86_64",
        version: "3.5.0",
        url: "https://www.argyllcms.com/Argyll_V3.5.0_linux_x86_64_bin.tgz",
        sha256: "0d1da052de22396f4141c5ca3ee0c17a434bc142048a327dd86565a9f20d0c13",
    },
    OfficialArchiveEntry {
        target_os: "windows",
        target_arch: "x86_64",
        version: "3.5.0",
        url: "https://www.argyllcms.com/Argyll_V3.5.0_win64_exe.zip",
        sha256: "c80f78ba30e715079a00a14c2e7c9f533c58e6c8fdbc27f2d32b3d7813f9d132",
    },
    OfficialArchiveEntry {
        target_os: "windows",
        target_arch: "aarch64",
        version: "3.5.0",
        url: "https://www.argyllcms.com/Argyll_V3.5.0_win_arm64_exe.zip",
        sha256: "e154c7e4db8e25ad1720280190edd344a16ce89c48ac8af52878221cce1ce787",
    },
    OfficialArchiveEntry {
        target_os: "macos",
        target_arch: "aarch64",
        version: "3.5.0",
        url: "https://www.argyllcms.com/Argyll_V3.5.0_macOS11_arm64_bin.tgz",
        sha256: "b1f27d638ddca054db3f5ff866410d5b36f179770cee5591f116352b1853d957",
    },
    OfficialArchiveEntry {
        target_os: "macos",
        target_arch: "x86_64",
        version: "3.5.0",
        url: "https://www.argyllcms.com/Argyll_V3.5.0_osx10.6_x86_64_bin.tgz",
        sha256: "69fcab29d555890434e90c91f7a2b86f0a21551f194dd816a8681d0f7e99a01d",
    },
];

pub fn manifest_for_current_target() -> Option<&'static OfficialArchiveEntry> {
    OFFICIAL_3_5_0_MANIFEST
        .iter()
        .find(|e| e.target_os == std::env::consts::OS && e.target_arch == std::env::consts::ARCH)
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

pub fn verify_sha256_hex(bytes: &[u8], expected_hex: &str) -> bool {
    sha256_hex(bytes).eq_ignore_ascii_case(expected_hex.trim())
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
