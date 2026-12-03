//! A small blog built as static files. No page loads a script, so the site ships no wasm.

use penoos_ui_router::{Location, Resolution, RouteSpec, RouteTable};
use penoos_ui_ssg::{Output, Page, Params, Site, SsgError};
use penoos_ui_ssr::render_to_string;
use penoos_ui_view::{Renderer, Shared, append_child, create_element, create_text};

/// One post.
pub struct Post {
    /// The URL slug.
    pub slug: &'static str,
    /// The title.
    pub title: &'static str,
    /// The paragraphs of the body.
    pub body: &'static [&'static str],
}

/// The posts of the blog.
pub const POSTS: &[Post] = &[
    Post {
        slug: "hello-world",
        title: "Hello, world",
        body: &[
            "This page was rendered once, at build time.",
            "It ships no JavaScript and no wasm.",
        ],
    },
    Post {
        slug: "tips-and-tricks",
        title: "Tips & tricks <for builders>",
        body: &["Titles are escaped, so a title with <angle brackets> and & is safe."],
    },
];

fn routes() -> RouteTable<()> {
    let mut table = RouteTable::new();
    table
        .add(RouteSpec::new("/").name("home"))
        .expect("static route");
    table
        .add(RouteSpec::new("/about").name("about"))
        .expect("static route");
    table
        .add(RouteSpec::new("/posts/:slug").name("post"))
        .expect("dynamic route");
    table
}

fn element<R: Renderer>(r: &Shared<R>, tag: &str, text: &str) -> R::Node {
    let node = create_element(r, tag);
    append_child(r, &node, &create_text(r, text));
    node
}

fn page_for(table: &RouteTable<()>, location: &Location) -> Result<Page, String> {
    let Resolution::Found(found) = table.resolve(location) else {
        return Err(format!("no route for {}", location.path()));
    };
    let post = found
        .params
        .get("slug")
        .map(|slug| {
            POSTS
                .iter()
                .find(|p| p.slug == slug)
                .ok_or(format!("no post `{slug}`"))
        })
        .transpose()?;
    let rendered = render_to_string(|r| {
        let main = create_element(r, "main");
        match post {
            Some(post) => {
                append_child(r, &main, &element(r, "h1", post.title));
                for paragraph in post.body {
                    append_child(r, &main, &element(r, "p", paragraph));
                }
            }
            None if location.path() == "/" => {
                append_child(r, &main, &element(r, "h1", "The blog"));
                let list = create_element(r, "ul");
                for post in POSTS {
                    append_child(r, &list, &element(r, "li", post.title));
                }
                append_child(r, &main, &list);
            }
            None => append_child(r, &main, &element(r, "h1", "About")),
        }
        main
    });
    let title = post.map_or("The blog", |p| p.title);
    Ok(Page::new(title, &rendered.html))
}

/// Builds the whole site in memory.
///
/// # Errors
///
/// Returns the [`SsgError`] of the generator.
pub fn build_site() -> Result<Output, SsgError> {
    let table = routes();
    let pages: Vec<Params> = POSTS
        .iter()
        .map(|p| vec![("slug".to_owned(), p.slug.to_owned())])
        .collect();
    Site::new(&table, "https://blog.example.com")
        .stylesheet("/style.css")
        .paths("post", pages)
        .build(
            |location| page_for(&table, location),
            || Page::new("Not found", "<main><h1>Page not found</h1></main>"),
        )
}
