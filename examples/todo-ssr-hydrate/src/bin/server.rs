//! Runs the todo server: `server [--addr 127.0.0.1:8080] [--static dist]`.
//!
//! It prints `listening on http://ADDR` once the socket is bound, so a test can read the port.

#[cfg(not(target_arch = "wasm32"))]
fn main() {
    use std::path::PathBuf;
    use std::sync::Arc;

    use penoos_ui_server_fn::{ServeOptions, Server};
    use penoos_ui_todo_ssr_hydrate::server::{State, handler};

    let mut addr = String::from("127.0.0.1:8080");
    let mut static_dir = None;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--addr" => addr = args.next().expect("--addr needs a value"),
            "--static" => {
                static_dir = Some(PathBuf::from(args.next().expect("--static needs a value")))
            }
            other => {
                eprintln!("unknown argument `{other}`; use --addr and --static");
                std::process::exit(2);
            }
        }
    }

    let state = Arc::new(State::seeded());
    let server = Server::bind(&addr, ServeOptions::default(), handler(state, static_dir))
        .unwrap_or_else(|error| {
            eprintln!("cannot listen on {addr}: {error}");
            std::process::exit(1);
        });
    println!("listening on http://{}", server.local_addr());
    loop {
        std::thread::park();
    }
}

#[cfg(target_arch = "wasm32")]
fn main() {}
