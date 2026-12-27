//! Native GTK4/Cairo vector DrawList renderer (`FillRect`, `FillPolygon`, `StrokePolyline`,
//! `FillCircle`, `DrawText`) and zero-copy `gdk::MemoryTexture` bridge for 16-bit viewports.

use achroma_charts::{DrawList, DrawOp, Rgba8, TextAlign};
use gtk::cairo;
use gtk::gdk;
use gtk::glib;
use gtk::prelude::*;

pub fn draw_list_on_cairo(cr: &cairo::Context, dl: &DrawList) {
    for op in &dl.ops {
        match op {
            DrawOp::FillRect { x, y, w, h, color } => {
                set_color(cr, *color);
                cr.rectangle(f64::from(*x), f64::from(*y), f64::from(*w), f64::from(*h));
                let _ = cr.fill();
            }
            DrawOp::FillPolygon { points, color } => {
                if points.len() < 3 {
                    continue;
                }
                set_color(cr, *color);
                cr.move_to(f64::from(points[0].0), f64::from(points[0].1));
                for &(px, py) in &points[1..] {
                    cr.line_to(f64::from(px), f64::from(py));
                }
                cr.close_path();
                let _ = cr.fill();
            }
            DrawOp::StrokePolyline {
                points,
                closed,
                width,
                color,
            } => {
                if points.len() < 2 {
                    continue;
                }
                set_color(cr, *color);
                cr.set_line_width(f64::from(*width));
                cr.set_line_join(cairo::LineJoin::Round);
                cr.set_line_cap(cairo::LineCap::Round);
                cr.move_to(f64::from(points[0].0), f64::from(points[0].1));
                for &(px, py) in &points[1..] {
                    cr.line_to(f64::from(px), f64::from(py));
                }
                if *closed {
                    cr.close_path();
                }
                let _ = cr.stroke();
            }
            DrawOp::FillCircle {
                cx,
                cy,
                radius,
                color,
            } => {
                set_color(cr, *color);
                cr.arc(
                    f64::from(*cx),
                    f64::from(*cy),
                    f64::from(*radius),
                    0.0,
                    std::f64::consts::TAU,
                );
                let _ = cr.fill();
            }
            DrawOp::DrawText {
                x,
                y,
                text,
                size,
                color,
                align,
            } => {
                set_color(cr, *color);
                cr.select_font_face("Sans", cairo::FontSlant::Normal, cairo::FontWeight::Normal);
                cr.set_font_size(f64::from(*size));
                let mut tx = f64::from(*x);
                if let Ok(ext) = cr.text_extents(text) {
                    match align {
                        TextAlign::Left => {}
                        TextAlign::Center => tx -= ext.width() * 0.5 + ext.x_bearing(),
                        TextAlign::Right => tx -= ext.width() + ext.x_bearing(),
                    }
                }
                cr.move_to(tx, f64::from(*y));
                let _ = cr.show_text(text);
            }
        }
    }
}

fn set_color(cr: &cairo::Context, c: Rgba8) {
    cr.set_source_rgba(
        f64::from(c.r) / 255.0,
        f64::from(c.g) / 255.0,
        f64::from(c.b) / 255.0,
        f64::from(c.a) / 255.0,
    );
}

/// Builds a native GTK4 `DrawingArea` rendering a Rust `DrawList`.
pub fn chart_widget(dl: DrawList, min_w: i32, min_h: i32) -> gtk::DrawingArea {
    let area = gtk::DrawingArea::builder()
        .content_width(min_w)
        .content_height(min_h)
        .hexpand(true)
        .build();
    area.set_draw_func(move |_area, cr, width, height| {
        let sx = f64::from(width) / f64::from(dl.width.max(1.0));
        let sy = f64::from(height) / f64::from(dl.height.max(1.0));
        let _ = cr.save();
        cr.scale(sx, sy);
        draw_list_on_cairo(cr, &dl);
        let _ = cr.restore();
    });
    area
}

/// Converts raw RGBA8 bytes from `AchromaController::render_scanner_*` into a native `gdk::MemoryTexture`.
pub fn rgba_to_texture(rgba: Vec<u8>, width: i32, height: i32) -> gdk::MemoryTexture {
    let stride = (width as usize) * 4;
    let bytes = glib::Bytes::from_owned(rgba);
    gdk::MemoryTexture::new(width, height, gdk::MemoryFormat::R8g8b8a8, &bytes, stride)
}
