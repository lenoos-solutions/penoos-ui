//! The generated app: files, manifest, worker, and the static server.

use std::path::Path;

use penoos_ui_pwa_offline::{build, files, serve};
use penoos_ui_server_fn::Request;

fn text(label: &str, path: &str) -> String {
    let file = files(label)
        .into_iter()
        .find(|f| f.path == path)
        .unwrap_or_else(|| panic!("{path} missing"));
    String::from_utf8(file.bytes).unwrap()
}

#[test]
fn every_page_links_the_manifest_and_registers_the_worker() {
    for path in ["index.html", "notes/index.html", "offline.html"] {
        let html = text("v1", path);
        assert!(
            html.contains("<link rel=\"manifest\" href=\"/manifest.webmanifest\">"),
            "{path}"
        );
        assert!(html.contains("<script src=\"/register.js\"></script>"));
        assert!(html.contains("lang=\"en\"") && html.contains("name=\"viewport\""));
    }
}

#[test]
fn the_worker_precaches_what_the_pages_need_and_changes_with_the_release() {
    let v1 = text("v1", "sw.js");
    for url in [
        "\"/\"",
        "\"/notes\"",
        "\"/offline.html\"",
        "\"/register.js\"",
        ".css\"",
    ] {
        assert!(v1.contains(url), "{url} is not precached");
    }
    assert!(v1.contains("const OFFLINE_URL = \"/offline.html\";"));
    let v2 = text("v2", "sw.js");
    assert_ne!(
        v1, v2,
        "a new release is a new worker, so browsers notice the update"
    );
    assert_eq!(text("v1", "sw.js"), v1, "builds are reproducible");
}

#[test]
fn the_manifest_is_installable() {
    let manifest = text("v1", "manifest.webmanifest");
    assert!(manifest.contains("192x192") && manifest.contains("512x512"));
    assert!(manifest.contains("\"display\":\"standalone\""));
}

#[test]
fn the_server_serves_pages_with_the_right_types_and_a_no_cache_worker() {
    let root = std::env::temp_dir().join(format!("penoos-pwa-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    assert_eq!(build(&root, "v1").unwrap(), 9);

    let get = |path: &str| serve(&root, &Request::new("GET", path));
    assert_eq!(
        get("/").get("content-type"),
        Some("text/html; charset=utf-8")
    );
    assert_eq!(get("/notes").status, 200);
    assert_eq!(
        get("/manifest.webmanifest").get("content-type"),
        Some("application/manifest+json")
    );
    assert_eq!(
        get("/sw.js").get("cache-control"),
        Some("no-cache"),
        "the worker is always revalidated"
    );
    assert_eq!(get("/icons/192.png").get("content-type"), Some("image/png"));

    for bad in [
        "/../Cargo.toml",
        "/.git/config",
        "/%2e%2e/x",
        "/nope",
        "/sw.js/..",
        "/a\\b",
    ] {
        assert_eq!(get(bad).status, 404, "{bad}");
    }
    assert_eq!(
        serve(Path::new(&root), &Request::new("POST", "/")).status,
        405
    );
    std::fs::remove_dir_all(&root).unwrap();
}
