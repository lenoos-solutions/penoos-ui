//! Jobs over small PDFs built in memory. Every wait has a timeout, so a bug cannot hang the suite.

use std::sync::{Arc, mpsc};
use std::thread;
use std::time::Duration;

use penoos_ui_pdf_services::{Event, Job, JobId, Limits, LinkDest, Services};

const WAIT: Duration = Duration::from_secs(10);

fn obj(text: &str) -> Vec<u8> {
    text.as_bytes().to_vec()
}

fn stream(data: &str) -> Vec<u8> {
    format!("<< /Length {} >>\nstream\n{data}\nendstream", data.len()).into_bytes()
}

/// A PDF whose object `i + 1` is `bodies[i]`, with a correct xref table.
fn pdf(bodies: &[Vec<u8>]) -> Vec<u8> {
    let mut out = b"%PDF-1.7\n".to_vec();
    let mut offsets = Vec::new();
    for (i, body) in bodies.iter().enumerate() {
        offsets.push(out.len());
        out.extend(format!("{} 0 obj\n", i + 1).as_bytes());
        out.extend_from_slice(body);
        out.extend_from_slice(b"\nendobj\n");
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

/// A document with one 200 by 100 page per entry of `texts`, each showing its text in Helvetica.
/// `catalog_extra` is added to the catalog, and `extra` objects follow the page contents, so the
/// first of them is object `3 + 2 * texts.len()`.
fn document(catalog_extra: &str, texts: &[&str], extra: Vec<Vec<u8>>) -> Vec<u8> {
    let n = texts.len();
    let kids: Vec<String> = (0..n).map(|i| format!("{} 0 R", 3 + i)).collect();
    let mut bodies = vec![
        obj(&format!(
            "<< /Type /Catalog /Pages 2 0 R {catalog_extra} >>"
        )),
        obj(&format!(
            "<< /Type /Pages /Kids [{}] /Count {n} >>",
            kids.join(" ")
        )),
    ];
    for i in 0..n {
        bodies.push(obj(&format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 100] \
             /Resources << /Font << /F1 << /Type /Font /Subtype /Type1 /BaseFont /Helvetica >> >> >> \
             /Contents {} 0 R >>",
            3 + n + i
        )));
    }
    for text in texts {
        bodies.push(stream(&format!("BT /F1 12 Tf 10 50 Td ({text}) Tj ET")));
    }
    bodies.extend(extra);
    pdf(&bodies)
}

fn services(bytes: Vec<u8>, workers: usize) -> Services {
    services_over(Arc::from(bytes), workers)
}

fn services_over(bytes: Arc<[u8]>, workers: usize) -> Services {
    Services::open(bytes, Limits::default(), workers).expect("workers start")
}

fn is_terminal(event: &Event) -> bool {
    matches!(
        event,
        Event::Finished { .. } | Event::Cancelled { .. } | Event::Failed { .. }
    )
}

/// Waits for `id` until its terminal event, and returns its events in order.
fn finish(services: &Services, id: JobId) -> Vec<Event> {
    let mut events = Vec::new();
    loop {
        let event = services
            .wait(id, WAIT)
            .unwrap_or_else(|| panic!("job {id:?} did not finish within {WAIT:?}"));
        let terminal = is_terminal(&event);
        events.push(event);
        if terminal {
            return events;
        }
    }
}

fn run(services: &Services, job: Job) -> Vec<Event> {
    let handle = services.submit(job);
    finish(services, handle.id)
}

fn render_job(page: usize) -> Job {
    Job::Render {
        page,
        scale: 2.0,
        rotation: None,
    }
}

#[test]
fn render_returns_an_image_of_the_scaled_page_size() {
    let services = services(document("", &["alpha"], vec![]), 2);
    let events = run(&services, render_job(0));
    let Event::Rendered { page, image, .. } = &events[0] else {
        panic!("expected Rendered first, got {events:?}");
    };
    assert_eq!(*page, 0);
    assert_eq!((image.width, image.height), (400, 200));
    assert!(matches!(events.last(), Some(Event::Finished { .. })));
}

#[test]
fn render_turns_the_image_for_a_rotation_and_refuses_bad_requests() {
    let services = services(document("", &["alpha"], vec![]), 1);
    let turned = run(
        &services,
        Job::Render {
            page: 0,
            scale: 1.0,
            rotation: Some(90),
        },
    );
    let Event::Rendered { image, .. } = &turned[0] else {
        panic!("expected Rendered, got {turned:?}");
    };
    assert_eq!((image.width, image.height), (100, 200));

    let missing = run(&services, render_job(7));
    assert!(
        matches!(&missing[..], [Event::Failed { error, .. }] if error.contains("does not exist"))
    );
    let bad_scale = run(
        &services,
        Job::Render {
            page: 0,
            scale: 0.0,
            rotation: None,
        },
    );
    assert!(matches!(bad_scale[..], [Event::Failed { .. }]));
}

#[test]
fn find_streams_one_found_event_per_matching_page_then_finishes() {
    let services = services(document("", &["alpha one", "beta", "alpha two"], vec![]), 2);
    let events = run(
        &services,
        Job::Find {
            query: "alpha".to_owned(),
            case_sensitive: false,
            first_page: 0,
            page_count: None,
        },
    );
    let found: Vec<usize> = events
        .iter()
        .filter_map(|event| match event {
            Event::Found { matches, .. } => matches.first().map(|m| m.page),
            _ => None,
        })
        .collect();
    assert_eq!(found, vec![0, 2]);
    let progress: Vec<(usize, usize)> = events
        .iter()
        .filter_map(|event| match event {
            Event::Progress { done, total, .. } => Some((*done, *total)),
            _ => None,
        })
        .collect();
    assert_eq!(progress, vec![(1, 3), (2, 3), (3, 3)]);
    assert!(matches!(events.last(), Some(Event::Finished { .. })));
}

#[test]
fn find_honours_case_sensitivity() {
    let services = services(document("", &["Alpha"], vec![]), 1);
    let search = |case_sensitive| {
        run(
            &services,
            Job::Find {
                query: "alpha".to_owned(),
                case_sensitive,
                first_page: 0,
                page_count: None,
            },
        )
        .iter()
        .any(|event| matches!(event, Event::Found { .. }))
    };
    assert!(!search(true));
    assert!(search(false));
}

#[test]
fn a_job_cancelled_while_queued_is_removed_and_never_renders() {
    let texts = vec!["alpha"; 300];
    let services = services(document("", &texts, vec![]), 1);
    let busy = services.submit(Job::Find {
        query: "alpha".to_owned(),
        case_sensitive: false,
        first_page: 0,
        page_count: None,
    });
    let queued = services.submit(render_job(0));
    queued.cancel();
    let events = finish(&services, queued.id);
    assert!(
        matches!(&events[..], [Event::Cancelled { .. }]),
        "{events:?}"
    );
    finish(&services, busy.id);
}

#[test]
fn cancelling_mid_find_stops_before_the_last_page() {
    let texts = vec!["alpha"; 200];
    let services = services(document("", &texts, vec![]), 1);
    let handle = services.submit(Job::Find {
        query: "alpha".to_owned(),
        case_sensitive: false,
        first_page: 0,
        page_count: None,
    });
    let mut events = Vec::new();
    loop {
        let event = services
            .wait(handle.id, WAIT)
            .expect("the first match arrives");
        let found = matches!(event, Event::Found { .. });
        events.push(event);
        if found {
            break;
        }
    }
    handle.cancel();
    events.extend(finish(&services, handle.id));

    assert!(matches!(events.last(), Some(Event::Cancelled { .. })));
    assert!(!events.iter().any(|e| matches!(e, Event::Finished { .. })));
    let found = events
        .iter()
        .filter(|e| matches!(e, Event::Found { .. }))
        .count();
    assert!(found < 200, "the search ran to the end: {found} pages");
}

#[test]
fn a_thumbnail_fits_its_longest_side_into_max_side() {
    let services = services(document("", &["alpha"], vec![]), 2);
    let events = run(
        &services,
        Job::Thumbnail {
            page: 0,
            max_side: 50,
        },
    );
    let Event::Thumbnail { image, .. } = &events[0] else {
        panic!("expected Thumbnail, got {events:?}");
    };
    assert_eq!((image.width, image.height), (50, 25));
}

#[test]
fn form_set_returns_a_file_whose_field_reads_the_new_value() {
    let field = obj("<< /FT /Tx /T (name) /V (old) >>");
    let original = document("/AcroForm << /Fields [5 0 R] >>", &["hello"], vec![field]);
    let services = services(original.clone(), 2);
    let events = run(
        &services,
        Job::FormSet {
            field: "name".to_owned(),
            value: "Saeed".to_owned(),
        },
    );
    let Event::FormWritten { bytes, .. } = &events[0] else {
        panic!("expected FormWritten, got {events:?}");
    };
    assert!(bytes.starts_with(&original));
    let fields = penoos_ui_pdf_core::Document::open(bytes, Limits::default())
        .expect("the updated file opens")
        .form_fields();
    assert_eq!(fields[0].value, "Saeed");
}

#[test]
fn navigate_resolves_named_destinations_and_classifies_other_targets() {
    let dests = "/Dests << /chapter2 [4 0 R /XYZ 10 70 0] >>";
    let services = services(document(dests, &["one", "two"], vec![]), 2);
    let target = |text: &str| {
        let events = run(
            &services,
            Job::Navigate {
                target: text.to_owned(),
            },
        );
        match &events[0] {
            Event::Navigated { dest, .. } => dest.clone(),
            other => panic!("expected Navigated, got {other:?}"),
        }
    };
    assert_eq!(target("chapter2"), LinkDest::Page(1, Some(70.0)));
    assert_eq!(target("#0"), LinkDest::Page(0, None));
    assert!(matches!(target("https://example.com/"), LinkDest::Uri(_)));
}

#[test]
fn inline_mode_gives_the_same_events_as_the_threaded_mode() {
    let bytes: Arc<[u8]> = Arc::from(document("", &["alpha"], vec![]));
    let threaded = Services::open(Arc::clone(&bytes), Limits::default(), 1).expect("starts");
    let inline = Services::inline(bytes, Limits::default());
    let threaded_events = run(&threaded, render_job(0));
    let inline_events = run(&inline, render_job(0));
    assert_eq!(threaded_events, inline_events);
    assert!(matches!(
        &inline_events[..],
        [Event::Rendered { .. }, Event::Finished { .. }]
    ));
}

#[test]
fn a_result_over_the_event_budget_fails_and_nothing_is_buffered() {
    let services = services(document("", &["alpha"], vec![]), 1);
    services.set_event_budget(1000);
    let events = run(&services, render_job(0));
    assert!(matches!(
        &events[..],
        [Event::Failed { error, .. }] if error.contains("event budget")
    ));
    assert!(services.poll().is_empty());
}

#[test]
fn render_jobs_run_before_queued_thumbnails() {
    let texts = vec!["alpha"; 300];
    let services = services(document("", &texts, vec![]), 1);
    let busy = services.submit(Job::Find {
        query: "alpha".to_owned(),
        case_sensitive: false,
        first_page: 0,
        page_count: None,
    });
    let thumbnails: Vec<JobId> = (0..3)
        .map(|page| services.submit(Job::Thumbnail { page, max_side: 20 }).id)
        .collect();
    let render = services.submit(render_job(0)).id;

    let mut order = Vec::new();
    while order.len() < 5 {
        for event in services.poll() {
            if matches!(event, Event::Finished { .. }) {
                order.push(event.id());
            }
        }
        thread::sleep(Duration::from_millis(1));
    }
    let position = |id: JobId| order.iter().position(|&done| done == id).expect("finished");
    for thumbnail in thumbnails {
        assert!(position(render) < position(thumbnail));
    }
    assert!(position(busy.id) < position(render));
}

#[test]
fn wait_returns_none_when_no_event_arrives_in_time() {
    let services = services(document("", &["alpha"], vec![]), 1);
    let handle = services.submit(render_job(0));
    finish(&services, handle.id);
    assert!(
        services
            .wait(handle.id, Duration::from_millis(20))
            .is_none()
    );
}

#[test]
fn dropping_the_services_joins_its_workers() {
    let texts = vec!["alpha"; 300];
    let services = services(document("", &texts, vec![]), 2);
    services.submit(Job::Find {
        query: "alpha".to_owned(),
        case_sensitive: false,
        first_page: 0,
        page_count: None,
    });
    let (done, joined) = mpsc::channel();
    thread::spawn(move || {
        drop(services);
        let _ = done.send(());
    });
    joined
        .recv_timeout(WAIT)
        .expect("dropping the services joined its workers");
}

#[test]
fn workers_share_one_allocation_of_the_file_bytes() {
    let bytes: Arc<[u8]> = Arc::from(document("", &["alpha"], vec![]));
    let services = services_over(Arc::clone(&bytes), 3);
    assert_eq!(
        Arc::strong_count(&bytes),
        4,
        "one reference for the test and one per worker"
    );
    drop(services);
    assert_eq!(
        Arc::strong_count(&bytes),
        1,
        "dropping releases every worker"
    );
}

#[test]
fn a_viewer_opened_by_a_thumbnail_job_shares_the_bytes_too() {
    let bytes: Arc<[u8]> = Arc::from(document("", &["alpha"], vec![]));
    let services = services_over(Arc::clone(&bytes), 1);
    run(
        &services,
        Job::Thumbnail {
            page: 0,
            max_side: 50,
        },
    );
    assert_eq!(
        Arc::strong_count(&bytes),
        3,
        "the test, the worker and its viewer"
    );
}

#[test]
fn a_render_over_the_event_budget_is_refused_by_its_pixel_size() {
    let services = services(document("", &["alpha"], vec![]), 1);
    services.set_event_budget(1000);
    let events = run(&services, render_job(0));
    assert!(
        matches!(
            &events[..],
            [Event::Failed { error, .. }] if error.contains("event budget") && error.contains("320000 bytes")
        ),
        "{events:?}"
    );
}

#[test]
fn a_render_fits_a_budget_of_exactly_its_pixel_bytes() {
    // The page is 400 by 200 pixels at scale 2, four bytes each.
    let exact = 400 * 200 * 4;
    let services = services(document("", &["alpha"], vec![]), 1);
    services.set_event_budget(exact - 1);
    assert!(matches!(
        &run(&services, render_job(0))[..],
        [Event::Failed { .. }]
    ));
    services.set_event_budget(exact);
    assert!(matches!(
        &run(&services, render_job(0))[..],
        [Event::Rendered { .. }, Event::Finished { .. }]
    ));
}

#[test]
fn a_prefetched_page_that_fails_is_reported_and_the_others_still_render() {
    let services = services(document("", &["alpha", "beta"], vec![]), 1);
    let events = run(
        &services,
        Job::Prefetch {
            pages: vec![9, 1],
            scale: 1.0,
        },
    );
    assert!(
        matches!(&events[0], Event::PageFailed { page: 9, error, .. } if error.contains("does not exist")),
        "{events:?}"
    );
    assert!(
        events
            .iter()
            .any(|e| matches!(e, Event::Rendered { page: 1, .. }))
    );
    assert!(!events.iter().any(|e| matches!(e, Event::Failed { .. })));
    assert!(matches!(events.last(), Some(Event::Finished { .. })));
}

/// Two pages. Page 0 shows "alpha". Page 1's content stream uses a filter the reader does not
/// support, so its text cannot be read.
fn document_with_unreadable_page() -> Vec<u8> {
    let page = |contents: usize| {
        obj(&format!(
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 200 100] \
             /Resources << /Font << /F1 << /Type /Font /Subtype /Type1 /BaseFont /Helvetica >> >> >> \
             /Contents {contents} 0 R >>"
        ))
    };
    let unsupported = b"<< /Length 3 /Filter /LZWDecode >>\nstream\nabc\nendstream".to_vec();
    pdf(&[
        obj("<< /Type /Catalog /Pages 2 0 R >>"),
        obj("<< /Type /Pages /Kids [3 0 R 4 0 R] /Count 2 >>"),
        page(5),
        page(6),
        stream("BT /F1 12 Tf 10 50 Td (alpha) Tj ET"),
        unsupported,
    ])
}

#[test]
fn a_page_whose_text_cannot_be_read_is_reported_and_the_find_goes_on() {
    let services = services(document_with_unreadable_page(), 1);
    let events = run(
        &services,
        Job::Find {
            query: "alpha".to_owned(),
            case_sensitive: false,
            first_page: 0,
            page_count: None,
        },
    );
    assert!(
        matches!(&events[0], Event::Found { matches, .. } if matches[0].page == 0),
        "{events:?}"
    );
    assert!(
        matches!(&events[2], Event::PageFailed { page: 1, .. }),
        "{events:?}"
    );
    assert!(
        matches!(events.last(), Some(Event::Finished { .. })),
        "{events:?}"
    );
    assert!(!events.iter().any(|e| matches!(e, Event::Failed { .. })));
}
