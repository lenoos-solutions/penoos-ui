//! A minimal HTTP/1.1 server on `std::net`, for development and small deployments.
//!
//! It reads one request per connection, calls the handler, writes the response, and closes.
//! Each connection runs on its own thread, up to a limit. Past the limit a connection gets a
//! `503` at once, so a burst cannot exhaust the machine. Reads time out, so a client that sends
//! a byte at a time cannot hold a slot forever. The core never depends on this adapter: any
//! HTTP framework can call [`ServerFns::handle`](crate::ServerFns::handle) instead.

use std::io::{self, Write};
use std::net::{SocketAddr, TcpListener, TcpStream};
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use crate::http::{Limits, Request, Response, read_request};

/// A request handler.
pub type Handler = Arc<dyn Fn(&Request) -> Response + Send + Sync>;

/// How the server limits its clients.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ServeOptions {
    /// Request size limits.
    pub limits: Limits,
    /// How long a read may wait for the next bytes.
    pub read_timeout: Duration,
    /// The most connections served at once.
    pub max_connections: usize,
}

impl Default for ServeOptions {
    fn default() -> Self {
        Self {
            limits: Limits::default(),
            read_timeout: Duration::from_secs(10),
            max_connections: 256,
        }
    }
}

/// A running server. Dropping it shuts it down.
pub struct Server {
    addr: SocketAddr,
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Server {
    /// Binds `addr` (use port 0 for any free port) and starts serving on a background thread.
    ///
    /// # Errors
    ///
    /// Returns the error from binding the socket.
    pub fn bind(addr: &str, options: ServeOptions, handler: Handler) -> io::Result<Self> {
        let listener = TcpListener::bind(addr)?;
        let addr = listener.local_addr()?;
        let stop = Arc::new(AtomicBool::new(false));
        let active = Arc::new(AtomicUsize::new(0));
        let flag = Arc::clone(&stop);
        let thread = thread::spawn(move || {
            for stream in listener.incoming() {
                if flag.load(Ordering::SeqCst) {
                    break;
                }
                let Ok(stream) = stream else { continue };
                if active.fetch_add(1, Ordering::SeqCst) >= options.max_connections {
                    active.fetch_sub(1, Ordering::SeqCst);
                    let _ = reject(stream);
                    continue;
                }
                let (handler, active) = (Arc::clone(&handler), Arc::clone(&active));
                thread::spawn(move || {
                    let _ = serve_connection(stream, &options, &handler);
                    active.fetch_sub(1, Ordering::SeqCst);
                });
            }
        });
        Ok(Self {
            addr,
            stop,
            thread: Some(thread),
        })
    }

    /// The address the server listens on.
    pub fn local_addr(&self) -> SocketAddr {
        self.addr
    }

    /// Stops accepting connections and waits for the accept loop to end. Connections that are
    /// already being served finish on their own threads.
    pub fn shutdown(mut self) {
        self.stop_now();
    }

    fn stop_now(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
        // `accept` blocks, so a connection to ourselves wakes the loop to see the flag.
        let _ = TcpStream::connect(self.addr);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        self.stop_now();
    }
}

fn reject(mut stream: TcpStream) -> io::Result<()> {
    Response::text(503, "server busy").write_to(&mut stream)
}

fn serve_connection(
    mut stream: TcpStream,
    options: &ServeOptions,
    handler: &Handler,
) -> io::Result<()> {
    stream.set_read_timeout(Some(options.read_timeout))?;
    stream.set_write_timeout(Some(options.read_timeout))?;
    let response = match read_request(&mut stream, &options.limits) {
        Ok(request) => match catch_unwind(AssertUnwindSafe(|| handler(&request))) {
            Ok(response) => response,
            Err(_) => Response::text(500, "internal error"),
        },
        Err(error) => Response::text(error.status(), "bad request"),
    };
    response.write_to(&mut stream)?;
    stream.flush()?;
    // A clean shutdown lets the client read everything we wrote before the socket closes.
    stream.shutdown(std::net::Shutdown::Write)
}
