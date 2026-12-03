//! Writes the blog to `dist/`: `blog-ssg [output-folder]`.

use std::path::Path;
use std::process::ExitCode;

fn main() -> ExitCode {
    let folder = std::env::args().nth(1).unwrap_or_else(|| "dist".to_owned());
    match penoos_ui_blog_ssg::build_site().and_then(|site| site.write_to(Path::new(&folder))) {
        Ok(count) => {
            println!("wrote {count} files to {folder}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}
