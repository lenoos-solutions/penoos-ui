//! The server side: the page, the server functions, and static files.
#![cfg(not(target_arch = "wasm32"))]

use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::{Arc, Mutex};

use penoos_ui_json::Value;
use penoos_ui_server_fn::{Handler, Request, Response, ServerFnError, ServerFns};
use penoos_ui_ssr::{Document, render_to_string};

use crate::{AddAction, MAX_TITLE_CHARS, Todo, app, todos_to_value};

/// The todos, shared by every request.
#[derive(Default)]
pub struct State {
    todos: Mutex<Vec<Todo>>,
}

impl State {
    /// A state with a few todos, so a first page is not empty.
    pub fn seeded() -> Self {
        let titles = ["Read the architecture drafts", "Hydrate this page"];
        let todos = titles
            .iter()
            .zip(1..)
            .map(|(title, id)| Todo {
                id,
                title: (*title).to_owned(),
                done: false,
            })
            .collect();
        Self {
            todos: Mutex::new(todos),
        }
    }

    /// A copy of the current list.
    pub fn list(&self) -> Vec<Todo> {
        self.todos
            .lock()
            .expect("the todo lock is not poisoned")
            .clone()
    }

    fn add(&self, title: &str) -> Result<Todo, ServerFnError> {
        let title = title.trim();
        if title.is_empty() {
            return Err(ServerFnError::BadRequest("a todo needs a title".into()));
        }
        if title.chars().count() > MAX_TITLE_CHARS {
            return Err(ServerFnError::BadRequest(format!(
                "a title may have at most {MAX_TITLE_CHARS} characters"
            )));
        }
        let mut todos = self.todos.lock().expect("the todo lock is not poisoned");
        let id = todos.iter().map(|t| t.id).max().unwrap_or(0) + 1;
        let todo = Todo {
            id,
            title: title.to_owned(),
            done: false,
        };
        todos.push(todo.clone());
        Ok(todo)
    }
}

/// The server functions: `list_todos` and `add_todo`.
pub fn server_fns(state: &Arc<State>) -> ServerFns {
    let mut fns = ServerFns::new().logger(|line| eprintln!("[server-fn] {line}"));
    let list = Arc::clone(state);
    fns.register("list_todos", move |_, _| Ok(todos_to_value(&list.list())))
        .expect("the name is valid");
    let add = Arc::clone(state);
    fns.register_typed("add_todo", move |_, input: AddInput| add.add(&input.title))
        .expect("the name is valid");
    fns
}

/// The input of `add_todo`.
struct AddInput {
    title: String,
}

impl penoos_ui_json::Decode for AddInput {
    fn decode(value: &Value) -> Result<Self, penoos_ui_json::DecodeError> {
        Ok(Self {
            title: value.decode_field("title")?,
        })
    }
}

/// The content security policy of the page: only our own origin, and wasm for the app.
const CSP: &str = "default-src 'self'; script-src 'self' 'wasm-unsafe-eval'; \
                   style-src 'self'; connect-src 'self'; base-uri 'none'; form-action 'self'; \
                   frame-ancestors 'none'";

/// Renders the page for the current todos.
pub fn page(state: &State) -> Response {
    let todos = state.list();
    // The server never runs the add action.
    let add: AddAction = Rc::new(|_, _| {});
    let rendered = render_to_string(|r| app(r, todos.clone(), Rc::clone(&add)));
    let document = Document::new()
        .title("Todos")
        .module_script("/init.js")
        .data("todos", todos_to_value(&todos));
    match document.render(&rendered.html) {
        Ok(html) => Response::html(200, &html).with_header("content-security-policy", CSP),
        Err(error) => Response::text(500, &format!("cannot render the page: {error}")),
    }
}

/// The content type for a file extension.
fn content_type(path: &Path) -> &'static str {
    match path.extension().and_then(|e| e.to_str()) {
        Some("js" | "mjs") => "text/javascript; charset=utf-8",
        Some("wasm") => "application/wasm",
        Some("css") => "text/css; charset=utf-8",
        Some("html") => "text/html; charset=utf-8",
        Some("json") => "application/json",
        _ => "application/octet-stream",
    }
}

/// Serves `request_path` from `root`, or `None` when it is not a plain file inside `root`.
///
/// The path must be made of ordinary names. Anything with `..`, a backslash, a NUL, a hidden
/// name, or a percent escape is refused, so the request cannot leave `root`.
pub fn static_file(root: &Path, request_path: &str) -> Option<Response> {
    let relative = request_path.strip_prefix('/')?;
    let ordinary = !relative.is_empty()
        && relative.split('/').all(|part| {
            !part.is_empty() && !part.starts_with('.') && !part.contains(['\\', '\0', '%', ':'])
        });
    if !ordinary {
        return None;
    }
    let full: PathBuf = root.join(relative);
    // Resolve symlinks and check the result is still under the root.
    let canonical = full.canonicalize().ok()?;
    if !canonical.starts_with(root.canonicalize().ok()?) || !canonical.is_file() {
        return None;
    }
    let bytes = std::fs::read(&canonical).ok()?;
    Some(Response::new(200, content_type(&canonical), bytes))
}

/// The whole app: server functions, the page, and static files from `static_dir`.
pub fn handler(state: Arc<State>, static_dir: Option<PathBuf>) -> Handler {
    let fns = server_fns(&state);
    Arc::new(move |request: &Request| {
        if fns.owns(&request.path) {
            return fns.handle(request);
        }
        if request.method != "GET" {
            return Response::text(405, "method not allowed").with_header("allow", "GET");
        }
        if request.path == "/" {
            return page(&state);
        }
        // The example has no icon. An empty answer keeps the browser console free of 404s.
        if request.path == "/favicon.ico" {
            return Response::new(204, "image/x-icon", Vec::new());
        }
        static_dir
            .as_deref()
            .and_then(|root| static_file(root, &request.path))
            .unwrap_or_else(|| Response::text(404, "not found"))
    })
}
