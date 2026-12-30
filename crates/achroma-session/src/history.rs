//! Local EDID-keyed display calibration history ledger with CSV export.

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CalibrationHistoryEntry {
    pub id: String,
    pub timestamp_utc: String,
    pub display_key: String,
    pub display_name: String,
    pub instrument: String,
    pub white_point_cct_k: f64,
    pub luminance_nits: f64,
    pub contrast_ratio: f64,
    pub mean_de2000: f64,
    pub p95_de2000: f64,
    pub max_de2000: f64,
    pub srgb_coverage_pct: f64,
    pub p3_coverage_pct: f64,
    pub passed: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct CalibrationHistoryLedger {
    pub schema_version: u32,
    pub entries: Vec<CalibrationHistoryEntry>,
}

impl CalibrationHistoryLedger {
    pub fn default_ledger_path() -> PathBuf {
        #[cfg(target_os = "windows")]
        {
            let base = std::env::var("LOCALAPPDATA").unwrap_or_else(|_| ".".into());
            PathBuf::from(base).join("Achroma").join("history.toml")
        }
        #[cfg(target_os = "macos")]
        {
            let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
            PathBuf::from(home).join("Library/Application Support/Achroma/history.toml")
        }
        #[cfg(not(any(target_os = "windows", target_os = "macos")))]
        {
            let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
            PathBuf::from(home).join(".local/share/achroma/history.toml")
        }
    }

    pub fn load_or_default(path: &Path) -> Self {
        if let Ok(text) = fs::read_to_string(path)
            && let Ok(parsed) = toml::from_str::<Self>(&text)
        {
            return parsed;
        }
        Self {
            schema_version: 1,
            entries: Vec::new(),
        }
    }

    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        let encoded = toml::to_string_pretty(self).map_err(std::io::Error::other)?;
        fs::write(path, encoded)
    }

    pub fn push_entry(&mut self, entry: CalibrationHistoryEntry) {
        self.schema_version = 1;
        self.entries.push(entry);
    }

    pub fn remove_entry(&mut self, id: &str) {
        self.entries.retain(|e| e.id != id);
    }

    pub fn entries_for_display<'a>(
        &'a self,
        display_key: &str,
    ) -> Vec<&'a CalibrationHistoryEntry> {
        self.entries
            .iter()
            .filter(|e| e.display_key == display_key)
            .collect()
    }

    /// Exports all history entries as RFC 4180 CSV.
    pub fn to_csv(&self) -> String {
        let mut out = String::from(
            "id,timestamp_utc,display_key,display_name,instrument,white_point_cct_k,luminance_nits,contrast_ratio,mean_de2000,p95_de2000,max_de2000,srgb_coverage_pct,p3_coverage_pct,passed\n",
        );
        let reading = |v: f64, decimals| {
            if v.is_finite() && v > 0.0 {
                format!("{v:.decimals$}")
            } else {
                String::new()
            }
        };
        for e in &self.entries {
            out.push_str(&format!(
                "{},{},\"{}\",\"{}\",\"{}\",{},{},{},{:.2},{:.2},{:.2},{:.1},{:.1},{}\n",
                e.id,
                e.timestamp_utc,
                e.display_key.replace('"', "\"\""),
                e.display_name.replace('"', "\"\""),
                e.instrument.replace('"', "\"\""),
                reading(e.white_point_cct_k, 1),
                reading(e.luminance_nits, 1),
                reading(e.contrast_ratio, 0),
                e.mean_de2000,
                e.p95_de2000,
                e.max_de2000,
                e.srgb_coverage_pct,
                e.p3_coverage_pct,
                if e.passed { "PASS" } else { "FAIL" }
            ));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn saves_loads_and_exports_history_csv() {
        let mut ledger = CalibrationHistoryLedger::default();
        ledger.push_entry(CalibrationHistoryEntry {
            id: "run-01".into(),
            timestamp_utc: "2026-12-20T09:00:00Z".into(),
            display_key: "DP-1:DELL_U2723QE".into(),
            display_name: "DELL U2723QE".into(),
            instrument: "i1DisplayPro".into(),
            white_point_cct_k: 6518.0,
            luminance_nits: 120.2,
            contrast_ratio: 1850.0,
            mean_de2000: 0.41,
            p95_de2000: 0.88,
            max_de2000: 1.21,
            srgb_coverage_pct: 99.8,
            p3_coverage_pct: 97.4,
            passed: true,
        });
        let tmp = std::env::temp_dir().join("achroma_history_test.toml");
        ledger.save(&tmp).unwrap();
        let reloaded = CalibrationHistoryLedger::load_or_default(&tmp);
        let _ = fs::remove_file(&tmp);
        assert_eq!(reloaded.entries.len(), 1);
        let csv = reloaded.to_csv();
        assert!(csv.contains("DELL U2723QE"));
        assert!(csv.contains("6518.0"));
    }
}
