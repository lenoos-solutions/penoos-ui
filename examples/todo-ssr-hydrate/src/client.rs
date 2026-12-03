//! The browser side: read the server's data, hydrate, and call server functions.
#![cfg(target_arch = "wasm32")]

use std::cell::RefCell;
use std::rc::Rc;

use penoos_ui_backend_web::{Hydrated, Mode, View, hydrate, read_data};
use penoos_ui_json::{Decode, Value};
use penoos_ui_server_fn::call;
use penoos_ui_view::{Renderer, Shared};
use penoos_ui_web_api::FetchNetwork;
use wasm_bindgen::prelude::*;

use crate::{AddAction, Todo, app, todos_from_value};

thread_local! {
    // Keeps the hydrated view alive for the page lifetime, so its listeners stay attached.
    static APP: RefCell<Option<Hydrated>> = const { RefCell::new(None) };
}

/// The app with the todos the server embedded in the page.
struct TodoApp {
    initial: Vec<Todo>,
}

impl View for TodoApp {
    fn build<R: Renderer>(&self, r: &Shared<R>) -> R::Node {
        let add: AddAction = Rc::new(|title, todos| {
            wasm_bindgen_futures::spawn_local(async move {
                let input = Value::object([("title", Value::String(title))]);
                match call(&FetchNetwork, "/_fn", "add_todo", &input).await {
                    Ok(value) => {
                        if let Ok(todo) = Todo::decode(&value) {
                            todos.update(|list| list.push(todo));
                        }
                    }
                    Err(error) => web_sys::console::error_1(&error.to_string().into()),
                }
            });
        });
        app(r, self.initial.clone(), add)
    }
}

/// Browser entry point: hydrate `#app`, then mark it so tests can wait for it.
#[wasm_bindgen(start)]
pub fn start() {
    let document = web_sys::window()
        .and_then(|window| window.document())
        .expect("a browser document is available");
    let container = document
        .get_element_by_id("app")
        .expect("the server page has an #app element");
    let initial = read_data("todos")
        .map(|v| todos_from_value(&v))
        .unwrap_or_default();
    match hydrate(&container, &TodoApp { initial }, Mode::Production) {
        Ok(hydrated) => {
            let state = if hydrated.mismatch.is_none() {
                "true"
            } else {
                "client"
            };
            APP.with(|slot| *slot.borrow_mut() = Some(hydrated));
            container
                .set_attribute("data-hydrated", state)
                .expect("set_attribute: name is valid");
        }
        Err(mismatch) => web_sys::console::error_1(&mismatch.path.into()),
    }
}
