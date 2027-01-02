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
        crate::config::default_app_data_dir(None).join("history.toml")
    }

    /// Loads TOML (or legacy JSON) history ledger, falling back cleanly if absent or corrupt.
    pub fn load_or_default(path: &Path) -> Self {
        let try_read = |p: &Path| -> Option<Self> {
            let text = fs::read_to_string(p).ok()?;
            toml::from_str::<Self>(&text)
                .ok()
                .or_else(|| serde_json::from_str::<Self>(&text).ok())
        };
        if let Some(parsed) = try_read(path) {
            return parsed;
        }
        // Seamless migration from legacy `history.json` to `history.toml`
        if path.extension().and_then(|e| e.to_str()) == Some("toml")
            && let Some(legacy) = try_read(&path.with_extension("json"))
        {
            return legacy;
        }
        Self {
            schema_version: 1,
            entries: Vec::new(),
        }
    }

    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        let encoded = toml::to_string_pretty(self).map_err(std::io::Error::other)?;
        crate::config::atomic_write(path, encoded.as_bytes())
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

    /// Exports all history entries as RFC 4180 CSV with spreadsheet formula-injection neutralization.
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
        let safe_csv = |s: &str| -> String {
            let clean = s.replace(['\r', '\n'], " ");
            let neutralized = if clean.starts_with(['=', '+', '-', '@', '\t']) {
                format!("'{clean}")
            } else {
                clean
            };
            format!("\"{}\"", neutralized.replace('"', "\"\""))
        };
        for e in &self.entries {
            out.push_str(&format!(
                "{},{},{},{},{},{},{},{},{:.2},{:.2},{:.2},{:.1},{:.1},{}\n",
                safe_csv(&e.id),
                safe_csv(&e.timestamp_utc),
                safe_csv(&e.display_key),
                safe_csv(&e.display_name),
                safe_csv(&e.instrument),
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

        // Verify CSV formula injection neutralization
        ledger.push_entry(CalibrationHistoryEntry {
            id: "run-02".into(),
            timestamp_utc: "2026-12-21T09:00:00Z".into(),
            display_key: "DP-1".into(),
            display_name: "=CMD|' /C calc'!A0".into(),
            instrument: "+EvilMeter".into(),
            white_point_cct_k: 6500.0,
            luminance_nits: 120.0,
            contrast_ratio: 1000.0,
            mean_de2000: 0.5,
            p95_de2000: 1.0,
            max_de2000: 1.2,
            srgb_coverage_pct: 99.0,
            p3_coverage_pct: 90.0,
            passed: true,
        });
        let safe_csv = ledger.to_csv();
        assert!(safe_csv.contains("\"'=CMD|' /C calc'!A0\""));
        assert!(safe_csv.contains("\"'+EvilMeter\""));
    }
}
