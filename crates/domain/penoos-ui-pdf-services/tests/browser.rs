//! `WorkerServices` in a real browser. A Render job runs in a module Web Worker, and its result
//! comes back through `poll` after the main thread has yielded. Waits are bounded, so a worker that
//! never starts fails the test instead of hanging it.
#![cfg(target_arch = "wasm32")]

use js_sys::{Array, Function, Promise, Reflect};
use penoos_ui_pdf_services::{Event, Job, JobId, Limits, WorkerServices};
use wasm_bindgen::JsValue;
use wasm_bindgen_futures::JsFuture;
use wasm_bindgen_test::*;
use web_sys::{Blob, BlobPropertyBag, Url};

wasm_bindgen_test_configure!(run_in_browser);

const POLLS: usize = 200;

/// A one-page PDF with a 200 by 100 point page that shows the text `alpha` in Helvetica.
fn one_page_pdf() -> Vec<u8> {
    let content = "BT /F1 12 Tf 10 50 Td (alpha) Tj ET";
    let bodies = [
        "<< /Type /Catalog /Pages 2 0 R >>".to_owned(),
        "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_owned(),
        "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 100] \
         /Resources << /Font << /F1 4 0 R >> >> /Contents 5 0 R >>"
            .to_owned(),
        "<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".to_owned(),
        format!(
            "<< /Length {} >>\nstream\n{content}\nendstream",
            content.len()
        ),
    ];
    let mut out = b"%PDF-1.7\n".to_vec();
    let mut offsets = Vec::new();
    for (i, body) in bodies.iter().enumerate() {
        offsets.push(out.len());
        out.extend(format!("{} 0 obj\n{body}\nendobj\n", i + 1).as_bytes());
    }
    let xref = out.len();
    out.extend(format!("xref\n0 {}\n0000000000 65535 f \n", bodies.len() + 1).as_bytes());
    for offset in offsets {
        out.extend(format!("{offset:010} 00000 n \n").as_bytes());
    }
    out.extend(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n",
            bodies.len() + 1
        )
        .as_bytes(),
    );
    out
}

/// Resolves after `ms` milliseconds.
async fn sleep(ms: i32) {
    let promise = Promise::new(&mut |resolve: Function, _reject: Function| {
        web_sys::window()
            .unwrap()
            .set_timeout_with_callback_and_timeout_and_arguments_0(&resolve, ms)
            .unwrap();
    });
    JsFuture::from(promise).await.unwrap();
}

/// The wasm file of the test page, from its resource entries. The runner serves the glue at the
/// same URL without the `_bg.wasm` suffix.
fn wasm_url() -> String {
    let entries = web_sys::window()
        .unwrap()
        .performance()
        .unwrap()
        .get_entries_by_type("resource");
    entries
        .iter()
        .filter_map(|entry| Reflect::get(&entry, &JsValue::from_str("name")).ok())
        .filter_map(|name| name.as_string())
        .find(|name| name.ends_with("_bg.wasm"))
        .expect("the test page loads its wasm module")
}

/// A module worker entry, as `web/worker.js` describes, built as a Blob so the test needs no file.
/// The URLs are passed to `init` explicitly: the runner serves the glue under a name that differs
/// from the default wasm path that `init()` derives from it.
fn worker_entry_url() -> String {
    let wasm = wasm_url();
    let glue = wasm.trim_end_matches("_bg.wasm");
    let source = format!(
        "import init, {{ pdf_worker_main }} from '{glue}';\n\
         await init({{ module_or_path: '{wasm}' }});\n\
         pdf_worker_main();\n"
    );
    let parts = Array::of1(&JsValue::from_str(&source));
    let options = BlobPropertyBag::new();
    options.set_type("text/javascript");
    let blob = Blob::new_with_str_sequence_and_options(&parts, &options).unwrap();
    Url::create_object_url_with_blob(&blob).unwrap()
}

/// Waits until the worker reports `Finished` for `id`, or gives up after `POLLS` polls. Returns the
/// events received, in order.
async fn run_to_finish(services: &WorkerServices, id: JobId) -> Vec<Event> {
    let mut events = Vec::new();
    for _ in 0..POLLS {
        sleep(50).await;
        events.extend(services.poll());
        if events
            .iter()
            .any(|event| matches!(event, Event::Finished { id: done } if *done == id))
        {
            break;
        }
    }
    events
}

#[wasm_bindgen_test]
async fn find_job_reports_matches_from_a_worker() {
    let services =
        WorkerServices::new(&worker_entry_url(), one_page_pdf(), Limits::default()).unwrap();
    let handle = services.submit(Job::Find {
        query: "alpha".to_owned(),
        case_sensitive: true,
        first_page: 0,
        page_count: None,
    });
    let events = run_to_finish(&services, handle.id).await;

    let found = events.iter().find_map(|event| match event {
        Event::Found { id, matches } if *id == handle.id => Some(matches),
        _ => None,
    });
    let matches = found.unwrap_or_else(|| panic!("no Found event in {events:?}"));
    assert_eq!(matches.len(), 1);
    assert_eq!(matches[0].page, 0);
    assert_eq!(matches[0].offset, 0);
    assert!(matches[0].rect.x1 > matches[0].rect.x0);
    assert!(
        events
            .iter()
            .any(|event| matches!(event, Event::Finished { id } if *id == handle.id))
    );
}

#[wasm_bindgen_test]
async fn render_job_returns_its_pixels_from_a_worker() {
    let services =
        WorkerServices::new(&worker_entry_url(), one_page_pdf(), Limits::default()).unwrap();
    let handle = services.submit(Job::Render {
        page: 0,
        scale: 1.0,
        rotation: None,
    });

    // Messages are delivered in later tasks, so nothing can have arrived in this one.
    assert!(services.poll().is_empty());

    let events = run_to_finish(&services, handle.id).await;

    let rendered = events.iter().find_map(|event| match event {
        Event::Rendered { id, page, image } if *id == handle.id => Some((*page, image)),
        _ => None,
    });
    let (page, image) = rendered.unwrap_or_else(|| panic!("no Rendered event in {events:?}"));
    assert_eq!(page, 0);
    assert_eq!((image.width, image.height), (200, 100));
    assert_eq!(image.pixels.len(), 200 * 100 * 4);
    assert!(
        events
            .iter()
            .any(|event| matches!(event, Event::Finished { id } if *id == handle.id))
    );
}
