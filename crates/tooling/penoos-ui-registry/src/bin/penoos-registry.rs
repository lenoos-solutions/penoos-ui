//! `penoos-ui-registry index` writes `registry/index.json`. `penoos-ui-registry check` verifies it.
//!
//! Run from the repository root. The same logic will move into `penoos add` in the CLI.

use std::path::Path;
use std::process::ExitCode;

use penoos_ui_registry::{Index, build_index};

fn main() -> ExitCode {
    let command = std::env::args().nth(1).unwrap_or_default();
    let root = Path::new(".");
    let index_path = root.join("registry/index.json");
    let index = match build_index(root) {
        Ok(index) => index,
        Err(error) => {
            eprintln!("error: {error}");
            return ExitCode::FAILURE;
        }
    };
    match command.as_str() {
        "index" => match std::fs::write(&index_path, index.to_json()) {
            Ok(()) => {
                println!(
                    "wrote {} ({} components)",
                    index_path.display(),
                    index.components.len()
                );
                ExitCode::SUCCESS
            }
            Err(error) => {
                eprintln!("error: cannot write {}: {error}", index_path.display());
                ExitCode::FAILURE
            }
        },
        "check" => {
            let on_disk = std::fs::read_to_string(&index_path).unwrap_or_default();
            if on_disk == index.to_json() && Index::from_json(&on_disk).is_ok() {
                println!("registry/index.json is up to date");
                ExitCode::SUCCESS
            } else {
                eprintln!(
                    "registry/index.json is stale: run `cargo run -p penoos-ui-registry -- index`"
                );
                ExitCode::FAILURE
            }
        }
        _ => {
            eprintln!("usage: penoos-ui-registry index | check");
            ExitCode::from(2)
        }
    }
}
