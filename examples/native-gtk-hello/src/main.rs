//! Runs the native GTK hello example.

fn main() {
    if let Err(error) = penoos_ui_native_gtk_hello::run() {
        eprintln!("{error}");
        std::process::exit(2);
    }
}
