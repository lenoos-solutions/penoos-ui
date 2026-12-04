//! The development HTTP server. It serves files from one folder, injects the reload client into
//! HTML pages, and streams reload events to browsers with server-sent events (SSE).
//!
//! The server answers only local requests (the `Host` header must name the loopback address),
//! and it only serves files inside its folder.

use std::fs;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::mpsc::RecvTimeoutError;
use std::thread;
use std::time::Duration;

use crate::hub::Hub;

/// The path of the event stream.
pub const EVENTS_PATH: &str = "/__penoos/events";
/// The path of the reload client script.
pub const CLIENT_PATH: &str = "/__penoos/client.js";
/// Requests larger than this are cut off. The server reads only the request line and headers.
const MAX_REQUEST_BYTES: u64 = 16 * 1024;
/// How often an idle event stream sends a comment, so that dead connections are noticed.
const HEARTBEAT: Duration = Duration::from_secs(15);
const CLIENT_JS: &str = include_str!("client.js");

/// The frame that tells every browser to reload.
pub fn reload_frame() -> String {
    "event: reload\ndata: changed\n\n".to_owned()
}

/// Accepts connections on `listener` and serves `root` until the listener fails. Each connection
/// runs on its own thread.
pub fn serve(listener: TcpListener, root: PathBuf, hub: Hub) {
    for stream in listener.incoming().flatten() {
        let (root, hub) = (root.clone(), hub.clone());
        thread::spawn(move || {
            let _ = handle(stream, &root, &hub);
        });
    }
}

fn handle(stream: TcpStream, root: &Path, hub: &Hub) -> io::Result<()> {
    let mut reader = BufReader::new(stream.try_clone()?.take(MAX_REQUEST_BYTES));
    let mut request_line = String::new();
    if reader.read_line(&mut request_line)? == 0 {
        return Ok(());
    }
    let mut host = None;
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line)? == 0 {
            break;
        }
        let line = line.trim_end();
        if line.is_empty() {
            break;
        }
        if let Some((name, value)) = line.split_once(':')
            && name.eq_ignore_ascii_case("host")
        {
            host = Some(value.trim().to_owned());
        }
    }

    let mut out = stream;
    let mut parts = request_line.split_whitespace();
    let method = parts.next().unwrap_or("");
    let target = parts.next().unwrap_or("/");
    if !host.as_deref().is_some_and(is_local_host) {
        return respond(
            &mut out,
            403,
            "text/plain; charset=utf-8",
            b"local requests only",
        );
    }
    if method != "GET" {
        return respond(&mut out, 405, "text/plain; charset=utf-8", b"GET only");
    }
    let path = target.split('?').next().unwrap_or("/");
    match path {
        EVENTS_PATH => events(out, hub),
        CLIENT_PATH => respond(
            &mut out,
            200,
            "text/javascript; charset=utf-8",
            CLIENT_JS.as_bytes(),
        ),
        _ => serve_file(&mut out, root, path),
    }
}

/// True for `localhost`, `127.0.0.1`, and `[::1]`, with or without a port.
fn is_local_host(host: &str) -> bool {
    let name = match host.strip_prefix('[') {
        Some(rest) => rest
            .split(']')
            .next()
            .map(|v| format!("[{v}]"))
            .unwrap_or_default(),
        None => host.split(':').next().unwrap_or_default().to_owned(),
    };
    matches!(name.as_str(), "127.0.0.1" | "localhost" | "[::1]")
}

fn events(mut out: TcpStream, hub: &Hub) -> io::Result<()> {
    let messages = hub.subscribe();
    out.write_all(
        b"HTTP/1.1 200 OK\r\nContent-Type: text/event-stream\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n: connected\n\n",
    )?;
    loop {
        match messages.recv_timeout(HEARTBEAT) {
            Ok(frame) => out.write_all(frame.as_bytes())?,
            Err(RecvTimeoutError::Timeout) => out.write_all(b": ping\n\n")?,
            Err(RecvTimeoutError::Disconnected) => return Ok(()),
        }
    }
}

fn serve_file(out: &mut TcpStream, root: &Path, path: &str) -> io::Result<()> {
    let relative = if path == "/" {
        "index.html"
    } else {
        path.trim_start_matches('/')
    };
    let Some(file) = resolve(root, relative) else {
        return respond(out, 404, "text/plain; charset=utf-8", b"not found");
    };
    let body = match fs::read(&file) {
        Ok(body) => body,
        Err(_) => return respond(out, 404, "text/plain; charset=utf-8", b"not found"),
    };
    let mime = content_type(&file);
    if mime.starts_with("text/html") {
        let html = inject_client(&String::from_utf8_lossy(&body));
        respond(out, 200, mime, html.as_bytes())
    } else {
        respond(out, 200, mime, &body)
    }
}

/// Maps a request path to a file inside `root`. Returns `None` for `..`, for backslashes, for
/// folders without an `index.html`, and for anything that resolves outside `root`.
fn resolve(root: &Path, relative: &str) -> Option<PathBuf> {
    if relative.contains(['\\', '\0']) {
        return None;
    }
    let mut path = root.to_path_buf();
    for part in relative.split('/') {
        match part {
            "" | "." => {}
            ".." => return None,
            name => path.push(name),
        }
    }
    if path.is_dir() {
        path.push("index.html");
    }
    let file = path.canonicalize().ok()?;
    let base = root.canonicalize().ok()?;
    (file.starts_with(&base) && file.is_file()).then_some(file)
}

/// Adds the reload client before `</body>`, or at the end when the page has no body end tag.
fn inject_client(html: &str) -> String {
    let tag = format!("<script src=\"{CLIENT_PATH}\"></script>");
    match html.rfind("</body>") {
        Some(at) => format!("{}{tag}{}", &html[..at], &html[at..]),
        None => format!("{html}{tag}"),
    }
}

fn content_type(file: &Path) -> &'static str {
    let ext = file
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    match ext.as_str() {
        "html" | "htm" => "text/html; charset=utf-8",
        "js" | "mjs" => "text/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "wasm" => "application/wasm",
        "json" | "map" => "application/json",
        "webmanifest" => "application/manifest+json",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "ico" => "image/x-icon",
        "txt" => "text/plain; charset=utf-8",
        _ => "application/octet-stream",
    }
}

fn respond(out: &mut impl Write, status: u16, content_type: &str, body: &[u8]) -> io::Result<()> {
    let reason = match status {
        200 => "OK",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        _ => "Error",
    };
    write!(
        out,
        "HTTP/1.1 {status} {reason}\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\nCache-Control: no-store\r\nConnection: close\r\n\r\n",
        body.len()
    )?;
    out.write_all(body)
}
