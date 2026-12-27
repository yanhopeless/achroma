//! Bridges framework-independent `achroma-charts::DrawList` onto `nsh_core::Painter`
//! and embeds pure-Rust QR SVGs.

use achroma_charts::{DrawList, DrawOp, Rgba8, render_qr_svg};
use nsh_core::element::ImageSrc;
use nsh_core::prelude::*;

fn to_nsh_rgba(c: Rgba8) -> Rgba {
    let packed =
        (u32::from(c.r) << 24) | (u32::from(c.g) << 16) | (u32::from(c.b) << 8) | u32::from(c.a);
    rgba(packed)
}

/// Converts a pure-Rust `DrawList` into an NSH `Painter` using Canvas 2D path primitives.
pub fn draw_list_to_painter(list: &DrawList) -> Painter {
    let mut p = Painter::new();
    for op in &list.ops {
        match op {
            DrawOp::FillRect { x, y, w, h, color } => {
                p = p.fill_color(to_nsh_rgba(*color)).fill_rect(*x, *y, *w, *h);
            }
            DrawOp::StrokePolyline {
                points,
                closed,
                width,
                color,
            } => {
                if let Some(&(x0, y0)) = points.first() {
                    p = p
                        .begin_path()
                        .stroke_color(to_nsh_rgba(*color))
                        .line_width(*width)
                        .move_to(x0, y0);
                    for &(x, y) in &points[1..] {
                        p = p.line_to(x, y);
                    }
                    if *closed {
                        p = p.close_path();
                    }
                    p = p.stroke();
                }
            }
            DrawOp::FillCircle {
                cx,
                cy,
                radius,
                color,
            } => {
                p = p
                    .begin_path()
                    .fill_color(to_nsh_rgba(*color))
                    .arc(*cx, *cy, *radius, 0.0_f32, std::f32::consts::TAU)
                    .fill();
            }
        }
    }
    p
}

/// Renders a `DrawList` inside a fixed-size NSH `CanvasView`.
pub fn chart_canvas(list: DrawList) -> CanvasView {
    let w = list.width;
    let h = list.height;
    let painter = draw_list_to_painter(&list);
    canvas(painter)
        .w(px(w))
        .h(px(h))
        .rounded(px(6.0))
        .overflow_hidden()
}

/// Renders an inline pure-Rust QR code SVG suitable for scanning from phone/TV browsers.
pub fn qr_code_view(url: &str, size_px: u32) -> impl IntoElement {
    let markup = render_qr_svg(url, size_px, "#111111", "#FFFFFF");
    svg(ImageSrc::svg_markup(&markup))
        .w(px(size_px as f32))
        .h(px(size_px as f32))
        .rounded(px(6.0))
}
