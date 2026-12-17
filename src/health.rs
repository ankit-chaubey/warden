// Copyright (c) 2026 Ankit Chaubey
// SPDX-License-Identifier: MIT OR Apache-2.0

use std::sync::Arc;
use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::sync::Semaphore;

const OK: &str = "HTTP/1.1 200 OK\r\nContent-Type: text/plain\r\nContent-Length: 15\r\nConnection: close\r\n\r\nwarden running\n";
const MISSING: &str = "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";

pub fn reply(request_line: &str) -> &'static str {
    let mut p = request_line.split_whitespace();
    match (p.next(), p.next()) {
        (Some("GET" | "HEAD"), Some("/" | "/health")) => OK,
        _ => MISSING,
    }
}

pub async fn serve(port: u16) {
    let listener = match TcpListener::bind(("0.0.0.0", port)).await {
        Ok(l) => l,
        Err(e) => {
            tracing::warn!("health server failed to bind {port}: {e}");
            return;
        }
    };
    tracing::info!("health endpoint on port {port}");
    let gate = Arc::new(Semaphore::new(64));
    loop {
        let Ok((mut sock, _)) = listener.accept().await else { continue };
        let Ok(permit) = gate.clone().try_acquire_owned() else { continue };
        tokio::spawn(async move {
            let work = async {
                let mut buf = [0u8; 1024];
                let n = sock.read(&mut buf).await.unwrap_or(0);
                let head = String::from_utf8_lossy(&buf[..n]);
                let out = reply(head.lines().next().unwrap_or(""));
                sock.write_all(out.as_bytes()).await.ok();
                sock.shutdown().await.ok();
            };
            tokio::time::timeout(Duration::from_secs(5), work).await.ok();
            drop(permit);
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn health_paths() {
        assert!(reply("GET /health HTTP/1.1").starts_with("HTTP/1.1 200"));
        assert!(reply("GET / HTTP/1.1").starts_with("HTTP/1.1 200"));
        assert!(reply("HEAD /health HTTP/1.1").starts_with("HTTP/1.1 200"));
    }

    #[test]
    fn everything_else_is_404() {
        assert!(reply("GET /admin HTTP/1.1").starts_with("HTTP/1.1 404"));
        assert!(reply("POST /health HTTP/1.1").starts_with("HTTP/1.1 404"));
        assert!(reply("").starts_with("HTTP/1.1 404"));
    }

    #[test]
    fn content_length_matches_body() {
        let body = OK.split("\r\n\r\n").nth(1).unwrap();
        assert_eq!(body.len(), 15);
    }

    #[tokio::test]
    async fn serves_over_tcp() {
        use tokio::net::TcpStream;
        tokio::spawn(serve(18765));
        tokio::time::sleep(Duration::from_millis(200)).await;
        let mut s = TcpStream::connect("127.0.0.1:18765").await.unwrap();
        s.write_all(b"GET /health HTTP/1.1\r\nHost: x\r\n\r\n").await.unwrap();
        let mut out = String::new();
        s.read_to_string(&mut out).await.unwrap();
        assert!(out.starts_with("HTTP/1.1 200 OK") && out.ends_with("warden running\n"));
    }
}
