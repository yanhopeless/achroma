//! Automatic discovery of bundled Sidecar ArgyllCMS 3.5+ binaries, user-managed runtimes,
//! custom override paths, and system `PATH` without modifying distro packages.

use crate::version::{ArgyllVersion, BinaryAvailability, check_version_floor};
use std::path::{Path, PathBuf};
use std::process::Command;

/// App-local directory where Achroma installs standalone official ArgyllCMS 3.5.x archives.
pub fn default_managed_argyll_dir() -> PathBuf {
    if let Ok(data_dir) = std::env::var("ACHROMA_DATA_DIR")
        && !data_dir.is_empty()
    {
        return PathBuf::from(data_dir).join("argyll").join("bin");
    }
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

/// Candidate sidecar directories bundled inside Standard (non-Lite) Achroma releases.
pub fn bundled_sidecar_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    if let Ok(exe) = std::env::current_exe()
        && let Some(exe_dir) = exe.parent()
    {
        // Linux & Windows portable bundles: <app_dir>/argyll/bin
        dirs.push(exe_dir.join("argyll").join("bin"));
        // macOS .app bundle: Achroma.app/Contents/MacOS/../Resources/argyll/<arch>/bin & Resources/argyll/bin
        if let Some(contents_dir) = exe_dir.parent() {
            let res_argyll = contents_dir.join("Resources").join("argyll");
            #[cfg(target_arch = "aarch64")]
            dirs.push(res_argyll.join("arm64").join("bin"));
            #[cfg(target_arch = "x86_64")]
            dirs.push(res_argyll.join("x86_64").join("bin"));
            dirs.push(res_argyll.join("bin"));
        }
    }
    dirs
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

/// Resolves an ArgyllCMS reference file (`.cht`, `.ccss`, `.cie`) from `<bin_dir>/../ref/`.
pub fn resolve_ref_file(bin_dir: &Path, filename: &str) -> Option<PathBuf> {
    let candidate = bin_dir.parent()?.join("ref").join(filename);
    if candidate.is_file() {
        return Some(candidate);
    }
    let system_ref = Path::new("/usr/share/color/argyll/ref").join(filename);
    if system_ref.is_file() {
        return Some(system_ref);
    }
    None
}

/// Probes user override dir, bundled sidecar dirs, managed dir, and system `PATH` for ArgyllCMS 3.0+.
pub fn discover_argyll(user_override_dir: Option<&Path>) -> BinaryAvailability {
    let mut candidates = Vec::new();
    if let Some(dir) = user_override_dir {
        candidates.push(dir.to_path_buf());
        candidates.push(dir.join("bin"));
    }
    candidates.extend(bundled_sidecar_dirs());
    candidates.push(default_managed_argyll_dir());
    if let Some(path_var) = std::env::var_os("PATH") {
        candidates.extend(std::env::split_paths(&path_var));
    }

    let mut fallback = BinaryAvailability::Missing;
    for dir in candidates {
        let dispcal = resolve_tool_path(&dir, "dispcal");
        if !dispcal.is_file() {
            continue;
        }
        // Prefer `targen` / `colprof` for version banner probing because they never enumerate
        // X11 displays or USB/serial ports (which can stall `dispcal -?` on headless/Wayland hosts).
        let probe_bin = ["targen", "colprof"]
            .iter()
            .map(|t| resolve_tool_path(&dir, t))
            .find(|p| p.is_file())
            .unwrap_or(dispcal);
        if let Some(output) = probe_binary_output(&probe_bin) {
            let status = probe_status(dir, &output);
            if matches!(status, BinaryAvailability::Ready { .. }) {
                return status;
            }
            if matches!(fallback, BinaryAvailability::Missing) {
                fallback = status;
            }
        }
    }

    fallback
}

fn probe_status(dir: PathBuf, output: &str) -> BinaryAvailability {
    // A loader diagnostic can contain the Achroma version in the executable path.
    // Check for it before interpreting any version number as an ArgyllCMS banner.
    if let Some((_, detail)) = output.split_once("error while loading shared libraries: ")
        && let Some((library, _)) = detail.split_once(':')
        && !library.is_empty()
    {
        return BinaryAvailability::MissingLibrary {
            library: library.to_owned(),
        };
    }
    ArgyllVersion::parse_from_banner(output)
        .map(|version| check_version_floor(dir, version))
        .unwrap_or(BinaryAvailability::Missing)
}

fn probe_binary_output(tool_path: &Path) -> Option<String> {
    use std::io::Read;
    use std::process::Stdio;
    use std::time::{Duration, Instant};

    let mut child = Command::new(tool_path)
        .arg("-?")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .ok()?;

    let deadline = Instant::now() + Duration::from_secs(2);
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if Instant::now() < deadline => {
                std::thread::sleep(Duration::from_millis(15));
            }
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                break;
            }
        }
    }

    let mut combined = String::new();
    if let Some(mut out) = child.stdout.take() {
        let _ = out.read_to_string(&mut combined);
    }
    combined.push('\n');
    if let Some(mut err) = child.stderr.take() {
        let _ = err.read_to_string(&mut combined);
    }
    Some(combined)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loader_errors_do_not_use_the_bundle_path_as_the_argyll_version() {
        let output = "/tmp/achroma-v3.5.0/argyll/bin/targen: error while loading shared libraries: libXss.so.1: cannot open shared object file: No such file or directory";
        assert_eq!(
            probe_status(PathBuf::new(), output),
            BinaryAvailability::MissingLibrary {
                library: "libXss.so.1".into()
            }
        );
    }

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
            BinaryAvailability::MissingLibrary { library } => assert!(!library.is_empty()),
            BinaryAvailability::Missing => {}
        }
    }
}
