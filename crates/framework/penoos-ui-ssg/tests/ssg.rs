//! Static generation: files, sitemap, hydration choice, and path safety.

use std::fs;

use penoos_ui_router::{Location, Resolution, RouteSpec, RouteTable};
use penoos_ui_ssg::{Output, Page, Site, SsgError, hashed_name, output_path, xml_escape};
use penoos_ui_ssr::render_to_string;
use penoos_ui_view::{append_child, create_element, create_text};

fn blog() -> RouteTable<()> {
    let mut table = RouteTable::<()>::new();
    for (path, name) in [("/", "home"), ("/about", "about"), ("/blog", "blog")] {
        table.add(RouteSpec::new(path).name(name)).unwrap();
    }
    table
        .add(RouteSpec::new("/blog/:slug").name("post"))
        .unwrap();
    table.add(RouteSpec::new("/files/*.pdf")).unwrap();
    table
}

fn posts(slugs: &[&str]) -> Vec<Vec<(String, String)>> {
    slugs
        .iter()
        .map(|s| vec![("slug".to_owned(), (*s).to_owned())])
        .collect()
}

fn render(table: &RouteTable<()>) -> impl Fn(&Location) -> Result<Page, String> + '_ {
    move |location| {
        let Resolution::Found(found) = table.resolve(location) else {
            return Err(format!("no route for {}", location.path()));
        };
        let heading = found
            .params
            .get("slug")
            .unwrap_or(location.path())
            .to_owned();
        let rendered = render_to_string(|r| {
            let h1 = create_element(r, "h1");
            append_child(r, &h1, &create_text(r, &heading));
            h1
        });
        Ok(Page::new(&heading, &rendered.html))
    }
}

fn not_found() -> Page {
    Page::new("Not found", "<h1>404</h1>")
}

#[test]
fn static_routes_and_dynamic_pages_are_listed_in_order() {
    let table = blog();
    let site = Site::new(&table, "https://example.com").paths("post", posts(&["hello", "world"]));
    assert_eq!(
        site.urls().unwrap(),
        ["/", "/about", "/blog", "/blog/hello", "/blog/world"],
        "static routes first, a glob route is not enumerable, then the dynamic pages"
    );
}

#[test]
fn the_build_writes_one_index_per_page_plus_404_and_a_sitemap() {
    let table = blog();
    let output = Site::new(&table, "https://example.com")
        .paths("post", posts(&["hello"]))
        .build(render(&table), not_found)
        .unwrap();
    let paths: Vec<_> = output.files.iter().map(|f| f.path.as_str()).collect();
    assert_eq!(
        paths,
        [
            "index.html",
            "about/index.html",
            "blog/index.html",
            "blog/hello/index.html",
            "404.html",
            "sitemap.xml"
        ]
    );
    let hello = &output.get("blog/hello/index.html").unwrap().content;
    assert!(hello.starts_with("<!DOCTYPE html>") && hello.contains("<title>hello</title>"));
    assert!(hello.contains("<div id=\"app\"><h1>hello</h1></div>"));
    assert!(
        output
            .get("404.html")
            .unwrap()
            .content
            .contains("<h1>404</h1>")
    );
}

#[test]
fn pages_without_hydration_ship_no_script_so_the_site_has_no_wasm() {
    let table = blog();
    let output = Site::new(&table, "https://example.com")
        .script("/app.js")
        .stylesheet("/style.css")
        .paths("post", posts(&["a", "b"]))
        .build(render(&table), not_found)
        .unwrap();
    for file in output.files.iter().filter(|f| f.path.ends_with(".html")) {
        assert!(
            !file.content.contains("<script"),
            "{} must have no script",
            file.path
        );
        assert!(file.content.contains("href=\"/style.css\""));
    }
    assert!(
        output
            .files
            .iter()
            .all(|f| !f.path.ends_with(".wasm") && !f.path.ends_with(".js"))
    );
}

#[test]
fn a_page_can_opt_in_to_hydration_and_out_of_the_sitemap() {
    let table = blog();
    let output = Site::new(&table, "https://example.com")
        .script("/app.js")
        .build(
            |location| {
                let page = Page::new("t", "<p>x</p>");
                Ok(match location.path() {
                    "/about" => page.hydrate(),
                    "/blog" => page.hidden(),
                    _ => page,
                })
            },
            not_found,
        )
        .unwrap();
    assert!(
        output
            .get("about/index.html")
            .unwrap()
            .content
            .contains("<script type=\"module\" src=\"/app.js\"></script>")
    );
    assert!(
        !output
            .get("index.html")
            .unwrap()
            .content
            .contains("<script")
    );
    let sitemap = &output.get("sitemap.xml").unwrap().content;
    assert!(sitemap.contains("<loc>https://example.com/about</loc>"));
    assert!(
        !sitemap.contains("/blog</loc>"),
        "a hidden page is not listed"
    );
    assert!(!sitemap.contains("404"));
}

#[test]
fn the_sitemap_is_well_formed_and_escaped() {
    let table = blog();
    let output = Site::new(&table, "https://example.com/")
        .paths("post", posts(&["a&b", "x<y"]))
        .build(render(&table), not_found)
        .unwrap();
    let sitemap = &output.get("sitemap.xml").unwrap().content;
    assert!(sitemap.starts_with("<?xml version=\"1.0\" encoding=\"UTF-8\"?>"));
    assert!(
        sitemap.contains("<loc>https://example.com/blog/a%26b</loc>"),
        "{sitemap}"
    );
    assert!(sitemap.contains("x%3Cy"));
    assert!(!sitemap.contains("a&b") && !sitemap.contains("x<y"));
    assert_eq!(
        sitemap.matches("<url>").count(),
        sitemap.matches("</url>").count()
    );
    assert_eq!(
        xml_escape("a&b<c>\"d\"'e'"),
        "a&amp;b&lt;c&gt;&quot;d&quot;&apos;e&apos;"
    );
}

#[test]
fn unsafe_segments_cannot_escape_the_output_folder() {
    for bad in [
        "/a/../b",
        "/.hidden",
        "/a%2Fb",
        "/a%5Cb",
        "/%2e%2e/x",
        "/c:/x",
        "/a%00b",
        "/a%0Ab",
    ] {
        let location = Location::parse(bad);
        // `Location::parse` keeps `..` as a segment, and decoding reveals the rest.
        assert!(
            matches!(output_path(&location), Err(SsgError::UnsafePath(_))),
            "{bad} must be refused, got {:?}",
            output_path(&location)
        );
    }
    assert_eq!(output_path(&Location::parse("/")).unwrap(), "index.html");
    assert_eq!(
        output_path(&Location::parse("/a/b/")).unwrap(),
        "a/b/index.html"
    );
    assert_eq!(
        output_path(&Location::parse("/caf%C3%A9")).unwrap(),
        "café/index.html"
    );

    let table = blog();
    let error = Site::new(&table, "https://example.com")
        .paths("post", posts(&["../../etc"]))
        .build(render(&table), not_found)
        .unwrap_err();
    assert!(
        matches!(error, SsgError::UnsafePath(_) | SsgError::Url(_)),
        "{error}"
    );
}

#[test]
fn duplicate_pages_and_bad_routes_are_errors() {
    let table = blog();
    let duplicate = Site::new(&table, "https://example.com")
        .paths("post", posts(&["same", "same"]))
        .build(render(&table), not_found)
        .unwrap_err();
    assert_eq!(
        duplicate,
        SsgError::Duplicate("blog/same/index.html".into())
    );

    let unknown = Site::new(&table, "https://example.com")
        .paths("nope", posts(&["x"]))
        .urls()
        .unwrap_err();
    assert!(matches!(unknown, SsgError::Url(_)));
    let missing_param = Site::new(&table, "https://example.com")
        .paths("post", vec![vec![]])
        .urls()
        .unwrap_err();
    assert!(matches!(missing_param, SsgError::Url(m) if m.contains("slug")));

    let failed = Site::new(&table, "https://example.com")
        .build(|_| Err("database is down".to_owned()), not_found)
        .unwrap_err();
    assert_eq!(failed, SsgError::Render("database is down".into()));
}

#[test]
fn a_bad_language_or_script_url_is_refused() {
    let table = blog();
    let error = Site::new(&table, "https://example.com")
        .lang("en\"><x")
        .build(render(&table), not_found)
        .unwrap_err();
    assert!(matches!(error, SsgError::Document(_)));
    let error = Site::new(&table, "https://example.com")
        .script("javascript:alert(1)")
        .build(|_| Ok(Page::new("t", "x").hydrate()), not_found)
        .unwrap_err();
    assert!(matches!(error, SsgError::Document(_)));
}

#[test]
fn files_are_written_under_the_output_folder_only() {
    let table = blog();
    let output = Site::new(&table, "https://example.com")
        .paths("post", posts(&["hello"]))
        .build(render(&table), not_found)
        .unwrap();
    let root = std::env::temp_dir().join(format!("penoos-ssg-{}", std::process::id()));
    let _ = fs::remove_dir_all(&root);
    assert_eq!(output.write_to(&root).unwrap(), 6);
    assert!(
        fs::read_to_string(root.join("blog/hello/index.html"))
            .unwrap()
            .contains("<h1>hello</h1>")
    );
    assert!(root.join("sitemap.xml").exists());

    let evil = Output {
        files: vec![penoos_ui_ssg::OutputFile {
            path: "../escape.txt".into(),
            content: "x".into(),
        }],
    };
    assert!(matches!(evil.write_to(&root), Err(SsgError::UnsafePath(_))));
    let absolute = Output {
        files: vec![penoos_ui_ssg::OutputFile {
            path: "/tmp/escape.txt".into(),
            content: "x".into(),
        }],
    };
    assert!(matches!(
        absolute.write_to(&root),
        Err(SsgError::UnsafePath(_))
    ));
    assert!(!root.parent().unwrap().join("escape.txt").exists());
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn hashed_names_change_with_the_content_and_keep_the_extension() {
    let a = hashed_name("app.js", b"one");
    let b = hashed_name("app.js", b"two");
    assert_ne!(a, b);
    assert_eq!(
        a,
        hashed_name("app.js", b"one"),
        "the same bytes give the same name"
    );
    assert!(a.starts_with("app.") && a.ends_with(".js") && a.len() == "app..js".len() + 8);
    assert!(hashed_name("LICENSE", b"x").starts_with("LICENSE."));
    assert!(hashed_name("a.b.css", b"x").ends_with(".css"));
}
