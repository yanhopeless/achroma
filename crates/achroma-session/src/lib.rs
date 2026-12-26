//! Resumable `.colproj` project bundles (transparent directory & single-file ZIP archive).

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::Path;
use thiserror::Error;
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
    #[error("missing manifest.toml in .colproj archive")]
    MissingManifest,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ProjectKind {
    Display,
    Printer,
    Scanner,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StripProgress {
    pub total_rows: u32,
    pub completed_rows: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProjectManifest {
    pub schema_version: u32,
    pub name: String,
    pub kind: ProjectKind,
    pub instrument_model: Option<String>,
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
    pub fn save_zip(&self, path: &Path) -> Result<(), SessionError> {
        let file = File::create(path)?;
        let mut zip = ZipWriter::new(file);
        let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);

        let manifest_toml = toml::to_string_pretty(&self.manifest)?;
        zip.start_file("manifest.toml", opts)?;
        zip.write_all(manifest_toml.as_bytes())?;

        for (rel, data) in &self.files {
            zip.start_file(rel, opts)?;
            zip.write_all(data)?;
        }
        zip.finish()?;
        Ok(())
    }

    pub fn load_zip(path: &Path) -> Result<Self, SessionError> {
        let file = File::open(path)?;
        let mut archive = ZipArchive::new(file)?;
        let mut manifest: Option<ProjectManifest> = None;
        let mut files = BTreeMap::new();

        for i in 0..archive.len() {
            let mut entry = archive.by_index(i)?;
            let name = entry.name()?.into_owned();
            let mut buf = Vec::new();
            entry.read_to_end(&mut buf)?;
            if name == "manifest.toml" {
                let text = String::from_utf8_lossy(&buf);
                manifest = Some(toml::from_str(&text)?);
            } else {
                files.insert(name, buf);
            }
        }

        Ok(Self {
            manifest: manifest.ok_or(SessionError::MissingManifest)?,
            files,
        })
    }

    pub fn save_dir(&self, dir: &Path) -> Result<(), SessionError> {
        fs::create_dir_all(dir)?;
        let manifest_toml = toml::to_string_pretty(&self.manifest)?;
        fs::write(dir.join("manifest.toml"), manifest_toml)?;
        for (rel, data) in &self.files {
            let full = dir.join(rel);
            if let Some(parent) = full.parent() {
                fs::create_dir_all(parent)?;
            }
            fs::write(full, data)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_colproj_zip_archive() {
        let mut files = BTreeMap::new();
        files.insert(
            "target.ti2".to_owned(),
            b"CTI2\nBEGIN_DATA\nEND_DATA\n".to_vec(),
        );
        let bundle = ColProjBundle {
            manifest: ProjectManifest {
                schema_version: 1,
                name: "Epson_P900_Baryta".to_owned(),
                kind: ProjectKind::Printer,
                instrument_model: Some("i1Pro 3".to_owned()),
                notes: "Dried 24h".to_owned(),
                strip_progress: Some(StripProgress {
                    total_rows: 22,
                    completed_rows: vec!["A".into(), "B".into(), "C".into()],
                }),
            },
            files,
        };

        let tmp = std::env::temp_dir().join("achroma_test_roundtrip.colproj");
        bundle.save_zip(&tmp).unwrap();
        let loaded = ColProjBundle::load_zip(&tmp).unwrap();
        let _ = fs::remove_file(&tmp);
        assert_eq!(bundle, loaded);
    }
}
