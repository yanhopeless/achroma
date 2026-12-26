//! Typed ArgyllCMS command builders with shell-safe live CLI preview formatting.

use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ToneCurveTarget {
    Gamma22,
    Srgb,
    LStar,
    Bt1886,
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
    pub white_level_nits: Option<f32>,
    pub tone_curve: ToneCurveTarget,
    pub quality: CalQuality,
    pub patch_scale: f32,
    pub black_background: bool,
    pub output_stem: String,
}

impl Default for DisplayCalArgs {
    fn default() -> Self {
        Self {
            display_index: 1,
            mode_flag: Some('l'),
            ccss_path: None,
            white_point_kelvin: Some(6500),
            white_level_nits: Some(120.0),
            tone_curve: ToneCurveTarget::Gamma22,
            quality: CalQuality::Medium,
            patch_scale: 1.0,
            black_background: true,
            output_stem: "display_d65".to_owned(),
        }
    }
}

impl DisplayCalArgs {
    pub fn to_argv(&self) -> Vec<String> {
        let mut args = vec![
            "dispcal".to_owned(),
            "-v".to_owned(),
            format!("-d{}", self.display_index),
        ];
        if let Some(m) = self.mode_flag {
            args.push(format!("-y{m}"));
        }
        if let Some(ccss) = &self.ccss_path {
            args.push("-X".to_owned());
            args.push(ccss.display().to_string());
        }
        if let Some(k) = self.white_point_kelvin {
            args.push(format!("-t{k}"));
        }
        if let Some(nits) = self.white_level_nits {
            args.push(format!("-b{nits:.1}"));
        }
        match self.tone_curve {
            ToneCurveTarget::Gamma22 => args.push("-g2.2".to_owned()),
            ToneCurveTarget::Srgb => args.push("-gs".to_owned()),
            ToneCurveTarget::LStar => args.push("-gL".to_owned()),
            ToneCurveTarget::Bt1886 => args.push("-G2.4".to_owned()),
            ToneCurveTarget::Native => {}
        }
        args.push(match self.quality {
            CalQuality::Low => "-ql".to_owned(),
            CalQuality::Medium => "-qm".to_owned(),
            CalQuality::High => "-qh".to_owned(),
        });
        if (self.patch_scale - 1.0).abs() > 0.01 {
            args.push(format!("-P0.5,0.5,{:.2}", self.patch_scale));
        }
        if self.black_background {
            args.push("-B".to_owned());
        }
        args.push(self.output_stem.clone());
        args
    }

    pub fn preview_command_line(&self) -> String {
        format_argv_preview(&self.to_argv())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SpotReadArgs {
    pub ambient: bool,
    pub spectral: bool,
    pub display_mode: Option<char>,
}

impl SpotReadArgs {
    pub fn to_argv(&self) -> Vec<String> {
        let mut args = vec!["spotread".to_owned(), "-v".to_owned()];
        if self.ambient {
            args.push("-a".to_owned());
        } else if let Some(m) = self.display_mode {
            args.push(format!("-y{m}"));
        }
        if self.spectral {
            args.push("-s".to_owned());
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
            self.color_space_flag.to_owned(),
            format!("-f{}", self.total_patches),
            format!("-g{}", self.gray_steps),
        ];
        if let Some(lim) = self.total_ink_limit {
            args.push(format!("-l{lim}"));
        }
        args.push(self.output_stem.clone());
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
    fn formats_dispcal_preview_cleanly() {
        let args = DisplayCalArgs {
            ccss_path: Some(PathBuf::from("/opt/ccss/WLED PFS.ccss")),
            patch_scale: 0.5,
            ..Default::default()
        };
        let cmd = args.preview_command_line();
        assert!(cmd.contains("dispcal -v -d1 -yl"));
        assert!(cmd.contains("\"/opt/ccss/WLED PFS.ccss\""));
        assert!(cmd.contains("-t6500 -b120.0 -g2.2 -qm -P0.5,0.5,0.50 -B display_d65"));
    }
}
