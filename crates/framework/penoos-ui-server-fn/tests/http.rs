//! The HTTP parser and the TCP server, including hostile input.

use std::io::{Cursor, Read, Write};
use std::net::TcpStream;
use std::sync::Arc;
use std::time::{Duration, Instant};

use penoos_ui_server_fn::{
    Limits, ParseError, Request, Response, ServeOptions, Server, ServerFns, read_request,
};

fn parse(raw: &str) -> Result<Request, ParseError> {
    read_request(
        &mut Cursor::new(raw.as_bytes().to_vec()),
        &Limits::default(),
    )
}

#[test]
fn a_well_formed_request_is_parsed() {
    let request = parse(
        "POST /_fn/echo?x=1 HTTP/1.1\r\nHost: app.test\r\nContent-Type: application/json\r\n\
         Content-Length: 7\r\n\r\n{\"n\":1}",
    )
    .unwrap();
    assert_eq!(request.method, "POST");
    assert_eq!(request.path, "/_fn/echo");
    assert_eq!(request.query, "x=1");
    assert_eq!(request.get("HOST"), Some("app.test"));
    assert_eq!(request.body, b"{\"n\":1}");
}

#[test]
fn smuggling_and_malformed_requests_are_refused() {
    let cases: &[(&str, u16)] = &[
        ("GET / HTTP/1.1\r\nTransfer-Encoding: chunked\r\n\r\n", 501),
        (
            "POST / HTTP/1.1\r\nContent-Length: 1\r\nContent-Length: 1\r\n\r\nx",
            400,
        ),
        ("POST / HTTP/1.1\r\nContent-Length: -1\r\n\r\n", 400),
        ("POST / HTTP/1.1\r\nContent-Length: +1\r\n\r\nx", 400),
        ("POST / HTTP/1.1\r\nContent-Length: 1\r\n\r\nxx", 400),
        ("GET / HTTP/2.0\r\n\r\n", 400),
        ("get / HTTP/1.1\r\n\r\n", 400),
        ("GET http://evil/ HTTP/1.1\r\n\r\n", 400),
        ("GET /a b HTTP/1.1\r\n\r\n", 400),
        ("GET / HTTP/1.1\nHost: a\n\n", 400),
        ("GET / HTTP/1.1\r\nHost: a\rX: b\r\n\r\n", 400),
        ("GET / HTTP/1.1\r\nBad Header: x\r\n\r\n", 400),
        ("GET / HTTP/1.1\r\nNoColon\r\n\r\n", 400),
        ("GET / HTTP/1.1\r\nX: a\x01b\r\n\r\n", 400),
        ("GET /\r\n\r\n", 400),
        ("", 400),
        ("GET / HTTP/1.1\r\nHost: a", 400),
    ];
    for (raw, status) in cases {
        let error = parse(raw).expect_err(raw);
        assert_eq!(error.status(), *status, "{raw:?} gave {error}");
    }
}

#[test]
fn limits_are_enforced_before_memory_is_spent() {
    let limits = Limits {
        max_header_bytes: 256,
        max_body_bytes: 8,
        max_headers: 3,
    };
    let run = |raw: String| read_request(&mut Cursor::new(raw.into_bytes()), &limits);

    let huge_header = format!("GET / HTTP/1.1\r\nX: {}\r\n\r\n", "a".repeat(1000));
    assert_eq!(run(huge_header).unwrap_err(), ParseError::HeadersTooLarge);

    let many = "GET / HTTP/1.1\r\nA: 1\r\nB: 2\r\nC: 3\r\nD: 4\r\n\r\n".to_owned();
    assert_eq!(run(many).unwrap_err(), ParseError::HeadersTooLarge);

    let body = "POST / HTTP/1.1\r\nContent-Length: 9\r\n\r\n123456789".to_owned();
    assert_eq!(run(body).unwrap_err(), ParseError::BodyTooLarge);

    let endless = "GET / HTTP/1.1\r\n".to_owned() + &"X: y\r\n".repeat(1000);
    assert_eq!(run(endless).unwrap_err(), ParseError::HeadersTooLarge);
}

#[test]
fn a_short_body_is_incomplete_and_random_bytes_never_panic() {
    assert_eq!(
        parse("POST / HTTP/1.1\r\nContent-Length: 10\r\n\r\nabc").unwrap_err(),
        ParseError::Incomplete
    );
    let mut seed = 0x2545_f491_4f6c_dd1du64;
    for _ in 0..2000 {
        let mut bytes = Vec::new();
        for _ in 0..(seed % 200) {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            bytes.push(seed as u8);
        }
        let _ = read_request(&mut Cursor::new(bytes), &Limits::default());
    }
}

#[test]
fn responses_get_security_headers_and_cannot_split() {
    let response = Response::html(200, "<p>x</p>")
        .with_header("x-custom", "ok")
        .with_header("x-evil", "a\r\nset-cookie: pwned=1")
        .with_header("bad:name", "v")
        .with_header("x-frame-options", "SAMEORIGIN");
    let mut out = Vec::new();
    response.write_to(&mut out).unwrap();
    let text = String::from_utf8(out).unwrap();
    assert!(text.starts_with("HTTP/1.1 200 OK\r\n"));
    assert!(text.contains("x-content-type-options: nosniff\r\n"));
    assert!(text.contains("x-frame-options: SAMEORIGIN\r\n"));
    assert!(!text.contains("DENY"), "a handler's own value wins");
    assert!(!text.contains("pwned") && !text.contains("bad:name"));
    assert!(text.contains("content-length: 8\r\nconnection: close\r\n\r\n<p>x</p>"));
}

/// Sends raw bytes and reads the whole response.
fn exchange(server: &Server, raw: &[u8]) -> String {
    let mut stream = TcpStream::connect(server.local_addr()).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    stream.write_all(raw).unwrap();
    let mut out = String::new();
    let _ = stream.read_to_string(&mut out);
    out
}

fn start(options: ServeOptions) -> Server {
    let mut fns = ServerFns::new();
    fns.register("echo", |_, v| Ok(v.clone())).unwrap();
    fns.register("panic", |_, _| panic!("boom")).unwrap();
    let handler = Arc::new(move |request: &Request| {
        if fns.owns(&request.path) {
            fns.handle(request)
        } else if request.path == "/crash" {
            panic!("handler crash");
        } else if request.path == "/" {
            Response::html(200, "<h1>home</h1>")
        } else {
            Response::text(404, "not found")
        }
    });
    Server::bind("127.0.0.1:0", options, handler).unwrap()
}

#[test]
fn the_server_serves_pages_and_server_functions_over_tcp() {
    let server = start(ServeOptions::default());

    let page = exchange(&server, b"GET / HTTP/1.1\r\nHost: x\r\n\r\n");
    assert!(page.starts_with("HTTP/1.1 200 OK\r\n"), "{page}");
    assert!(page.ends_with("<h1>home</h1>"));

    let call = exchange(
        &server,
        b"POST /_fn/echo HTTP/1.1\r\nHost: x\r\nContent-Type: application/json\r\n\
          Content-Length: 9\r\n\r\n{\"a\":[1]}",
    );
    assert!(call.starts_with("HTTP/1.1 200 OK\r\n"), "{call}");
    assert!(call.ends_with("{\"ok\":{\"a\":[1]}}"));
    assert!(call.contains("cache-control: no-store"));

    let missing = exchange(&server, b"GET /nope HTTP/1.1\r\n\r\n");
    assert!(missing.starts_with("HTTP/1.1 404 Not Found\r\n"));
    server.shutdown();
}

#[test]
fn the_server_survives_bad_requests_and_handler_panics() {
    let server = start(ServeOptions::default());
    let bad = exchange(&server, b"NOT HTTP AT ALL\r\n\r\n");
    assert!(bad.starts_with("HTTP/1.1 400 Bad Request\r\n"), "{bad}");

    let crash = exchange(&server, b"GET /crash HTTP/1.1\r\n\r\n");
    assert!(crash.starts_with("HTTP/1.1 500 "), "{crash}");

    let panics = exchange(
        &server,
        b"POST /_fn/panic HTTP/1.1\r\nContent-Type: application/json\r\nContent-Length: 2\r\n\r\n{}",
    );
    assert!(panics.starts_with("HTTP/1.1 500 "));
    assert!(!panics.contains("boom"));

    let still_up = exchange(&server, b"GET / HTTP/1.1\r\n\r\n");
    assert!(still_up.starts_with("HTTP/1.1 200 OK\r\n"));
}

#[test]
fn a_slow_client_is_cut_off_by_the_read_timeout() {
    let server = start(ServeOptions {
        read_timeout: Duration::from_millis(200),
        ..ServeOptions::default()
    });
    let started = Instant::now();
    let reply = exchange(&server, b"GET / HTT");
    assert!(reply.starts_with("HTTP/1.1 408 "), "{reply}");
    assert!(started.elapsed() < Duration::from_secs(3));
}

#[test]
fn connections_past_the_limit_get_503() {
    let server = start(ServeOptions {
        max_connections: 1,
        read_timeout: Duration::from_secs(5),
        ..ServeOptions::default()
    });
    // The first connection holds the only slot by sending nothing.
    let _holder = TcpStream::connect(server.local_addr()).unwrap();
    std::thread::sleep(Duration::from_millis(100));
    let reply = exchange(&server, b"GET / HTTP/1.1\r\n\r\n");
    assert!(reply.starts_with("HTTP/1.1 503 "), "{reply}");
}
