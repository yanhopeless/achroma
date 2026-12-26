//! Portable 2D vector drawing commands decoupled from any specific UI toolkit.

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
    pub const GREEN_CH: Self = Self::new(0x5C, 0xB8, 0x5C, 0xFF);
    pub const BLUE_CH: Self = Self::new(0x4A, 0x90, 0xE2, 0xFF);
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
}
