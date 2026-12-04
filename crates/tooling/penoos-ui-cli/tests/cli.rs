//! The commands, run in-process against temporary directories.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use penoos_ui_cli::{Env, Probe, USAGE, parse_rust_version, run};

struct Fake(BTreeMap<String, String>);

impl Fake {
    fn all() -> Self {
        let mut m = BTreeMap::new();
        for (program, output) in [
            ("rustc", "rustc 1.100.1 (abc 2026-01-01)\n"),
            ("cargo", "cargo 1.100.1 (def 2026-01-01)\n"),
            (
                "rustup",
                "x86_64-unknown-linux-gnu\nwasm32-unknown-unknown\n",
            ),
            ("wasm-bindgen", "wasm-bindgen 0.2.130\n"),
            ("google-chrome", "Google Chrome 158.0\n"),
            ("node", "v24.0.0\n"),
        ] {
            m.insert(program.to_owned(), output.to_owned());
        }
        Self(m)
    }

    fn without(mut self, program: &str) -> Self {
        self.0.remove(program);
        self
    }

    fn with(mut self, program: &str, output: &str) -> Self {
        self.0.insert(program.to_owned(), output.to_owned());
        self
    }
}

impl Probe for Fake {
    fn run(&self, program: &str, _args: &[&str]) -> Option<String> {
        self.0.get(program).cloned()
    }
}

struct Scratch(PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("penoos-cli-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }

    fn write(&self, path: &str, text: &str) {
        let target = self.0.join(path);
        fs::create_dir_all(target.parent().unwrap()).unwrap();
        fs::write(target, text).unwrap();
    }

    fn read(&self, path: &str) -> String {
        fs::read_to_string(self.0.join(path)).unwrap()
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn cli(args: &[&str], cwd: &Path, probe: &dyn Probe) -> (i32, String, String) {
    let argv: Vec<String> = args.iter().map(|a| (*a).to_owned()).collect();
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = run(
        &argv,
        &mut Env {
            cwd: cwd.to_path_buf(),
            out: &mut out,
            err: &mut err,
            probe,
        },
    );
    (
        code,
        String::from_utf8(out).unwrap(),
        String::from_utf8(err).unwrap(),
    )
}

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .unwrap()
}

// ---- usage ----

#[test]
fn help_unknown_commands_and_bad_options_are_clear() {
    let dir = Scratch::new("usage");
    let (code, out, _) = cli(&["help"], &dir.0, &Fake::all());
    assert_eq!(code, 0);
    assert_eq!(out.trim_end(), USAGE.trim_end());
    assert_eq!(cli(&[], &dir.0, &Fake::all()).0, 1);

    let (code, _, err) = cli(&["frobnicate"], &dir.0, &Fake::all());
    assert_eq!(code, 1);
    assert!(err.contains("unknown command `frobnicate`") && err.contains("USAGE"));

    for (args, needle) in [
        (&["tokens", "--nope"][..], "unknown option `--nope`"),
        (&["tokens", "--out"][..], "needs a value"),
        (&["tokens", "--out", "a", "--out", "b"][..], "given twice"),
        (&["add", "--force=yes", "button"][..], "takes no value"),
        (&["i18n"][..], "penoos i18n check"),
    ] {
        let (code, _, err) = cli(args, &dir.0, &Fake::all());
        assert_eq!(code, 1, "{args:?}");
        assert!(err.contains(needle), "{args:?}: {err}");
    }
}

// ---- dev ----

#[test]
fn dev_refuses_a_missing_dist_folder_and_unknown_options() {
    let dir = Scratch::new("dev");
    let (code, _, err) = cli(&["dev"], &dir.0, &Fake::all());
    assert_eq!(code, 1);
    assert!(err.contains("is not a dist directory"), "{err}");

    let (code, _, err) = cli(&["dev", "--poll-fast"], &dir.0, &Fake::all());
    assert_eq!(code, 1);
    assert!(err.contains("unknown option `--poll-fast`"), "{err}");
}

// ---- doctor ----

#[test]
fn doctor_passes_with_every_tool_and_reports_each_one() {
    let dir = Scratch::new("doctor");
    let (code, out, _) = cli(&["doctor"], &dir.0, &Fake::all());
    assert_eq!(code, 0, "{out}");
    for line in [
        "ok      rustc 1.100.1",
        "ok      cargo 1.100.1",
        "ok      wasm32-unknown-unknown target",
        "ok      wasm-bindgen 0.2.130",
        "ok      Google Chrome 158.0",
        "ok      node v24.0.0",
        "All required tools are installed.",
    ] {
        assert!(out.contains(line), "missing `{line}` in\n{out}");
    }
}

#[test]
fn doctor_fails_for_a_missing_required_tool_and_only_warns_for_optional_ones() {
    let dir = Scratch::new("doctor-fail");
    let (code, out, _) = cli(
        &["doctor"],
        &dir.0,
        &Fake::all().with("rustc", "rustc 1.80.0 (x)\n"),
    );
    assert_eq!(code, 2, "a missing toolchain is exit code 2");
    assert!(out.contains("MISSING rustc 1.80.0") && out.contains("needs 1.100 or newer"));

    let (code, out, _) = cli(
        &["doctor"],
        &dir.0,
        &Fake::all().with("rustup", "x86_64-unknown-linux-gnu\n"),
    );
    assert_eq!(code, 2, "a missing toolchain is exit code 2");
    assert!(
        out.contains("rustup target add wasm32-unknown-unknown"),
        "{out}"
    );

    let (code, out, _) = cli(
        &["doctor"],
        &dir.0,
        &Fake::all().without("rustc").without("cargo"),
    );
    assert_eq!(code, 2, "a missing toolchain is exit code 2");
    assert!(out.contains("rustc: not found") && out.contains("2 required tool(s) missing"));

    let optional = Fake::all()
        .without("wasm-bindgen")
        .without("google-chrome")
        .without("node");
    let (code, out, _) = cli(&["doctor"], &dir.0, &optional);
    assert_eq!(code, 0, "optional tools do not fail doctor: {out}");
    assert_eq!(out.matches("warn   ").count(), 3);
}

#[test]
fn rust_versions_are_read_from_the_version_line() {
    assert_eq!(
        parse_rust_version("rustc 1.100.1 (abc 2026-01-01)"),
        Some((1, 100))
    );
    assert_eq!(parse_rust_version("rustc 1.9.0"), Some((1, 9)));
    assert_eq!(parse_rust_version("rustc nightly"), None);
    assert_eq!(parse_rust_version(""), None);
    assert!((1, 100) >= penoos_ui_cli::MIN_RUST && (1, 99) < penoos_ui_cli::MIN_RUST);
}

// ---- tokens ----

#[test]
fn tokens_writes_the_three_outputs_for_the_builtin_theme() {
    let dir = Scratch::new("tokens");
    let (code, out, err) = cli(&["tokens"], &dir.0, &Fake::all());
    assert_eq!(code, 0, "{err}");
    assert!(
        out.contains("theme `penoos-default`: wrote tokens.css, tokens.rs, tailwind-preset.js")
    );
    assert!(
        dir.read("dist/tokens/tokens.css")
            .contains("--penoos-color-accent: #2563eb;")
    );
    assert!(
        dir.read("dist/tokens/tokens.rs")
            .contains("pub const COLOR_ACCENT")
    );
    assert!(
        dir.read("dist/tokens/tailwind-preset.js")
            .contains("module.exports")
    );
}

#[test]
fn tokens_reads_a_custom_theme_and_a_custom_output_folder() {
    let dir = Scratch::new("tokens-custom");
    dir.write(
        "brand.toml",
        "[theme]\nname = \"brand\"\n[theme.light.color]\naccent = \"#0b6e4f\"\n",
    );
    let (code, out, _) = cli(
        &["tokens", "brand.toml", "--out", "build/css"],
        &dir.0,
        &Fake::all(),
    );
    assert_eq!(code, 0);
    assert!(out.contains("theme `brand`"));
    assert!(
        dir.read("build/css/tokens.css")
            .contains("--penoos-color-accent: #0b6e4f;")
    );
}

#[test]
fn a_theme_that_fails_contrast_is_refused_unless_allowed() {
    let dir = Scratch::new("tokens-contrast");
    dir.write(
        "bad.toml",
        "[theme.light.color]\ntext.primary = \"#cccccc\"\n",
    );
    let (code, _, err) = cli(&["tokens", "bad.toml"], &dir.0, &Fake::all());
    assert_eq!(code, 1);
    assert!(err.contains("contrast: light: color.text.primary on color.surface"));
    assert!(err.contains("--allow-contrast-warnings"));
    assert!(
        !dir.0.join("dist/tokens/tokens.css").exists(),
        "nothing is written for a failing theme"
    );

    let (code, _, err) = cli(
        &["tokens", "bad.toml", "--allow-contrast-warnings"],
        &dir.0,
        &Fake::all(),
    );
    assert_eq!(code, 0);
    assert!(err.contains("warning: continuing"));
    assert!(dir.0.join("dist/tokens/tokens.css").exists());
}

#[test]
fn tokens_reports_unreadable_and_invalid_themes() {
    let dir = Scratch::new("tokens-bad");
    let (code, _, err) = cli(&["tokens", "missing.toml"], &dir.0, &Fake::all());
    assert_eq!(
        (code, err.contains("cannot read `missing.toml`")),
        (1, true)
    );
    dir.write("typo.toml", "[theme.light.color]\naccnt = \"#fff\"\n");
    let (code, _, err) = cli(&["tokens", "typo.toml"], &dir.0, &Fake::all());
    assert_eq!(code, 1);
    assert!(err.contains("typo.toml: unknown token `color.accnt`"));
}

// ---- i18n check ----

fn locales(dir: &Scratch) {
    dir.write(
        "locales/en/app.toml",
        "hello = \"Hello {name}\"\nposts = \"{n, plural, one {# post} other {# posts}}\"\n",
    );
    dir.write("locales/en/extra.toml", "bye = \"Bye\"\n");
}

#[test]
fn i18n_check_passes_for_a_complete_translation() {
    let dir = Scratch::new("i18n-ok");
    locales(&dir);
    dir.write("locales/de/app.toml", "hello = \"Hallo {name}\"\nposts = \"{n, plural, one {# Beitrag} other {# Beiträge}}\"\nbye = \"Tschüss\"\n");
    let (code, out, _) = cli(&["i18n", "check"], &dir.0, &Fake::all());
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("de: 0 untranslated of 3") && out.contains("i18n check passed"));
}

#[test]
fn i18n_check_fails_with_one_line_per_problem() {
    let dir = Scratch::new("i18n-fail");
    locales(&dir);
    dir.write(
        "locales/de/app.toml",
        "hello = \"Hallo {nam}\"\nstray = \"x\"\nposts = \"{n, plural, one {# a} other {# b}}\"\n",
    );
    let (code, out, _) = cli(&["i18n", "check"], &dir.0, &Fake::all());
    assert_eq!(code, 1);
    for line in [
        "error: de: missing key `bye`",
        "error: de: `stray` is not in the default locale",
        "error: de: `hello` has placeholders [\"nam\"], the default has [\"name\"]",
        "de: 1 untranslated of 3",
        "i18n check failed",
    ] {
        assert!(out.contains(line), "missing `{line}` in\n{out}");
    }
}

#[test]
fn i18n_check_flags_plural_problems_and_unused_keys() {
    let dir = Scratch::new("i18n-plural");
    locales(&dir);
    dir.write("locales/ja/app.toml", "hello = \"こんにちは {name}\"\nposts = \"{n, plural, one {# a} other {# b}}\"\nbye = \"さようなら\"\n");
    dir.write(
        "src/main.rs",
        "fn main() { t!(i18n, \"hello\", name = 1); }\n",
    );
    let (code, out, _) = cli(&["i18n", "check", "--used", "src"], &dir.0, &Fake::all());
    assert_eq!(code, 1);
    assert!(out.contains("error: ja: `posts` uses plural category `one`"));
    assert!(out.contains("warning: `posts` is not used in the source"));
    assert!(out.contains("warning: `bye` is not used in the source"));
    assert!(!out.contains("`hello` is not used"));
}

#[test]
fn i18n_check_reports_a_bad_setup() {
    let dir = Scratch::new("i18n-bad");
    let (code, _, err) = cli(&["i18n", "check"], &dir.0, &Fake::all());
    assert_eq!((code, err.contains("cannot read")), (1, true));
    dir.write("locales/de/a.toml", "x = \"y\"\n");
    let (code, _, err) = cli(&["i18n", "check"], &dir.0, &Fake::all());
    assert_eq!(code, 1);
    assert!(err.contains("default locale `en` has no folder"));
    dir.write("locales/en/a.toml", "x = \"{broken\"\n");
    let (code, _, err) = cli(&["i18n", "check"], &dir.0, &Fake::all());
    assert_eq!(code, 1);
    assert!(err.contains("a.toml") && err.contains('x'), "{err}");
}

// ---- registry ----

fn source_arg() -> String {
    repo_root().display().to_string()
}

#[test]
fn list_shows_every_registry_component() {
    let dir = Scratch::new("list");
    let (code, out, _) = cli(&["list", "--source", &source_arg()], &dir.0, &Fake::all());
    assert_eq!(code, 0);
    assert_eq!(out.lines().count(), 56);
    assert!(out.contains("button") && out.contains("A button with Default, Outline"));
}

#[test]
fn add_copies_a_component_with_its_dependencies_and_records_checksums() {
    let dir = Scratch::new("add");
    let (code, out, err) = cli(
        &["add", "button", "--source", &source_arg()],
        &dir.0,
        &Fake::all(),
    );
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("installing: base, button"));
    for file in ["util.rs", "components.css", "button.rs"] {
        assert!(
            dir.0.join("src/components/ui").join(file).exists(),
            "{file}"
        );
        assert!(
            out.contains(&format!("added      src/components/ui/{file}")),
            "{out}"
        );
    }
    let lock = dir.read("penoos.lock");
    assert_eq!(lock.lines().count(), 3);
    assert!(lock.contains("\"src/components/ui/button.rs\" = \""));

    // Components that share a dependency copy it once.
    let (_, out, _) = cli(
        &["add", "card", "badge", "--source", &source_arg()],
        &dir.0,
        &Fake::all(),
    );
    assert_eq!(out.matches("util.rs").count(), 1, "{out}");
}

#[test]
fn adding_again_changes_nothing_and_an_edited_file_is_kept() {
    let dir = Scratch::new("add-edit");
    cli(
        &["add", "button", "--source", &source_arg()],
        &dir.0,
        &Fake::all(),
    );
    let (code, out, _) = cli(
        &["add", "button", "--source", &source_arg()],
        &dir.0,
        &Fake::all(),
    );
    assert_eq!(code, 0);
    assert_eq!(out.matches("unchanged").count(), 3);

    let path = "src/components/ui/button.rs";
    dir.write(path, "// my own button\n");
    let (code, out, _) = cli(
        &["add", "button", "--source", &source_arg()],
        &dir.0,
        &Fake::all(),
    );
    assert_eq!(code, 1, "{out}");
    assert!(out.contains("modified locally, kept") && out.contains("1 file(s) kept"));
    assert_eq!(dir.read(path), "// my own button\n", "the edit survives");

    let (code, out, _) = cli(
        &["add", "button", "--force", "--source", &source_arg()],
        &dir.0,
        &Fake::all(),
    );
    assert_eq!(code, 0);
    assert!(out.contains("updated"));
    assert_ne!(dir.read(path), "// my own button\n");
}

#[test]
fn a_pristine_copy_is_updated_when_the_registry_changes() {
    // Build a scratch registry whose button source changes between two adds.
    let src = Scratch::new("add-update-src");
    let project = Scratch::new("add-update");
    let repo = repo_root();
    for rel in [
        "crates/ui/penoos-ui-components/src/util.rs",
        "crates/ui/penoos-ui-components/css/components.css",
        "crates/ui/penoos-ui-components/src/button.rs",
    ] {
        src.write(rel, &fs::read_to_string(repo.join(rel)).unwrap());
    }
    src.write(
        "registry/index.json",
        &fs::read_to_string(repo.join("registry/index.json")).unwrap(),
    );
    cli(
        &["add", "button", "--source", &src.0.display().to_string()],
        &project.0,
        &Fake::all(),
    );

    // The "new release": change the source and the index checksum together.
    let rel = "crates/ui/penoos-ui-components/src/button.rs";
    let old = fs::read(src.0.join(rel)).unwrap();
    let new_text = format!(
        "{}\n// release 2\n",
        String::from_utf8(old.clone()).unwrap()
    );
    let index = src.read("registry/index.json").replace(
        &penoos_ui_registry::sha256_hex(&old),
        &penoos_ui_registry::sha256_hex(new_text.as_bytes()),
    );
    src.write(rel, &new_text);
    src.write("registry/index.json", &index);

    let (code, out, _) = cli(
        &["add", "button", "--source", &src.0.display().to_string()],
        &project.0,
        &Fake::all(),
    );
    assert_eq!(code, 0, "{out}");
    assert!(out.contains("updated    src/components/ui/button.rs"));
    assert!(
        project
            .read("src/components/ui/button.rs")
            .ends_with("// release 2\n")
    );
}

#[test]
fn a_source_file_that_does_not_match_the_index_is_refused() {
    let src = Scratch::new("add-tamper-src");
    let project = Scratch::new("add-tamper");
    let repo = repo_root();
    for rel in [
        "crates/ui/penoos-ui-components/src/util.rs",
        "crates/ui/penoos-ui-components/css/components.css",
        "crates/ui/penoos-ui-components/src/button.rs",
    ] {
        src.write(rel, &fs::read_to_string(repo.join(rel)).unwrap());
    }
    src.write(
        "registry/index.json",
        &fs::read_to_string(repo.join("registry/index.json")).unwrap(),
    );
    src.write(
        "crates/ui/penoos-ui-components/src/button.rs",
        "pub fn evil() {}\n",
    );

    let (code, _, err) = cli(
        &["add", "button", "--source", &src.0.display().to_string()],
        &project.0,
        &Fake::all(),
    );
    assert_eq!(code, 1);
    assert!(err.contains("does not match the registry index"), "{err}");
    assert!(!project.0.join("src/components/ui/button.rs").exists());
}

#[test]
fn add_reports_unknown_components_and_missing_arguments() {
    let dir = Scratch::new("add-errors");
    let (code, _, err) = cli(&["add"], &dir.0, &Fake::all());
    assert_eq!(
        (code, err.contains("name at least one component")),
        (1, true)
    );
    let (code, _, err) = cli(
        &["add", "nope", "--source", &source_arg()],
        &dir.0,
        &Fake::all(),
    );
    assert_eq!((code, err.contains("no component named `nope`")), (1, true));
    let (code, _, err) = cli(&["list", "--source", "/nonexistent"], &dir.0, &Fake::all());
    assert_eq!((code, err.contains("cannot read")), (1, true));
}

// ---- new ----

#[test]
fn new_creates_a_project_from_the_csr_template() {
    let dir = Scratch::new("new");
    let (code, out, err) = cli(&["new", "my-app"], &dir.0, &Fake::all());
    assert_eq!(code, 0, "{err}");
    assert!(out.contains("created `my-app` from the csr template"));
    for file in [
        "Cargo.toml",
        "penoos.toml",
        "src/lib.rs",
        "index.html",
        ".gitignore",
    ] {
        assert!(dir.0.join("my-app").join(file).exists(), "{file}");
    }
    // Cargo.toml uses inline tables, which Cargo reads and the framework's subset reader does not,
    // so only the framework's own file is parsed here.
    assert!(dir.read("my-app/Cargo.toml").contains("name = \"my-app\""));
    assert!(penoos_ui_toml::parse(&dir.read("my-app/penoos.toml")).is_ok());
    assert!(
        dir.read("my-app/index.html").contains("./pkg/my_app.js"),
        "the crate name uses underscores"
    );
    assert!(dir.read("my-app/src/lib.rs").contains("//! my_app"));
}

#[test]
fn new_refuses_bad_names_unknown_templates_and_non_empty_folders() {
    let dir = Scratch::new("new-bad");
    for bad in ["My App", "1app", "../escape", "a/b", "", "UPPER"] {
        let (code, _, err) = cli(&["new", bad], &dir.0, &Fake::all());
        assert_eq!(code, 1, "{bad:?}");
        assert!(
            err.contains("not a valid project name") || err.contains("usage"),
            "{bad:?}: {err}"
        );
    }
    let (code, _, err) = cli(&["new", "x", "--template", "ssr"], &dir.0, &Fake::all());
    assert_eq!((code, err.contains("unknown template `ssr`")), (1, true));

    dir.write("taken/file.txt", "x");
    let (code, _, err) = cli(&["new", "taken"], &dir.0, &Fake::all());
    assert_eq!((code, err.contains("exists and is not empty")), (1, true));
    assert_eq!(
        dir.read("taken/file.txt"),
        "x",
        "an existing folder is never touched"
    );

    let (code, _, _) = cli(&["new", "app", "--dir", "elsewhere"], &dir.0, &Fake::all());
    assert_eq!(code, 0);
    assert!(dir.0.join("elsewhere/Cargo.toml").exists());
}
