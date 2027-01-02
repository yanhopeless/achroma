//! Streaming parser for real ArgyllCMS 3.x interactive PTY output (`dispcal`, `dispread`,
//! `spotread -s`, `chartread`, `profcheck`, `scanin`, `colprof`) plus mock fixtures.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum InstrumentFamily {
    I1Display,
    I1Pro,
    Spyder,
    ColorMunki,
    ColorHug,
    Jeti,
    Klein,
    Myiro,
    Dtp94,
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
    /// Sensor dark calibration / cap-on / ambient diffuser prompt.
    SensorActionRequired { instruction: String },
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
    #[serde(default)]
    pub cri_ra: Option<f64>,
    #[serde(default)]
    pub cri_r9: Option<f64>,
    #[serde(default)]
    pub tlci: Option<f64>,
    #[serde(default)]
    pub duv: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProfCheckPatch {
    pub id: String,
    pub predicted_lab: [f64; 3],
    pub measured_lab: [f64; 3],
    pub delta_e: f64,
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
    /// Parsed `spotread -s` spectral power distribution pairs `(wavelength_nm, relative_power)`.
    SpectralUpdate(Vec<(f32, f32)>),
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
    /// Real `profcheck` summary errors.
    VerificationSummary {
        mean_de: f64,
        max_de: f64,
        rms_de: f64,
        #[serde(default)]
        patches: Vec<ProfCheckPatch>,
    },
    UsbPermissionDenied {
        detail: String,
    },
    JobFinished {
        exit_ok: bool,
    },
    RawLine(String),
}

/// Incrementally consumes PTY chunks containing `\r` progress overwrites and `\n` lines.
#[derive(Debug, Default)]
pub struct PtyStreamParser {
    buffer: String,
    current_row: Option<String>,
    last_spot: Option<SpotReading>,
    expecting_spectrum_values: bool,
    spectrum_range: (f32, f32),
    spectrum_expected_steps: usize,
    spectrum_accum: Vec<f32>,
    verification_patches: Vec<ProfCheckPatch>,
}

impl PtyStreamParser {
    pub fn push_chunk(&mut self, chunk: &str) -> Vec<ArgyllEvent> {
        let mut events = Vec::new();
        for ch in chunk.chars() {
            if ch == '\n' || ch == '\r' {
                let raw = self.buffer.trim().to_owned();
                self.buffer.clear();
                let line = strip_ansi_escapes(&raw);
                let line = line.trim();
                if !line.is_empty() {
                    events.extend(self.parse_line(line));
                }
            } else {
                self.buffer.push(ch);
            }
        }
        events
    }

    /// Flushes any accumulated multi-line spectrum buffer on stream EOF.
    pub fn finish(&mut self) -> Vec<ArgyllEvent> {
        let mut out = Vec::new();
        if let Some(ev) = self.flush_spectrum() {
            out.push(ev);
        }
        out
    }

    fn flush_spectrum(&mut self) -> Option<ArgyllEvent> {
        self.expecting_spectrum_values = false;
        let vals = std::mem::take(&mut self.spectrum_accum);
        self.spectrum_expected_steps = 0;
        if vals.len() < 4 {
            return None;
        }
        let (lo, hi) = self.spectrum_range;
        let max_v = vals.iter().copied().fold(0.001_f32, f32::max);
        let n = vals.len();
        let pairs: Vec<(f32, f32)> = vals
            .into_iter()
            .enumerate()
            .map(|(i, v)| {
                let wl = lo + (hi - lo) * (i as f32 / (n - 1).max(1) as f32);
                (wl, (v / max_v).clamp(0.0, 1.0))
            })
            .collect();
        Some(ArgyllEvent::SpectralUpdate(pairs))
    }

    pub fn parse_line(&mut self, line: &str) -> Vec<ArgyllEvent> {
        let mut out = Vec::new();
        let lower = line.to_ascii_lowercase();

        // Multi-line `spotread -s` spectral continuation (real Argyll wraps 36–107 bands across multiple lines)
        if self.expecting_spectrum_values {
            let tokens: Vec<&str> = line
                .split(|c: char| c == ',' || c.is_whitespace())
                .filter(|s| !s.is_empty())
                .collect();
            let parsed: Vec<f32> = tokens
                .iter()
                .filter_map(|s| s.parse::<f32>().ok())
                .filter(|v| v.is_finite())
                .collect();
            let is_numeric_line = !parsed.is_empty() && parsed.len() == tokens.len();
            if is_numeric_line {
                self.spectrum_accum.extend(parsed);
                if self.spectrum_expected_steps > 0
                    && self.spectrum_accum.len() >= self.spectrum_expected_steps
                    && let Some(ev) = self.flush_spectrum()
                {
                    out.push(ev);
                }
            } else if let Some(ev) = self.flush_spectrum() {
                out.push(ev);
            }
        }

        if lower.contains("spectrum from") && lower.contains("to") {
            let nums: Vec<f32> = line
                .split(|c: char| !(c.is_ascii_digit() || c == '.'))
                .filter(|s| !s.is_empty())
                .filter_map(|s| s.parse::<f32>().ok())
                .collect();
            if nums.len() >= 2 {
                self.spectrum_range = (nums[0], nums[1]);
                self.spectrum_expected_steps = nums
                    .get(2)
                    .map(|&n| n.round().clamp(0.0, 512.0) as usize)
                    .unwrap_or(0);
                self.spectrum_accum.clear();
                self.expecting_spectrum_values = true;
            }
        }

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

        if (lower.contains("place instrument on") && lower.contains("calibration"))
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
        } else if lower.contains("cover sensor")
            || lower.contains("dark calibration")
            || lower.contains("ambient diffuser")
            || lower.contains("hit esc or q to give up")
        {
            out.push(ArgyllEvent::Prompt(
                InstrumentPrompt::SensorActionRequired {
                    instruction: line.to_owned(),
                },
            ));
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
            self.last_spot = Some(spot);
            out.push(ArgyllEvent::SpotUpdate(spot));
        } else if let Some(mut last) = self.last_spot {
            // Real `spotread -T` prints CCT, Duv, Ambient Lux, CRI Ra/R9, and TLCI on following lines.
            let mut updated = false;
            if let Some(cct) = extract_number_after(line, "CCT = ")
                .or_else(|| extract_number_after(line, "temperature = "))
                .or_else(|| extract_number_after(line, "Correlated Color Temp = "))
            {
                last.cct_kelvin = Some(cct);
                updated = true;
            }
            if let Some(lux) = extract_number_after(line, "Ambient = ") {
                last.lux = Some(lux);
                updated = true;
            }
            if let Some(ra) = extract_number_after(line, "Color Rendering Index (Ra) = ")
                .or_else(|| extract_number_after(line, "CRI Ra = "))
            {
                last.cri_ra = Some(ra);
                updated = true;
            }
            if let Some(r9) = extract_number_after(line, "R9 = ")
                .or_else(|| extract_number_after(line, "CRI R9 = "))
            {
                last.cri_r9 = Some(r9);
                updated = true;
            }
            if let Some(tlci) = extract_number_after(line, "TLCI = ")
                .or_else(|| extract_number_after(line, "TLCI-2012 = "))
            {
                last.tlci = Some(tlci);
                updated = true;
            }
            if let Some(duv) = extract_number_after(line, "delta E = ")
                .or_else(|| extract_number_after(line, "Duv = "))
            {
                last.duv = Some(duv);
                updated = true;
            }
            if updated {
                self.last_spot = Some(last);
                out.push(ArgyllEvent::SpotUpdate(last));
            }
        }

        if let Some(patch) = parse_profcheck_patch(line) {
            self.verification_patches.push(patch);
        } else if let Some((mean_de, max_de, rms_de)) = parse_profcheck_summary(line) {
            out.push(ArgyllEvent::VerificationSummary {
                mean_de,
                max_de,
                rms_de,
                patches: std::mem::take(&mut self.verification_patches),
            });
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

fn strip_ansi_escapes(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            if chars.peek() == Some(&'[') {
                chars.next();
                for ch in chars.by_ref() {
                    if ('@'..='~').contains(&ch) {
                        break;
                    }
                }
            }
        } else {
            out.push(c);
        }
    }
    out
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
    } else if lower.contains("colorhug") {
        InstrumentFamily::ColorHug
    } else if lower.contains("jeti") || lower.contains("specbos") {
        InstrumentFamily::Jeti
    } else if lower.contains("klein") || lower.contains("k-10") || lower.contains("k10") {
        InstrumentFamily::Klein
    } else if lower.contains("myiro") || lower.contains("fd-5") || lower.contains("fd-7") {
        InstrumentFamily::Myiro
    } else if lower.contains("dtp94") {
        InstrumentFamily::Dtp94
    } else {
        InstrumentFamily::Unknown
    }
}

fn parse_patch_progress(line: &str) -> Option<(u32, u32)> {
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

fn mccamy_cct(x: f64, y: f64) -> Option<f64> {
    let denom = 0.1858 - y;
    if denom.abs() <= 1e-6 || !(0.1..=0.7).contains(&x) || !(0.1..=0.7).contains(&y) {
        return None;
    }
    let n = (x - 0.3320) / denom;
    let cct = 449.0 * n.powi(3) + 3525.0 * n.powi(2) + 6823.3 * n + 5520.33;
    cct.is_finite().then(|| cct.clamp(1500.0, 25000.0))
}

fn parse_tuning_line(line: &str) -> Option<TuningReading> {
    // 1. Structured telemetry: "Current: Br 118.4 cd/m^2, CCT 6720K, dE 1.42, R +1.4%, G 0.0%, B -2.1%"
    if line.contains("cd/m") && line.contains("dE") {
        let lum = extract_number_after(line, "Br ")?;
        let cct = extract_number_after(line, "CCT ")?;
        let de = extract_number_after(line, "dE ")?;
        let r = extract_number_after(line, "R ").unwrap_or(0.0);
        let g = extract_number_after(line, "G ").unwrap_or(0.0);
        let b = extract_number_after(line, "B ").unwrap_or(0.0);
        return Some(TuningReading {
            luminance_nits: lum,
            cct_kelvin: cct,
            delta_e: de,
            red_offset_pct: r,
            green_offset_pct: g,
            blue_offset_pct: b,
        });
    }

    // 2. Real ArgyllCMS dispcal interactive output:
    //    "Current Br 119.20, x 0.3125+, y 0.3289-  DE  0.84  R+  G=  B-"
    if line.contains("Current Br ") && line.contains("DE") {
        let lum = extract_number_after(line, "Current Br ")?;
        let de = extract_number_after(line, "DE ")?;
        let cct = extract_number_after(line, "CCT ")
            .or_else(|| {
                let x = extract_number_after(line, "x ")?;
                let y = extract_number_after(line, "y ")?;
                mccamy_cct(x, y)
            })
            .unwrap_or(6500.0);
        let channel_delta = |ch: &str| -> f64 {
            if line.contains(&format!("{ch}++")) {
                -2.5
            } else if line.contains(&format!("{ch}+")) {
                -1.0
            } else if line.contains(&format!("{ch}--")) {
                2.5
            } else if line.contains(&format!("{ch}-")) {
                1.0
            } else {
                0.0
            }
        };
        let r = channel_delta("R");
        let g = channel_delta("G");
        let b = channel_delta("B");
        return Some(TuningReading {
            luminance_nits: lum,
            cct_kelvin: cct,
            delta_e: de,
            red_offset_pct: r,
            green_offset_pct: g,
            blue_offset_pct: b,
        });
    }

    None
}

fn parse_profcheck_patch(line: &str) -> Option<ProfCheckPatch> {
    // profcheck -v2 -k: [dE] id: device channels -> predicted Lab should be measured Lab
    fn lab(text: &str) -> Option<[f64; 3]> {
        let mut values = text.split_whitespace();
        let mut result = [0.0_f64; 3];
        for value in &mut result {
            *value = values.next()?.parse().ok()?;
            if !value.is_finite() {
                return None;
            }
        }
        Some(result)
    }
    let (de, line) = line.strip_prefix('[')?.split_once(']')?;
    let delta_e: f64 = de.trim().parse().ok()?;
    let (id, line) = line.split_once(':')?;
    if !delta_e.is_finite() || delta_e < 0.0 || id.trim().is_empty() {
        return None;
    }
    let (_, values) = line.split_once("->")?;
    let (predicted, measured) = values.split_once("should be")?;
    Some(ProfCheckPatch {
        id: id.trim().to_owned(),
        predicted_lab: lab(predicted)?,
        measured_lab: lab(measured)?,
        delta_e,
    })
}

fn parse_profcheck_summary(line: &str) -> Option<(f64, f64, f64)> {
    // Matches ArgyllCMS profcheck: "Profile check complete, errors (CIEDE2000): max. = 1.24, avg. = 0.38, RMS = 0.45"
    if !line.contains("Profile check complete") || !line.contains("CIEDE2000") {
        return None;
    }
    let max_de = extract_number_after(line, "max. = ")?;
    let mean_de = extract_number_after(line, "avg. = ")?;
    let rms_de = extract_number_after(line, "RMS = ").unwrap_or(mean_de);
    (mean_de.is_finite() && max_de.is_finite() && mean_de >= 0.0 && max_de >= mean_de)
        .then_some((mean_de, max_de, rms_de))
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
        cri_ra: None,
        cri_r9: None,
        tlci: None,
        duv: None,
    })
}

fn parse_ready_strip_row(line: &str) -> Option<String> {
    let marker = "Ready to read strip ";
    let idx = line.find(marker)?;
    for tok in line[idx + marker.len()..].split_whitespace() {
        let cleaned = tok.trim_matches(|c: char| !c.is_ascii_alphanumeric());
        if cleaned.is_empty() {
            continue;
        }
        let lower = cleaned.to_ascii_lowercase();
        if matches!(lower.as_str(), "pass" | "strip" | "row" | "sheet") {
            continue;
        }
        return Some(cleaned.to_owned());
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_real_dispcal_profcheck_and_multiline_spotread_spectrum() {
        let mut p = PtyStreamParser::default();
        let evs = p.push_chunk(
            "Current Br 119.20, x 0.3125+, y 0.3289-  DE  0.84  R+  G=  B-\n\
             Result is XYZ: 114.2 120.0 130.5, D50 Lab: 99.7 -0.2 0.4\n\
             Closest Planckian temperature = 6512 K\n\
             Ambient = 320.5 Lux\n\
             Spectrum from 380.000 to 730.000 nm in 10 steps\n\
             0.10, 0.25, 0.85, 0.60, 0.45, 0.50, 0.72, 0.95, 0.40, 0.12\n\
             Profile check complete, errors (CIEDE2000): max. = 1.24, avg. = 0.38, RMS = 0.45\n",
        );
        assert!(
            evs.iter().any(
                |e| matches!(e, ArgyllEvent::TuningUpdate(t) if (t.delta_e - 0.84).abs() < 1e-4)
            )
        );
        assert!(
            evs.iter()
                .any(|e| matches!(e, ArgyllEvent::SpectralUpdate(s) if s.len() == 10))
        );
        assert!(evs.iter().any(|e| matches!(e, ArgyllEvent::VerificationSummary { mean_de, max_de, .. } if (*mean_de - 0.38).abs() < 1e-4 && (*max_de - 1.24).abs() < 1e-4)));
    }

    #[test]
    fn parses_wrapped_multiline_spectrum_cri_strip_pass_and_real_cct() {
        let mut p = PtyStreamParser::default();
        let evs = p.push_chunk(
            "\x1b[1mCurrent Br 119.20, x 0.3127+, y 0.3290-  DE  0.42  R=  G++  B-\x1b[0m\n\
             Ready to read strip pass B\n\
             Result is XYZ: 95.0 100.0 108.9, D50 Lab: 100.0 0.0 0.0\n\
             Color Rendering Index (Ra) = 96.4\n\
             R9 = 88.2\n\
             Spectrum from 380.0 to 730.0 nm in 12 steps\n\
             0.10 0.20 0.30 0.40 0.50 0.60\n\
             0.70 0.80 0.90 1.00 0.65 0.25\n",
        );
        assert!(evs.iter().any(|e| matches!(
            e,
            ArgyllEvent::TuningUpdate(t)
                if (t.cct_kelvin - 6504.0).abs() < 30.0 && (t.green_offset_pct + 2.5).abs() < 1e-6
        )));
        assert!(evs.iter().any(|e| matches!(
            e,
            ArgyllEvent::Prompt(InstrumentPrompt::ReadyToScanStrip { row_label }) if row_label == "B"
        )));
        assert!(evs.iter().any(|e| matches!(
            e,
            ArgyllEvent::SpotUpdate(s) if s.cri_ra == Some(96.4) && s.cri_r9 == Some(88.2)
        )));
        assert!(
            evs.iter()
                .any(|e| matches!(e, ArgyllEvent::SpectralUpdate(s) if s.len() == 12))
        );
    }
}
