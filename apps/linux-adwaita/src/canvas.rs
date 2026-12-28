//! Native GTK4/Cairo vector DrawList renderer (`FillRect`, `FillPolygon`, `StrokePolyline`,
//! `FillCircle`, `DrawText`) with 1:1 live pixel rendering (zero aspect-ratio distortion)
//! and zero-copy `gdk::MemoryTexture` bridge for 16-bit viewports.

use achroma_charts::{DrawList, DrawOp, Rgba8, TextAlign};
use achroma_ffi::{AchromaController, ChartKind};
use gtk::cairo;
use gtk::gdk;
use gtk::glib;
use gtk::prelude::*;
use std::cell::RefCell;
use std::rc::Rc;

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

/// Builds a native GTK4 `DrawingArea` that rebuilds the Rust `DrawList` at the EXACT live
/// allocated `(width, height)` in pixels, guaranteeing 1:1 aspect ratio and razor-sharp text.
pub fn live_chart_widget(
    ctrl: &Rc<RefCell<AchromaController>>,
    kind: ChartKind,
    min_w: i32,
    min_h: i32,
) -> gtk::DrawingArea {
    let area = gtk::DrawingArea::builder()
        .content_width(min_w)
        .content_height(min_h)
        .hexpand(true)
        .build();
    area.add_css_class("achroma-chart");
    let c = Rc::clone(ctrl);
    area.set_draw_func(move |_area, cr, width, height| {
        let dl = c
            .borrow()
            .build_chart(kind, width.max(16) as f32, height.max(16) as f32);
        draw_list_on_cairo(cr, &dl);
    });
    area
}

/// Converts raw RGBA8 bytes from `AchromaController::render_scanner_*` into a native `gdk::MemoryTexture`.
pub fn rgba_to_texture(rgba: Vec<u8>, width: i32, height: i32) -> gdk::MemoryTexture {
    let stride = (width as usize) * 4;
    let bytes = glib::Bytes::from_owned(rgba);
    gdk::MemoryTexture::new(width, height, gdk::MemoryFormat::R8g8b8a8, &bytes, stride)
}
