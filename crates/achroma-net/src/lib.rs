//! Pure-Rust LAN wireless patch generator protocol (std::net TCP/HTTP JSON)
//! enabling desktop ArgyllCMS to drive Android phones/tablets or external TVs/browsers
//! as calibrated full-screen test pattern displays (including OLED patch sizing),
//! plus a pure-Rust HTTP patch receiver client for Android fullscreen patch mode.

use serde::{Deserialize, Serialize};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpListener, TcpStream, ToSocketAddrs, UdpSocket};
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, Ordering},
};
use std::thread::{self, JoinHandle};
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PatchPayload {
    /// Normalized 0.0..=1.0 RGB patch value (10-bit/16-bit precision preserved as f32).
    pub r: f32,
    pub g: f32,
    pub b: f32,
    /// Relative window size ratio (`0.10..=1.00`, default 0.10 for OLED ABL protection).
    pub window_scale: f32,
    /// Background neutral gray luminance (`0.0` pure black for OLED).
    pub bg_gray: f32,
    pub sequence: u64,
}

impl Default for PatchPayload {
    fn default() -> Self {
        Self {
            r: 0.5,
            g: 0.5,
            b: 0.5,
            window_scale: 0.25,
            bg_gray: 0.0,
            sequence: 0,
        }
    }
}

pub struct WirelessPatchServer {
    addr: SocketAddr,
    current: Arc<Mutex<PatchPayload>>,
    stop: Arc<AtomicBool>,
    worker: Option<JoinHandle<()>>,
}

impl WirelessPatchServer {
    /// Binds an HTTP/JSON patch endpoint on `bind_addr` (pass `127.0.0.1:0` or `0.0.0.0:8080`).
    pub fn start(bind_addr: &str) -> std::io::Result<Self> {
        let listener = TcpListener::bind(bind_addr)?;
        let addr = listener.local_addr()?;
        listener.set_nonblocking(true)?;

        let current = Arc::new(Mutex::new(PatchPayload::default()));
        let stop = Arc::new(AtomicBool::new(false));

        let c_ref = Arc::clone(&current);
        let s_ref = Arc::clone(&stop);

        let worker = thread::spawn(move || {
            while !s_ref.load(Ordering::Relaxed) {
                match listener.accept() {
                    Ok((stream, _)) => {
                        let _ = handle_client(stream, &c_ref);
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                        thread::sleep(Duration::from_millis(12));
                    }
                    Err(_) => break,
                }
            }
        });

        Ok(Self {
            addr,
            current,
            stop,
            worker: Some(worker),
        })
    }

    pub fn local_addr(&self) -> SocketAddr {
        self.addr
    }

    /// Best-effort LAN URL suitable for phone/TV QR scanning.
    pub fn lan_url(&self) -> String {
        let ip = if self.addr.ip().is_unspecified() {
            detect_lan_ipv4().unwrap_or(IpAddr::V4(Ipv4Addr::LOCALHOST))
        } else {
            self.addr.ip()
        };
        format!("http://{ip}:{}/", self.addr.port())
    }

    pub fn set_patch(&self, mut patch: PatchPayload) {
        if let Ok(mut guard) = self.current.lock() {
            patch.sequence = guard.sequence.saturating_add(1);
            *guard = patch;
        }
    }

    pub fn current_patch(&self) -> PatchPayload {
        self.current.lock().map(|g| *g).unwrap_or_default()
    }
}

impl Drop for WirelessPatchServer {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        // Connect via loopback on the bound port (never 0.0.0.0, which fails with WSAEADDRNOTAVAIL on Windows).
        let wake_addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), self.addr.port());
        let _ = TcpStream::connect_timeout(&wake_addr, Duration::from_millis(80));
        if let Some(h) = self.worker.take() {
            let _ = h.join();
        }
    }
}

/// Probes the host's primary non-loopback IPv4 address using an unconnected UDP route lookup.
pub fn detect_lan_ipv4() -> Option<IpAddr> {
    let sock = UdpSocket::bind("0.0.0.0:0").ok()?;
    sock.connect("8.8.8.8:80").ok()?;
    let ip = sock.local_addr().ok()?.ip();
    if ip.is_loopback() { None } else { Some(ip) }
}

/// Pure-Rust HTTP client polling `GET /patch` from a desktop Achroma `WirelessPatchServer`
/// (used by Android fullscreen wireless patch receiver mode).
pub fn fetch_remote_patch(base_url: &str) -> Result<PatchPayload, String> {
    let stripped = base_url
        .trim()
        .strip_prefix("http://")
        .or_else(|| base_url.trim().strip_prefix("https://"))
        .unwrap_or(base_url.trim());
    let host_port = stripped.split('/').next().unwrap_or("").trim();
    if host_port.is_empty() {
        return Err("Empty wireless host URL".to_owned());
    }
    let addr = host_port
        .to_socket_addrs()
        .map_err(|e| format!("Invalid host {host_port}: {e}"))?
        .next()
        .ok_or_else(|| format!("Cannot resolve {host_port}"))?;
    let mut stream = TcpStream::connect_timeout(&addr, Duration::from_millis(800))
        .map_err(|e| format!("Connect failed: {e}"))?;
    let _ = stream.set_read_timeout(Some(Duration::from_millis(800)));
    let _ = stream.set_write_timeout(Some(Duration::from_millis(800)));
    write!(
        stream,
        "GET /patch HTTP/1.1\r\nHost: {host_port}\r\nConnection: close\r\n\r\n"
    )
    .map_err(|e| format!("Write failed: {e}"))?;
    stream.flush().map_err(|e| format!("Flush failed: {e}"))?;
    let mut raw = String::new();
    stream
        .take(32_768)
        .read_to_string(&mut raw)
        .map_err(|e| format!("Read failed: {e}"))?;
    let body = raw
        .split_once("\r\n\r\n")
        .or_else(|| raw.split_once("\n\n"))
        .map(|(_, b)| b)
        .unwrap_or("");
    serde_json::from_str::<PatchPayload>(body.trim())
        .map_err(|e| format!("Invalid patch JSON: {e}"))
}

fn handle_client(mut stream: TcpStream, state: &Arc<Mutex<PatchPayload>>) -> std::io::Result<()> {
    // Explicitly switch accepted socket to blocking mode (macOS/BSD inherit non-blocking from listener!)
    // and enforce strict 1.5s read/write timeouts to prevent Slowloris stalls.
    let _ = stream.set_nonblocking(false);
    let _ = stream.set_read_timeout(Some(Duration::from_millis(1500)));
    let _ = stream.set_write_timeout(Some(Duration::from_millis(1500)));

    let mut reader = BufReader::new(stream.try_clone()?);
    let mut req_line = String::new();
    reader.read_line(&mut req_line)?;

    // Drain headers (capped to avoid unbounded reads)
    let mut header = String::new();
    for _ in 0..64 {
        header.clear();
        if reader.read_line(&mut header)? == 0 || header == "\r\n" || header == "\n" {
            break;
        }
    }

    let patch = state.lock().map(|g| *g).unwrap_or_default();
    if req_line.starts_with("GET /patch") {
        let body = serde_json::to_string(&patch).unwrap_or_else(|_| "{}".to_owned());
        write!(
            stream,
            "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nCache-Control: no-store\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            body.len(),
            body
        )?;
    } else {
        let r8 = (patch.r.clamp(0.0, 1.0) * 255.0).round() as u8;
        let g8 = (patch.g.clamp(0.0, 1.0) * 255.0).round() as u8;
        let b8 = (patch.b.clamp(0.0, 1.0) * 255.0).round() as u8;
        let bg8 = (patch.bg_gray.clamp(0.0, 1.0) * 255.0).round() as u8;
        let pct = (patch.window_scale.clamp(0.05, 1.0) * 100.0).round() as u8;
        let html = format!(
            "<!doctype html><html><body style=\"margin:0;height:100vh;display:flex;align-items:center;justify-content:center;background:rgb({bg8},{bg8},{bg8})\">\
             <div id=\"p\" style=\"width:{pct}vw;height:{pct}vh;background:rgb({r8},{g8},{b8})\"></div>\
             <script>setInterval(async()=>{{const r=await fetch('/patch');const d=await r.json();const el=document.getElementById('p');el.style.width=(d.window_scale*100)+'vw';el.style.height=(d.window_scale*100)+'vh';el.style.background=`rgb(${{Math.round(d.r*255)}},${{Math.round(d.g*255)}},${{Math.round(d.b*255)}})`;}},120);</script>\
             </body></html>"
        );
        write!(
            stream,
            "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            html.len(),
            html
        )?;
    }
    stream.flush()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn serves_and_fetches_updated_patch_over_local_http() {
        let server = WirelessPatchServer::start("127.0.0.1:0").unwrap();
        server.set_patch(PatchPayload {
            r: 1.0,
            g: 0.5,
            b: 0.25,
            window_scale: 0.1,
            bg_gray: 0.0,
            sequence: 0,
        });

        let url = format!("http://{}/", server.local_addr());
        let fetched = fetch_remote_patch(&url).unwrap();
        assert!((fetched.r - 1.0).abs() < 1e-5);
        assert!((fetched.window_scale - 0.1).abs() < 1e-5);
        assert_eq!(fetched.sequence, 1);
    }
}
