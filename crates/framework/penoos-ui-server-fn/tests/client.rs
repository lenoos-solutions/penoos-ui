//! The client call against a fake network and against the real server over TCP.

use std::future::Future;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::pin::Pin;
use std::sync::Arc;

use penoos_ui_json::{Value, parse};
use penoos_ui_platform::fake::FakeNetwork;
use penoos_ui_platform::{NetError, Network, Request as NetRequest, Response as NetResponse};
use penoos_ui_runtime::block_on;
use penoos_ui_server_fn::{
    CallError, Request, ServeOptions, Server, ServerFnError, ServerFns, call,
};

#[test]
fn a_successful_call_returns_the_ok_value_and_sends_json() {
    let net = FakeNetwork::new();
    net.enqueue(Ok(NetResponse {
        status: 200,
        body: r#"{"ok":{"id":7}}"#.into(),
    }));
    let value = block_on(call(
        &net,
        "/_fn/",
        "add",
        &parse(r#"{"title":"x"}"#).unwrap(),
    ))
    .unwrap();
    assert_eq!(value.get("id").and_then(Value::as_f64), Some(7.0));

    let sent = &net.sent()[0];
    assert_eq!(sent.url, "/_fn/add");
    assert_eq!(sent.body.as_deref(), Some(r#"{"title":"x"}"#));
    assert!(
        sent.headers
            .contains(&("content-type".to_owned(), "application/json".to_owned()))
    );
}

#[test]
fn server_errors_keep_their_status_code_and_message() {
    let net = FakeNetwork::new();
    net.enqueue(Ok(NetResponse {
        status: 403,
        body: r#"{"error":{"code":"forbidden","message":"not yours"}}"#.into(),
    }));
    let error = block_on(call(&net, "/_fn", "x", &Value::Null)).unwrap_err();
    assert_eq!(
        error,
        CallError::Server {
            status: 403,
            code: "forbidden".into(),
            message: "not yours".into()
        }
    );
}

#[test]
fn transport_failures_and_odd_responses_are_distinct_errors() {
    let net = FakeNetwork::new();
    net.enqueue(Err(NetError::Aborted));
    net.enqueue(Ok(NetResponse {
        status: 200,
        body: "<html>".into(),
    }));
    net.enqueue(Ok(NetResponse {
        status: 200,
        body: "{}".into(),
    }));
    net.enqueue(Ok(NetResponse {
        status: 502,
        body: "{}".into(),
    }));
    let run = || block_on(call(&net, "/_fn", "x", &Value::Null));
    assert_eq!(run().unwrap_err(), CallError::Transport(NetError::Aborted));
    assert_eq!(run().unwrap_err(), CallError::BadResponse);
    assert_eq!(run().unwrap_err(), CallError::BadResponse);
    assert_eq!(run().unwrap_err(), CallError::BadResponse);
    assert_eq!(
        block_on(call(&net, "/_fn", "x", &Value::Number(f64::NAN))).unwrap_err(),
        CallError::Encode(penoos_ui_json::EncodeError::NonFiniteNumber)
    );
}

/// A `Network` that talks to a local server over a plain TCP socket.
struct TcpNetwork {
    addr: std::net::SocketAddr,
}

impl Network for TcpNetwork {
    fn send<'a>(
        &'a self,
        request: NetRequest,
    ) -> Pin<Box<dyn Future<Output = Result<NetResponse, NetError>> + 'a>> {
        Box::pin(async move {
            let body = request.body.unwrap_or_default();
            let mut raw = format!("POST {} HTTP/1.1\r\nHost: {}\r\n", request.url, self.addr);
            for (name, value) in &request.headers {
                raw.push_str(&format!("{name}: {value}\r\n"));
            }
            raw.push_str(&format!("Content-Length: {}\r\n\r\n{body}", body.len()));
            let mut stream =
                TcpStream::connect(self.addr).map_err(|e| NetError::Transport(e.to_string()))?;
            stream
                .write_all(raw.as_bytes())
                .map_err(|e| NetError::Transport(e.to_string()))?;
            let mut text = String::new();
            stream
                .read_to_string(&mut text)
                .map_err(|e| NetError::Transport(e.to_string()))?;
            let status = text[9..12].parse().unwrap();
            let body = text
                .split_once("\r\n\r\n")
                .map(|(_, b)| b)
                .unwrap_or_default()
                .to_owned();
            Ok(NetResponse { status, body })
        })
    }
}

#[test]
fn the_client_talks_to_the_real_server() {
    let mut fns = ServerFns::new();
    fns.register("double", |_, v| {
        let n = v
            .as_f64()
            .ok_or_else(|| ServerFnError::BadRequest("send a number".into()))?;
        Ok(Value::Number(n * 2.0))
    })
    .unwrap();
    let handler = Arc::new(move |request: &Request| fns.handle(request));
    let server = Server::bind("127.0.0.1:0", ServeOptions::default(), handler).unwrap();
    let net = TcpNetwork {
        addr: server.local_addr(),
    };

    let ok = block_on(call(&net, "/_fn", "double", &Value::Number(21.0))).unwrap();
    assert_eq!(ok.as_f64(), Some(42.0));

    let error = block_on(call(&net, "/_fn", "double", &Value::String("x".into()))).unwrap_err();
    assert_eq!(
        error,
        CallError::Server {
            status: 400,
            code: "bad_request".into(),
            message: "send a number".into()
        }
    );
    let unknown = block_on(call(&net, "/_fn", "nope", &Value::Null)).unwrap_err();
    assert!(matches!(unknown, CallError::Server { status: 404, .. }));
}
