//! Lightweight background VCGT LUT persistence watchdog (`dispwin -d<n> -L`) and
//! optional XDG/OS autostart installer for platforms where the OS does not natively lock VCGT.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::mpsc::{self, RecvTimeoutError, Sender};
use std::thread::{self, JoinHandle};
use std::time::Duration;

/// Running background thread that periodically re-applies the installed VCGT calibration
/// curve via `dispwin -d<display_index> -L` (recovering from sleep/wake or fullscreen resets).
pub struct VcgtGuardHandle {
    stop_tx: Sender<()>,
    worker: Option<JoinHandle<()>>,
}

impl VcgtGuardHandle {
    pub fn start(dispwin_path: PathBuf, display_index: u8, interval: Duration) -> Self {
        let (stop_tx, stop_rx) = mpsc::channel();
        let tick = interval.max(Duration::from_secs(5));
        let worker = thread::Builder::new()
            .name("achroma-vcgt-guard".to_owned())
            .spawn(move || {
                // Apply immediately once on start, then re-apply on interval until stopped.
                let _ = reapply_vcgt_once(&dispwin_path, display_index);
                loop {
                    match stop_rx.recv_timeout(tick) {
                        Ok(()) | Err(RecvTimeoutError::Disconnected) => break,
                        Err(RecvTimeoutError::Timeout) => {
                            let _ = reapply_vcgt_once(&dispwin_path, display_index);
                        }
                    }
                }
            })
            .ok();
        Self { stop_tx, worker }
    }

    pub fn stop(&mut self) {
        let _ = self.stop_tx.send(());
        if let Some(h) = self.worker.take() {
            let _ = h.join();
        }
    }
}

impl Drop for VcgtGuardHandle {
    fn drop(&mut self) {
        self.stop();
    }
}

/// Runs `dispwin -d<display_index> -L` once to reload the display's installed VCGT LUT.
pub fn reapply_vcgt_once(dispwin_path: &Path, display_index: u8) -> Result<(), String> {
    #[cfg(any(target_os = "android", target_os = "ios"))]
    {
        let _ = (dispwin_path, display_index);
        return Err("VCGT reload is not supported on mobile platforms.".to_owned());
    }

    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    {
        let out = Command::new(dispwin_path)
            .arg(format!("-d{display_index}"))
            .arg("-L")
            .output()
            .map_err(|e| format!("Failed to invoke dispwin: {e}"))?;
        if out.status.success() {
            Ok(())
        } else {
            Err(String::from_utf8_lossy(&out.stderr).trim().to_owned())
        }
    }
}

/// Installs a lightweight login autostart entry to reload the display's VCGT calibration on boot.
pub fn install_vcgt_autostart(dispwin_path: &Path, display_index: u8) -> Result<PathBuf, String> {
    #[cfg(target_os = "linux")]
    {
        let config_dir = std::env::var("XDG_CONFIG_HOME")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                PathBuf::from(std::env::var("HOME").unwrap_or_default()).join(".config")
            });
        let autostart_dir = config_dir.join("autostart");
        std::fs::create_dir_all(&autostart_dir)
            .map_err(|e| format!("Cannot create autostart dir: {e}"))?;
        let desktop_path = autostart_dir.join("achroma-vcgt-loader.desktop");
        let exec = dispwin_path.display().to_string().replace('"', "\\\"");
        let body = format!(
            "[Desktop Entry]\n\
             Type=Application\n\
             Name=Achroma VCGT Profile Loader\n\
             Comment=Reload calibrated display VCGT LUT on login\n\
             Exec=\"{exec}\" -d{display_index} -L\n\
             Terminal=false\n\
             X-GNOME-Autostart-enabled=true\n"
        );
        std::fs::write(&desktop_path, body)
            .map_err(|e| format!("Cannot write autostart entry: {e}"))?;
        Ok(desktop_path)
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (dispwin_path, display_index);
        Err(
            "Login autostart entry is managed natively by OS color management on this platform."
                .to_owned(),
        )
    }
}
