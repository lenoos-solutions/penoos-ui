use std::future::Future;
use std::pin::Pin;

use penoos_ui_platform::{Method, NetError, Network, Request, Response};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::JsFuture;
use web_sys::{DomException, Headers, RequestInit};

/// [`Network`] backed by the browser `fetch` API.
#[derive(Debug, Clone, Copy, Default)]
pub struct FetchNetwork;

impl Network for FetchNetwork {
    fn send<'a>(
        &'a self,
        request: Request,
    ) -> Pin<Box<dyn Future<Output = Result<Response, NetError>> + 'a>> {
        Box::pin(send_fetch(request))
    }
}

async fn send_fetch(request: Request) -> Result<Response, NetError> {
    let headers = Headers::new().map_err(js_transport)?;
    for (name, value) in &request.headers {
        headers.append(name, value).map_err(js_transport)?;
    }

    let init = RequestInit::new();
    init.set_method(method_name(request.method));
    init.set_headers(&headers);
    if let Some(body) = &request.body {
        init.set_body(&JsValue::from_str(body));
    }

    let web_request =
        web_sys::Request::new_with_str_and_init(&request.url, &init).map_err(js_transport)?;
    let window = web_sys::window().ok_or_else(|| NetError::Transport("no window".into()))?;

    let response: web_sys::Response = JsFuture::from(window.fetch_with_request(&web_request))
        .await
        .map_err(js_error)?
        .dyn_into()
        .map_err(js_error)?;
    let text = JsFuture::from(response.text().map_err(js_error)?)
        .await
        .map_err(js_error)?;

    Ok(Response {
        status: response.status(),
        body: text.as_string().unwrap_or_default(),
    })
}

fn method_name(method: Method) -> &'static str {
    match method {
        Method::Get => "GET",
        Method::Post => "POST",
        Method::Put => "PUT",
        Method::Patch => "PATCH",
        Method::Delete => "DELETE",
    }
}

/// Maps a rejected `fetch` promise. An abort is reported as [`NetError::Aborted`].
fn js_error(error: JsValue) -> NetError {
    match error.dyn_ref::<DomException>() {
        Some(exception) if exception.name() == "AbortError" => NetError::Aborted,
        Some(exception) => NetError::Transport(exception.message()),
        None => NetError::Transport(error.as_string().unwrap_or_else(|| "fetch failed".into())),
    }
}

fn js_transport(error: JsValue) -> NetError {
    NetError::Transport(
        error
            .as_string()
            .unwrap_or_else(|| "invalid request".into()),
    )
}
