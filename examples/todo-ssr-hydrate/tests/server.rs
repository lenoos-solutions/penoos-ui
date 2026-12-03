//! The todo server in-process: the page, server functions, and static files.
#![cfg(not(target_arch = "wasm32"))]

use std::sync::Arc;

use penoos_ui_json::{Value, parse};
use penoos_ui_server_fn::Request;
use penoos_ui_todo_ssr_hydrate::server::{State, handler, page, static_file};
use penoos_ui_todo_ssr_hydrate::{Todo, todos_from_value, todos_to_value};

fn body(response: &penoos_ui_server_fn::Response) -> String {
    String::from_utf8(response.body.clone()).unwrap()
}

fn call(state: &Arc<State>, name: &str, json: &str) -> penoos_ui_server_fn::Response {
    handler(Arc::clone(state), None)(
        &Request::new("POST", &format!("/_fn/{name}"))
            .header("content-type", "application/json")
            .header("host", "app.test")
            .body(json.as_bytes()),
    )
}

#[test]
fn the_page_has_the_todos_the_data_and_a_strict_csp() {
    let state = State::seeded();
    let response = page(&state);
    let html = body(&response);
    assert_eq!(response.status, 200);
    assert!(html.contains("<li>Read the architecture drafts</li>"));
    assert!(html.contains("<li>Hydrate this page</li>"));
    assert!(html.contains("id=\"penoos-data\""));
    assert!(html.contains("<script type=\"module\" src=\"/init.js\"></script>"));
    let csp = response.get("content-security-policy").unwrap();
    assert!(csp.contains("script-src 'self'") && !csp.contains("unsafe-inline"));
    assert!(csp.contains("frame-ancestors 'none'"));
}

#[test]
fn embedded_data_matches_the_rendered_list() {
    let html = body(&page(&State::seeded()));
    let start = html.find("id=\"penoos-data\">").unwrap() + "id=\"penoos-data\">".len();
    let end = html[start..].find("</script>").unwrap() + start;
    let data = parse(&html[start..end]).unwrap();
    let todos = todos_from_value(data.get("todos").unwrap());
    assert_eq!(todos.len(), 2);
    assert_eq!(todos[0].title, "Read the architecture drafts");
}

#[test]
fn adding_a_todo_updates_the_list_and_the_next_page() {
    let state = Arc::new(State::seeded());
    let added = call(&state, "add_todo", r#"{"title":"  Write tests  "}"#);
    assert_eq!(added.status, 200, "{}", body(&added));
    let value = parse(&body(&added)).unwrap();
    let todo = value.get("ok").unwrap();
    assert_eq!(
        todo.get("title").and_then(Value::as_str),
        Some("Write tests")
    );
    assert_eq!(todo.get("id").and_then(Value::as_f64), Some(3.0));

    let listed = call(&state, "list_todos", "null");
    let items = todos_from_value(parse(&body(&listed)).unwrap().get("ok").unwrap());
    assert_eq!(items.len(), 3);
    assert!(body(&page(&state)).contains("<li>Write tests</li>"));
}

#[test]
fn titles_are_validated_and_escaped_in_the_page() {
    let state = Arc::new(State::seeded());
    assert_eq!(call(&state, "add_todo", r#"{"title":"   "}"#).status, 400);
    assert_eq!(call(&state, "add_todo", r#"{}"#).status, 400);
    let long = format!(r#"{{"title":"{}"}}"#, "x".repeat(201));
    assert_eq!(call(&state, "add_todo", &long).status, 400);
    assert_eq!(state.list().len(), 2, "rejected input changes nothing");

    let hostile = r#"{"title":"<img src=x onerror=alert(1)>"}"#;
    assert_eq!(call(&state, "add_todo", hostile).status, 200);
    let html = body(&page(&state));
    assert!(html.contains("&lt;img src=x onerror=alert(1)&gt;"));
    assert!(!html.contains("<img"));
}

#[test]
fn only_get_pages_and_post_functions_are_served() {
    let state = Arc::new(State::seeded());
    let app = handler(Arc::clone(&state), None);
    assert_eq!(app(&Request::new("GET", "/")).status, 200);
    assert_eq!(app(&Request::new("POST", "/")).status, 405);
    assert_eq!(app(&Request::new("GET", "/missing")).status, 404);
    assert_eq!(app(&Request::new("GET", "/_fn/list_todos")).status, 405);
    let cross = Request::new("POST", "/_fn/add_todo")
        .header("content-type", "application/json")
        .header("host", "app.test")
        .header("origin", "https://evil.test")
        .body(br#"{"title":"x"}"#);
    assert_eq!(app(&cross).status, 403);
    assert_eq!(state.list().len(), 2, "a cross-origin call changes nothing");
}

#[test]
fn static_files_cannot_escape_their_directory() {
    let root = std::env::temp_dir().join(format!("penoos-static-{}", std::process::id()));
    std::fs::create_dir_all(root.join("pkg")).unwrap();
    std::fs::write(root.join("init.js"), "export {}").unwrap();
    std::fs::write(root.join("pkg/app.wasm"), [0, 97, 115, 109]).unwrap();
    std::fs::write(root.join(".secret"), "hidden").unwrap();
    let outside = root.parent().unwrap().join("penoos-outside.txt");
    std::fs::write(&outside, "outside").unwrap();

    let js = static_file(&root, "/init.js").unwrap();
    assert_eq!(
        js.get("content-type"),
        Some("text/javascript; charset=utf-8")
    );
    assert_eq!(
        static_file(&root, "/pkg/app.wasm")
            .unwrap()
            .get("content-type"),
        Some("application/wasm")
    );

    for bad in [
        "/",
        "/..",
        "/../penoos-outside.txt",
        "/pkg/../init.js",
        "/.secret",
        "/%2e%2e/x",
        "/pkg",
        "/missing.js",
        "//init.js",
        "/pkg\\app.wasm",
        "/c:/windows",
    ] {
        assert!(
            static_file(&root, bad).is_none(),
            "{bad} must not be served"
        );
    }
    std::fs::remove_dir_all(&root).unwrap();
    std::fs::remove_file(outside).unwrap();
}

#[test]
fn todos_survive_the_json_round_trip() {
    let todos = vec![
        Todo {
            id: 1,
            title: "a \"quoted\" <b>".into(),
            done: true,
        },
        Todo {
            id: 2,
            title: "ü".into(),
            done: false,
        },
    ];
    assert_eq!(todos_from_value(&todos_to_value(&todos)), todos);
    assert!(todos_from_value(&Value::Null).is_empty());
}
