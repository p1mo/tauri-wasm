//! Local HTTP and WebSocket peer for the http, upload, websocket, and updater calls.
//!
//! One thread, port 17321. Each connection is one request. A WebSocket upgrade stays open
//! until the peer closes it so `connect` can finish the handshake.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::thread;

use base64::Engine;
use sha1::{Digest, Sha1};

pub const PORT: u16 = 17321;

pub fn spawn() {
    thread::spawn(|| {
        let listener = TcpListener::bind(("127.0.0.1", PORT)).expect("e2e port 17321");
        for stream in listener.incoming().flatten() {
            thread::spawn(|| {
                let _ = handle(stream);
            });
        }
    });
}

fn handle(mut stream: TcpStream) {
    let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(5)));
    let mut buf = Vec::new();
    let mut tmp = [0_u8; 2048];
    let header_end = loop {
        let n = stream.read(&mut tmp).unwrap_or(0);
        if n == 0 {
            return;
        }
        buf.extend_from_slice(&tmp[..n]);
        if let Some(pos) = find_header_end(&buf) {
            break pos;
        }
        if buf.len() > 64 * 1024 {
            return;
        }
    };
    let head = String::from_utf8_lossy(&buf[..header_end]).to_string();
    let rest = buf[header_end..].to_vec();
    if head.to_ascii_lowercase().contains("upgrade: websocket") {
        let _ = accept_websocket(&mut stream, &head);
        return;
    }
    let length = content_length(&head);
    let mut body = rest;
    while body.len() < length {
        let n = stream.read(&mut tmp).unwrap_or(0);
        if n == 0 {
            break;
        }
        body.extend_from_slice(&tmp[..n]);
    }
    let path = head.split_whitespace().nth(1).unwrap_or("/");
    let payload: &[u8] = if path.starts_with("/update.json") {
        br#"{"version":"0.0.0","notes":"e2e","url":"http://127.0.0.1:17321/e2e.bin","signature":"e2e"}"#
    } else if path.starts_with("/upload") {
        b"uploaded"
    } else {
        b"ok"
    };
    let response = format!(
        "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
        payload.len()
    );
    let _ = stream.write_all(response.as_bytes());
    let _ = stream.write_all(payload);
}

fn accept_websocket(stream: &mut TcpStream, head: &str) -> std::io::Result<()> {
    let key = head
        .lines()
        .find_map(|line| {
            let (name, value) = line.split_once(':')?;
            if name.eq_ignore_ascii_case("sec-websocket-key") {
                Some(value.trim().to_string())
            } else {
                None
            }
        })
        .unwrap_or_default();
    let mut hasher = Sha1::new();
    hasher.update(key.as_bytes());
    hasher.update(b"258EAFA5-E914-47DA-95CA-C5AB0DC85B11");
    let accept = base64::engine::general_purpose::STANDARD.encode(hasher.finalize());
    let response = format!(
        "HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: {accept}\r\n\r\n"
    );
    stream.write_all(response.as_bytes())?;
    let _ = stream.set_read_timeout(Some(std::time::Duration::from_secs(30)));
    let mut sink = [0_u8; 256];
    while stream.read(&mut sink).unwrap_or(0) > 0 {}
    Ok(())
}

fn find_header_end(buf: &[u8]) -> Option<usize> {
    buf.windows(4)
        .position(|window| window == b"\r\n\r\n")
        .map(|pos| pos + 4)
}

fn content_length(head: &str) -> usize {
    head.lines()
        .find_map(|line| {
            let (name, value) = line.split_once(':')?;
            if name.eq_ignore_ascii_case("content-length") {
                value.trim().parse().ok()
            } else {
                None
            }
        })
        .unwrap_or(0)
}
