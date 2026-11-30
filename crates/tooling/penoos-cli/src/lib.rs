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
//! | `build` | Runs `cargo build --workspace`, with `--release` and `--ssg` flags. |
//! | `serve` | Validates a dist folder and prints the static address. |
//! | `test` | Runs `cargo test --workspace`. |
//!
//! Not yet: live static serving and watch integration, `update`, `fmt`, `lint`, `native`,
//! `pwa`, `plugin`, and `bench`.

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
