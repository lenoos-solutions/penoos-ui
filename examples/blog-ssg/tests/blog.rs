//! The Phase 7 gate for static output: the blog ships no wasm, and its pages are safe.

use penoos_ui_blog_ssg::{POSTS, build_site};

#[test]
fn the_blog_ships_no_script_and_no_wasm() {
    let site = build_site().unwrap();
    assert_eq!(
        site.files.len(),
        2 + POSTS.len() + 2,
        "home, about, posts, 404, sitemap"
    );
    for file in &site.files {
        assert!(
            !file.path.ends_with(".wasm") && !file.path.ends_with(".js"),
            "{}",
            file.path
        );
        if file.path.ends_with(".html") {
            assert!(
                !file.content.contains("<script"),
                "{} loads a script",
                file.path
            );
            assert!(!file.content.contains(".wasm"));
        }
    }
}

#[test]
fn pages_have_their_content_and_posts_are_escaped() {
    let site = build_site().unwrap();
    assert!(
        site.get("index.html")
            .unwrap()
            .content
            .contains("<li>Hello, world</li>")
    );
    let tips = &site
        .get("posts/tips-and-tricks/index.html")
        .unwrap()
        .content;
    assert!(
        tips.contains("<title>Tips &amp; tricks &lt;for builders&gt;</title>"),
        "{tips}"
    );
    assert!(tips.contains("<h1>Tips &amp; tricks &lt;for builders&gt;</h1>"));
    assert!(!tips.contains("<for builders>"));
    assert!(
        site.get("404.html")
            .unwrap()
            .content
            .contains("Page not found")
    );
}

#[test]
fn the_sitemap_lists_every_page_but_the_404() {
    let site = build_site().unwrap();
    let sitemap = &site.get("sitemap.xml").unwrap().content;
    for url in [
        "https://blog.example.com/",
        "https://blog.example.com/about",
        "https://blog.example.com/posts/hello-world",
        "https://blog.example.com/posts/tips-and-tricks",
    ] {
        assert!(sitemap.contains(&format!("<loc>{url}</loc>")), "{url}");
    }
    assert!(!sitemap.contains("404"));
}

#[test]
fn the_build_writes_to_disk() {
    let root = std::env::temp_dir().join(format!("penoos-blog-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&root);
    let count = build_site().unwrap().write_to(&root).unwrap();
    assert_eq!(count, 6);
    assert!(root.join("posts/hello-world/index.html").exists());
    std::fs::remove_dir_all(&root).unwrap();
}
