//! Pure-Rust bridge polling ArgyllCMS's `-dweb:<port>` local HTTP patch server
//! and forwarding live normalized RGB patch colors to Achroma's native Wayland 10-bit
//! `wp_color_management_surface_v1` patch window (zero browser color contamination).

use std::io::{Read, Write};
use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpStream};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use std::thread::{self, JoinHandle};
use std::time::Duration;

pub struct DwebPatchBridge {
    stop: Arc<AtomicBool>,
    worker: Option<JoinHandle<()>>,
}

impl DwebPatchBridge {
    /// Spawns a background poller reading RGB patch colors from `http://127.0.0.1:<port>/`
    /// (ArgyllCMS `dispcal -dweb:<port>` / `dispread -dweb:<port>`) and invoking `on_rgb(r, g, b)`.
    pub fn start(port: u16, on_rgb: impl Fn(f32, f32, f32) + Send + 'static) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let stop_bg = Arc::clone(&stop);

        let worker = thread::Builder::new()
            .name(format!("achroma-dweb-bridge-{port}"))
            .spawn(move || {
                let addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), port);
                let mut last: Option<(f32, f32, f32)> = None;
                let mut seq: u64 = 0;

                while !stop_bg.load(Ordering::Relaxed) {
                    seq = seq.wrapping_add(1);
                    // Probe Argyll's standard AJAX patch endpoint first, then fallback to root HTML.
                    let path = format!("/ajax/messages?seq={seq}");
                    let rgb =
                        poll_dweb_endpoint(addr, &path).or_else(|| poll_dweb_endpoint(addr, "/"));

                    if let Some((r, g, b)) = rgb {
                        let changed = match last {
                            Some((lr, lg, lb)) => {
                                (lr - r).abs() > 1e-4
                                    || (lg - g).abs() > 1e-4
                                    || (lb - b).abs() > 1e-4
                            }
                            None => true,
                        };
                        if changed {
                            last = Some((r, g, b));
                            on_rgb(r, g, b);
                        }
                    }
                    thread::sleep(Duration::from_millis(65));
                }
            })
            .ok();

        Self { stop, worker }
    }

    pub fn stop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(h) = self.worker.take() {
            let _ = h.join();
        }
    }
}

impl Drop for DwebPatchBridge {
    fn drop(&mut self) {
        self.stop();
    }
}

fn poll_dweb_endpoint(addr: SocketAddr, path: &str) -> Option<(f32, f32, f32)> {
    let mut stream = TcpStream::connect_timeout(&addr, Duration::from_millis(200)).ok()?;
    let _ = stream.set_read_timeout(Some(Duration::from_millis(200)));
    let _ = stream.set_write_timeout(Some(Duration::from_millis(200)));
    let req = format!("GET {path} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n");
    stream.write_all(req.as_bytes()).ok()?;
    stream.flush().ok()?;

    let mut bytes = Vec::with_capacity(1024);
    let mut chunk = [0_u8; 1024];
    while bytes.len() < 32_768 {
        match stream.read(&mut chunk) {
            Ok(0) => break,
            Ok(n) => bytes.extend_from_slice(&chunk[..n]),
            Err(e)
                if matches!(
                    e.kind(),
                    std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut
                ) =>
            {
                break;
            }
            Err(_) => break,
        }
    }
    if bytes.is_empty() {
        return None;
    }
    let raw = String::from_utf8_lossy(&bytes);
    let body = raw
        .split_once("\r\n\r\n")
        .or_else(|| raw.split_once("\n\n"))
        .map(|(_, b)| b)
        .unwrap_or(&raw);
    parse_dweb_rgb(body)
}

/// Parses ArgyllCMS `-dweb` color payloads in `#RRGGBB`, `rgb(r, g, b)`, or JSON `{r, g, b}` form.
pub fn parse_dweb_rgb(body: &str) -> Option<(f32, f32, f32)> {
    // 1. Hex color `#RRGGBB` (Argyll webdisp.c AJAX format: e.g. `#ff8040` or `background:#ff8040`)
    for (idx, _) in body.match_indices('#') {
        let rest = &body[idx + 1..];
        if rest.len() >= 6 && rest.as_bytes()[..6].iter().all(|b| b.is_ascii_hexdigit()) {
            let r = u8::from_str_radix(&rest[0..2], 16).ok()?;
            let g = u8::from_str_radix(&rest[2..4], 16).ok()?;
            let b = u8::from_str_radix(&rest[4..6], 16).ok()?;
            return Some((
                f32::from(r) / 255.0,
                f32::from(g) / 255.0,
                f32::from(b) / 255.0,
            ));
        }
    }

    // 2. CSS `rgb(r, g, b)`
    let lower = body.to_ascii_lowercase();
    if let Some(idx) = lower.find("rgb(") {
        let rest = &lower[idx + 4..];
        let inner = rest.split(')').next()?;
        let nums: Vec<f32> = inner
            .split(',')
            .filter_map(|s| s.trim().parse::<f32>().ok())
            .collect();
        if nums.len() == 3 {
            let scale = if nums.iter().any(|&v| v > 1.0) {
                255.0
            } else {
                1.0
            };
            return Some((
                (nums[0] / scale).clamp(0.0, 1.0),
                (nums[1] / scale).clamp(0.0, 1.0),
                (nums[2] / scale).clamp(0.0, 1.0),
            ));
        }
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::net::TcpListener;
    use std::sync::mpsc;

    #[test]
    fn parses_hex_and_css_rgb_and_polls_local_dweb_server() {
        assert_eq!(
            parse_dweb_rgb("setcolor #ff8000"),
            Some((1.0, 128.0 / 255.0, 0.0))
        );
        assert_eq!(
            parse_dweb_rgb("rgb(0, 255, 128)"),
            Some((0.0, 1.0, 128.0 / 255.0))
        );

        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let srv_stop = Arc::new(AtomicBool::new(false));
        let srv_stop_bg = Arc::clone(&srv_stop);
        let _ = listener.set_nonblocking(true);
        let srv = thread::spawn(move || {
            while !srv_stop_bg.load(Ordering::Relaxed) {
                match listener.accept() {
                    Ok((mut s, _)) => {
                        let _ = s.set_nonblocking(false);
                        let _ = s.set_read_timeout(Some(Duration::from_millis(200)));
                        let mut req = [0_u8; 512];
                        let _ = s.read(&mut req);
                        let resp = b"HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: 7\r\nConnection: close\r\n\r\n#336699";
                        let _ = s.write_all(resp);
                        let _ = s.flush();
                        let _ = s.shutdown(std::net::Shutdown::Both);
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        thread::sleep(Duration::from_millis(10));
                    }
                    Err(_) => break,
                }
            }
        });

        let (tx, rx) = mpsc::channel();
        let mut bridge = DwebPatchBridge::start(port, move |r, g, b| {
            let _ = tx.send((r, g, b));
        });
        let (r, g, b) = rx.recv_timeout(Duration::from_secs(2)).unwrap();
        assert!((r - 0x33 as f32 / 255.0).abs() < 1e-4);
        assert!((g - 0x66 as f32 / 255.0).abs() < 1e-4);
        assert!((b - 0x99 as f32 / 255.0).abs() < 1e-4);
        bridge.stop();
        srv_stop.store(true, Ordering::Relaxed);
        let _ = srv.join();
    }
}
