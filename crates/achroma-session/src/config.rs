//! Persistent user settings (`config.toml`), per-session calibration job directories,
//! and real UTC ISO-8601 timestamps (zero external datetime dependency).

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AchromaConfig {
    pub schema_version: u32,
    pub locale: String,
    /// `"system"` | `"light"` | `"dark"` | `"neutral_gray"`
    pub theme_mode: String,
    pub neutral_gray_locked: bool,
    pub oled_panel_guard: bool,
    pub cie_use_uv_1976: bool,
    pub vcgt_tray_guard_active: bool,
    pub skip_osd_tuning: bool,
    pub auto_deploy_on_pass: bool,
    pub custom_argyll_dir: Option<String>,
    pub custom_jobs_dir: Option<String>,
    pub wayland_dweb_port: u16,
    pub default_white_point_k: u32,
    pub default_luminance_nits: f32,
    pub default_tone_curve: String,
    pub default_quality: String,
    pub preferred_display_connector: Option<String>,
    pub wireless_receiver_url: String,
}

impl Default for AchromaConfig {
    fn default() -> Self {
        Self {
            schema_version: 1,
            locale: "zh-CN".to_owned(),
            theme_mode: "system".to_owned(),
            neutral_gray_locked: false,
            oled_panel_guard: false,
            cie_use_uv_1976: false,
            vcgt_tray_guard_active: true,
            skip_osd_tuning: false,
            auto_deploy_on_pass: true,
            custom_argyll_dir: None,
            custom_jobs_dir: None,
            wayland_dweb_port: 8088,
            default_white_point_k: 6500,
            default_luminance_nits: 120.0,
            default_tone_curve: "gamma22".to_owned(),
            default_quality: "medium".to_owned(),
            preferred_display_connector: None,
            wireless_receiver_url: String::new(),
        }
    }
}

/// Detects the host OS preferred locale (`"zh-CN"` for Chinese environments, `"en-US"` otherwise).
pub fn detect_system_locale() -> String {
    for var in ["LC_ALL", "LC_MESSAGES", "LANG", "LANGUAGE"] {
        if let Ok(val) = std::env::var(var) {
            let trimmed = val.trim();
            if trimmed.is_empty()
                || trimmed.eq_ignore_ascii_case("C")
                || trimmed.starts_with("POSIX")
            {
                continue;
            }
            if trimmed.to_ascii_lowercase().starts_with("zh") {
                return "zh-CN".to_owned();
            }
            return "en-US".to_owned();
        }
    }
    "zh-CN".to_owned()
}

/// Atomically writes bytes via a sibling temporary file + rename so crashes never corrupt state.
pub fn atomic_write(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent)?;
    }
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let tmp = path.with_extension(format!("tmp.{}.{stamp}", std::process::id()));
    fs::write(&tmp, bytes)?;
    match fs::rename(&tmp, path) {
        Ok(()) => Ok(()),
        Err(_) => {
            // Windows fallback when destination already exists across rename semantics
            let res = fs::write(path, bytes);
            let _ = fs::remove_file(&tmp);
            res
        }
    }
}

/// Resolves the platform-appropriate writable Achroma app data directory.
pub fn default_app_data_dir(override_dir: Option<&Path>) -> PathBuf {
    if let Some(d) = override_dir {
        return d.to_path_buf();
    }
    if let Ok(env_dir) = std::env::var("ACHROMA_DATA_DIR")
        && !env_dir.trim().is_empty()
    {
        return PathBuf::from(env_dir);
    }
    #[cfg(target_os = "windows")]
    {
        let base = std::env::var("LOCALAPPDATA").unwrap_or_else(|_| ".".into());
        PathBuf::from(base).join("Achroma")
    }
    #[cfg(target_os = "macos")]
    {
        let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
        PathBuf::from(home).join("Library/Application Support/Achroma")
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        if let Ok(xdg) = std::env::var("XDG_DATA_HOME")
            && !xdg.is_empty()
        {
            return PathBuf::from(xdg).join("achroma");
        }
        let home = std::env::var("HOME").unwrap_or_else(|_| ".".into());
        PathBuf::from(home).join(".local/share/achroma")
    }
}

impl AchromaConfig {
    pub fn config_path(data_dir: &Path) -> PathBuf {
        data_dir.join("config.toml")
    }

    pub fn load_or_default(data_dir: &Path) -> Self {
        let path = Self::config_path(data_dir);
        if let Ok(raw) = fs::read_to_string(&path)
            && let Ok(parsed) = toml::from_str::<Self>(&raw)
        {
            return parsed;
        }
        Self {
            locale: detect_system_locale(),
            ..Self::default()
        }
    }

    pub fn save(&self, data_dir: &Path) -> std::io::Result<()> {
        let path = Self::config_path(data_dir);
        let serialized = toml::to_string_pretty(self)
            .map_err(|e| std::io::Error::other(format!("config serialize failed: {e}")))?;
        atomic_write(&path, serialized.as_bytes())
    }
}

/// Creates a structured per-session job working directory (`<jobs_root>/<YYYYMMDD_HHMMSS>_<stem>`).
pub fn create_session_job_dir(jobs_root: &Path, stem: &str) -> std::io::Result<PathBuf> {
    let safe_stem: String = stem
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .take(48)
        .collect();
    let stamp = utc_compact_stamp();
    let name = format!(
        "{stamp}_{}",
        if safe_stem.is_empty() {
            "session"
        } else {
            &safe_stem
        }
    );
    let root = std::path::absolute(jobs_root)?;
    fs::create_dir_all(&root)?;
    // Concurrent runs and fast retries can start in the same second.
    let mut dir = root.join(&name);
    let mut suffix = 0_u64;
    loop {
        match fs::create_dir(&dir) {
            Ok(()) => return Ok(dir),
            Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => {
                suffix += 1;
                dir = root.join(format!("{name}_{suffix}"));
            }
            Err(err) => return Err(err),
        }
    }
}

/// Real UTC ISO-8601 timestamp (`YYYY-MM-DDTHH:MM:SSZ`) computed from `SystemTime::now()`.
pub fn utc_now_iso8601() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let (y, m, d, hh, mm, ss) = unix_secs_to_utc(secs);
    format!("{y:04}-{m:02}-{d:02}T{hh:02}:{mm:02}:{ss:02}Z")
}

pub fn utc_compact_stamp() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let (y, m, d, hh, mm, ss) = unix_secs_to_utc(secs);
    format!("{y:04}{m:02}{d:02}_{hh:02}{mm:02}{ss:02}")
}

/// Howard Hinnant's civil-from-days algorithm (exact proleptic Gregorian calendar).
fn unix_secs_to_utc(secs: u64) -> (i64, u32, u32, u32, u32, u32) {
    let days = (secs / 86_400) as i64;
    let rem = (secs % 86_400) as u32;
    let hh = rem / 3600;
    let mm = (rem % 3600) / 60;
    let ss = rem % 60;

    let z = days + 719_468;
    let era = if z >= 0 { z } else { z - 146_096 } / 146_097;
    let doe = (z - era * 146_097) as u64;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let y = yoe as i64 + era * 400;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y_adj = y + i64::from(m <= 2);
    (y_adj, m as u32, d as u32, hh, mm, ss)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn utc_timestamp_is_valid_iso8601_and_config_roundtrips() {
        let ts = utc_now_iso8601();
        assert_eq!(ts.len(), 20);
        assert!(ts.ends_with('Z'));
        assert_eq!(unix_secs_to_utc(0), (1970, 1, 1, 0, 0, 0));

        let tmp = std::env::temp_dir().join(format!("achroma-cfg-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        let cfg = AchromaConfig {
            locale: "en-US".into(),
            default_white_point_k: 5000,
            wayland_dweb_port: 8099,
            ..Default::default()
        };
        cfg.save(&tmp).unwrap();
        let loaded = AchromaConfig::load_or_default(&tmp);
        assert_eq!(loaded, cfg);
        let _ = fs::remove_dir_all(&tmp);
    }
}
