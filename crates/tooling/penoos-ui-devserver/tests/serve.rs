//! The dev server: static files, the reload client, the Host guard, and the reload event stream.

use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::thread;
use std::time::Duration;

use penoos_ui_devserver::hub::Hub;
use penoos_ui_devserver::server::{self, CLIENT_PATH, EVENTS_PATH};

fn site(name: &str) -> PathBuf {
    let base = std::env::temp_dir().join(format!("penoos-dev-serve-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(base.join("site")).unwrap();
    fs::write(base.join("secret.txt"), "outside the served folder").unwrap();
    fs::write(
        base.join("site/index.html"),
        "<html><body>hello</body></html>",
    )
    .unwrap();
    base
}

fn start(root: PathBuf, hub: Hub) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap().to_string();
    thread::spawn(move || server::serve(listener, root, hub));
    addr
}

fn request(addr: &str, raw: &str) -> String {
    let mut stream = TcpStream::connect(addr).unwrap();
    stream.write_all(raw.as_bytes()).unwrap();
    let mut response = String::new();
    stream.read_to_string(&mut response).unwrap();
    response
}

#[test]
fn serves_html_with_the_reload_client_injected() {
    let base = site("inject");
    let addr = start(base.join("site"), Hub::new());
    let response = request(&addr, "GET / HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n");
    assert!(response.starts_with("HTTP/1.1 200 OK"), "{response}");
    assert!(response.contains("text/html"));
    assert!(response.contains(&format!("<script src=\"{CLIENT_PATH}\"></script></body>")));
}

#[test]
fn refuses_paths_outside_the_served_folder() {
    let base = site("traversal");
    let addr = start(base.join("site"), Hub::new());
    let response = request(
        &addr,
        "GET /../secret.txt HTTP/1.1\r\nHost: localhost\r\n\r\n",
    );
    assert!(response.starts_with("HTTP/1.1 404"), "{response}");
    assert!(!response.contains("outside the served folder"));
}

#[test]
fn refuses_requests_for_another_host() {
    let base = site("host");
    let addr = start(base.join("site"), Hub::new());
    let response = request(&addr, "GET / HTTP/1.1\r\nHost: attacker.example\r\n\r\n");
    assert!(response.starts_with("HTTP/1.1 403"), "{response}");
}

#[test]
fn streams_a_reload_event_to_a_connected_browser() {
    let base = site("events");
    let hub = Hub::new();
    let addr = start(base.join("site"), hub.clone());
    let mut stream = TcpStream::connect(&addr).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(5)))
        .unwrap();
    stream
        .write_all(format!("GET {EVENTS_PATH} HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n").as_bytes())
        .unwrap();
    let mut reader = BufReader::new(stream);
    let mut line = String::new();
    // The server writes ": connected" after it subscribes, so the send below reaches this stream.
    loop {
        line.clear();
        reader.read_line(&mut line).unwrap();
        if line.starts_with(": connected") {
            break;
        }
    }
    assert_eq!(hub.send(&server::reload_frame()), 1);
    let mut saw_reload = false;
    while reader.read_line(&mut line).unwrap() > 0 {
        if line.trim() == "event: reload" {
            saw_reload = true;
            break;
        }
        line.clear();
    }
    assert!(saw_reload);
}
