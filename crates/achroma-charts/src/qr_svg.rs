//! Pure-Rust QR code SVG generator for pairing phones/TVs to the LAN wireless patch server.

use qrcode::{Color, QrCode};

/// Encodes `payload` into a clean inline SVG QR code with quiet-zone padding.
pub fn render_qr_svg(payload: &str, size_px: u32, fg_hex: &str, bg_hex: &str) -> String {
    let Ok(code) = QrCode::new(payload.as_bytes()) else {
        return format!(
            "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 10 10\" width=\"{size_px}\" height=\"{size_px}\"><rect width=\"10\" height=\"10\" fill=\"{bg_hex}\"/></svg>"
        );
    };
    let width = code.width();
    let quiet = 2_usize;
    let total = width + quiet * 2;
    let mut path_data = String::with_capacity(width * width * 6);
    for y in 0..width {
        for x in 0..width {
            if code[(x, y)] == Color::Dark {
                let gx = x + quiet;
                let gy = y + quiet;
                path_data.push_str(&format!("M{gx} {gy}h1v1h-1z"));
            }
        }
    }
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {total} {total}\" width=\"{size_px}\" height=\"{size_px}\" shape-rendering=\"crispEdges\">\
         <rect width=\"{total}\" height=\"{total}\" fill=\"{bg_hex}\"/>\
         <path d=\"{path_data}\" fill=\"{fg_hex}\"/>\
         </svg>"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_url_into_valid_svg_qr() {
        let svg = render_qr_svg("http://192.0.2.10:8080/", 144, "#111111", "#FFFFFF");
        assert!(svg.starts_with("<svg "));
        assert!(svg.contains("<path d=\"M"));
    }
}
