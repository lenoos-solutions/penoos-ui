//! The `penoos` command line.
//!
//! Commands are plain functions over an [`Env`] (working directory, output streams, and a tool
//! probe), so tests run them in-process and compare their output.
//!
//! | Command | What it does |
//! |---------|--------------|
//! | `new` | Creates a project from the `csr` template. |
//! | `doctor` | Checks the Rust version, the wasm target, and the optional tools. |
//! | `tokens` | Builds CSS, Rust constants, and a Tailwind preset from a theme, after a contrast check. |
//! | `i18n check` | Compares message catalogs with the default locale. |
//! | `add`, `list` | Copy components from the registry, with checksums and edit detection. |
//!
//! Not yet: `build`, `serve`, `test`, `update`, `fmt`, and `lint`, which need the dev server and
//! the hot reload protocol (Phase 6 steps 3 to 8).

mod args;
mod commands;
mod templates;

pub use args::{ArgError, Args, Spec};
pub use commands::{parse_rust_version, run, Env, Probe, MIN_RUST, USAGE};

/// A [`Probe`] that runs the real programs.
pub struct SystemProbe;

impl Probe for SystemProbe {
    fn run(&self, program: &str, args: &[&str]) -> Option<String> {
        let output = std::process::Command::new(program)
            .args(args)
            .output()
            .ok()?;
        output
            .status
            .success()
            .then(|| String::from_utf8_lossy(&output.stdout).into_owned())
    }
}
