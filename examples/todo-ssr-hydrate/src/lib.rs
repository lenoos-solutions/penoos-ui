//! Shared code of the todo example: the model, the view, and the browser entry point.
//!
//! The view is written once against `Renderer`. The server renders it with `penoos-ui-ssr`, and
//! the browser hydrates it with `penoos-ui-backend-web`. Adding a todo calls a server function.

use std::rc::Rc;

use penoos_ui_json::{Decode, DecodeError, Encode, Value};
use penoos_ui_macros::view;
use penoos_ui_reactive::Signal;
use penoos_ui_view::{Model, Renderer, Shared};

#[cfg(target_arch = "wasm32")]
mod client;
#[cfg(not(target_arch = "wasm32"))]
pub mod server;

/// The longest title a todo may have.
pub const MAX_TITLE_CHARS: usize = 200;

/// One todo item.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Todo {
    /// Unique id, assigned by the server.
    pub id: u32,
    /// What to do.
    pub title: String,
    /// Whether it is finished.
    pub done: bool,
}

impl Encode for Todo {
    fn encode(&self) -> Value {
        Value::object([
            ("id", Value::Number(f64::from(self.id))),
            ("title", Value::String(self.title.clone())),
            ("done", Value::Bool(self.done)),
        ])
    }
}

impl Decode for Todo {
    fn decode(value: &Value) -> Result<Self, DecodeError> {
        Ok(Self {
            id: u32::try_from(value.decode_field::<i64>("id")?)
                .map_err(|_| DecodeError::new("a u32 id", "an out-of-range number"))?,
            title: value.decode_field("title")?,
            done: value.decode_field("done")?,
        })
    }
}

/// Encodes a list of todos as a JSON array.
pub fn todos_to_value(todos: &[Todo]) -> Value {
    Value::Array(todos.iter().map(Encode::encode).collect())
}

/// Decodes a JSON array of todos. Items that do not decode are skipped.
pub fn todos_from_value(value: &Value) -> Vec<Todo> {
    value
        .as_array()
        .unwrap_or_default()
        .iter()
        .filter_map(|item| Todo::decode(item).ok())
        .collect()
}

/// What happens when the user adds a todo. The server render never runs it.
pub type AddAction = Rc<dyn Fn(String, Signal<Vec<Todo>>)>;

/// Runs a `view!` closure with `r`. The signature tells the compiler which renderer it builds for.
fn apply<R: Renderer>(r: &Shared<R>, view: impl FnOnce(&Shared<R>) -> R::Node) -> R::Node {
    view(r)
}

/// Builds the app. State is created here, so the server render and each client build get their own.
pub fn app<R: Renderer>(r: &Shared<R>, initial: Vec<Todo>, add: AddAction) -> R::Node {
    let todos = Signal::new(initial);
    let draft_text = Signal::new(String::new());
    let draft = Model::new(draft_text);
    let submit = move || {
        let title = draft_text.get();
        if title.trim().is_empty() {
            return;
        }
        add(title, todos);
        draft_text.set(String::new());
    };
    apply(
        r,
        view! {
            <main>
                <h1>"Todos"</h1>
                <form on:submit.prevent={submit}>
                    <input type="text" model:value={draft} aria-label="New todo" maxlength="200" />
                    <button type="submit">"Add"</button>
                </form>
                <ul aria-label="Todo list">
                    <For each={todos.get()} key={|todo: &Todo| todo.id} item="todo">
                        <li class:done={todo.done}>{todo.title.clone()}</li>
                    </For>
                </ul>
            </main>
        },
    )
}
