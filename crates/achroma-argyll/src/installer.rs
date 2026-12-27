//! Official ArgyllCMS 3.x offline archive importer (`.tgz` / `.tar.gz` / `.zip`) and
//! SHA-256 verified HTTPS downloader installing into Achroma's isolated app-local bin dir.

use crate::discovery::{default_managed_argyll_dir, discover_argyll};
use crate::version::{BinaryAvailability, OfficialArchiveEntry, verify_sha256_hex};
use flate2::read::GzDecoder;
use std::fs::{self, File};
use std::io::{self, Cursor};
use std::path::{Path, PathBuf};
use std::process::Command;
use tar::Archive;
use thiserror::Error;
use zip::ZipArchive;

#[derive(Debug, Error)]
pub enum InstallError {
    #[error("I/O error: {0}")]
    Io(#[from] io::Error),
    #[error("ZIP archive error: {0}")]
    Zip(#[from] zip::result::ZipError),
    #[error("SHA-256 verification failed for downloaded/imported ArgyllCMS archive")]
    ChecksumMismatch,
    #[error("Unsupported archive format (expected .zip, .tgz, or .tar.gz): {0}")]
    UnsupportedFormat(String),
    #[error("No ArgyllCMS executables found inside archive")]
    NoBinariesFound,
    #[error("HTTPS download failed: {0}")]
    DownloadFailed(String),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InstallReport {
    pub bin_dir: PathBuf,
    pub extracted_count: usize,
    pub availability: BinaryAvailability,
}

/// Installs an offline ArgyllCMS archive (`.zip`, `.tgz`, or `.tar.gz`) into `target_bin_dir`.
///
/// If `expected_sha256` is `Some(hex)` and not a placeholder (`pending-...`), verifies the
/// archive digest before extracting any file.
pub fn install_argyll_archive(
    archive_path: &Path,
    target_bin_dir: &Path,
    expected_sha256: Option<&str>,
) -> Result<InstallReport, InstallError> {
    let bytes = fs::read(archive_path)?;
    if let Some(hex) = expected_sha256
        && !hex.is_empty()
        && !hex.starts_with("pending-")
        && !verify_sha256_hex(&bytes, hex)
    {
        return Err(InstallError::ChecksumMismatch);
    }

    fs::create_dir_all(target_bin_dir)?;
    let lower = archive_path
        .file_name()
        .map(|n| n.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();

    let extracted_count = if lower.ends_with(".zip") {
        extract_zip_bins(&bytes, target_bin_dir)?
    } else if lower.ends_with(".tgz") || lower.ends_with(".tar.gz") {
        extract_tgz_bins(&bytes, target_bin_dir)?
    } else {
        return Err(InstallError::UnsupportedFormat(
            archive_path.display().to_string(),
        ));
    };

    if extracted_count == 0 {
        return Err(InstallError::NoBinariesFound);
    }

    let availability = discover_argyll(Some(target_bin_dir));
    Ok(InstallReport {
        bin_dir: target_bin_dir.to_path_buf(),
        extracted_count,
        availability,
    })
}

/// Downloads the official ArgyllCMS archive for the current host via OS TLS (`curl`)
/// and installs it into Achroma's isolated managed runtime directory.
pub fn download_and_install_official_argyll(
    entry: &OfficialArchiveEntry,
    expected_sha256_override: Option<&str>,
) -> Result<InstallReport, InstallError> {
    let target_bin_dir = default_managed_argyll_dir();
    let staging_dir = target_bin_dir
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join("downloads");
    fs::create_dir_all(&staging_dir)?;

    let file_name = entry.url.rsplit('/').next().unwrap_or("Argyll_archive.tgz");
    let archive_path = staging_dir.join(file_name);

    let out = Command::new("curl")
        .args([
            "-fSL",
            "--proto",
            "=https",
            "--tlsv1.2",
            "--max-time",
            "180",
            "-o",
        ])
        .arg(&archive_path)
        .arg(entry.url)
        .output()
        .map_err(|e| InstallError::DownloadFailed(format!("failed to invoke curl: {e}")))?;

    if !out.status.success() {
        return Err(InstallError::DownloadFailed(
            String::from_utf8_lossy(&out.stderr).trim().to_owned(),
        ));
    }

    let sha = expected_sha256_override.or(Some(entry.sha256));
    let report = install_argyll_archive(&archive_path, &target_bin_dir, sha)?;
    let _ = fs::remove_file(&archive_path);
    Ok(report)
}

fn is_argyll_bin_entry(raw_name: &str) -> Option<String> {
    let norm = raw_name.replace('\\', "/");
    let parts: Vec<&str> = norm.split('/').filter(|s| !s.is_empty()).collect();
    if parts.is_empty() {
        return None;
    }
    let file_name = *parts.last()?;
    if file_name.is_empty() || file_name.starts_with('.') {
        return None;
    }
    // Extract files located inside a `bin/` directory, or root-level Argyll executables.
    let in_bin = parts.iter().any(|p| p.eq_ignore_ascii_case("bin"));
    if in_bin || is_known_argyll_binary_name(file_name) {
        Some(file_name.to_owned())
    } else {
        None
    }
}

fn is_known_argyll_binary_name(name: &str) -> bool {
    let stem = name.strip_suffix(".exe").unwrap_or(name);
    matches!(
        stem,
        "dispcal"
            | "dispread"
            | "dispwin"
            | "colprof"
            | "profcheck"
            | "spotread"
            | "targen"
            | "printtarg"
            | "chartread"
            | "scanin"
            | "ccxxmake"
            | "oeminst"
            | "xicclu"
            | "iccdump"
            | "collink"
    )
}

fn extract_zip_bins(bytes: &[u8], target_bin_dir: &Path) -> Result<usize, InstallError> {
    let mut archive = ZipArchive::new(Cursor::new(bytes))?;
    let mut count = 0_usize;
    for i in 0..archive.len() {
        let mut entry = archive.by_index(i)?;
        if entry.is_dir() {
            continue;
        }
        let name = entry.name()?.into_owned();
        let Some(file_name) = is_argyll_bin_entry(&name) else {
            continue;
        };
        let out_path = target_bin_dir.join(file_name);
        let mut out_file = File::create(&out_path)?;
        io::copy(&mut entry, &mut out_file)?;
        set_executable_if_unix(&out_path)?;
        count += 1;
    }
    Ok(count)
}

fn extract_tgz_bins(bytes: &[u8], target_bin_dir: &Path) -> Result<usize, InstallError> {
    let gz = GzDecoder::new(Cursor::new(bytes));
    let mut archive = Archive::new(gz);
    let mut count = 0_usize;
    for entry_res in archive.entries()? {
        let mut entry = entry_res?;
        if !entry.header().entry_type().is_file() {
            continue;
        }
        let path_str = entry.path()?.to_string_lossy().into_owned();
        let Some(file_name) = is_argyll_bin_entry(&path_str) else {
            continue;
        };
        let out_path = target_bin_dir.join(file_name);
        let mut out_file = File::create(&out_path)?;
        io::copy(&mut entry, &mut out_file)?;
        set_executable_if_unix(&out_path)?;
        count += 1;
    }
    Ok(count)
}

#[cfg(unix)]
fn set_executable_if_unix(path: &Path) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    let mut perms = fs::metadata(path)?.permissions();
    perms.set_mode(0o755);
    fs::set_permissions(path, perms)
}

#[cfg(not(unix))]
fn set_executable_if_unix(_path: &Path) -> io::Result<()> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use flate2::Compression;
    use flate2::write::GzEncoder;
    use std::io::Write;
    use zip::write::SimpleFileOptions;

    #[test]
    fn extracts_tgz_and_zip_archives_and_rejects_bad_sha256() {
        let tmp =
            std::env::temp_dir().join(format!("achroma-argyll-inst-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();

        // Build synthetic .tgz archive
        let tgz_path = tmp.join("Argyll_V3.5.0_test.tgz");
        {
            let file = File::create(&tgz_path).unwrap();
            let enc = GzEncoder::new(file, Compression::default());
            let mut tar = tar::Builder::new(enc);
            let data = b"#!/bin/sh\necho 'Calibrate a Display, Version 3.5.0'\n";
            let mut hdr = tar::Header::new_gnu();
            hdr.set_size(data.len() as u64);
            hdr.set_mode(0o755);
            hdr.set_cksum();
            tar.append_data(&mut hdr, "Argyll_V3.5.0/bin/dispcal", &data[..])
                .unwrap();
            tar.finish().unwrap();
        }

        let target_bin = tmp.join("managed_bin_tgz");
        // Tampered hash must be rejected
        assert!(matches!(
            install_argyll_archive(&tgz_path, &target_bin, Some("deadbeef")),
            Err(InstallError::ChecksumMismatch)
        ));

        let rep = install_argyll_archive(&tgz_path, &target_bin, None).unwrap();
        assert_eq!(rep.extracted_count, 1);
        assert!(target_bin.join("dispcal").is_file());

        // Build synthetic .zip archive
        let zip_path = tmp.join("Argyll_V3.5.0_win.zip");
        {
            let file = File::create(&zip_path).unwrap();
            let mut zw = zip::ZipWriter::new(file);
            zw.start_file(
                "Argyll_V3.5.0/bin/dispcal.exe",
                SimpleFileOptions::default(),
            )
            .unwrap();
            zw.write_all(b"MZ_FAKE_DISPCAL").unwrap();
            zw.finish().unwrap();
        }
        let target_zip = tmp.join("managed_bin_zip");
        let rep_zip = install_argyll_archive(&zip_path, &target_zip, None).unwrap();
        assert_eq!(rep_zip.extracted_count, 1);
        assert!(target_zip.join("dispcal.exe").is_file());

        let _ = fs::remove_dir_all(&tmp);
    }
}
