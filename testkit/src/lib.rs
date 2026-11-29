//! Helpers used by course tests: count heap allocations made by the code under test.

use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

thread_local! {
    static COUNT: Cell<usize> = const { Cell::new(0) };
}

/// Allocator that counts allocations per thread, so parallel tests don't mix counts.
pub struct CountingAlloc;

// SAFETY: every call is forwarded unchanged to the system allocator.
unsafe impl GlobalAlloc for CountingAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        let _ = COUNT.try_with(|c| c.set(c.get() + 1));
        // SAFETY: same contract as this function's caller.
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: same contract as this function's caller.
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        let _ = COUNT.try_with(|c| c.set(c.get() + 1));
        // SAFETY: same contract as this function's caller.
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

/// Put `testkit::install_counting_allocator!();` at the top of a test file.
#[macro_export]
macro_rules! install_counting_allocator {
    () => {
        #[global_allocator]
        static COURSE_ALLOC: $crate::CountingAlloc = $crate::CountingAlloc;
    };
}

/// Runs `f` and returns its result plus how many heap allocations it made on this thread.
/// Only meaningful in a test binary that installed the counting allocator.
pub fn count_allocs<T>(f: impl FnOnce() -> T) -> (T, usize) {
    let before = COUNT.with(Cell::get);
    let out = f();
    let after = COUNT.with(Cell::get);
    (out, after - before)
}

/// A tiny HTTP/1.1 server for tests of HTTP clients. Standard library only.
pub mod http {
    use std::io::{BufRead, BufReader, Read, Write};
    use std::net::TcpListener;
    use std::time::Duration;

    /// One request as the handler sees it.
    pub struct Request {
        pub method: String,
        /// Path and query, e.g. `/cues?page=2`.
        pub path: String,
        pub body: String,
    }

    /// What the handler sends back. `delay` waits before answering (for timeout tests).
    pub struct Response {
        pub status: u16,
        pub body: String,
        pub delay: Duration,
    }

    impl Response {
        pub fn new(status: u16, body: impl Into<String>) -> Response {
            Response {
                status,
                body: body.into(),
                delay: Duration::ZERO,
            }
        }
    }

    /// Serves every connection on a background thread with `handler`, one request per
    /// connection. Returns the base URL, e.g. `http://127.0.0.1:50123`.
    pub fn serve(handler: impl Fn(&Request) -> Response + Send + Sync + 'static) -> String {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind a local port");
        let url = format!("http://{}", listener.local_addr().expect("local addr"));
        let handler = std::sync::Arc::new(handler);
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let handler = std::sync::Arc::clone(&handler);
                std::thread::spawn(move || {
                    let mut reader = BufReader::new(&stream);
                    let mut line = String::new();
                    if reader.read_line(&mut line).is_err() {
                        return;
                    }
                    let mut parts = line.split_whitespace();
                    let method = parts.next().unwrap_or("").to_string();
                    let path = parts.next().unwrap_or("").to_string();
                    let mut len = 0;
                    loop {
                        let mut h = String::new();
                        if reader.read_line(&mut h).is_err() || h.trim().is_empty() {
                            break;
                        }
                        if let Some((k, v)) = h.split_once(':')
                            && k.eq_ignore_ascii_case("content-length")
                        {
                            len = v.trim().parse().unwrap_or(0);
                        }
                    }
                    // Capped, and a short body ends the read instead of blocking.
                    let mut body = Vec::new();
                    let _ = reader.take(len.min(1 << 20) as u64).read_to_end(&mut body);
                    let req = Request {
                        method,
                        path,
                        body: String::from_utf8_lossy(&body).into_owned(),
                    };
                    let res = handler(&req);
                    std::thread::sleep(res.delay);
                    // One write: small pieces could each wait on Nagle and delayed ACKs.
                    let response = format!(
                        "HTTP/1.1 {} X\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                        res.status,
                        res.body.len(),
                        res.body
                    );
                    let _ = (&stream).write_all(response.as_bytes());
                });
            }
        });
        url
    }
}

/// Calls Tauri commands the way the frontend's `invoke` does, without a real window.
#[cfg(feature = "tauri")]
pub mod tauri {
    use serde_json::Value;
    use tauri::ipc::{CallbackFn, InvokeBody};
    use tauri::test::{
        INVOKE_KEY, MockRuntime, get_ipc_response, mock_builder, mock_context, noop_assets,
    };
    use tauri::webview::InvokeRequest;
    use tauri::{App, Builder, WebviewWindow, WebviewWindowBuilder};

    /// A built app with one window. Keep it alive as long as you invoke commands.
    pub struct TestApp {
        pub app: App<MockRuntime>,
        pub window: WebviewWindow<MockRuntime>,
    }

    /// Builds your app setup on the mock runtime: `testkit::tauri::app(my_crate::setup)`.
    pub fn app(setup: impl FnOnce(Builder<MockRuntime>) -> Builder<MockRuntime>) -> TestApp {
        let mut app = setup(mock_builder())
            .build(mock_context(noop_assets()))
            .expect("the app builds");
        // The app's `.setup` hook runs on the first event-loop turn, as in a real app. One turn
        // only, so the busy-loop the deprecation warns about can't happen.
        #[allow(deprecated)]
        app.run_iteration(|_, _| {});
        let window = WebviewWindowBuilder::new(&app, "main", Default::default())
            .build()
            .expect("a window");
        TestApp { app, window }
    }

    impl TestApp {
        /// Like `invoke(cmd, args)` in JS: Ok with the command's JSON result, or Err with its
        /// JSON error (a command's `Err` value, or Tauri's message for an unknown command).
        pub fn invoke(&self, cmd: &str, args: Value) -> Result<Value, Value> {
            let req = InvokeRequest {
                cmd: cmd.into(),
                callback: CallbackFn(0),
                error: CallbackFn(1),
                url: "tauri://localhost".parse().expect("url"),
                body: InvokeBody::Json(args),
                headers: Default::default(),
                invoke_key: INVOKE_KEY.to_string(),
            };
            get_ipc_response(&self.window, req)
                .map(|body| body.deserialize::<Value>().expect("a JSON result"))
        }
    }
}
