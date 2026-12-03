//! The `penoos` program.

use std::process::ExitCode;

use penoos_ui_cli::{Env, SystemProbe, run};

fn main() -> ExitCode {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    let cwd = std::env::current_dir().unwrap_or_else(|_| ".".into());
    let (mut out, mut err) = (std::io::stdout(), std::io::stderr());
    let mut env = Env {
        cwd,
        out: &mut out,
        err: &mut err,
        probe: &SystemProbe,
    };
    let code = run(&argv, &mut env);
    ExitCode::from(u8::try_from(code).unwrap_or(1))
}
