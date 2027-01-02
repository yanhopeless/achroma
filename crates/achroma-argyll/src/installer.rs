//! Official ArgyllCMS 3.x offline archive importer (`.tgz` / `.tar.gz` / `.zip`) and
//! HTTPS downloader installing `bin/`, `ref/` (`.cht`/`.ccss`/`.cie`), `usb/`, and `License.txt`
//! into Achroma's isolated app-local runtime directory with anti-zip-bomb & checksum guards.

use crate::discovery::{default_managed_argyll_dir, discover_argyll};
use crate::version::{BinaryAvailability, OfficialArchiveEntry, sha256_hex, verify_sha256_hex};
use flate2::read::GzDecoder;
use std::fs::{self, File};
use std::io::{self, Cursor, Read};
use std::path::{Path, PathBuf};
use std::process::Command;
use tar::Archive;
use thiserror::Error;
use zip::ZipArchive;

/// Maximum uncompressed bytes allowed during archive extraction (anti zip-bomb protection).
const MAX_EXTRACT_BYTES: u64 = 256 * 1024 * 1024;

#[derive(Debug, Error)]
pub enum InstallError {
    #[error("I/O error: {0}")]
    Io(#[from] io::Error),
    #[error("ZIP archive error: {0}")]
    Zip(#[from] zip::result::ZipError),
    #[error("SHA-256 verification failed for downloaded/imported ArgyllCMS archive")]
    ChecksumMismatch,
    #[error("Archive exceeds safety extraction cap (256 MB)")]
    ArchiveTooLarge,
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
    pub extracted_refs: usize,
    pub archive_sha256: String,
    pub availability: BinaryAvailability,
}

/// Installs an offline ArgyllCMS archive (`.zip`, `.tgz`, or `.tar.gz`) into `target_bin_dir`
/// (and sibling `ref/`, `usb/`, `License.txt` directories under `target_bin_dir.parent()`).
pub fn install_argyll_archive(
    archive_path: &Path,
    target_bin_dir: &Path,
    expected_sha256: Option<&str>,
) -> Result<InstallReport, InstallError> {
    let meta = fs::metadata(archive_path)?;
    if meta.len() > MAX_EXTRACT_BYTES {
        return Err(InstallError::ArchiveTooLarge);
    }
    let bytes = fs::read(archive_path)?;
    let actual_sha = sha256_hex(&bytes);
    if let Some(hex) = expected_sha256
        && (hex.trim().is_empty() || !verify_sha256_hex(&bytes, hex))
    {
        return Err(InstallError::ChecksumMismatch);
    }

    let root_dir = target_bin_dir
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| target_bin_dir.to_path_buf());
    // Stage extraction into a temporary sibling directory so a corrupt/truncated archive
    // never leaves a half-overwritten runtime directory.
    let staging_root = root_dir.join(format!(".staging_{}", std::process::id()));
    let _ = fs::remove_dir_all(&staging_root);
    let staging_bin = staging_root.join("bin");
    fs::create_dir_all(&staging_bin)?;
    fs::create_dir_all(staging_root.join("ref"))?;
    fs::create_dir_all(staging_root.join("usb"))?;

    let lower = archive_path
        .file_name()
        .map(|n| n.to_string_lossy().to_ascii_lowercase())
        .unwrap_or_default();

    let extract_res = if lower.ends_with(".zip") {
        extract_zip_payload(&bytes, &staging_root, &staging_bin)
    } else if lower.ends_with(".tgz") || lower.ends_with(".tar.gz") {
        extract_tgz_payload(&bytes, &staging_root, &staging_bin)
    } else {
        Err(InstallError::UnsupportedFormat(
            archive_path.display().to_string(),
        ))
    };

    let (extracted_bins, extracted_refs) = match extract_res {
        Ok(counts) if counts.0 > 0 => counts,
        Ok(_) => {
            let _ = fs::remove_dir_all(&staging_root);
            return Err(InstallError::NoBinariesFound);
        }
        Err(err) => {
            let _ = fs::remove_dir_all(&staging_root);
            return Err(err);
        }
    };

    fs::create_dir_all(target_bin_dir)?;
    fs::create_dir_all(root_dir.join("ref"))?;
    fs::create_dir_all(root_dir.join("usb"))?;
    copy_dir_recursive(&staging_bin, target_bin_dir)?;
    copy_dir_recursive(&staging_root.join("ref"), &root_dir.join("ref"))?;
    copy_dir_recursive(&staging_root.join("usb"), &root_dir.join("usb"))?;
    for lic in ["License.txt", "License2.txt", "License3.txt"] {
        let src = staging_root.join(lic);
        if src.is_file() {
            let _ = fs::copy(&src, root_dir.join(lic));
        }
    }
    let _ = fs::remove_dir_all(&staging_root);

    let availability = discover_argyll(Some(target_bin_dir));
    Ok(InstallReport {
        bin_dir: target_bin_dir.to_path_buf(),
        extracted_count: extracted_bins,
        extracted_refs,
        archive_sha256: actual_sha,
        availability,
    })
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> io::Result<()> {
    if !src.exists() {
        return Ok(());
    }
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let sp = entry.path();
        let dp = dst.join(entry.file_name());
        if sp.is_dir() {
            copy_dir_recursive(&sp, &dp)?;
        } else {
            fs::copy(&sp, &dp)?;
            #[cfg(unix)]
            if let Ok(m) = fs::metadata(&sp) {
                let _ = fs::set_permissions(&dp, m.permissions());
            }
        }
    }
    Ok(())
}

/// Downloads the official ArgyllCMS archive for the current host via OS TLS (`curl`)
/// and installs `bin/`, `ref/`, `usb/`, and `License.txt` into Achroma's isolated managed dir.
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

    let sha = expected_sha256_override
        .or((!entry.sha256.is_empty()).then_some(entry.sha256))
        .ok_or(InstallError::ChecksumMismatch)?;
    let report = install_argyll_archive(&archive_path, &target_bin_dir, Some(sha));
    let _ = fs::remove_file(&archive_path);
    report
}

enum EntryTarget {
    Bin(String),
    Ref(String),
    /// Preserves relative subdirectories inside `usb/` (e.g. `amd64/ArgyllCMS.inf`, `x86/...`).
    Usb(PathBuf),
    License(String),
}

fn is_reserved_windows_name(segment: &str) -> bool {
    let upper = segment
        .split('.')
        .next()
        .unwrap_or(segment)
        .to_ascii_uppercase();
    matches!(
        upper.as_str(),
        "CON"
            | "PRN"
            | "AUX"
            | "NUL"
            | "COM1"
            | "COM2"
            | "COM3"
            | "COM4"
            | "COM5"
            | "COM6"
            | "COM7"
            | "COM8"
            | "COM9"
            | "LPT1"
            | "LPT2"
            | "LPT3"
            | "LPT4"
            | "LPT5"
            | "LPT6"
            | "LPT7"
            | "LPT8"
            | "LPT9"
    )
}

fn classify_entry(raw_name: &str) -> Option<EntryTarget> {
    let norm = raw_name.replace('\\', "/");
    let parts: Vec<&str> = norm
        .split('/')
        .filter(|s| !s.is_empty() && *s != ".")
        .collect();
    if parts.is_empty()
        || parts.iter().any(|p| {
            *p == ".." || p.contains(':') || p.starts_with('.') || is_reserved_windows_name(p)
        })
    {
        return None;
    }
    let file_name = *parts.last()?;
    if file_name.is_empty() {
        return None;
    }
    if parts.iter().any(|p| p.eq_ignore_ascii_case("bin")) || is_known_argyll_binary_name(file_name)
    {
        Some(EntryTarget::Bin(file_name.to_owned()))
    } else if parts.iter().any(|p| p.eq_ignore_ascii_case("ref")) {
        Some(EntryTarget::Ref(file_name.to_owned()))
    } else if let Some(usb_idx) = parts.iter().position(|p| p.eq_ignore_ascii_case("usb")) {
        let mut rel = PathBuf::new();
        for seg in &parts[usb_idx + 1..] {
            rel.push(seg);
        }
        (!rel.as_os_str().is_empty()).then_some(EntryTarget::Usb(rel))
    } else if file_name.eq_ignore_ascii_case("License.txt")
        || file_name.eq_ignore_ascii_case("License2.txt")
        || file_name.eq_ignore_ascii_case("License3.txt")
    {
        Some(EntryTarget::License(file_name.to_owned()))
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

fn copy_capped(
    reader: &mut impl Read,
    writer: &mut File,
    total_written: &mut u64,
) -> Result<(), InstallError> {
    let remaining = MAX_EXTRACT_BYTES.saturating_sub(*total_written);
    if remaining == 0 {
        return Err(InstallError::ArchiveTooLarge);
    }
    let mut limited = reader.take(remaining + 1);
    let n = io::copy(&mut limited, writer)?;
    *total_written = total_written.saturating_add(n);
    if *total_written > MAX_EXTRACT_BYTES {
        return Err(InstallError::ArchiveTooLarge);
    }
    Ok(())
}

fn extract_zip_payload(
    bytes: &[u8],
    root_dir: &Path,
    target_bin_dir: &Path,
) -> Result<(usize, usize), InstallError> {
    let mut archive = ZipArchive::new(Cursor::new(bytes))?;
    let mut bins = 0_usize;
    let mut refs = 0_usize;
    let mut total_written = 0_u64;

    for i in 0..archive.len() {
        let mut entry = archive.by_index(i)?;
        if entry.is_dir() {
            continue;
        }
        let name = entry.name()?.into_owned();
        let Some(target) = classify_entry(&name) else {
            continue;
        };
        let (out_path, is_bin) = match target {
            EntryTarget::Bin(f) => {
                bins += 1;
                (target_bin_dir.join(f), true)
            }
            EntryTarget::Ref(f) => {
                refs += 1;
                (root_dir.join("ref").join(f), false)
            }
            EntryTarget::Usb(rel) => (root_dir.join("usb").join(rel), false),
            EntryTarget::License(f) => (root_dir.join(f), false),
        };
        if let Some(parent) = out_path.parent() {
            fs::create_dir_all(parent)?;
        }
        let mut out_file = File::create(&out_path)?;
        copy_capped(&mut entry, &mut out_file, &mut total_written)?;
        if is_bin {
            set_executable_if_unix(&out_path)?;
        }
    }
    Ok((bins, refs))
}

fn extract_tgz_payload(
    bytes: &[u8],
    root_dir: &Path,
    target_bin_dir: &Path,
) -> Result<(usize, usize), InstallError> {
    let gz = GzDecoder::new(Cursor::new(bytes));
    let mut archive = Archive::new(gz);
    let mut bins = 0_usize;
    let mut refs = 0_usize;
    let mut total_written = 0_u64;

    for entry_res in archive.entries()? {
        let mut entry = entry_res?;
        if !entry.header().entry_type().is_file() {
            continue;
        }
        let path_str = entry.path()?.to_string_lossy().into_owned();
        let Some(target) = classify_entry(&path_str) else {
            continue;
        };
        let (out_path, is_bin) = match target {
            EntryTarget::Bin(f) => {
                bins += 1;
                (target_bin_dir.join(f), true)
            }
            EntryTarget::Ref(f) => {
                refs += 1;
                (root_dir.join("ref").join(f), false)
            }
            EntryTarget::Usb(rel) => (root_dir.join("usb").join(rel), false),
            EntryTarget::License(f) => (root_dir.join(f), false),
        };
        if let Some(parent) = out_path.parent() {
            fs::create_dir_all(parent)?;
        }
        let mut out_file = File::create(&out_path)?;
        copy_capped(&mut entry, &mut out_file, &mut total_written)?;
        if is_bin {
            set_executable_if_unix(&out_path)?;
        }
    }
    Ok((bins, refs))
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
    fn extracts_tgz_and_zip_bins_refs_and_rejects_bad_sha256() {
        let tmp =
            std::env::temp_dir().join(format!("achroma-argyll-inst-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();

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

            let cht = b"BOXES 24\n";
            let mut hdr2 = tar::Header::new_gnu();
            hdr2.set_size(cht.len() as u64);
            hdr2.set_mode(0o644);
            hdr2.set_cksum();
            tar.append_data(&mut hdr2, "Argyll_V3.5.0/ref/ColorChecker.cht", &cht[..])
                .unwrap();
            tar.finish().unwrap();
        }

        let target_bin = tmp.join("managed_tgz/bin");
        assert!(matches!(
            install_argyll_archive(&tgz_path, &target_bin, Some("deadbeef")),
            Err(InstallError::ChecksumMismatch)
        ));

        let rep = install_argyll_archive(&tgz_path, &target_bin, None).unwrap();
        assert_eq!(rep.extracted_count, 1);
        assert_eq!(rep.extracted_refs, 1);
        assert!(target_bin.join("dispcal").is_file());
        assert!(tmp.join("managed_tgz/ref/ColorChecker.cht").is_file());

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
            zw.start_file("Argyll_V3.5.0/ref/it8.cht", SimpleFileOptions::default())
                .unwrap();
            zw.write_all(b"IT8").unwrap();
            zw.finish().unwrap();
        }
        let target_zip = tmp.join("managed_zip/bin");
        let rep_zip = install_argyll_archive(&zip_path, &target_zip, None).unwrap();
        assert_eq!(rep_zip.extracted_count, 1);
        assert_eq!(rep_zip.extracted_refs, 1);
        assert!(target_zip.join("dispcal.exe").is_file());
        assert!(tmp.join("managed_zip/ref/it8.cht").is_file());

        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn preserves_usb_subdirs_and_rejects_traversal_and_reserved_names() {
        assert!(classify_entry("../../etc/passwd").is_none());
        assert!(classify_entry("Argyll_V3.5.0/bin/CON.exe").is_none());
        assert!(classify_entry("Argyll_V3.5.0/bin/NUL").is_none());
        assert!(classify_entry("C:/Argyll/bin/dispcal.exe").is_none());

        let usb = classify_entry("Argyll_V3.5.0/usb/amd64/libusb0.dll");
        assert!(matches!(usb, Some(EntryTarget::Usb(p)) if p == Path::new("amd64/libusb0.dll")));

        // Verify empty SHA-256 fails closed
        let tmp =
            std::env::temp_dir().join(format!("achroma-inst-failclosed-{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();
        let dummy = tmp.join("dummy.zip");
        fs::write(&dummy, b"PK\x05\x06").unwrap();
        assert!(matches!(
            install_argyll_archive(&dummy, &tmp.join("out/bin"), Some("")),
            Err(InstallError::ChecksumMismatch)
        ));
        let _ = fs::remove_dir_all(&tmp);
    }
}
