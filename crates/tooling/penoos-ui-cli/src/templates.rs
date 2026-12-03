//! The files of the project templates.

/// `Cargo.toml` of a new project.
pub fn cargo_toml(name: &str) -> String {
    format!(
        "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\nrust-version = \"1.100\"\n\n\
         [lib]\ncrate-type = [\"cdylib\", \"rlib\"]\n\n\
         [dependencies]\n\
         penoos-ui-reactive = {{ git = \"https://github.com/lenoos-solutions/penoos-ui\", branch = \"develop\" }}\n\
         penoos-ui-view = {{ git = \"https://github.com/lenoos-solutions/penoos-ui\", branch = \"develop\" }}\n\
         penoos-ui-macros = {{ git = \"https://github.com/lenoos-solutions/penoos-ui\", branch = \"develop\" }}\n\n\
         [target.'cfg(target_arch = \"wasm32\")'.dependencies]\n\
         penoos-ui-backend-web = {{ git = \"https://github.com/lenoos-solutions/penoos-ui\", branch = \"develop\" }}\n\
         wasm-bindgen = \"0.2\"\n\
         web-sys = {{ version = \"0.3\", features = [\"Document\", \"Window\", \"Element\"] }}\n"
    )
}

/// `penoos.toml` of a new project.
pub fn penoos_ui_toml(name: &str) -> String {
    format!(
        "[project]\nname = \"{name}\"\ntemplate = \"csr\"\n\n[runtime]\ntheme = \"system\"\nlocale = \"en\"\n"
    )
}

/// `src/lib.rs` of the csr template: a counter.
pub fn lib_rs(crate_name: &str) -> String {
    format!(
        "//! {crate_name}: a client-side counter built with Penoos UI.\n\
         #![cfg(target_arch = \"wasm32\")]\n\n\
         use penoos_ui_backend_web::WebRenderer;\n\
         use penoos_ui_macros::view;\n\
         use penoos_ui_reactive::Signal;\n\
         use penoos_ui_view::mount;\n\
         use wasm_bindgen::prelude::*;\n\n\
         /// Mounts the app into `document.body`.\n\
         #[wasm_bindgen(start)]\n\
         pub fn start() {{\n\
         \x20   let count = Signal::new(0);\n\
         \x20   let app = mount(\n\
         \x20       view! {{ <button on:click={{move || count.update(|c| *c += 1)}}>\"Clicked \" {{count.get()}}</button> }},\n\
         \x20       WebRenderer::new().expect(\"a browser document\"),\n\
         \x20   );\n\
         \x20   let body = web_sys::window().and_then(|w| w.document()).and_then(|d| d.body()).expect(\"a body\");\n\
         \x20   body.append_child(&app.root).expect(\"the body accepts the app\");\n\
         \x20   // Keep the app alive: dropping it would drop the click listener.\n\
         \x20   std::mem::forget(app);\n\
         }}\n"
    )
}

/// `index.html` of the csr template.
pub fn index_html(name: &str, crate_name: &str) -> String {
    format!(
        "<!DOCTYPE html>\n<html lang=\"en\">\n<head>\n  <meta charset=\"utf-8\">\n  \
         <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n  \
         <title>{name}</title>\n</head>\n<body>\n  \
         <script type=\"module\">\n    import init from \"./pkg/{crate_name}.js\";\n    init();\n  </script>\n</body>\n</html>\n"
    )
}
