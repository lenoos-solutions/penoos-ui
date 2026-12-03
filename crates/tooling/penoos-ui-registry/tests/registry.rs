//! The registry: checksums, manifests, resolution, drift, and the committed index.

use std::path::{Path, PathBuf};

use penoos_ui_registry::{DriftKind, Index, RegistryError, build_index, sha256_hex};

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .unwrap()
}

/// A scratch repository with one source file and the given manifests.
struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str, manifests: &[(&str, &str)]) -> Self {
        let root =
            std::env::temp_dir().join(format!("penoos-registry-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("src")).unwrap();
        std::fs::write(root.join("src/a.rs"), "fn a() {}\n").unwrap();
        std::fs::write(root.join("src/b.rs"), "fn b() {}\n").unwrap();
        for (folder, text) in manifests {
            let dir = root.join("registry/components").join(folder);
            std::fs::create_dir_all(&dir).unwrap();
            std::fs::write(dir.join("component.toml"), text).unwrap();
        }
        Self(root)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn manifest(name: &str, deps: &str, files: &str) -> String {
    format!(
        "[component]\nname = \"{name}\"\nversion = \"1.2.3\"\ndescription = \"A {name}.\"\n\
         deps = [{deps}]\ntokens = [\"color.accent\"]\nfiles = [{files}]\na11y = \"Accessible.\"\n"
    )
}

// ---- SHA-256 ----

#[test]
fn sha256_matches_the_published_vectors() {
    assert_eq!(
        sha256_hex(b""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        sha256_hex(b"abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_eq!(
        sha256_hex(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq"),
        "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
    );
    // Lengths around the padding boundaries (55, 56, 63, 64, 65 bytes) all work.
    let digests: Vec<_> = [55, 56, 63, 64, 65, 119, 120, 128]
        .iter()
        .map(|n| sha256_hex(&vec![b'a'; *n]))
        .collect();
    let mut unique = digests.clone();
    unique.sort();
    unique.dedup();
    assert_eq!(unique.len(), digests.len());
    assert_eq!(
        sha256_hex(&vec![b'a'; 1_000_000]),
        "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0"
    );
}

// ---- Manifests ----

#[test]
fn a_valid_registry_builds_an_index_with_checksums() {
    let s = Scratch::new(
        "valid",
        &[
            ("base", &manifest("base", "", "\"src/a.rs\"")),
            (
                "button",
                &manifest("button", "\"base\"", "\"src/b.rs\", \"src/a.rs\""),
            ),
        ],
    );
    let index = build_index(&s.0).unwrap();
    assert_eq!(index.components.len(), 2);
    let button = index.get("button").unwrap();
    assert_eq!(button.files[0].sha256, sha256_hex(b"fn b() {}\n"));
    assert_eq!(button.deps, ["base"]);
}

#[test]
fn bad_manifests_are_refused_with_the_component_and_the_reason() {
    let cases: Vec<(&str, String, &str)> = vec![
        (
            "x",
            manifest("y", "", "\"src/a.rs\""),
            "must match its folder",
        ),
        ("Bad", manifest("Bad", "", "\"src/a.rs\""), "kebab-case"),
        (
            "x",
            manifest("x", "", "\"src/a.rs\"").replace("1.2.3", "1.2"),
            "major.minor.patch",
        ),
        (
            "x",
            manifest("x", "", "\"src/a.rs\"").replace("color.accent", "color.accnt"),
            "unknown token",
        ),
        ("x", manifest("x", "", ""), "at least one file"),
        (
            "x",
            manifest("x", "", "\"../outside.rs\""),
            "safe relative path",
        ),
        (
            "x",
            manifest("x", "", "\"/etc/passwd\""),
            "safe relative path",
        ),
        (
            "x",
            manifest("x", "", "\"src\\\\a.rs\""),
            "safe relative path",
        ),
        (
            "x",
            manifest("x", "", "\"src/a.rs\", \"src/a.rs\""),
            "listed twice",
        ),
        (
            "x",
            manifest("x", "", "\"src/a.rs\"").replace("a11y = \"Accessible.\"\n", ""),
            "`a11y` is missing",
        ),
        (
            "x",
            manifest("x", "", "\"src/a.rs\"") + "extra = 1\n",
            "unknown key",
        ),
        (
            "x",
            manifest("x", "", "\"src/a.rs\"").replace("deps = []", "deps = 3"),
            "list of strings",
        ),
        ("x", "[component\n".to_owned(), "line 1"),
    ];
    for (folder, text, needle) in cases {
        let s = Scratch::new("bad", &[(folder, &text)]);
        let error = build_index(&s.0).unwrap_err();
        let shown = error.to_string();
        assert!(
            shown.contains(needle),
            "expected `{needle}`, got `{shown}` for\n{text}"
        );
    }
}

#[test]
fn a_file_that_does_not_exist_is_an_io_error() {
    let s = Scratch::new("missing", &[("x", &manifest("x", "", "\"src/none.rs\""))]);
    assert!(matches!(
        build_index(&s.0).unwrap_err(),
        RegistryError::Io { .. }
    ));
}

// ---- Dependencies ----

#[test]
fn dependencies_resolve_first_and_once() {
    let s = Scratch::new(
        "deps",
        &[
            ("a", &manifest("a", "\"b\", \"c\"", "\"src/a.rs\"")),
            ("b", &manifest("b", "\"d\"", "\"src/a.rs\"")),
            ("c", &manifest("c", "\"d\"", "\"src/a.rs\"")),
            ("d", &manifest("d", "", "\"src/a.rs\"")),
        ],
    );
    let index = build_index(&s.0).unwrap();
    let names = |plan: Vec<&penoos_ui_registry::Component>| {
        plan.iter().map(|c| c.name.clone()).collect::<Vec<_>>()
    };
    assert_eq!(names(index.resolve(&["a"]).unwrap()), ["d", "b", "c", "a"]);
    assert_eq!(
        names(index.resolve(&["c", "a"]).unwrap()),
        ["d", "c", "b", "a"]
    );
    assert_eq!(
        index.resolve(&["nope"]).unwrap_err(),
        RegistryError::UnknownComponent("nope".into())
    );
}

#[test]
fn unknown_dependencies_and_cycles_are_refused_when_the_index_is_built() {
    let s = Scratch::new(
        "unknown",
        &[("a", &manifest("a", "\"ghost\"", "\"src/a.rs\""))],
    );
    assert_eq!(
        build_index(&s.0).unwrap_err(),
        RegistryError::UnknownDependency {
            component: "a".into(),
            dependency: "ghost".into()
        }
    );
    let s = Scratch::new(
        "cycle",
        &[
            ("a", &manifest("a", "\"b\"", "\"src/a.rs\"")),
            ("b", &manifest("b", "\"a\"", "\"src/a.rs\"")),
        ],
    );
    let RegistryError::Cycle(path) = build_index(&s.0).unwrap_err() else {
        panic!("expected a cycle");
    };
    assert_eq!(path.first(), path.last());
    assert!(path.len() >= 3);
}

#[test]
fn tokens_for_a_plan_are_unique_and_sorted() {
    let s = Scratch::new(
        "tokens",
        &[
            ("a", &manifest("a", "", "\"src/a.rs\"")),
            (
                "b",
                &manifest("b", "\"a\"", "\"src/a.rs\"")
                    .replace("[\"color.accent\"]", "[\"color.accent\", \"space.2\"]"),
            ),
        ],
    );
    let index = build_index(&s.0).unwrap();
    let plan = index.resolve(&["b"]).unwrap();
    assert_eq!(Index::tokens_for(&plan), ["color.accent", "space.2"]);
}

// ---- Drift and JSON ----

#[test]
fn verify_finds_modified_and_missing_files() {
    let s = Scratch::new(
        "drift",
        &[("a", &manifest("a", "", "\"src/a.rs\", \"src/b.rs\""))],
    );
    let index = build_index(&s.0).unwrap();
    assert!(index.verify(&s.0).is_empty());

    std::fs::write(s.0.join("src/a.rs"), "fn a() { changed }\n").unwrap();
    std::fs::remove_file(s.0.join("src/b.rs")).unwrap();
    let drift = index.verify(&s.0);
    assert_eq!(drift.len(), 2);
    assert!(
        drift
            .iter()
            .any(|d| d.path == "src/a.rs" && d.kind == DriftKind::Modified)
    );
    assert!(
        drift
            .iter()
            .any(|d| d.path == "src/b.rs" && d.kind == DriftKind::Missing)
    );
}

#[test]
fn the_index_survives_a_json_round_trip_and_rejects_tampering() {
    let s = Scratch::new(
        "json",
        &[
            ("a", &manifest("a", "", "\"src/a.rs\"")),
            ("b", &manifest("b", "\"a\"", "\"src/b.rs\"")),
        ],
    );
    let index = build_index(&s.0).unwrap();
    let json = index.to_json();
    assert_eq!(Index::from_json(&json).unwrap(), index);
    assert!(json.ends_with("}\n") && json.lines().count() > 4);

    for (from, to) in [
        ("\"version\": 1", "\"version\": 2"),
        ("src/a.rs", "../a.rs"),
        ("\"deps\":[\"a\"]", "\"deps\":[\"ghost\"]"),
    ] {
        assert!(
            Index::from_json(&json.replacen(from, to, 1)).is_err(),
            "{from} -> {to}"
        );
    }
    assert!(Index::from_json("not json").is_err());
    let short_sum = json.replacen(&index.components[0].files[0].sha256, "abcd", 1);
    assert!(Index::from_json(&short_sum).is_err());
}

// ---- The real registry ----

#[test]
fn the_committed_index_matches_the_sources() {
    let root = repo_root();
    let built = build_index(&root).expect("the registry manifests are valid");
    let committed = std::fs::read_to_string(root.join("registry/index.json"))
        .expect("registry/index.json exists");
    assert_eq!(
        committed,
        built.to_json(),
        "registry/index.json is stale: run `cargo run -p penoos-ui-registry -- index`"
    );
    assert!(built.verify(&root).is_empty());
}

#[test]
fn every_real_component_is_installable_and_names_what_it_uses() {
    let index = build_index(&repo_root()).unwrap();
    for name in [
        "base",
        "button",
        "text-field",
        "checkbox",
        "switch",
        "card",
        "badge",
        "alert",
        "separator",
        "spinner",
        "progress",
        "skeleton",
        "textarea",
        "radio",
        "select",
        "avatar",
        "dialog",
        "sheet",
        "tabs",
        "tooltip",
        "popover",
        "toast",
        "table",
        "textarea",
        "radio",
        "select",
        "avatar",
        "dialog",
        "sheet",
        "tabs",
        "tooltip",
        "popover",
        "toast",
        "table",
    ] {
        let component = index
            .get(name)
            .unwrap_or_else(|| panic!("`{name}` is missing"));
        let plan = index.resolve(&[name]).unwrap();
        assert_eq!(plan.last().unwrap().name, name);
        assert!(
            !component.a11y.is_empty() && !component.tokens.is_empty(),
            "{name}"
        );
        if name != "base" {
            assert!(
                component.deps.contains(&"base".to_owned()),
                "{name} builds on base"
            );
        }
    }
}

#[test]
fn every_token_the_stylesheet_uses_is_listed_by_a_component() {
    // The union of the components' tokens must cover the stylesheet, so `penoos add` can make
    // sure a project's theme defines everything the CSS reads.
    let root = repo_root();
    let index = build_index(&root).unwrap();
    let listed: std::collections::BTreeSet<String> = index
        .components
        .iter()
        .flat_map(|c| {
            c.tokens
                .iter()
                .map(|t| format!("--penoos-{}", t.replace('.', "-")))
        })
        .collect();
    let css =
        std::fs::read_to_string(root.join("crates/ui/penoos-ui-components/css/components.css"))
            .unwrap();
    let used: std::collections::BTreeSet<String> = css
        .split("var(")
        .skip(1)
        .filter_map(|r| r.split([')', ',']).next())
        .map(|v| v.trim().to_owned())
        .collect();
    // Components set these per instance from their props, so they are not design tokens.
    const RUNTIME_VARS: [&str; 3] = [
        "--penoos-marquee-direction",
        "--penoos-marquee-duration",
        "--penoos-marquee-repeats",
    ];
    let unlisted: Vec<_> = used
        .difference(&listed)
        .filter(|name| !RUNTIME_VARS.contains(&name.as_str()))
        .collect();
    assert!(
        unlisted.is_empty(),
        "tokens used by the CSS but listed by no component: {unlisted:?}"
    );
}
