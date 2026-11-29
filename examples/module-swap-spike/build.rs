//! Build script: links the wasm logic module against the host-owned memory.

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    // The host owns the linear memory so that a second instance can reuse it.
    if std::env::var("CARGO_CFG_TARGET_ARCH").as_deref() == Ok("wasm32") {
        println!("cargo::rustc-link-arg-cdylib=--import-memory");
    }
}
