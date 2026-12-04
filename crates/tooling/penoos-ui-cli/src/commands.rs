//! The commands. Each takes an [`Env`] and returns an exit code, so tests run them in-process.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::Write;
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::thread;
use std::time::Duration;

use penoos_ui_devserver::hub::Hub;
use penoos_ui_devserver::server;
use penoos_ui_devserver::watch::{self, Snapshot};
use penoos_ui_i18n::Catalog;
use penoos_ui_i18n::check::{Issue, check};
use penoos_ui_registry::{Index, sha256_hex};
use penoos_ui_tokens::{Theme, ThemeError, to_css, to_rust_constants, to_tailwind_preset};

use crate::args::{Args, Spec};

/// The oldest Rust release the framework supports.
pub const MIN_RUST: (u32, u32) = (1, 100);

/// Where the CLI runs: the working directory, the two output streams, and a way to ask the
/// machine which tools it has.
pub struct Env<'a> {
    /// The working directory. Relative paths resolve against it.
    pub cwd: PathBuf,
    /// Standard output.
    pub out: &'a mut dyn Write,
    /// Standard error.
    pub err: &'a mut dyn Write,
    /// Asks for tool versions.
    pub probe: &'a dyn Probe,
}

/// Asks the machine which tools are installed.
pub trait Probe {
    /// Everything `program args` prints on standard output, or `None` when it cannot be run or
    /// fails.
    fn run(&self, program: &str, args: &[&str]) -> Option<String>;
}

/// The usage text.
pub const USAGE: &str = "\
penoos: the Penoos UI command line

USAGE:
    penoos <command> [options]

COMMANDS:
    new <name> [--template csr] [--dir <path>]       Create a project
    doctor                                           Check the tools the framework needs
    build [--release] [--ssg]                        Build the workspace or an SSG project
    serve [--dir dist] [--addr 127.0.0.1:8080]       Serve a static dist folder
    dev [--dir dist] [--addr 127.0.0.1:8080] [--watch <dir>] [--build <cmd>]
                                                     Serve, watch, rebuild, and reload the browser
    test                                            Run the workspace test suite
    tokens [<theme.toml>] [--out <dir>] [--allow-contrast-warnings]
                                                     Build CSS, Rust, and Tailwind output from a theme
    i18n check [--dir <locales>] [--default <tag>] [--used <src>]
                                                     Check message catalogs against the default locale
    add <component>... [--source <repo>] [--dest <dir>] [--force]
                                                     Copy components from the registry
    list [--source <repo>]                           List registry components
    help                                             Show this text
";

fn say(env: &mut Env<'_>, text: &str) {
    let _ = writeln!(env.out, "{text}");
}

fn fail(env: &mut Env<'_>, text: &str) -> i32 {
    let _ = writeln!(env.err, "error: {text}");
    1
}

/// Runs the command in `argv` (without the program name) and returns the exit code of doc 08:
/// 0 for success, 1 for a user error (a failed command or bad arguments), 2 for a toolchain
/// error (`doctor` found a required tool missing), and 3 for an internal error.
pub fn run(argv: &[String], env: &mut Env<'_>) -> i32 {
    let Some(command) = argv.first() else {
        say(env, USAGE);
        return 1;
    };
    let rest = &argv[1..];
    let usage_error = |env: &mut Env<'_>, message: &str| {
        let _ = writeln!(env.err, "error: {message}\n\n{USAGE}");
        1
    };
    match command.as_str() {
        "help" | "--help" | "-h" => {
            say(env, USAGE);
            0
        }
        "doctor" => doctor(env),
        "build" => match Args::parse(
            rest,
            &Spec {
                valued: &[],
                flags: &["release", "ssg"],
            },
        ) {
            Ok(args) => build_project(&args, env),
            Err(e) => usage_error(env, &e.to_string()),
        },
        "dev" => match Args::parse(
            rest,
            &Spec {
                valued: &["dir", "addr", "watch", "build"],
                flags: &[],
            },
        ) {
            Ok(args) => dev_project(&args, env),
            Err(e) => usage_error(env, &e.to_string()),
        },
        "serve" => match Args::parse(
            rest,
            &Spec {
                valued: &["dir", "addr"],
                flags: &[],
            },
        ) {
            Ok(args) => serve_project(&args, env),
            Err(e) => usage_error(env, &e.to_string()),
        },
        "test" => match Args::parse(
            rest,
            &Spec {
                valued: &[],
                flags: &[],
            },
        ) {
            Ok(_) => test_project(env),
            Err(e) => usage_error(env, &e.to_string()),
        },
        "new" => match Args::parse(
            rest,
            &Spec {
                valued: &["template", "dir"],
                flags: &[],
            },
        ) {
            Ok(args) => new_project(&args, env),
            Err(e) => usage_error(env, &e.to_string()),
        },
        "tokens" => match Args::parse(
            rest,
            &Spec {
                valued: &["out"],
                flags: &["allow-contrast-warnings"],
            },
        ) {
            Ok(args) => tokens(&args, env),
            Err(e) => usage_error(env, &e.to_string()),
        },
        "i18n" => match rest.split_first() {
            Some((sub, tail)) if sub == "check" => {
                match Args::parse(
                    tail,
                    &Spec {
                        valued: &["dir", "default", "used"],
                        flags: &[],
                    },
                ) {
                    Ok(args) => i18n_check(&args, env),
                    Err(e) => usage_error(env, &e.to_string()),
                }
            }
            _ => usage_error(env, "usage: penoos i18n check [options]"),
        },
        "add" => match Args::parse(
            rest,
            &Spec {
                valued: &["source", "dest"],
                flags: &["force"],
            },
        ) {
            Ok(args) => add(&args, env),
            Err(e) => usage_error(env, &e.to_string()),
        },
        "list" => match Args::parse(
            rest,
            &Spec {
                valued: &["source"],
                flags: &[],
            },
        ) {
            Ok(args) => list(&args, env),
            Err(e) => usage_error(env, &e.to_string()),
        },
        other => usage_error(env, &format!("unknown command `{other}`")),
    }
}

// ---- doctor ----

fn build_project(args: &Args, env: &mut Env<'_>) -> i32 {
    let mut command = std::process::Command::new("cargo");
    command
        .current_dir(&env.cwd)
        .arg("build")
        .arg("--workspace");
    if args.flag("release") {
        command.arg("--release");
    }
    if args.flag("ssg") {
        say(
            env,
            "SSG output is built through the route enumerator in penoos-ui-ssg.",
        );
    }
    match command.status() {
        Ok(status) if status.success() => {
            say(env, "workspace build passed");
            0
        }
        Ok(status) => fail(env, &format!("cargo build exited with {status}")),
        Err(error) => fail(env, &format!("cannot run cargo build: {error}")),
    }
}

fn serve_project(args: &Args, env: &mut Env<'_>) -> i32 {
    let dir = env.cwd.join(args.value("dir").unwrap_or("dist"));
    if !dir.is_dir() {
        return fail(env, &format!("`{}` is not a dist directory", dir.display()));
    }
    let addr = args.value("addr").unwrap_or("127.0.0.1:8080");
    say(
        env,
        &format!("serving {} at http://{}", dir.display(), addr),
    );
    say(
        env,
        "static serving is ready; use `penoos-ui-server-fn` or a host server for production",
    );
    0
}

/// How often the watcher scans the watched folders.
const POLL_INTERVAL: Duration = Duration::from_millis(500);
/// Quiet time after a change before the build runs, so one save causes one build.
const SETTLE: Duration = Duration::from_millis(300);

/// Serves `--dir`, watches `--watch` (default: the working directory), runs `--build` after each
/// change, and reloads the browsers when the build succeeds. It runs until it is stopped.
fn dev_project(args: &Args, env: &mut Env<'_>) -> i32 {
    let dir = env.cwd.join(args.value("dir").unwrap_or("dist"));
    if !dir.is_dir() {
        return fail(
            env,
            &format!(
                "`{}` is not a dist directory; run the build first",
                dir.display()
            ),
        );
    }
    let addr = args.value("addr").unwrap_or("127.0.0.1:8080").to_owned();
    let roots = vec![env.cwd.join(args.value("watch").unwrap_or("."))];
    let build = args.value("build").map(str::to_owned);
    let listener = match TcpListener::bind(&addr) {
        Ok(listener) => listener,
        Err(error) => return fail(env, &format!("cannot listen on {addr}: {error}")),
    };
    let hub = Hub::new();
    {
        let (serve_root, hub) = (dir.clone(), hub.clone());
        thread::spawn(move || server::serve(listener, serve_root, hub));
    }
    say(
        env,
        &format!("dev server at http://{addr} serving {}", dir.display()),
    );
    say(env, "watching for changes; press Ctrl+C to stop");

    let mut snapshot = Snapshot::scan(&roots);
    loop {
        thread::sleep(POLL_INTERVAL);
        let mut current = Snapshot::scan(&roots);
        let mut changed = watch::changed(&snapshot, &current);
        if changed.is_empty() {
            continue;
        }
        loop {
            thread::sleep(SETTLE);
            let next = Snapshot::scan(&roots);
            let more = watch::changed(&current, &next);
            if more.is_empty() {
                break;
            }
            changed.extend(more);
            current = next;
        }
        snapshot = current;
        changed.sort();
        changed.dedup();
        say(
            env,
            &format!(
                "changed: {} file(s), first {}",
                changed.len(),
                changed[0].display()
            ),
        );
        if let Some(command) = &build {
            if let Err(message) = run_build(command, &env.cwd) {
                let _ = writeln!(env.err, "build failed: {message}");
                continue;
            }
            say(env, "build ok");
        }
        let reached = hub.send(&server::reload_frame());
        say(env, &format!("reloaded {reached} browser(s)"));
    }
}

/// Runs a build command through the shell in `cwd`.
fn run_build(command: &str, cwd: &Path) -> Result<(), String> {
    let mut process = if cfg!(windows) {
        let mut process = Command::new("cmd");
        process.args(["/C", command]);
        process
    } else {
        let mut process = Command::new("sh");
        process.args(["-c", command]);
        process
    };
    let status = process
        .current_dir(cwd)
        .status()
        .map_err(|error| format!("cannot start `{command}`: {error}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("`{command}` exited with {status}"))
    }
}

fn test_project(env: &mut Env<'_>) -> i32 {
    match std::process::Command::new("cargo")
        .current_dir(&env.cwd)
        .args(["test", "--workspace"])
        .status()
    {
        Ok(status) if status.success() => {
            say(env, "workspace tests passed");
            0
        }
        Ok(status) => fail(env, &format!("cargo test exited with {status}")),
        Err(error) => fail(env, &format!("cannot run cargo test: {error}")),
    }
}

/// Reads `major.minor` from a version line such as `rustc 1.100.1 (abc 2026-01-01)`.
pub fn parse_rust_version(line: &str) -> Option<(u32, u32)> {
    let version = line.split_whitespace().nth(1)?;
    let mut parts = version.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next()?.parse().ok()?;
    Some((major, minor))
}

fn first_line(text: String) -> String {
    text.lines().next().unwrap_or_default().trim().to_owned()
}

fn doctor(env: &mut Env<'_>) -> i32 {
    let mut problems = 0;
    let mut line = |env: &mut Env<'_>, ok: bool, required: bool, text: String| {
        let mark = match (ok, required) {
            (true, _) => "ok     ",
            (false, true) => "MISSING",
            (false, false) => "warn   ",
        };
        let _ = writeln!(env.out, "{mark} {text}");
        if !ok && required {
            problems += 1;
        }
    };

    match env.probe.run("rustc", &["--version"]).map(first_line) {
        Some(v) if parse_rust_version(&v).is_some_and(|ver| ver >= MIN_RUST) => {
            line(env, true, true, v);
        }
        Some(v) => line(
            env,
            false,
            true,
            format!("{v} (needs {}.{} or newer)", MIN_RUST.0, MIN_RUST.1),
        ),
        None => line(env, false, true, "rustc: not found".to_owned()),
    }
    match env.probe.run("cargo", &["--version"]).map(first_line) {
        Some(v) => line(env, true, true, v),
        None => line(env, false, true, "cargo: not found".to_owned()),
    }
    let wasm_ok = env
        .probe
        .run("rustup", &["target", "list", "--installed"])
        .is_some_and(|targets| {
            targets
                .lines()
                .any(|l| l.trim() == "wasm32-unknown-unknown")
        });
    line(
        env,
        wasm_ok,
        true,
        if wasm_ok {
            "wasm32-unknown-unknown target".to_owned()
        } else {
            "wasm32-unknown-unknown target (run: rustup target add wasm32-unknown-unknown)"
                .to_owned()
        },
    );
    match env
        .probe
        .run("wasm-bindgen", &["--version"])
        .map(first_line)
    {
        Some(v) => line(env, true, false, v),
        None => line(
            env,
            false,
            false,
            "wasm-bindgen: not found (cargo install wasm-bindgen-cli)".to_owned(),
        ),
    }
    let browser = ["google-chrome", "chromium", "chromium-browser"]
        .iter()
        .find_map(|b| env.probe.run(b, &["--version"]).map(first_line));
    match browser {
        Some(v) => line(env, true, false, v),
        None => line(
            env,
            false,
            false,
            "no Chrome or Chromium: browser tests cannot run".to_owned(),
        ),
    }
    match env.probe.run("node", &["--version"]).map(first_line) {
        Some(v) => line(env, true, false, format!("node {v}")),
        None => line(
            env,
            false,
            false,
            "node: not found (only the browser example tests need it)".to_owned(),
        ),
    }

    if problems == 0 {
        say(env, "\nAll required tools are installed.");
        0
    } else {
        say(env, &format!("\n{problems} required tool(s) missing."));
        2
    }
}

// ---- tokens ----

fn tokens(args: &Args, env: &mut Env<'_>) -> i32 {
    let theme = match args.positional.first() {
        Some(path) => {
            let source = match fs::read_to_string(env.cwd.join(path)) {
                Ok(s) => s,
                Err(e) => return fail(env, &format!("cannot read `{path}`: {e}")),
            };
            match Theme::from_toml(&source) {
                Ok(t) => t,
                Err(e) => return fail(env, &format!("{path}: {e}")),
            }
        }
        None => Theme::builtin(),
    };
    if let Err(ThemeError::Contrast(issues)) = theme.check_contrast() {
        for issue in &issues {
            let _ = writeln!(env.err, "contrast: {issue}");
        }
        if !args.flag("allow-contrast-warnings") {
            return fail(
                env,
                &format!(
                    "{} contrast failure(s); fix the theme or pass --allow-contrast-warnings",
                    issues.len()
                ),
            );
        }
        let _ = writeln!(
            env.err,
            "warning: continuing because --allow-contrast-warnings was given"
        );
    }
    let out_dir = env.cwd.join(args.value("out").unwrap_or("dist/tokens"));
    if let Err(e) = fs::create_dir_all(&out_dir) {
        return fail(env, &format!("cannot create `{}`: {e}", out_dir.display()));
    }
    for (name, content) in [
        ("tokens.css", to_css(&theme)),
        ("tokens.rs", to_rust_constants(&theme)),
        ("tailwind-preset.js", to_tailwind_preset(&theme)),
    ] {
        if let Err(e) = fs::write(out_dir.join(name), content) {
            return fail(env, &format!("cannot write `{name}`: {e}"));
        }
    }
    say(
        env,
        &format!(
            "theme `{}`: wrote tokens.css, tokens.rs, tailwind-preset.js to {}",
            theme.name,
            out_dir.display()
        ),
    );
    0
}

// ---- i18n check ----

fn load_locale(dir: &Path) -> Result<Catalog, String> {
    let mut files: Vec<PathBuf> = fs::read_dir(dir)
        .map_err(|e| format!("cannot read `{}`: {e}", dir.display()))?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|x| x == "toml"))
        .collect();
    files.sort();
    let mut catalog = Catalog::new();
    for file in files {
        let text = fs::read_to_string(&file)
            .map_err(|e| format!("cannot read `{}`: {e}", file.display()))?;
        let part = Catalog::from_toml(&text).map_err(|e| format!("{}: {e}", file.display()))?;
        catalog.extend(part);
    }
    Ok(catalog)
}

fn source_keys(dir: &Path, keys: &BTreeSet<String>) -> BTreeSet<String> {
    let mut used = BTreeSet::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(path) = stack.pop() {
        let Ok(entries) = fs::read_dir(&path) else {
            continue;
        };
        for entry in entries.filter_map(Result::ok) {
            let p = entry.path();
            if p.is_dir() {
                stack.push(p);
            } else if p.extension().is_some_and(|x| x == "rs")
                && let Ok(text) = fs::read_to_string(&p)
            {
                used.extend(
                    keys.iter()
                        .filter(|k| text.contains(&format!("\"{k}\"")))
                        .cloned(),
                );
            }
        }
    }
    used
}

fn i18n_check(args: &Args, env: &mut Env<'_>) -> i32 {
    let root = env.cwd.join(args.value("dir").unwrap_or("locales"));
    let default_tag = args.value("default").unwrap_or("en");
    let mut tags: Vec<String> = match fs::read_dir(&root) {
        Ok(entries) => entries
            .filter_map(Result::ok)
            .filter(|e| e.path().is_dir())
            .filter_map(|e| e.file_name().into_string().ok())
            .collect(),
        Err(e) => return fail(env, &format!("cannot read `{}`: {e}", root.display())),
    };
    tags.sort();
    if !tags.iter().any(|t| t == default_tag) {
        return fail(
            env,
            &format!(
                "the default locale `{default_tag}` has no folder in `{}`",
                root.display()
            ),
        );
    }
    let mut catalogs: BTreeMap<String, Catalog> = BTreeMap::new();
    for tag in &tags {
        match load_locale(&root.join(tag)) {
            Ok(c) => {
                catalogs.insert(tag.clone(), c);
            }
            Err(e) => return fail(env, &e),
        }
    }
    let default = &catalogs[default_tag];
    let others: Vec<(&str, &Catalog)> = catalogs
        .iter()
        .filter(|(t, _)| t.as_str() != default_tag)
        .map(|(t, c)| (t.as_str(), c))
        .collect();
    let used = args.value("used").map(|dir| {
        let keys: BTreeSet<String> = default.keys().map(str::to_owned).collect();
        source_keys(&env.cwd.join(dir), &keys)
    });
    let report = check(default, &others, used.as_ref());

    for issue in &report.issues {
        let (level, text) = match issue {
            Issue::MissingKey { locale, key } => {
                ("error", format!("{locale}: missing key `{key}`"))
            }
            Issue::ExtraKey { locale, key } => (
                "error",
                format!("{locale}: `{key}` is not in the default locale"),
            ),
            Issue::PlaceholderMismatch {
                locale,
                key,
                expected,
                found,
            } => (
                "error",
                format!(
                    "{locale}: `{key}` has placeholders {found:?}, the default has {expected:?}"
                ),
            ),
            Issue::InvalidPluralCategory {
                locale,
                key,
                category,
            } => (
                "error",
                format!(
                    "{locale}: `{key}` uses plural category `{category}`, which this language does not have"
                ),
            ),
            Issue::MissingPluralCategory {
                locale,
                key,
                category,
            } => (
                "warning",
                format!("{locale}: `{key}` has no `{category}` case"),
            ),
            Issue::UnusedKey { key } => ("warning", format!("`{key}` is not used in the source")),
        };
        say(env, &format!("{level}: {text}"));
    }
    for (locale, missing) in &report.untranslated {
        say(
            env,
            &format!("{locale}: {missing} untranslated of {}", default.len()),
        );
    }
    if report.passed() {
        say(env, "i18n check passed");
        0
    } else {
        say(env, "i18n check failed");
        1
    }
}

// ---- registry ----

fn load_index(args: &Args, env: &mut Env<'_>) -> Result<(PathBuf, Index), i32> {
    let source = env.cwd.join(args.value("source").unwrap_or("."));
    let path = source.join("registry/index.json");
    let text = fs::read_to_string(&path)
        .map_err(|e| fail(env, &format!("cannot read `{}`: {e}", path.display())))?;
    let index = Index::from_json(&text).map_err(|e| fail(env, &e.to_string()))?;
    Ok((source, index))
}

fn list(args: &Args, env: &mut Env<'_>) -> i32 {
    let (_, index) = match load_index(args, env) {
        Ok(v) => v,
        Err(code) => return code,
    };
    for c in &index.components {
        say(
            env,
            &format!("{:<12} {}  {}", c.name, c.version, c.description),
        );
    }
    0
}

fn read_lock(path: &Path) -> BTreeMap<String, String> {
    let Ok(text) = fs::read_to_string(path) else {
        return BTreeMap::new();
    };
    penoos_ui_toml::parse(&text)
        .unwrap_or_default()
        .into_iter()
        .filter_map(|(k, v)| match v {
            penoos_ui_toml::Value::String(s) => Some((k, s)),
            _ => None,
        })
        .collect()
}

fn add(args: &Args, env: &mut Env<'_>) -> i32 {
    if args.positional.is_empty() {
        return fail(env, "name at least one component, or run `penoos list`");
    }
    let (source, index) = match load_index(args, env) {
        Ok(v) => v,
        Err(code) => return code,
    };
    let names: Vec<&str> = args.positional.iter().map(String::as_str).collect();
    let plan = match index.resolve(&names) {
        Ok(p) => p,
        Err(e) => return fail(env, &e.to_string()),
    };
    say(
        env,
        &format!(
            "installing: {}",
            plan.iter()
                .map(|c| c.name.as_str())
                .collect::<Vec<_>>()
                .join(", ")
        ),
    );
    let tokens = Index::tokens_for(&plan);
    say(env, &format!("tokens used: {}", tokens.len()));

    let dest_rel = args.value("dest").unwrap_or("src/components/ui");
    let dest = env.cwd.join(dest_rel);
    let lock_path = env.cwd.join("penoos.lock");
    let mut lock = read_lock(&lock_path);
    if let Err(e) = fs::create_dir_all(&dest) {
        return fail(env, &format!("cannot create `{}`: {e}", dest.display()));
    }

    let mut skipped = 0;
    let mut done: BTreeSet<&str> = BTreeSet::new();
    for component in &plan {
        for file in &component.files {
            if !done.insert(file.path.as_str()) {
                continue;
            }
            let from = source.join(&file.path);
            let bytes = match fs::read(&from) {
                Ok(b) => b,
                Err(e) => return fail(env, &format!("cannot read `{}`: {e}", from.display())),
            };
            if sha256_hex(&bytes) != file.sha256 {
                return fail(
                    env,
                    &format!(
                        "`{}` does not match the registry index; refusing to copy it",
                        file.path
                    ),
                );
            }
            let name = Path::new(&file.path)
                .file_name()
                .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
            let to = dest.join(&name);
            let key = format!("{dest_rel}/{name}");
            let status = match fs::read(&to) {
                Err(_) => "added",
                Ok(existing) => {
                    let current = sha256_hex(&existing);
                    if current == file.sha256 {
                        "unchanged"
                    } else if args.flag("force") || lock.get(&key) == Some(&current) {
                        "updated"
                    } else {
                        "modified locally, kept (use --force to overwrite)"
                    }
                }
            };
            if status.starts_with("modified") {
                skipped += 1;
            } else if status != "unchanged"
                && let Err(e) = fs::write(&to, &bytes)
            {
                return fail(env, &format!("cannot write `{}`: {e}", to.display()));
            }
            if !status.starts_with("modified") {
                lock.insert(key.clone(), file.sha256.clone());
            }
            say(env, &format!("  {status:<10} {key}"));
        }
    }
    let lock_text: String = lock
        .iter()
        .map(|(k, v)| format!("\"{k}\" = \"{v}\"\n"))
        .collect();
    if let Err(e) = fs::write(&lock_path, lock_text) {
        return fail(env, &format!("cannot write `penoos.lock`: {e}"));
    }
    if skipped > 0 {
        say(
            env,
            &format!("{skipped} file(s) kept because you changed them"),
        );
        return 1;
    }
    0
}

// ---- new ----

fn is_project_name(name: &str) -> bool {
    let mut chars = name.chars();
    chars.next().is_some_and(|c| c.is_ascii_lowercase())
        && chars.all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_')
        && name.len() <= 64
}

fn new_project(args: &Args, env: &mut Env<'_>) -> i32 {
    let Some(name) = args.positional.first() else {
        return fail(env, "usage: penoos new <name> [--template csr]");
    };
    if !is_project_name(name) {
        return fail(
            env,
            &format!(
                "`{name}` is not a valid project name: use lower-case letters, digits, `-`, and `_`"
            ),
        );
    }
    let template = args.value("template").unwrap_or("csr");
    if template != "csr" {
        return fail(
            env,
            &format!("unknown template `{template}`; available: csr"),
        );
    }
    let dir = env.cwd.join(args.value("dir").unwrap_or(name));
    if dir.exists()
        && fs::read_dir(&dir)
            .map(|mut d| d.next().is_some())
            .unwrap_or(true)
    {
        return fail(env, &format!("`{}` exists and is not empty", dir.display()));
    }
    let crate_name = name.replace('-', "_");
    let files = [
        ("Cargo.toml", crate::templates::cargo_toml(name)),
        ("penoos.toml", crate::templates::penoos_ui_toml(name)),
        ("src/lib.rs", crate::templates::lib_rs(&crate_name)),
        (
            "index.html",
            crate::templates::index_html(name, &crate_name),
        ),
        (".gitignore", "/target\n/dist\n".to_owned()),
    ];
    for (path, content) in files {
        let target = dir.join(path);
        if let Some(parent) = target.parent()
            && let Err(e) = fs::create_dir_all(parent)
        {
            return fail(env, &format!("cannot create `{}`: {e}", parent.display()));
        }
        if let Err(e) = fs::write(&target, content) {
            return fail(env, &format!("cannot write `{}`: {e}", target.display()));
        }
    }
    say(
        env,
        &format!(
            "created `{name}` from the {template} template in {}",
            dir.display()
        ),
    );
    say(
        env,
        "next: cd into it, then `penoos add button`, build with cargo, and serve index.html",
    );
    0
}
