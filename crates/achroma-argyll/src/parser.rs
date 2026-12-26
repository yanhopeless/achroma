//! Streaming parser for ArgyllCMS interactive PTY output (`\r` overwrites, prompts, telemetry).

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum InstrumentFamily {
    I1Display,
    I1Pro,
    Spyder,
    ColorMunki,
    Unknown,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum InstrumentPrompt {
    /// Spectrophotometer physical white reference tile calibration (i1Pro 2/3, ColorMunki).
    CalibrateWhiteTile,
    /// ColorMunki physical dial rotation prompt (e.g., calibration / ambient / projector).
    RotateDial { instruction: String },
    /// Interactive display menu ready (1=Black level, 2=White point, 7=Continue to calibration).
    InteractiveMenuReady,
    /// Wait for user to place sensor on display patch and press key.
    PlaceSensorOnDisplay,
    /// Strip read ready for a specific row label (e.g., "A", "H").
    ReadyToScanStrip { row_label: String },
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct TuningReading {
    pub luminance_nits: f64,
    pub cct_kelvin: f64,
    pub delta_e: f64,
    pub red_offset_pct: f64,
    pub green_offset_pct: f64,
    pub blue_offset_pct: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SpotReading {
    pub xyz: [f64; 3],
    pub lab: [f64; 3],
    pub cct_kelvin: Option<f64>,
    pub lux: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ArgyllEvent {
    InstrumentDetected {
        model: String,
        family: InstrumentFamily,
    },
    Prompt(InstrumentPrompt),
    TuningUpdate(TuningReading),
    SpotUpdate(SpotReading),
    PatchProgress {
        current: u32,
        total: u32,
    },
    StripAccepted {
        row_label: String,
    },
    StripError {
        row_label: String,
        reason: String,
    },
    UsbPermissionDenied {
        detail: String,
    },
    RawLine(String),
}

/// Incrementally consumes PTY chunks containing `\r` progress overwrites and `\n` lines.
#[derive(Debug, Default)]
pub struct PtyStreamParser {
    buffer: String,
    current_row: Option<String>,
}

impl PtyStreamParser {
    pub fn push_chunk(&mut self, chunk: &str) -> Vec<ArgyllEvent> {
        let mut events = Vec::new();
        for ch in chunk.chars() {
            if ch == '\n' || ch == '\r' {
                let line = self.buffer.trim().to_owned();
                self.buffer.clear();
                if !line.is_empty() {
                    events.extend(self.parse_line(&line));
                }
            } else {
                self.buffer.push(ch);
            }
        }
        events
    }

    pub fn parse_line(&mut self, line: &str) -> Vec<ArgyllEvent> {
        let mut out = Vec::new();
        let lower = line.to_ascii_lowercase();

        if lower.contains("instrument:")
            || lower.contains("i1 display")
            || lower.contains("i1pro")
            || lower.contains("spyder")
            || lower.contains("colormunki")
        {
            let family = detect_family(&lower);
            if family != InstrumentFamily::Unknown
                && (lower.contains("instrument")
                    || lower.contains("found")
                    || lower.contains("opening"))
            {
                out.push(ArgyllEvent::InstrumentDetected {
                    model: line.to_owned(),
                    family,
                });
            }
        }

        if lower.contains("place instrument on") && lower.contains("calibration")
            || lower.contains("calibration tile")
            || lower.contains("white reference")
        {
            out.push(ArgyllEvent::Prompt(InstrumentPrompt::CalibrateWhiteTile));
        } else if lower.contains("set dial")
            || lower.contains("turn dial")
            || lower.contains("calibrate position")
        {
            out.push(ArgyllEvent::Prompt(InstrumentPrompt::RotateDial {
                instruction: line.to_owned(),
            }));
        } else if lower.contains("place instrument on test window") {
            out.push(ArgyllEvent::Prompt(InstrumentPrompt::PlaceSensorOnDisplay));
        } else if lower.contains("7) continue on to calibration") {
            out.push(ArgyllEvent::Prompt(InstrumentPrompt::InteractiveMenuReady));
        }

        if lower.contains("eacces")
            || lower.contains("usb_open_port")
            || lower.contains("permission denied")
        {
            out.push(ArgyllEvent::UsbPermissionDenied {
                detail: line.to_owned(),
            });
        }

        if let Some((current, total)) = parse_patch_progress(line) {
            out.push(ArgyllEvent::PatchProgress { current, total });
        }

        if let Some(reading) = parse_tuning_line(line) {
            out.push(ArgyllEvent::TuningUpdate(reading));
        }

        if let Some(spot) = parse_spot_line(line) {
            out.push(ArgyllEvent::SpotUpdate(spot));
        }

        if let Some(row) = parse_ready_strip_row(line) {
            self.current_row = Some(row.clone());
            out.push(ArgyllEvent::Prompt(InstrumentPrompt::ReadyToScanStrip {
                row_label: row,
            }));
        } else if lower.contains("strip read failed") || lower.contains("too fast") {
            let row = self.current_row.clone().unwrap_or_else(|| "?".to_owned());
            out.push(ArgyllEvent::StripError {
                row_label: row,
                reason: line.to_owned(),
            });
        } else if lower.contains("strip read succeeded") || lower.contains("strip ok") {
            let row = self.current_row.clone().unwrap_or_else(|| "?".to_owned());
            out.push(ArgyllEvent::StripAccepted { row_label: row });
        }

        out.push(ArgyllEvent::RawLine(line.to_owned()));
        out
    }
}

fn detect_family(lower: &str) -> InstrumentFamily {
    if lower.contains("i1display") || lower.contains("i1 display") || lower.contains("calibrite") {
        InstrumentFamily::I1Display
    } else if lower.contains("i1pro") || lower.contains("i1 pro") {
        InstrumentFamily::I1Pro
    } else if lower.contains("spyder") {
        InstrumentFamily::Spyder
    } else if lower.contains("colormunki") {
        InstrumentFamily::ColorMunki
    } else {
        InstrumentFamily::Unknown
    }
}

fn parse_patch_progress(line: &str) -> Option<(u32, u32)> {
    // Matches "Patch 142 of 425" or "142/425"
    let lower = line.to_ascii_lowercase();
    if let Some(idx) = lower.find("patch ") {
        let rest = &lower[idx + 6..];
        let mut nums = rest
            .split(|c: char| !c.is_ascii_digit())
            .filter(|s| !s.is_empty());
        let cur: u32 = nums.next()?.parse().ok()?;
        let tot: u32 = nums.next()?.parse().ok()?;
        if tot > 0 && cur <= tot {
            return Some((cur, tot));
        }
    }
    None
}

fn parse_tuning_line(line: &str) -> Option<TuningReading> {
    // Recognizes structured dispcal telemetry such as:
    // "Current: Br 118.4 cd/m^2, CCT 6720K, dE 1.42, R +1.4%, G 0.0%, B -2.1%"
    if !line.contains("cd/m") || !line.contains("dE") {
        return None;
    }
    let lum = extract_number_after(line, "Br ")?;
    let cct = extract_number_after(line, "CCT ")?;
    let de = extract_number_after(line, "dE ")?;
    let r = extract_number_after(line, "R ").unwrap_or(0.0);
    let g = extract_number_after(line, "G ").unwrap_or(0.0);
    let b = extract_number_after(line, "B ").unwrap_or(0.0);
    Some(TuningReading {
        luminance_nits: lum,
        cct_kelvin: cct,
        delta_e: de,
        red_offset_pct: r,
        green_offset_pct: g,
        blue_offset_pct: b,
    })
}

fn extract_number_after(haystack: &str, needle: &str) -> Option<f64> {
    let idx = haystack.find(needle)?;
    let rest = haystack[idx + needle.len()..].trim_start();
    let num_str: String = rest
        .chars()
        .take_while(|c| c.is_ascii_digit() || matches!(c, '.' | '+' | '-'))
        .collect();
    num_str.parse::<f64>().ok()
}

fn parse_spot_line(line: &str) -> Option<SpotReading> {
    // Recognizes Argyll spotread output:
    // "Result is XYZ: 114.20 120.10 130.80, D50 Lab: 99.80 -0.21 0.45"
    if !line.contains("Result is XYZ:") {
        return None;
    }
    let after_xyz = line.split("Result is XYZ:").nth(1)?;
    let xyz_nums: Vec<f64> = after_xyz
        .split(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | '+' | '-')))
        .filter(|s| !s.is_empty())
        .take(3)
        .filter_map(|s| s.parse::<f64>().ok())
        .collect();
    if xyz_nums.len() != 3 {
        return None;
    }
    let lab = if let Some(after_lab) = line.split("Lab:").nth(1) {
        let lab_nums: Vec<f64> = after_lab
            .split(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | '+' | '-')))
            .filter(|s| !s.is_empty())
            .take(3)
            .filter_map(|s| s.parse::<f64>().ok())
            .collect();
        if lab_nums.len() == 3 {
            [lab_nums[0], lab_nums[1], lab_nums[2]]
        } else {
            [0.0; 3]
        }
    } else {
        [0.0; 3]
    };
    Some(SpotReading {
        xyz: [xyz_nums[0], xyz_nums[1], xyz_nums[2]],
        lab,
        cct_kelvin: extract_number_after(line, "CCT "),
        lux: extract_number_after(line, "Lux "),
    })
}

fn parse_ready_strip_row(line: &str) -> Option<String> {
    let marker = "Ready to read strip ";
    let idx = line.find(marker)?;
    let row = line[idx + marker.len()..]
        .split_whitespace()
        .next()?
        .trim_matches(|c: char| !c.is_ascii_alphanumeric());
    if row.is_empty() {
        None
    } else {
        Some(row.to_owned())
    }
}
