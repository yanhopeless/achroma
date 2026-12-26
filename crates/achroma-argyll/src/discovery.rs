//! Automatic discovery of external ArgyllCMS 3.0+ binaries without touching system packages.

use crate::version::{ArgyllVersion, BinaryAvailability, check_version_floor};
use std::path::{Path, PathBuf};
use std::process::Command;

/// App-local directory where Achroma installs standalone official ArgyllCMS 3.5.x archives.
pub fn default_managed_argyll_dir() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        let base = std::env::var("LOCALAPPDATA").unwrap_or_else(|_| ".".into());
        PathBuf::from(base)
            .join("Achroma")
            .join("argyll")
            .join("bin")
    }
    #[cfg(target_os = "macos")]
    {
        let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
        PathBuf::from(home).join("Library/Application Support/Achroma/argyll/bin")
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
        PathBuf::from(home).join(".local/share/achroma/argyll/bin")
    }
}

pub fn resolve_tool_path(bin_dir: &Path, tool_name: &str) -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        bin_dir.join(format!("{tool_name}.exe"))
    }
    #[cfg(not(target_os = "windows"))]
    {
        bin_dir.join(tool_name)
    }
}

/// Probes managed dir, optional user override dir, and system `PATH` for ArgyllCMS.
pub fn discover_argyll(user_override_dir: Option<&Path>) -> BinaryAvailability {
    let mut candidates = Vec::new();
    if let Some(dir) = user_override_dir {
        candidates.push(dir.to_path_buf());
    }
    candidates.push(default_managed_argyll_dir());
    if let Some(path_var) = std::env::var_os("PATH") {
        candidates.extend(std::env::split_paths(&path_var));
    }

    let mut legacy_fallback: Option<BinaryAvailability> = None;
    for dir in candidates {
        let dispcal = resolve_tool_path(&dir, "dispcal");
        if !dispcal.is_file() {
            continue;
        }
        if let Some(version) = probe_binary_version(&dispcal) {
            let status = check_version_floor(dir, version);
            match status {
                BinaryAvailability::Ready { .. } => return status,
                BinaryAvailability::LegacySystemPackage { .. } => {
                    if legacy_fallback.is_none() {
                        legacy_fallback = Some(status);
                    }
                }
                BinaryAvailability::Missing => {}
            }
        }
    }

    legacy_fallback.unwrap_or(BinaryAvailability::Missing)
}

fn probe_binary_version(dispcal_path: &Path) -> Option<ArgyllVersion> {
    let out = Command::new(dispcal_path).arg("-?").output().ok()?;
    let combined = format!(
        "{}\n{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    ArgyllVersion::parse_from_banner(&combined)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn discovery_returns_valid_state_without_panic() {
        let status = discover_argyll(None);
        match status {
            BinaryAvailability::Ready { version, .. } => {
                assert!(version >= ArgyllVersion::MIN_SUPPORTED);
            }
            BinaryAvailability::LegacySystemPackage { version, .. } => {
                assert!(version < ArgyllVersion::MIN_SUPPORTED);
            }
            BinaryAvailability::Missing => {}
        }
    }
}
