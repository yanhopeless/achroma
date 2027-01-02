//! Complete typed ArgyllCMS 3.x command builders for Display, Printer, Scanner, Spot, and Verification.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

/// Sanitizes an output file stem so it cannot inject CLI options (leading `-`) or traverse paths.
pub fn sanitize_argyll_stem(raw: &str, fallback: &str) -> String {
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
        fallback.to_owned()
    } else {
        trimmed.to_owned()
    }
}

/// Sanitizes an Argyll flag token (paper size, instrument code, illuminant) to ASCII alphanumerics.
pub fn sanitize_flag_token(raw: &str, fallback: &str) -> String {
    let cleaned: String = raw
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == '_')
        .take(24)
        .collect();
    if cleaned.is_empty() {
        fallback.to_owned()
    } else {
        cleaned
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum ToneCurveTarget {
    Gamma22,
    Srgb,
    LStar,
    Bt1886,
    PqSt2084,
    Hlg,
    CustomGamma(f32),
    Native,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CalQuality {
    Low,
    Medium,
    High,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DisplayCalArgs {
    pub display_index: u8,
    pub mode_flag: Option<char>,
    pub ccss_path: Option<PathBuf>,
    pub white_point_kelvin: Option<u32>,
    /// Optional explicit CIE 1931 (x, y) white point (`-w x,y`), overrides Kelvin when set.
    pub white_point_xy: Option<(f64, f64)>,
    pub white_level_nits: Option<f32>,
    pub tone_curve: ToneCurveTarget,
    pub quality: CalQuality,
    pub patch_scale: f32,
    pub black_background: bool,
    pub web_port: Option<u16>,
    pub output_stem: String,
}

impl Default for DisplayCalArgs {
    fn default() -> Self {
        Self {
            display_index: 1,
            mode_flag: Some('l'),
            ccss_path: None,
            white_point_kelvin: Some(6500),
            white_point_xy: None,
            white_level_nits: Some(120.0),
            tone_curve: ToneCurveTarget::Gamma22,
            quality: CalQuality::Medium,
            patch_scale: 1.0,
            black_background: true,
            web_port: None,
            output_stem: "display_d65".to_owned(),
        }
    }
}

impl DisplayCalArgs {
    pub fn to_argv(&self) -> Vec<String> {
        let mut args = vec!["dispcal".to_owned(), "-v".to_owned()];
        if let Some(port) = self.web_port {
            args.push(format!("-dweb:{port}"));
        } else {
            args.push(format!("-d{}", self.display_index));
        }
        if let Some(m) = self.mode_flag {
            args.push(format!("-y{m}"));
        }
        if let Some(ccss) = &self.ccss_path {
            args.push("-X".to_owned());
            args.push(ccss.display().to_string());
        }
        if let Some((wx, wy)) = self.white_point_xy {
            args.push(format!("-w{wx:.4},{wy:.4}"));
        } else if let Some(k) = self.white_point_kelvin {
            args.push(format!("-t{k}"));
        }
        if let Some(nits) = self.white_level_nits {
            args.push(format!("-b{nits:.1}"));
        }
        match self.tone_curve {
            ToneCurveTarget::Gamma22 => args.push("-g2.2".to_owned()),
            ToneCurveTarget::Srgb => args.push("-gs".to_owned()),
            ToneCurveTarget::LStar => args.push("-gl".to_owned()),
            ToneCurveTarget::Bt1886 => args.extend(["-G2.4".to_owned(), "-f0".to_owned()]),
            // HDR PQ / HLG: target 2.4 reference curve for SDR verification or native EOTF passthrough
            ToneCurveTarget::PqSt2084 => args.extend(["-G2.4".to_owned(), "-f0".to_owned()]),
            ToneCurveTarget::Hlg => args.push("-g2.2".to_owned()),
            ToneCurveTarget::CustomGamma(g) => args.push(format!("-g{:.2}", g.clamp(1.0, 3.6))),
            ToneCurveTarget::Native => {}
        }
        args.push(match self.quality {
            CalQuality::Low => "-ql".to_owned(),
            CalQuality::Medium => "-qm".to_owned(),
            CalQuality::High => "-qh".to_owned(),
        });
        append_patch_options(&mut args, self.patch_scale, self.black_background);
        args.push(sanitize_argyll_stem(&self.output_stem, "display_d65"));
        args
    }

    pub fn preview_command_line(&self) -> String {
        format_argv_preview(&self.to_argv())
    }
}

fn append_patch_options(args: &mut Vec<String>, scale: f32, black_background: bool) {
    if (scale - 1.0).abs() > 0.01 {
        args.push(format!("-P0.5,0.5,{scale:.2}"));
    }
    if black_background {
        args.push("-F".to_owned());
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DispReadArgs {
    pub display_index: u8,
    pub mode_flag: Option<char>,
    pub cal_file: Option<PathBuf>,
    pub ccss_path: Option<PathBuf>,
    pub patch_scale: f32,
    pub black_background: bool,
    pub web_port: Option<u16>,
    pub ti1_stem: String,
}

impl DispReadArgs {
    pub fn to_argv(&self) -> Vec<String> {
        let mut args = vec!["dispread".to_owned(), "-v".to_owned()];
        if let Some(port) = self.web_port {
            args.push(format!("-dweb:{port}"));
        } else {
            args.push(format!("-d{}", self.display_index));
        }
        if let Some(m) = self.mode_flag {
            args.push(format!("-y{m}"));
        }
        if let Some(cal) = &self.cal_file {
            args.push("-k".to_owned());
            args.push(cal.display().to_string());
        }
        if let Some(ccss) = &self.ccss_path {
            args.push("-X".to_owned());
            args.push(ccss.display().to_string());
        }
        append_patch_options(&mut args, self.patch_scale, self.black_background);
        args.push(self.ti1_stem.clone());
        args
    }

    pub fn preview_command_line(&self) -> String {
        format_argv_preview(&self.to_argv())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ColProfAlgorithm {
    SingleCurveMatrix,
    CurvesMatrix,
    XyzLut,
    LabLut,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ColProfArgs {
    pub algorithm: ColProfAlgorithm,
    pub quality: CalQuality,
    pub description: String,
    pub fwa_compensation: bool,
    pub illuminant: String,
    pub input_stem: String,
}

impl ColProfArgs {
    pub fn to_argv(&self) -> Vec<String> {
        let mut args = vec!["colprof".to_owned(), "-v".to_owned()];
        args.push(match self.quality {
            CalQuality::Low => "-ql".to_owned(),
            CalQuality::Medium => "-qm".to_owned(),
            CalQuality::High => "-qh".to_owned(),
        });
        args.push(match self.algorithm {
            ColProfAlgorithm::SingleCurveMatrix => "-aG".to_owned(),
            ColProfAlgorithm::CurvesMatrix => "-as".to_owned(),
            ColProfAlgorithm::XyzLut => "-ax".to_owned(),
            ColProfAlgorithm::LabLut => "-al".to_owned(),
        });
        if self.fwa_compensation {
            args.push("-f".to_owned());
        }
        if !self.illuminant.is_empty() {
            let illum = sanitize_flag_token(&self.illuminant, "D50");
            args.push(format!("-i{illum}"));
        }
        args.push("-D".to_owned());
        args.push(self.description.replace(['\r', '\n'], " "));
        // Keep the extension deterministic across platforms (.icm vs .icc).
        let stem = sanitize_argyll_stem(&self.input_stem, "profile");
        args.push("-O".to_owned());
        args.push(format!("{stem}.icc"));
        args.push(stem);
        args
    }

    pub fn preview_command_line(&self) -> String {
        format_argv_preview(&self.to_argv())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ProfCheckArgs {
    pub ti3_path: PathBuf,
    pub icc_path: PathBuf,
}

impl ProfCheckArgs {
    pub fn to_argv(&self) -> Vec<String> {
        vec![
            "profcheck".to_owned(),
            "-v2".to_owned(),
            "-k".to_owned(),
            self.ti3_path.display().to_string(),
            self.icc_path.display().to_string(),
        ]
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct DispWinArgs {
    pub display_index: u8,
    pub install_profile: Option<PathBuf>,
    pub clear_vcgt: bool,
}

impl DispWinArgs {
    pub fn to_argv(&self) -> Vec<String> {
        let mut args = vec!["dispwin".to_owned(), format!("-d{}", self.display_index)];
        if self.clear_vcgt {
            args.push("-c".to_owned());
        } else if let Some(icc) = &self.install_profile {
            args.push("-I".to_owned());
            args.push(icc.display().to_string());
        }
        args
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SpotReadArgs {
    pub ambient: bool,
    pub spectral: bool,
    pub display_mode: Option<char>,
    #[serde(default)]
    pub ccss_path: Option<PathBuf>,
    #[serde(default)]
    pub measure_cri_tlci: bool,
    #[serde(default)]
    pub high_res: bool,
}

impl SpotReadArgs {
    pub fn to_argv(&self) -> Vec<String> {
        let mut args = vec!["spotread".to_owned(), "-v".to_owned()];
        if self.ambient {
            args.push("-a".to_owned());
        } else if let Some(m) = self.display_mode {
            args.push("-e".to_owned());
            args.push(format!("-y{m}"));
        }
        if let Some(ccss) = &self.ccss_path {
            args.push("-X".to_owned());
            args.push(ccss.display().to_string());
        }
        if self.high_res {
            args.push("-H".to_owned());
        }
        if self.spectral {
            args.push("-s".to_owned());
        }
        if self.measure_cri_tlci {
            args.push("-T".to_owned());
        }
        args
    }

    pub fn preview_command_line(&self) -> String {
        format_argv_preview(&self.to_argv())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct CcxxMakeArgs {
    pub display_index: u8,
    pub mode_flag: Option<char>,
    pub description: String,
    pub output_ccmx: PathBuf,
}

impl CcxxMakeArgs {
    pub fn to_argv(&self) -> Vec<String> {
        let mut args = vec![
            "ccxxmake".to_owned(),
            "-v".to_owned(),
            format!("-d{}", self.display_index),
        ];
        if let Some(m) = self.mode_flag {
            args.push(format!("-y{m}"));
        }
        args.push("-D".to_owned());
        args.push(self.description.replace(['\r', '\n'], " "));
        args.push(self.output_ccmx.display().to_string());
        args
    }

    pub fn preview_command_line(&self) -> String {
        format_argv_preview(&self.to_argv())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct OemInstArgs {
    pub source_file: Option<PathBuf>,
}

impl OemInstArgs {
    pub fn to_argv(&self) -> Vec<String> {
        let mut args = vec!["oeminst".to_owned(), "-v".to_owned()];
        if let Some(src) = &self.source_file {
            args.push(src.display().to_string());
        }
        args
    }

    pub fn preview_command_line(&self) -> String {
        format_argv_preview(&self.to_argv())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TargetGenArgs {
    pub color_space_flag: String,
    pub total_patches: u32,
    pub gray_steps: u32,
    pub total_ink_limit: Option<u32>,
    pub output_stem: String,
}

impl TargetGenArgs {
    pub fn to_argv(&self) -> Vec<String> {
        let mut args = vec![
            "targen".to_owned(),
            "-v".to_owned(),
            self.color_space_flag.clone(),
            format!("-f{}", self.total_patches),
            format!("-g{}", self.gray_steps),
        ];
        if let Some(lim) = self.total_ink_limit {
            args.push(format!("-l{}", lim.clamp(150, 400)));
        }
        args.push(sanitize_argyll_stem(&self.output_stem, "target"));
        args
    }

    pub fn preview_command_line(&self) -> String {
        format_argv_preview(&self.to_argv())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PrintTargArgs {
    pub instrument_flag: String,
    pub paper_size: String,
    pub tiff_dpi: u32,
    pub stem: String,
}

impl PrintTargArgs {
    pub fn to_argv(&self) -> Vec<String> {
        let inst = sanitize_flag_token(&self.instrument_flag, "i1");
        let paper = sanitize_flag_token(&self.paper_size, "A4");
        let stem = sanitize_argyll_stem(&self.stem, "printer_chart");
        vec![
            "printtarg".to_owned(),
            "-v".to_owned(),
            format!("-i{inst}"),
            format!("-p{paper}"),
            format!("-T{}", self.tiff_dpi.clamp(72, 1200)),
            stem,
        ]
    }

    pub fn preview_command_line(&self) -> String {
        format_argv_preview(&self.to_argv())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ChartReadArgs {
    pub resume_partial: bool,
    pub patch_mode: bool,
    pub stem: String,
}

impl ChartReadArgs {
    pub fn to_argv(&self) -> Vec<String> {
        let mut args = vec!["chartread".to_owned(), "-v".to_owned()];
        if self.resume_partial {
            args.push("-r".to_owned());
        }
        if self.patch_mode {
            args.push("-p".to_owned());
        }
        args.push(sanitize_argyll_stem(&self.stem, "printer_chart"));
        args
    }

    pub fn preview_command_line(&self) -> String {
        format_argv_preview(&self.to_argv())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ScanInArgs {
    pub tiff_path: PathBuf,
    pub cht_path: PathBuf,
    pub ref_path: PathBuf,
    pub output_ti3: PathBuf,
    pub diagnostic_image: Option<PathBuf>,
}

impl ScanInArgs {
    pub fn to_argv(&self) -> Vec<String> {
        let mut args = vec!["scanin".to_owned(), "-v".to_owned(), "-a".to_owned()];
        if self.diagnostic_image.is_some() {
            args.push("-dipn".to_owned());
        }
        args.push("-O".to_owned());
        args.push(self.output_ti3.display().to_string());
        args.push(self.tiff_path.display().to_string());
        args.push(self.cht_path.display().to_string());
        args.push(self.ref_path.display().to_string());
        if let Some(diag) = &self.diagnostic_image {
            args.push(diag.display().to_string());
        }
        args
    }

    pub fn preview_command_line(&self) -> String {
        format_argv_preview(&self.to_argv())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ColLinkArgs {
    pub src_profile: PathBuf,
    pub dst_profile: PathBuf,
    pub intent_flag: String,
    pub grid_size: u8,
    pub output_cube: PathBuf,
    #[serde(default)]
    pub cal_file: Option<PathBuf>,
}

impl ColLinkArgs {
    pub fn to_argv(&self) -> Vec<String> {
        let mut args = vec![
            "collink".to_owned(),
            "-v".to_owned(),
            "-3".to_owned(),
            "c".to_owned(),
            format!("-r{}", self.grid_size.clamp(17, 65)),
            self.intent_flag.clone(),
        ];
        if let Some(cal) = &self.cal_file {
            args.push("-a".to_owned());
            args.push(cal.display().to_string());
        }
        args.push(self.src_profile.display().to_string());
        args.push(self.dst_profile.display().to_string());
        args.push(self.output_cube.display().to_string());
        args
    }

    pub fn preview_command_line(&self) -> String {
        format_argv_preview(&self.to_argv())
    }
}

pub fn format_argv_preview(argv: &[String]) -> String {
    argv.iter()
        .map(|arg| {
            if arg.contains(char::is_whitespace) {
                format!("\"{}\"", arg.replace('"', "\\\""))
            } else {
                arg.clone()
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uses_argyll_tone_curve_and_measurement_flags() {
        let mut args = DisplayCalArgs {
            tone_curve: ToneCurveTarget::Bt1886,
            ..Default::default()
        };
        assert!(args.preview_command_line().contains("-G2.4 -f0"));
        args.tone_curve = ToneCurveTarget::LStar;
        assert!(args.to_argv().iter().any(|a| a == "-gl"));
        let mut spot = SpotReadArgs {
            ambient: false,
            spectral: true,
            display_mode: Some('l'),
            ccss_path: None,
            measure_cri_tlci: false,
            high_res: false,
        };
        assert_eq!(spot.to_argv(), ["spotread", "-v", "-e", "-yl", "-s"]);
        spot.ambient = true;
        spot.measure_cri_tlci = true;
        assert_eq!(spot.to_argv(), ["spotread", "-v", "-a", "-s", "-T"]);
    }

    #[test]
    fn scanin_separates_ti3_output_from_the_optional_diagnostic_image() {
        let mut args = ScanInArgs {
            tiff_path: "input.tif".into(),
            cht_path: "card.cht".into(),
            ref_path: "colors.cie".into(),
            output_ti3: "session data.ti3".into(),
            diagnostic_image: Some("corners.tif".into()),
        };
        assert_eq!(
            args.to_argv(),
            [
                "scanin",
                "-v",
                "-a",
                "-dipn",
                "-O",
                "session data.ti3",
                "input.tif",
                "card.cht",
                "colors.cie",
                "corners.tif"
            ]
        );
        args.diagnostic_image = None;
        assert_eq!(
            args.to_argv(),
            [
                "scanin",
                "-v",
                "-a",
                "-O",
                "session data.ti3",
                "input.tif",
                "card.cht",
                "colors.cie"
            ]
        );
    }

    #[test]
    fn formats_dispcal_and_printer_commands_cleanly() {
        let args = DisplayCalArgs {
            ccss_path: Some(PathBuf::from("/opt/ccss/WLED PFS.ccss")),
            patch_scale: 0.5,
            ..Default::default()
        };
        let cmd = args.preview_command_line();
        assert!(cmd.contains("dispcal -v -d1 -yl"));
        assert!(cmd.contains("\"/opt/ccss/WLED PFS.ccss\""));
        assert!(cmd.contains("-t6500 -b120.0 -g2.2 -qm -P0.5,0.5,0.50 -F display_d65"));

        let pt = PrintTargArgs {
            instrument_flag: "i1".into(),
            paper_size: "A4".into(),
            tiff_dpi: 300,
            stem: "baryta".into(),
        };
        assert_eq!(
            pt.preview_command_line(),
            "printtarg -v -ii1 -pA4 -T300 baryta"
        );

        let cr = ChartReadArgs {
            resume_partial: true,
            patch_mode: false,
            stem: "baryta".into(),
        };
        assert_eq!(cr.preview_command_line(), "chartread -v -r baryta");
    }
}
