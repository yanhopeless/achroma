//! CGATS text parser for ArgyllCMS `.ti1`, `.ti2`, `.ti3`, `.cal`, `.ccss`, and `.ccmx`.

use crate::cie::{Xyz, correlated_color_temp};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum CgatsError {
    #[error("empty CGATS document")]
    Empty,
    #[error("missing BEGIN_DATA_FORMAT / END_DATA_FORMAT block")]
    MissingDataFormat,
    #[error("missing BEGIN_DATA / END_DATA block")]
    MissingData,
    #[error("row {row} has {found} fields, expected {expected}")]
    ColumnMismatch {
        row: usize,
        expected: usize,
        found: usize,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CgatsDocument {
    pub signature: String,
    pub keywords: BTreeMap<String, String>,
    pub fields: Vec<String>,
    pub rows: Vec<Vec<String>>,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct DisplayMeasurements {
    pub instrument: String,
    pub white_point_cct_k: Option<f64>,
    pub luminance_nits: Option<f64>,
    pub contrast_ratio: Option<f64>,
}

impl CgatsDocument {
    /// CTI3 usually normalizes patch XYZ to white Y=100. Only the header
    /// (or explicitly unnormalized patch data) provides absolute luminance.
    pub fn display_measurements(&self) -> DisplayMeasurements {
        let rgb_cols = (|| -> Option<[usize; 3]> {
            Some([
                self.field_index("RGB_R")?,
                self.field_index("RGB_G")?,
                self.field_index("RGB_B")?,
            ])
        })();
        // Auto-detect 0..100 vs 0..1 RGB scaling
        let max_rgb = rgb_cols
            .map(|cols| {
                self.rows
                    .iter()
                    .flat_map(|row| cols.iter().filter_map(|&i| row.get(i)?.parse::<f64>().ok()))
                    .fold(0.0_f64, f64::max)
            })
            .unwrap_or(100.0);
        let white_level = if max_rgb <= 1.05 { 1.0 } else { 100.0 };
        let tol = white_level * 0.005;

        let patch = |level: f64| -> Option<Xyz> {
            let rgb = rgb_cols?;
            let row = self.rows.iter().find(|row| {
                rgb.iter().all(|&i| {
                    row.get(i)
                        .and_then(|v| v.parse::<f64>().ok())
                        .is_some_and(|v| (v - level).abs() <= tol)
                })
            })?;
            let value = |name| row.get(self.field_index(name)?)?.parse().ok();
            Some(Xyz {
                x: value("XYZ_X")?,
                y: value("XYZ_Y")?,
                z: value("XYZ_Z")?,
            })
        };
        let header_white = self.keywords.get("LUMINANCE_XYZ_CDM2").and_then(|s| {
            let mut values = s.split_whitespace();
            Some(Xyz {
                x: values.next()?.parse().ok()?,
                y: values.next()?.parse().ok()?,
                z: values.next()?.parse().ok()?,
            })
        });
        let white = patch(white_level);
        let black = patch(0.0);
        let absolute = self
            .keywords
            .get("NORMALIZED_TO_Y_100")
            .is_some_and(|s| s == "NO");
        let positive = |v: &f64| v.is_finite() && *v > 0.0;
        let contrast_ratio = white.zip(black).and_then(|(w, b)| {
            if !w.y.is_finite() || w.y <= 0.0 {
                None
            } else if !b.y.is_finite() || b.y <= 1e-6 {
                // OLED true-black: clamp finite sentinel to keep JSON/CSV serialization valid.
                Some(1_000_000.0)
            } else {
                Some(w.y / b.y)
            }
        });
        DisplayMeasurements {
            instrument: self
                .keywords
                .get("TARGET_INSTRUMENT")
                .or_else(|| self.keywords.get("INSTRUMENT"))
                .cloned()
                .unwrap_or_default(),
            white_point_cct_k: header_white
                .or(white)
                .and_then(Xyz::to_xy)
                .map(correlated_color_temp)
                .filter(positive),
            luminance_nits: header_white
                .or(white.filter(|_| absolute))
                .map(|v| v.y)
                .filter(positive),
            contrast_ratio,
        }
    }

    /// Parses all CGATS tables in a multi-table file (e.g., `.ti3` or `.ccss` containing multiple blocks).
    pub fn parse_all(input: &str) -> Result<Vec<Self>, CgatsError> {
        let mut docs = Vec::new();
        let mut chunk = String::new();
        let mut in_table = false;
        for line in input.lines() {
            let trimmed = line.trim();
            if trimmed == "END_DATA" {
                chunk.push_str(line);
                chunk.push('\n');
                docs.push(Self::parse(&chunk)?);
                chunk.clear();
                in_table = false;
            } else {
                if !trimmed.is_empty() && !trimmed.starts_with('#') {
                    in_table = true;
                }
                chunk.push_str(line);
                chunk.push('\n');
            }
        }
        if docs.is_empty() && (in_table || !chunk.trim().is_empty()) {
            docs.push(Self::parse(&chunk)?);
        }
        if docs.is_empty() {
            return Err(CgatsError::Empty);
        }
        Ok(docs)
    }

    /// Serializes this CGATS document back into standards-compliant ASCII CGATS text.
    pub fn to_cgats_string(&self) -> String {
        let mut out = String::new();
        out.push_str(&self.signature);
        out.push('\n');
        for (k, v) in &self.keywords {
            if k == "NUMBER_OF_FIELDS" || k == "NUMBER_OF_SETS" {
                continue;
            }
            let safe_v = v.replace(['"', '\r', '\n'], " ");
            out.push_str(&format!("{k} \"{safe_v}\"\n"));
        }
        out.push_str(&format!("NUMBER_OF_FIELDS {}\n", self.fields.len()));
        out.push_str("BEGIN_DATA_FORMAT\n");
        out.push_str(&self.fields.join(" "));
        out.push_str("\nEND_DATA_FORMAT\n");
        out.push_str(&format!("NUMBER_OF_SETS {}\n", self.rows.len()));
        out.push_str("BEGIN_DATA\n");
        for row in &self.rows {
            out.push_str(&row.join(" "));
            out.push('\n');
        }
        out.push_str("END_DATA\n");
        out
    }

    pub fn parse(input: &str) -> Result<Self, CgatsError> {
        let mut lines = input
            .lines()
            .map(str::trim)
            .filter(|l| !l.is_empty() && !l.starts_with('#'));

        let signature = lines.next().ok_or(CgatsError::Empty)?.to_owned();
        let mut keywords = BTreeMap::new();
        let mut fields = Vec::new();
        let mut rows = Vec::new();

        enum Section {
            Header,
            Format,
            Data,
            Done,
        }
        let mut section = Section::Header;
        let mut saw_format = false;
        let mut saw_data = false;

        for line in lines {
            match section {
                Section::Header => {
                    if line == "BEGIN_DATA_FORMAT" {
                        section = Section::Format;
                        saw_format = true;
                    } else if line == "BEGIN_DATA" {
                        section = Section::Data;
                        saw_data = true;
                    } else if let Some((k, v)) = split_keyword_line(line) {
                        keywords.insert(k, v);
                    }
                }
                Section::Format => {
                    if line == "END_DATA_FORMAT" {
                        section = Section::Header;
                    } else {
                        fields.extend(tokenize_cgats_line(line));
                    }
                }
                Section::Data => {
                    if line == "END_DATA" {
                        section = Section::Done;
                    } else {
                        let tokens = tokenize_cgats_line(line);
                        if !fields.is_empty() && tokens.len() != fields.len() {
                            return Err(CgatsError::ColumnMismatch {
                                row: rows.len() + 1,
                                expected: fields.len(),
                                found: tokens.len(),
                            });
                        }
                        rows.push(tokens);
                    }
                }
                Section::Done => break,
            }
        }

        if !saw_format || fields.is_empty() {
            return Err(CgatsError::MissingDataFormat);
        }
        if !saw_data {
            return Err(CgatsError::MissingData);
        }

        Ok(Self {
            signature,
            keywords,
            fields,
            rows,
        })
    }

    pub fn field_index(&self, name: &str) -> Option<usize> {
        self.fields.iter().position(|f| f == name)
    }

    pub fn column_f64(&self, name: &str) -> Option<Vec<f64>> {
        let idx = self.field_index(name)?;
        self.rows
            .iter()
            .map(|r| r.get(idx)?.parse::<f64>().ok())
            .collect()
    }
}

fn split_keyword_line(line: &str) -> Option<(String, String)> {
    let mut parts = line.splitn(2, char::is_whitespace);
    let key = parts.next()?.trim();
    let val = parts.next()?.trim().trim_matches('"');
    if key.is_empty() {
        return None;
    }
    Some((key.to_owned(), val.to_owned()))
}

fn tokenize_cgats_line(line: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = String::new();
    let mut in_quotes = false;

    for ch in line.chars() {
        match ch {
            '"' => in_quotes = !in_quotes,
            c if c.is_whitespace() && !in_quotes => {
                if !current.is_empty() {
                    out.push(std::mem::take(&mut current));
                }
            }
            c => current.push(c),
        }
    }
    if !current.is_empty() {
        out.push(current);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_ti3_measurement_file() {
        let sample = r#"
CTI3
DESCRIPTOR "Argyll Calibration Target chart information 3"
ORIGINATOR "Argyll dispread"
INSTRUMENT "X-Rite i1DisplayPro"
NUMBER_OF_FIELDS 7
BEGIN_DATA_FORMAT
SAMPLE_ID RGB_R RGB_G RGB_B XYZ_X XYZ_Y XYZ_Z
END_DATA_FORMAT
NUMBER_OF_SETS 2
BEGIN_DATA
1 0.00 0.00 0.00 0.08 0.09 0.14
2 100.00 100.00 100.00 114.20 120.10 130.80
END_DATA
"#;
        let doc = CgatsDocument::parse(sample).unwrap();
        assert_eq!(doc.signature, "CTI3");
        assert_eq!(doc.keywords["INSTRUMENT"], "X-Rite i1DisplayPro");
        assert_eq!(doc.rows.len(), 2);
        let y_vals = doc.column_f64("XYZ_Y").unwrap();
        assert_eq!(y_vals, vec![0.09, 120.10]);
        let readings = doc.display_measurements();
        assert_eq!(readings.instrument, "X-Rite i1DisplayPro");
        assert_eq!(readings.luminance_nits, None);
        assert_eq!(readings.contrast_ratio, Some(120.10 / 0.09));
        let mut doc = doc;
        doc.keywords
            .insert("LUMINANCE_XYZ_CDM2".into(), "95.047 100 108.883".into());
        let readings = doc.display_measurements();
        assert_eq!(readings.luminance_nits, Some(100.0));
        assert!((readings.white_point_cct_k.unwrap() - 6504.0).abs() < 10.0);

        let roundtrip = CgatsDocument::parse(&doc.to_cgats_string()).unwrap();
        assert_eq!(roundtrip.rows.len(), doc.rows.len());
    }
}
