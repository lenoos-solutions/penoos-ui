//! The manifest, the generated service worker text, and the service worker's behavior in Node.

use std::path::Path;
use std::process::Command;

use penoos_ui_pwa::{Display, Icon, Manifest, Match, ServiceWorker, Strategy};

fn manifest() -> Manifest {
    Manifest::new("Notes", "#0b6e4f", "#ffffff")
        .icon(Icon::png("icons/192.png", 192))
        .icon(Icon::png("icons/512.png", 512).maskable())
}

#[test]
fn a_valid_manifest_becomes_json_with_defaults() {
    let json = manifest().to_json().unwrap();
    for part in [
        "\"name\":\"Notes\"",
        "\"short_name\":\"Notes\"",
        "\"start_url\":\"./\"",
        "\"display\":\"standalone\"",
        "\"theme_color\":\"#0b6e4f\"",
        "\"src\":\"icons/512.png\"",
        "\"purpose\":\"maskable\"",
        "\"type\":\"image/png\"",
    ] {
        assert!(json.contains(part), "missing {part} in {json}");
    }
    let mut full = manifest();
    full.short_name = Some("Notes".into());
    full.description = Some("Take notes \"offline\"".into());
    full.lang = Some("fa".into());
    full.display = Display::Fullscreen;
    let json = full.to_json().unwrap();
    assert!(json.contains("\"display\":\"fullscreen\"") && json.contains("\\\"offline\\\""));
}

#[test]
fn every_manifest_problem_is_listed_at_once() {
    let mut bad = Manifest::new("", "red", "#12");
    bad.start_url = "https://evil.test/".into();
    bad.scope = "../up".into();
    bad.short_name = Some("a very long short name".into());
    bad.icons.push(Icon {
        src: "/abs.png".into(),
        sizes: "big".into(),
        media_type: "text/html".into(),
        purpose: Default::default(),
    });
    let error = bad.to_json().unwrap_err().to_string();
    for needle in [
        "`name` must be 1 to 45",
        "`short_name` must be 1 to 12",
        "`theme_color` must be a hex color",
        "`background_color` must be a hex color",
        "`start_url` must be a relative path",
        "`scope` must be a relative path",
        "icon `/abs.png` must be a relative path",
        "bad size `big`",
        "bad media type `text/html`",
        "needs a 192x192 icon",
        "needs a 512x512 icon",
    ] {
        assert!(error.contains(needle), "missing `{needle}` in {error}");
    }
}

fn worker() -> ServiceWorker {
    ServiceWorker::new("notes")
        .precache("/", "r1")
        .precache("/app.js", "r1")
        .precache("/offline.html", "r1")
        .offline_page("/offline.html")
        .app_shell("/")
        .rule(Match::Prefix, "/static/", Strategy::CacheFirst)
        .rule(Match::Prefix, "/api/", Strategy::NetworkFirst)
        .rule(Match::Suffix, ".woff2", Strategy::StaleWhileRevalidate)
        .rule(Match::Exact, "/live/stream", Strategy::NetworkOnly)
}

#[test]
fn the_worker_text_has_the_configuration_and_no_placeholders() {
    let js = worker().to_js().unwrap();
    assert!(js.contains("const PRECACHE_URLS = [\"/\",\"/app.js\",\"/offline.html\"];"));
    assert!(js.contains("const OFFLINE_URL = \"/offline.html\";"));
    assert!(js.contains("const NEVER_CACHE = [\"/_fn/\"];"));
    assert!(js.contains("\"strategy\":\"stale-while-revalidate\""));
    assert!(!js.contains('%'), "no unreplaced placeholder");
    assert!(
        js.contains("SKIP_WAITING")
            && !js.contains("self.skipWaiting();\n});\n\nself.addEventListener(\"activate\"")
    );
}

#[test]
fn the_cache_version_changes_with_any_file_revision_or_rule() {
    let base = worker().version();
    assert_eq!(base, worker().version(), "stable for the same input");
    assert_ne!(base, worker().precache("/new.js", "r1").version());
    let mut changed = worker();
    changed.precache[0].revision = "r2".into();
    assert_ne!(base, changed.version());
    assert_ne!(
        base,
        worker()
            .rule(Match::Exact, "/x", Strategy::CacheFirst)
            .version()
    );
    assert_ne!(
        base,
        ServiceWorker::new("other").precache("/", "r1").version()
    );
}

#[test]
fn bad_configurations_are_refused_with_every_reason() {
    let mut bad = ServiceWorker::new("not valid!");
    bad.precache.push(penoos_ui_pwa::Precache {
        url: "https://evil.test/x.js".into(),
        revision: String::new(),
    });
    bad.precache.push(penoos_ui_pwa::Precache {
        url: "/a\"b".into(),
        revision: "r".into(),
    });
    bad.precache.push(penoos_ui_pwa::Precache {
        url: "/../secret".into(),
        revision: "r".into(),
    });
    bad.precache.push(penoos_ui_pwa::Precache {
        url: "//other.host/x".into(),
        revision: "r".into(),
    });
    bad.offline_page = Some("/not-cached.html".into());
    bad.app_shell = Some("/also-not.html".into());
    bad.rules.push(penoos_ui_pwa::Rule {
        kind: Match::Prefix,
        value: "no-slash".into(),
        strategy: Strategy::CacheFirst,
    });
    bad.never_cache.push("api".into());
    bad.max_runtime_entries = 0;
    let error = bad.to_js().unwrap_err().to_string();
    for needle in [
        "`name` must be letters",
        "must be an absolute path on this site",
        "needs a revision",
        "`offline_page` `/not-cached.html` must be in the precache list",
        "`app_shell` `/also-not.html` must be in the precache list",
        "rule value `no-slash`",
        "`never_cache` entry `api`",
        "`max_runtime_entries` must be 1 to 1000",
    ] {
        assert!(error.contains(needle), "missing `{needle}` in {error}");
    }
    assert!(
        ServiceWorker::new("x")
            .to_js()
            .unwrap_err()
            .to_string()
            .contains("nothing is precached")
    );
}

#[test]
fn no_value_can_break_out_of_a_string_in_the_generated_file() {
    // A path with quotes or angle brackets is refused outright, and the values that are allowed
    // are JSON-encoded, so a backslash or a unicode line separator stays inside its string.
    let rule = ServiceWorker::new("x")
        .precache("/", "r")
        .rule(Match::Suffix, "\"); alert(1); (\"", Strategy::CacheFirst)
        .to_js()
        .unwrap();
    assert!(
        rule.contains("\\\"); alert(1); (\\\""),
        "the quote is escaped inside the string"
    );
    if node_available() {
        // Run the file: the hostile text must come back as the rule's value, unchanged, which
        // proves it stayed inside its string.
        let path = std::env::temp_dir().join(format!("penoos-sw-inject-{}.js", std::process::id()));
        std::fs::write(&path, &rule).unwrap();
        let script = format!(
            "const vm=require('node:vm');const fs=require('node:fs');\
             const self={{addEventListener(){{}},location:{{origin:'https://a.test'}}}};\
             const v=vm.runInNewContext(fs.readFileSync({:?},'utf8')+';RULES[0].value',{{self}});\
             if(v!=='\"); alert(1); (\"')process.exit(3);",
            path.display().to_string()
        );
        let status = Command::new("node").args(["-e", &script]).status().unwrap();
        let _ = std::fs::remove_file(&path);
        assert!(status.success(), "the value did not survive intact");
    }
}

fn node_available() -> bool {
    Command::new("node")
        .arg("--version")
        .output()
        .is_ok_and(|o| o.status.success())
}

#[test]
fn the_generated_worker_behaves_correctly_in_node() {
    if !node_available() {
        eprintln!("skipped: node is not installed");
        return;
    }
    // The harness config uses a cap of 5 runtime entries.
    let mut config = worker();
    config.max_runtime_entries = 5;
    let path = std::env::temp_dir().join(format!("penoos-sw-node-{}.js", std::process::id()));
    std::fs::write(&path, config.to_js().unwrap()).unwrap();
    let harness = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/sw-harness.mjs");
    let output = Command::new("node")
        .arg(&harness)
        .arg(&path)
        .output()
        .unwrap();
    let _ = std::fs::remove_file(&path);
    assert!(
        output.status.success(),
        "service worker scenarios failed:\n{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    let text = String::from_utf8_lossy(&output.stdout);
    assert!(
        text.contains("12 service worker scenarios passed"),
        "{text}"
    );
}
