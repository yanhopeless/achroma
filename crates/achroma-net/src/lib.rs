//! Pure-Rust LAN wireless patch generator protocol (std::net TCP/HTTP JSON)
//! enabling desktop ArgyllCMS to drive Android phones/tablets or external TVs/browsers
//! as calibrated full-screen test pattern displays (including OLED patch sizing),
//! plus a pure-Rust HTTP patch receiver client for Android fullscreen patch mode.

use serde::{Deserialize, Serialize};
use std::io::{Read, Write};
use std::net::{IpAddr, Ipv4Addr, SocketAddr, TcpListener, TcpStream, ToSocketAddrs, UdpSocket};
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicBool, AtomicUsize, Ordering},
};
use std::thread::{self, JoinHandle};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const MAX_HTTP_REQUEST_BYTES: u64 = 8192;
const MAX_CONCURRENT_CLIENTS: usize = 16;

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
    token: String,
    current: Arc<Mutex<PatchPayload>>,
    stop: Arc<AtomicBool>,
    worker: Option<JoinHandle<()>>,
}

fn generate_pairing_token(port: u16) -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos() as u64)
        .unwrap_or(0xA5A5_5A5A);
    let pid = u64::from(std::process::id());
    let mut x = nanos ^ (pid << 17) ^ (u64::from(port) << 41) ^ 0x9E37_79B9_7F4A_7C15;
    x ^= x >> 30;
    x = x.wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x ^= x >> 27;
    x = x.wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^= x >> 31;
    format!("{:08x}", (x & 0xFFFF_FFFF) as u32)
}

impl WirelessPatchServer {
    /// Binds a hardened HTTP/JSON patch endpoint on `bind_addr` (e.g. `127.0.0.1:0` or `0.0.0.0:0`).
    /// Non-loopback LAN clients must present the random pairing `?token=` embedded in `lan_url()`.
    pub fn start(bind_addr: &str) -> std::io::Result<Self> {
        let listener = TcpListener::bind(bind_addr)?;
        let addr = listener.local_addr()?;
        listener.set_nonblocking(true)?;

        let token = generate_pairing_token(addr.port());
        let current = Arc::new(Mutex::new(PatchPayload::default()));
        let stop = Arc::new(AtomicBool::new(false));
        let active_clients = Arc::new(AtomicUsize::new(0));

        let c_ref = Arc::clone(&current);
        let s_ref = Arc::clone(&stop);
        let tok_ref = token.clone();
        let clients_ref = Arc::clone(&active_clients);

        let worker = thread::spawn(move || {
            while !s_ref.load(Ordering::Relaxed) {
                match listener.accept() {
                    Ok((stream, peer)) => {
                        if clients_ref.load(Ordering::Relaxed) >= MAX_CONCURRENT_CLIENTS {
                            drop(stream);
                            continue;
                        }
                        clients_ref.fetch_add(1, Ordering::Relaxed);
                        let c = Arc::clone(&c_ref);
                        let t = tok_ref.clone();
                        let active = Arc::clone(&clients_ref);
                        let _ = thread::Builder::new()
                            .name("achroma-net-client".into())
                            .spawn(move || {
                                let _ = handle_client(stream, peer, &c, &t);
                                active.fetch_sub(1, Ordering::Relaxed);
                            });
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
            token,
            current,
            stop,
            worker: Some(worker),
        })
    }

    pub fn local_addr(&self) -> SocketAddr {
        self.addr
    }

    pub fn pairing_token(&self) -> &str {
        &self.token
    }

    /// Best-effort LAN URL with pairing token suitable for phone/TV QR scanning.
    pub fn lan_url(&self) -> String {
        let ip = if self.addr.ip().is_unspecified() {
            detect_lan_ipv4().unwrap_or(IpAddr::V4(Ipv4Addr::LOCALHOST))
        } else {
            self.addr.ip()
        };
        format!("http://{ip}:{}/?token={}", self.addr.port(), self.token)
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
        let wake_addr = SocketAddr::new(IpAddr::V4(Ipv4Addr::LOCALHOST), self.addr.port());
        let _ = TcpStream::connect_timeout(&wake_addr, Duration::from_millis(80));
        if let Some(h) = self.worker.take() {
            let _ = h.join();
        }
    }
}

/// Probes the host's primary non-loopback IPv4 address using unconnected UDP route lookups
/// across RFC 1918 private LAN subnets first (so air-gapped studio networks work without Internet).
pub fn detect_lan_ipv4() -> Option<IpAddr> {
    for probe in [
        "192.168.0.1:80",
        "10.255.255.1:80",
        "172.16.0.1:80",
        "8.8.8.8:80",
    ] {
        if let Ok(sock) = UdpSocket::bind("0.0.0.0:0")
            && sock.connect(probe).is_ok()
            && let Ok(local) = sock.local_addr()
        {
            let ip = local.ip();
            if !ip.is_loopback() && !ip.is_unspecified() {
                return Some(ip);
            }
        }
    }
    None
}

/// Pure-Rust HTTP client polling `GET /patch` from a desktop Achroma `WirelessPatchServer`
/// (preserving any `?token=` pairing query string and explicitly rejecting `https://`).
pub fn fetch_remote_patch(base_url: &str) -> Result<PatchPayload, String> {
    let trimmed = base_url.trim();
    if trimmed.to_ascii_lowercase().starts_with("https://") {
        return Err(
            "HTTPS is not supported for local LAN wireless patch server; use http://".into(),
        );
    }
    let stripped = trimmed.strip_prefix("http://").unwrap_or(trimmed);
    let (host_port, rest) = match stripped.find(['/', '?']) {
        Some(idx) => (&stripped[..idx], &stripped[idx..]),
        None => (stripped, ""),
    };
    let host_port = host_port.trim();
    if host_port.is_empty() {
        return Err("Empty wireless host URL".to_owned());
    }
    let query = rest
        .split_once('?')
        .map(|(_, q)| format!("?{q}"))
        .unwrap_or_default();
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
        "GET /patch{query} HTTP/1.1\r\nHost: {host_port}\r\nConnection: close\r\n\r\n"
    )
    .map_err(|e| format!("Write failed: {e}"))?;
    stream.flush().map_err(|e| format!("Flush failed: {e}"))?;
    let mut raw = String::new();
    stream
        .take(32_768)
        .read_to_string(&mut raw)
        .map_err(|e| format!("Read failed: {e}"))?;
    let (head, body) = raw
        .split_once("\r\n\r\n")
        .or_else(|| raw.split_once("\n\n"))
        .unwrap_or(("", ""));
    let status_line = head.lines().next().unwrap_or("");
    if !status_line.contains(" 200") {
        return Err(format!("Server returned {status_line}"));
    }
    serde_json::from_str::<PatchPayload>(body.trim())
        .map_err(|e| format!("Invalid patch JSON: {e}"))
}

fn extract_query_param<'a>(target: &'a str, key: &str) -> Option<&'a str> {
    let query = target.split_once('?')?.1;
    for pair in query.split('&') {
        if let Some((k, v)) = pair.split_once('=')
            && k == key
        {
            return Some(v);
        }
    }
    None
}

fn handle_client(
    mut stream: TcpStream,
    peer: SocketAddr,
    state: &Arc<Mutex<PatchPayload>>,
    expected_token: &str,
) -> std::io::Result<()> {
    let _ = stream.set_nonblocking(false);
    let _ = stream.set_read_timeout(Some(Duration::from_millis(1200)));
    let _ = stream.set_write_timeout(Some(Duration::from_millis(1200)));

    // Strictly cap total incoming request bytes to prevent unbounded-line OOM / Slowloris DoS.
    let mut buf = Vec::with_capacity(512);
    let mut tmp = [0_u8; 512];
    while (buf.len() as u64) < MAX_HTTP_REQUEST_BYTES {
        match stream.read(&mut tmp) {
            Ok(0) => break,
            Ok(n) => {
                buf.extend_from_slice(&tmp[..n]);
                if buf.windows(4).any(|w| w == b"\r\n\r\n") || buf.windows(2).any(|w| w == b"\n\n")
                {
                    break;
                }
            }
            Err(_) => break,
        }
    }
    let req_text = String::from_utf8_lossy(&buf);
    let req_line = req_text.lines().next().unwrap_or("");
    let target = req_line.split_whitespace().nth(1).unwrap_or("/");
    let path_only = target.split('?').next().unwrap_or("/");
    let supplied_token = extract_query_param(target, "token").unwrap_or("");

    // Require pairing token for all non-loopback LAN clients.
    if !peer.ip().is_loopback() && supplied_token != expected_token {
        let body = "Forbidden: scan the Achroma QR code with its pairing token.";
        write!(
            stream,
            "HTTP/1.1 403 Forbidden\r\nContent-Type: text/plain; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
            body.len(),
            body
        )?;
        return stream.flush();
    }

    let patch = state.lock().map(|g| *g).unwrap_or_default();
    if path_only == "/patch" {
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
        let tok_q = if supplied_token.is_empty() {
            String::new()
        } else {
            format!("?token={expected_token}")
        };
        let html = format!(
            "<!doctype html><html><head><meta charset=\"utf-8\"/><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"/>\
             <title>Achroma Patch Receiver</title></head>\
             <body style=\"margin:0;height:100vh;display:flex;align-items:center;justify-content:center;background:rgb({bg8},{bg8},{bg8});overflow:hidden\">\
             <div id=\"p\" style=\"width:{pct}vw;height:{pct}vh;background:rgb({r8},{g8},{b8})\"></div>\
             <button id=\"fs\" onclick=\"document.documentElement.requestFullscreen?.();this.style.display='none'\" \
             style=\"position:fixed;bottom:14px;right:14px;opacity:0.45;background:#222;color:#ddd;border:1px solid #555;border-radius:6px;padding:6px 10px;font:12px sans-serif\">Fullscreen</button>\
             <script>\
             if(navigator.wakeLock){{navigator.wakeLock.request('screen').catch(()=>{{}});}}\
             let busy=false,lastSeq=-1;\
             async function tick(){{if(busy)return;busy=true;try{{\
             const r=await fetch('/patch{tok_q}',{{cache:'no-store'}});if(!r.ok)return;\
             const d=await r.json();if(d.sequence<lastSeq)return;lastSeq=d.sequence;\
             const el=document.getElementById('p');\
             const bg=Math.round(Math.max(0,Math.min(1,d.bg_gray))*255);\
             document.body.style.background=`rgb(${{bg}},${{bg}},${{bg}})`;\
             el.style.width=(d.window_scale*100)+'vw';el.style.height=(d.window_scale*100)+'vh';\
             el.style.background=`rgb(${{Math.round(d.r*255)}},${{Math.round(d.g*255)}},${{Math.round(d.b*255)}})`;\
             }}catch(_e){{}}finally{{busy=false;}}}}\
             setInterval(tick,120);\
             </script></body></html>"
        );
        write!(
            stream,
            "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nCache-Control: no-store\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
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

        // Verify token-bearing LAN URL works and https:// is rejected explicitly
        let lan = server.lan_url();
        assert!(lan.contains("?token="));
        assert!(fetch_remote_patch(&lan).is_ok());
        assert!(fetch_remote_patch("https://127.0.0.1:8080/").is_err());
    }
}
