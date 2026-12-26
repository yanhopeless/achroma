//! CGATS text parser for ArgyllCMS `.ti1`, `.ti2`, `.ti3`, `.cal`, `.ccss`, and `.ccmx`.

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

impl CgatsDocument {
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
    }
}
