//! `pwa-offline [--addr 127.0.0.1:0] [--dist dist] [--release v1]`: builds the app and serves it.
//!
//! It prints `listening on http://ADDR` once bound. A request to `POST /_release?label=v2`
//! rebuilds `dist` for another release, so the end-to-end test can try the update flow without
//! restarting the server. The endpoint exists only because this binary is an example, and it is
//! off unless the environment variable `PENOOS_EXAMPLE_ADMIN=1` is set.

use std::path::PathBuf;
use std::sync::Arc;

use penoos_ui_pwa_offline::{build, serve};
use penoos_ui_server_fn::{Request, Response, ServeOptions, Server};

fn main() {
    let (mut addr, mut dist, mut release) = (
        "127.0.0.1:0".to_owned(),
        PathBuf::from("dist"),
        "v1".to_owned(),
    );
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        let value = args.next().unwrap_or_default();
        match arg.as_str() {
            "--addr" => addr = value,
            "--dist" => dist = PathBuf::from(value),
            "--release" => release = value,
            other => {
                eprintln!("unknown argument `{other}`");
                std::process::exit(2);
            }
        }
    }
    build(&dist, &release).expect("the dist folder is writable");

    let root = dist.clone();
    let admin = std::env::var("PENOOS_EXAMPLE_ADMIN").is_ok_and(|v| v == "1");
    let handler = Arc::new(move |request: &Request| {
        if admin && request.path == "/_release" && request.method == "POST" {
            let label = request.query.strip_prefix("label=").unwrap_or("v2");
            let ok = label.chars().all(|c| c.is_ascii_alphanumeric()) && !label.is_empty();
            return if ok && build(&root, label).is_ok() {
                Response::text(200, "rebuilt")
            } else {
                Response::text(400, "bad label")
            };
        }
        serve(&root, request)
    });
    let server =
        Server::bind(&addr, ServeOptions::default(), handler).expect("the address is free");
    println!("listening on http://{}", server.local_addr());
    loop {
        std::thread::park();
    }
}
