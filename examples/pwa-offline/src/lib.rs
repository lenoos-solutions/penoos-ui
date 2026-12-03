//! An installable, offline-first app: the files, the manifest, the service worker, and a tiny
//! static server for trying it.
//!
//! The app is a notes page. `build` writes `dist/` for a given release label, so the end-to-end
//! test can build "v1", load it, build "v2", and watch the update flow.

use std::path::{Path, PathBuf};

use penoos_ui_pwa::{Icon, Manifest, Match, ServiceWorker, Strategy, register_js};
use penoos_ui_server_fn::{Request, Response};
use penoos_ui_ssg::hashed_name;

/// One 1x1 transparent PNG, used as a placeholder for both icon sizes.
const PNG: [u8; 67] = [
    0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44, 0x52,
    0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x06, 0x00, 0x00, 0x00, 0x1f, 0x15, 0xc4,
    0x89, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x44, 0x41, 0x54, 0x78, 0x9c, 0x63, 0x00, 0x01, 0x00, 0x00,
    0x05, 0x00, 0x01, 0x0d, 0x0a, 0x2d, 0xb4, 0x00, 0x00, 0x00, 0x00, 0x49, 0x45, 0x4e, 0x44, 0xae,
    0x42, 0x60, 0x82,
];

/// One file to write.
pub struct File {
    /// The path relative to `dist/`.
    pub path: String,
    /// The bytes.
    pub bytes: Vec<u8>,
}

fn page(title: &str, label: &str, body: &str) -> String {
    format!(
        "<!DOCTYPE html><html lang=\"en\"><head><meta charset=\"utf-8\">\
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\
         <title>{title}</title><link rel=\"manifest\" href=\"/manifest.webmanifest\">\
         <meta name=\"theme-color\" content=\"#0b6e4f\"><link rel=\"stylesheet\" href=\"{css}\">\
         </head><body><main><h1 id=\"release\">{label}</h1>{body}</main>\
         <button id=\"update\" hidden>Update available</button>\
         <script src=\"/register.js\"></script>\
         <script>\
         new MutationObserver(function(){{var b=document.getElementById('update');\
         b.hidden=document.body.dataset.update!=='ready';}}).observe(document.body,{{attributes:true}});\
         document.getElementById('update').addEventListener('click',function(){{window.penoosApplyUpdate();}});\
         </script></body></html>",
        css = css_name(label)
    )
}

fn css_name(label: &str) -> String {
    format!(
        "/{}",
        hashed_name(
            "app.css",
            format!("body{{font-family:sans-serif}}/*{label}*/").as_bytes()
        )
    )
}

/// The files of the app for release `label`.
///
/// # Panics
///
/// Panics if the built-in configuration is invalid, which a test would catch.
pub fn files(label: &str) -> Vec<File> {
    let css = format!("body{{font-family:sans-serif}}/*{label}*/");
    let css_path = css_name(label);
    let home = page(
        "Notes",
        label,
        "<p id=\"where\">home</p><a href=\"/notes\">Notes</a>",
    );
    let notes = page(
        "Notes list",
        label,
        "<p id=\"where\">notes</p><a href=\"/\">Home</a>",
    );
    let offline = page(
        "Offline",
        label,
        "<p id=\"where\">You are offline, and this page is saved.</p>",
    );
    let register = register_js("/sw.js");
    let manifest = Manifest::new("Offline notes", "#0b6e4f", "#ffffff")
        .icon(Icon::png("icons/192.png", 192))
        .icon(Icon::png("icons/512.png", 512).maskable())
        .to_json()
        .expect("the built-in manifest is valid");

    let revision = |text: &str| hashed_name("x", text.as_bytes());
    let worker = ServiceWorker::new("notes")
        .precache("/", &revision(&home))
        .precache("/notes", &revision(&notes))
        .precache("/offline.html", &revision(&offline))
        .precache(&css_path, &revision(&css))
        .precache("/register.js", &revision(&register))
        .offline_page("/offline.html")
        .rule(Match::Prefix, "/icons/", Strategy::CacheFirst)
        .to_js()
        .expect("the built-in worker is valid");

    let text = |path: &str, content: String| File {
        path: path.to_owned(),
        bytes: content.into_bytes(),
    };
    vec![
        text("index.html", home),
        text("notes/index.html", notes),
        text("offline.html", offline),
        text(css_path.trim_start_matches('/'), css),
        text("register.js", register),
        text("manifest.webmanifest", manifest),
        text("sw.js", worker),
        File {
            path: "icons/192.png".into(),
            bytes: PNG.to_vec(),
        },
        File {
            path: "icons/512.png".into(),
            bytes: PNG.to_vec(),
        },
    ]
}

/// Writes the app for release `label` into `root`, replacing what is there.
///
/// # Errors
///
/// Returns the I/O error when a file cannot be written.
pub fn build(root: &Path, label: &str) -> std::io::Result<usize> {
    let all = files(label);
    for file in &all {
        let target = root.join(&file.path);
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(target, &file.bytes)?;
    }
    Ok(all.len())
}

/// The URL path of a page file: `/`, `/notes`, or the file itself.
fn file_for(path: &str) -> Option<PathBuf> {
    let relative = path.strip_prefix('/')?;
    let ordinary = relative
        .split('/')
        .all(|part| !part.starts_with('.') && !part.contains(['\\', '\0', '%', ':']));
    if !ordinary {
        return None;
    }
    Some(match relative.trim_end_matches('/') {
        "" => PathBuf::from("index.html"),
        "notes" => PathBuf::from("notes/index.html"),
        other => PathBuf::from(other),
    })
}

fn content_type(path: &Path) -> &'static str {
    match path.extension().and_then(|e| e.to_str()) {
        Some("html") => "text/html; charset=utf-8",
        Some("js") => "text/javascript; charset=utf-8",
        Some("css") => "text/css; charset=utf-8",
        Some("png") => "image/png",
        Some("webmanifest") => "application/manifest+json",
        _ => "application/octet-stream",
    }
}

/// Serves the files under `root`. The service worker is never cached by the browser, so an
/// update is noticed on the next visit.
pub fn serve(root: &Path, request: &Request) -> Response {
    if request.method != "GET" {
        return Response::text(405, "method not allowed").with_header("allow", "GET");
    }
    let Some(relative) = file_for(&request.path) else {
        return Response::text(404, "not found");
    };
    let full = root.join(&relative);
    let inside = full
        .canonicalize()
        .ok()
        .zip(root.canonicalize().ok())
        .is_some_and(|(f, r)| f.starts_with(r) && f.is_file());
    if !inside {
        return Response::text(404, "not found");
    }
    match std::fs::read(&full) {
        Ok(bytes) => {
            let response = Response::new(200, content_type(&full), bytes);
            if relative.as_os_str() == "sw.js" {
                response.with_header("cache-control", "no-cache")
            } else {
                response
            }
        }
        Err(_) => Response::text(404, "not found"),
    }
}
