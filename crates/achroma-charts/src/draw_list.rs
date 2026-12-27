//! Portable 2D vector drawing commands decoupled from any specific UI toolkit,
//! with Light/Dark adaptive scientific chart palettes, polygon fills, and crisp axis/legend text.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rgba8 {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Rgba8 {
    pub const fn new(r: u8, g: u8, b: u8, a: u8) -> Self {
        Self { r, g, b, a }
    }

    pub const NEUTRAL_BG: Self = Self::new(0x1C, 0x1C, 0x1C, 0xFF);
    pub const NEUTRAL_GRID: Self = Self::new(0x3A, 0x3A, 0x3A, 0xFF);
    pub const NEUTRAL_AXIS: Self = Self::new(0x6E, 0x6E, 0x6E, 0xFF);
    pub const NEUTRAL_TEXT: Self = Self::new(0xDC, 0xDC, 0xDC, 0xFF);
    pub const RED_CH: Self = Self::new(0xD9, 0x53, 0x4F, 0xFF);
    pub const GREEN_CH: Self = Self::new(0x4C, 0xAF, 0x68, 0xFF);
    pub const BLUE_CH: Self = Self::new(0x3E, 0x88, 0xDE, 0xFF);
    pub const AMBER: Self = Self::new(0xD9, 0x9B, 0x38, 0xFF);
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChartTheme {
    Light,
    Dark,
}

#[derive(Debug, Clone, Copy)]
pub struct ChartPalette {
    pub bg: Rgba8,
    pub panel_border: Rgba8,
    pub grid: Rgba8,
    pub axis: Rgba8,
    pub text: Rgba8,
    pub text_muted: Rgba8,
    pub locus_fill: Rgba8,
    pub primary_stroke: Rgba8,
    pub srgb_stroke: Rgba8,
    pub p3_stroke: Rgba8,
    pub compare_stroke: Rgba8,
    pub cell_pending: Rgba8,
    pub cell_active: Rgba8,
}

impl ChartTheme {
    pub fn palette(self) -> ChartPalette {
        match self {
            Self::Light => ChartPalette {
                bg: Rgba8::new(0xF5, 0xF5, 0xF7, 0xFF),
                panel_border: Rgba8::new(0xDC, 0xDC, 0xE0, 0xFF),
                grid: Rgba8::new(0xE2, 0xE2, 0xE7, 0xFF),
                axis: Rgba8::new(0x8A, 0x8A, 0x94, 0xFF),
                text: Rgba8::new(0x22, 0x22, 0x26, 0xFF),
                text_muted: Rgba8::new(0x62, 0x62, 0x6C, 0xFF),
                locus_fill: Rgba8::new(0x88, 0x98, 0xB8, 0x24),
                primary_stroke: Rgba8::new(0x18, 0x18, 0x1C, 0xFF),
                srgb_stroke: Rgba8::new(0x78, 0x78, 0x82, 0xFF),
                p3_stroke: Rgba8::new(0x2B, 0x72, 0xB8, 0xEE),
                compare_stroke: Rgba8::new(0xC8, 0x7A, 0x1A, 0xF0),
                cell_pending: Rgba8::new(0xE6, 0xE6, 0xEA, 0xFF),
                cell_active: Rgba8::new(0xC8, 0xD8, 0xEB, 0xFF),
            },
            Self::Dark => ChartPalette {
                bg: Rgba8::new(0x1A, 0x1A, 0x1C, 0xFF),
                panel_border: Rgba8::new(0x32, 0x32, 0x36, 0xFF),
                grid: Rgba8::new(0x2E, 0x2E, 0x33, 0xFF),
                axis: Rgba8::new(0x6A, 0x6A, 0x72, 0xFF),
                text: Rgba8::new(0xE4, 0xE4, 0xE8, 0xFF),
                text_muted: Rgba8::new(0x98, 0x98, 0xA2, 0xFF),
                locus_fill: Rgba8::new(0x70, 0x8A, 0xB0, 0x26),
                primary_stroke: Rgba8::new(0xEC, 0xEC, 0xF0, 0xFF),
                srgb_stroke: Rgba8::new(0x8A, 0x8A, 0x92, 0xFF),
                p3_stroke: Rgba8::new(0x5A, 0xA2, 0xE0, 0xDD),
                compare_stroke: Rgba8::new(0xE8, 0xA8, 0x4C, 0xF0),
                cell_pending: Rgba8::new(0x2A, 0x2A, 0x2E, 0xFF),
                cell_active: Rgba8::new(0x46, 0x52, 0x64, 0xFF),
            },
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TextAlign {
    Left,
    Center,
    Right,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum DrawOp {
    FillRect {
        x: f32,
        y: f32,
        w: f32,
        h: f32,
        color: Rgba8,
    },
    FillPolygon {
        points: Vec<(f32, f32)>,
        color: Rgba8,
    },
    StrokePolyline {
        points: Vec<(f32, f32)>,
        closed: bool,
        width: f32,
        color: Rgba8,
    },
    FillCircle {
        cx: f32,
        cy: f32,
        radius: f32,
        color: Rgba8,
    },
    DrawText {
        x: f32,
        y: f32,
        text: String,
        size: f32,
        color: Rgba8,
        align: TextAlign,
    },
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct DrawList {
    pub width: f32,
    pub height: f32,
    pub ops: Vec<DrawOp>,
}

impl DrawList {
    pub fn new(width: f32, height: f32) -> Self {
        Self {
            width,
            height,
            ops: Vec::new(),
        }
    }

    pub fn push(&mut self, op: DrawOp) {
        self.ops.push(op);
    }

    pub fn fill_background(&mut self, pal: ChartPalette) {
        self.push(DrawOp::FillRect {
            x: 0.0,
            y: 0.0,
            w: self.width,
            h: self.height,
            color: pal.bg,
        });
        self.push(DrawOp::StrokePolyline {
            points: vec![
                (0.5, 0.5),
                (self.width - 0.5, 0.5),
                (self.width - 0.5, self.height - 0.5),
                (0.5, self.height - 0.5),
            ],
            closed: true,
            width: 1.0,
            color: pal.panel_border,
        });
    }
}
