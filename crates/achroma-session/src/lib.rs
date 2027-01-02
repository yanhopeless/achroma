//! Resumable `.colproj` project bundles (transparent directory & single-file ZIP archive),
//! untagged 16-bit RGB printer chart TIFF export, local EDID calibration history,
//! and self-contained HTML verification reports.

pub mod config;
pub mod history;
pub mod report;

pub use config::{
    AchromaConfig, atomic_write, create_session_job_dir, default_app_data_dir,
    detect_system_locale, utc_compact_stamp, utc_now_iso8601,
};
pub use history::{CalibrationHistoryEntry, CalibrationHistoryLedger};
pub use report::{
    HtmlReportInput, render_self_contained_html_report, render_verification_csv,
    render_verification_json,
};

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{Cursor, Read, Write};
use std::path::Path;
use thiserror::Error;
use tiff::encoder::TiffEncoder;
use tiff::encoder::colortype::RGB16;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

#[derive(Debug, Error)]
pub enum SessionError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("manifest encode error: {0}")]
    TomlSer(#[from] toml::ser::Error),
    #[error("manifest decode error: {0}")]
    TomlDe(#[from] toml::de::Error),
    #[error("ZIP archive error: {0}")]
    Zip(#[from] zip::result::ZipError),
    #[error("TIFF encode error: {0}")]
    Tiff(#[from] tiff::TiffError),
    #[error("missing manifest.toml in .colproj archive")]
    MissingManifest,
    #[error(".colproj archive exceeds safety size cap")]
    ArchiveTooLarge,
}

const MAX_COLPROJ_TOTAL_BYTES: u64 = 128 * 1024 * 1024;
const MAX_COLPROJ_ENTRY_BYTES: u64 = 32 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProjectKind {
    Display,
    Printer,
    Scanner,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PrinterColorSpace {
    Rgb,
    Cmyk,
    Grayscale,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StripProgress {
    pub total_rows: u32,
    pub cols_per_row: u32,
    pub pages: u32,
    pub completed_rows: Vec<String>,
    pub failed_row: Option<String>,
}

impl StripProgress {
    pub fn next_row_index(&self) -> Option<u32> {
        for r in 0..self.total_rows {
            let label = row_index_to_label(r);
            if !self.completed_rows.contains(&label) {
                return Some(r);
            }
        }
        None
    }

    pub fn completion_ratio(&self) -> f32 {
        if self.total_rows == 0 {
            0.0
        } else {
            (self.completed_rows.len() as f32 / self.total_rows as f32).clamp(0.0, 1.0)
        }
    }
}

/// Base-26 bijective spreadsheet column/row label (`0 -> A`, `25 -> Z`, `26 -> AA`, `702 -> AAA`).
pub fn row_index_to_label(mut idx: u32) -> String {
    let mut chars = Vec::new();
    loop {
        chars.push((b'A' + (idx % 26) as u8) as char);
        if idx < 26 {
            break;
        }
        idx = idx / 26 - 1;
    }
    chars.into_iter().rev().collect()
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProjectManifest {
    pub schema_version: u32,
    pub name: String,
    pub kind: ProjectKind,
    pub instrument_model: Option<String>,
    pub paper_size: Option<String>,
    pub color_space: Option<PrinterColorSpace>,
    pub notes: String,
    pub strip_progress: Option<StripProgress>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ColProjBundle {
    pub manifest: ProjectManifest,
    /// Relative paths (e.g. `chart.ti2`, `partial.ti3`, `logs/session.log`) -> raw bytes.
    pub files: BTreeMap<String, Vec<u8>>,
}

impl ColProjBundle {
    pub fn new_printer_job(
        name: impl Into<String>,
        color_space: PrinterColorSpace,
        paper_size: impl Into<String>,
        total_rows: u32,
        cols_per_row: u32,
        pages: u32,
    ) -> Self {
        Self {
            manifest: ProjectManifest {
                schema_version: 1,
                name: name.into(),
                kind: ProjectKind::Printer,
                instrument_model: Some("i1Pro 3".into()),
                paper_size: Some(paper_size.into()),
                color_space: Some(color_space),
                notes: "Allow 12-24h drying before strip read".into(),
                strip_progress: Some(StripProgress {
                    total_rows,
                    cols_per_row,
                    pages,
                    completed_rows: Vec::new(),
                    failed_row: None,
                }),
            },
            files: BTreeMap::new(),
        }
    }

    /// Marks a strip accepted and immediately clears any prior failure marker on that row.
    pub fn record_strip_accepted(&mut self, row_label: &str) {
        if let Some(sp) = &mut self.manifest.strip_progress {
            if !sp.completed_rows.iter().any(|r| r == row_label) {
                sp.completed_rows.push(row_label.to_owned());
            }
            if sp.failed_row.as_deref() == Some(row_label) {
                sp.failed_row = None;
            }
        }
    }

    pub fn record_strip_error(&mut self, row_label: &str) {
        if let Some(sp) = &mut self.manifest.strip_progress {
            sp.failed_row = Some(row_label.to_owned());
        }
    }

    pub fn save_zip(&self, path: &Path) -> Result<(), SessionError> {
        let mut bytes = Vec::new();
        {
            let mut zip = ZipWriter::new(Cursor::new(&mut bytes));
            let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);

            let manifest_toml = toml::to_string_pretty(&self.manifest)?;
            zip.start_file("manifest.toml", opts)?;
            zip.write_all(manifest_toml.as_bytes())?;

            for (rel, data) in &self.files {
                if is_safe_rel_path(rel) {
                    zip.start_file(rel, opts)?;
                    zip.write_all(data)?;
                }
            }
            zip.finish()?;
        }
        atomic_write(path, &bytes)?;
        Ok(())
    }

    pub fn load_zip(path: &Path) -> Result<Self, SessionError> {
        let file = File::open(path)?;
        let mut archive = ZipArchive::new(file)?;
        let mut manifest: Option<ProjectManifest> = None;
        let mut files = BTreeMap::new();
        let mut total_read = 0_u64;

        for i in 0..archive.len() {
            let entry = archive.by_index(i)?;
            if entry.is_dir() {
                continue;
            }
            let name = entry.name()?.into_owned();
            if !is_safe_rel_path(&name) {
                continue;
            }
            let mut buf = Vec::new();
            let cap = MAX_COLPROJ_ENTRY_BYTES
                .min(MAX_COLPROJ_TOTAL_BYTES.saturating_sub(total_read))
                .saturating_add(1);
            entry.take(cap).read_to_end(&mut buf)?;
            if buf.len() as u64 > MAX_COLPROJ_ENTRY_BYTES
                || total_read.saturating_add(buf.len() as u64) > MAX_COLPROJ_TOTAL_BYTES
            {
                return Err(SessionError::ArchiveTooLarge);
            }
            total_read = total_read.saturating_add(buf.len() as u64);

            if name == "manifest.toml" {
                let text = String::from_utf8_lossy(&buf);
                let mut parsed: ProjectManifest = toml::from_str(&text)?;
                parsed.name = sanitize_project_name(&parsed.name);
                manifest = Some(parsed);
            } else {
                files.insert(name, buf);
            }
        }

        Ok(Self {
            manifest: manifest.ok_or(SessionError::MissingManifest)?,
            files,
        })
    }

    pub fn load_dir(dir: &Path) -> Result<Self, SessionError> {
        let manifest_text = fs::read_to_string(dir.join("manifest.toml"))
            .map_err(|_| SessionError::MissingManifest)?;
        let mut manifest: ProjectManifest = toml::from_str(&manifest_text)?;
        manifest.name = sanitize_project_name(&manifest.name);
        let mut files = BTreeMap::new();
        if let Ok(entries) = fs::read_dir(dir) {
            for entry in entries.flatten() {
                let p = entry.path();
                if p.is_file()
                    && let Some(name) = p.file_name().and_then(|n| n.to_str())
                    && name != "manifest.toml"
                    && let Ok(bytes) = fs::read(&p)
                {
                    files.insert(name.to_owned(), bytes);
                }
            }
        }
        Ok(Self { manifest, files })
    }

    pub fn save_dir(&self, dir: &Path) -> Result<(), SessionError> {
        fs::create_dir_all(dir)?;
        let manifest_toml = toml::to_string_pretty(&self.manifest)?;
        fs::write(dir.join("manifest.toml"), manifest_toml)?;
        for (rel, data) in &self.files {
            if !is_safe_rel_path(rel) {
                continue;
            }
            let full = dir.join(rel);
            if let Some(parent) = full.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::write(full, data)?;
        }
        Ok(())
    }
}

fn sanitize_project_name(raw: &str) -> String {
    let cleaned: String = raw
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '_' | '-') {
                c
            } else {
                '_'
            }
        })
        .take(64)
        .collect();
    let trimmed = cleaned.trim_start_matches('-').trim_matches('_');
    if trimmed.is_empty() {
        "printer_project".to_owned()
    } else {
        trimmed.to_owned()
    }
}

fn is_safe_rel_path(rel: &str) -> bool {
    let p = Path::new(rel);
    if p.is_absolute() || rel.is_empty() || rel.contains(':') {
        return false;
    }
    p.components()
        .all(|c| matches!(c, std::path::Component::Normal(_)))
}

/// Encodes an untagged 16-bit RGB patch sheet TIFF (strictly no ICC tag 34675) for unmanaged printing.
pub fn encode_untagged_16bit_chart_tiff(
    cols: u32,
    rows: u32,
    patch_px: u32,
) -> Result<Vec<u8>, SessionError> {
    let cols = cols.max(1);
    let rows = rows.max(1);
    let patch_px = patch_px.max(4);
    let width = cols * patch_px;
    let height = rows * patch_px;
    let mut rgb16 = vec![65535_u16; (width as usize) * (height as usize) * 3];

    for r in 0..rows {
        for c in 0..cols {
            let red = ((c * 65535) / cols.saturating_sub(1).max(1)) as u16;
            let green = ((r * 65535) / rows.saturating_sub(1).max(1)) as u16;
            let blue = (((r + c) * 65535) / (rows + cols).max(1)) as u16;

            for py in 1..patch_px.saturating_sub(1) {
                for px in 1..patch_px.saturating_sub(1) {
                    let x = c * patch_px + px;
                    let y = r * patch_px + py;
                    let idx = ((y as usize) * (width as usize) + (x as usize)) * 3;
                    rgb16[idx] = red;
                    rgb16[idx + 1] = green;
                    rgb16[idx + 2] = blue;
                }
            }
        }
    }

    let mut out = Vec::new();
    let mut enc = TiffEncoder::new(Cursor::new(&mut out))?;
    enc.write_image::<RGB16>(width, height, &rgb16)?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_colproj_zip_archive_and_strip_checkpoints() {
        let mut bundle = ColProjBundle::new_printer_job(
            "Epson_P900_Baryta",
            PrinterColorSpace::Rgb,
            "A4",
            22,
            24,
            1,
        );
        bundle.files.insert(
            "target.ti2".to_owned(),
            b"CTI2\nBEGIN_DATA\nEND_DATA\n".to_vec(),
        );
        bundle.record_strip_accepted("A");
        bundle.record_strip_error("B");
        bundle.record_strip_accepted("B");
        assert_eq!(
            bundle
                .manifest
                .strip_progress
                .as_ref()
                .unwrap()
                .next_row_index(),
            Some(2)
        );

        let tmp = std::env::temp_dir().join("achroma_test_roundtrip.colproj");
        bundle.save_zip(&tmp).unwrap();
        let loaded = ColProjBundle::load_zip(&tmp).unwrap();
        let _ = fs::remove_file(&tmp);
        assert_eq!(bundle, loaded);
    }

    #[test]
    fn encodes_untagged_16bit_chart_tiff() {
        let tiff_bytes = encode_untagged_16bit_chart_tiff(8, 6, 8).unwrap();
        assert!(tiff_bytes.len() > 200);
        // Little-endian TIFF magic ("II*\0")
        assert_eq!(&tiff_bytes[0..2], b"II");
    }

    #[test]
    fn rejects_traversal_and_sanitizes_manifest_and_roundtrips_dir() {
        let tmp = std::env::temp_dir().join(format!("achroma-sess-sec-{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        fs::create_dir_all(&tmp).unwrap();

        let zip_path = tmp.join("evil.colproj");
        {
            let file = fs::File::create(&zip_path).unwrap();
            let mut zw = zip::ZipWriter::new(file);
            let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
            zw.start_file("manifest.toml", opts).unwrap();
            let mut manifest = ColProjBundle::new_printer_job(
                "placeholder",
                PrinterColorSpace::Rgb,
                "A4",
                10,
                10,
                1,
            )
            .manifest;
            manifest.name = "--evil/name".to_owned();
            zw.write_all(toml::to_string_pretty(&manifest).unwrap().as_bytes())
                .unwrap();
            zw.start_file("../escape.txt", opts).unwrap();
            zw.write_all(b"nope").unwrap();
            zw.start_file("safe.ti2", opts).unwrap();
            zw.write_all(b"CTI2\n").unwrap();
            zw.finish().unwrap();
        }

        let loaded = ColProjBundle::load_zip(&zip_path).unwrap();
        assert_eq!(loaded.manifest.name, "evil_name");
        assert!(!loaded.files.contains_key("../escape.txt"));
        assert_eq!(
            loaded.files.get("safe.ti2").map(Vec::as_slice),
            Some(&b"CTI2\n"[..])
        );

        let dir_path = tmp.join("dir_proj");
        loaded.save_dir(&dir_path).unwrap();
        let reloaded = ColProjBundle::load_dir(&dir_path).unwrap();
        assert_eq!(loaded, reloaded);

        let _ = fs::remove_dir_all(&tmp);
    }
}
