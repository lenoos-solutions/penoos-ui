//! The Web Worker binding. [`WorkerServices`] runs PDF jobs in a module worker on the main thread's
//! behalf, and [`pdf_worker_main`] is the worker side. The entry module is described in
//! `web/README`.

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, VecDeque};
use std::rc::Rc;
use std::sync::Arc;

use js_sys::Function;
use penoos_ui_pdf_core::Limits;
use wasm_bindgen::prelude::*;
use web_sys::{
    DedicatedWorkerGlobalScope, ErrorEvent, MessageEvent, Worker, WorkerOptions, WorkerType,
};

use crate::cancel::CancelToken;
use crate::event::Event;
use crate::job::{Job, JobHandle, JobId};
use crate::services::Services;
use crate::web_codec::{self, Command, Outgoing};

/// Runs PDF jobs in a module Web Worker. The file is sent to the worker once, when the service is
/// created, and every job refers to it. Jobs run one at a time in the worker, in submit order.
///
/// Results arrive as messages. The worker's message handler queues them, and [`WorkerServices::poll`]
/// takes them without blocking. Dropping the service terminates the worker.
pub struct WorkerServices {
    shared: Rc<Shared>,
    next_id: Cell<u64>,
    _on_message: Closure<dyn FnMut(MessageEvent)>,
    _on_error: Closure<dyn FnMut(ErrorEvent)>,
}

/// State that the worker's handlers fill and [`WorkerServices::poll`] drains.
struct Shared {
    worker: Worker,
    events: RefCell<VecDeque<Event>>,
    /// Jobs without a terminal event, with the token that cancels each.
    in_flight: RefCell<HashMap<u64, CancelToken>>,
    /// False once the worker reported an error. Later submits fail at once.
    alive: Cell<bool>,
    /// False until the worker reports ready. Messages before that wait in `outbox`.
    ready: Cell<bool>,
    outbox: RefCell<Vec<Outgoing>>,
}

impl Shared {
    fn new(worker: Worker) -> Self {
        Self {
            worker,
            events: RefCell::default(),
            in_flight: RefCell::default(),
            alive: Cell::new(true),
            ready: Cell::new(false),
            outbox: RefCell::default(),
        }
    }

    fn push(&self, event: Event) {
        self.events.borrow_mut().push_back(event);
    }
}

impl WorkerServices {
    /// Starts a module worker from `worker_url` and sends it `bytes` and `limits`. The URL names
    /// the worker entry module, which calls [`pdf_worker_main`] (see `web/README`). The bytes move
    /// into the worker, so they are not copied on the main thread.
    pub fn new(worker_url: &str, bytes: Vec<u8>, limits: Limits) -> Result<Self, JsValue> {
        let options = WorkerOptions::new();
        options.set_type(WorkerType::Module);
        let worker = Worker::new_with_options(worker_url, &options)?;
        let shared = Rc::new(Shared::new(worker.clone()));

        let receiver = Rc::clone(&shared);
        let on_message = Closure::<dyn FnMut(MessageEvent)>::new(move |event: MessageEvent| {
            receive(&receiver, &event.data());
        });
        let failure = Rc::clone(&shared);
        let on_error = Closure::<dyn FnMut(ErrorEvent)>::new(move |event: ErrorEvent| {
            fail_all(&failure, &event.message());
        });
        worker.set_onmessage(Some(on_message.as_ref().unchecked_ref()));
        worker.set_onerror(Some(on_error.as_ref().unchecked_ref()));

        let service = Self {
            shared,
            next_id: Cell::new(0),
            _on_message: on_message,
            _on_error: on_error,
        };
        service.post(web_codec::load(&bytes, limits))?;
        Ok(service)
    }

    /// Sends `job` to the worker and returns its handle at once. Its events arrive through
    /// [`WorkerServices::poll`].
    pub fn submit(&self, job: Job) -> JobHandle {
        let id = JobId(self.next_id.get() + 1);
        self.next_id.set(id.0);
        let cancel = CancelToken::new();
        if !self.shared.alive.get() {
            self.shared.push(Event::Failed {
                id,
                error: "the PDF worker is not running".to_owned(),
            });
            return JobHandle { id, cancel };
        }
        self.shared
            .in_flight
            .borrow_mut()
            .insert(id.0, cancel.clone());
        if let Err(error) = self.post(web_codec::submit(id, &job)) {
            self.shared.in_flight.borrow_mut().remove(&id.0);
            self.shared.push(Event::Failed {
                id,
                error: describe(&error),
            });
        }
        JobHandle { id, cancel }
    }

    /// Cancels job `id`. A job still queued in the worker is removed and reports `Cancelled`. A
    /// job that has started runs to its end first, because the worker reads messages between jobs.
    pub fn cancel(&self, id: JobId) {
        let token = self.shared.in_flight.borrow_mut().remove(&id.0);
        if let Some(token) = token {
            token.cancel();
            let _ = self.post(web_codec::cancel(id));
        }
    }

    /// Takes every event received so far, in order. Cancellations requested on a [`JobHandle`]
    /// are sent to the worker here. Never blocks.
    pub fn poll(&self) -> Vec<Event> {
        let cancelled: Vec<JobId> = self
            .shared
            .in_flight
            .borrow()
            .iter()
            .filter(|(_, token)| token.is_cancelled())
            .map(|(id, _)| JobId(*id))
            .collect();
        for id in cancelled {
            self.cancel(id);
        }
        self.shared.events.borrow_mut().drain(..).collect()
    }

    fn post(&self, outgoing: Result<Outgoing, JsValue>) -> Result<(), JsValue> {
        let outgoing = outgoing?;
        if self.shared.ready.get() {
            send(&self.shared.worker, &outgoing)
        } else {
            self.shared.outbox.borrow_mut().push(outgoing);
            Ok(())
        }
    }
}

impl Drop for WorkerServices {
    /// Terminates the worker. Jobs still in flight get no further events.
    fn drop(&mut self) {
        self.shared.worker.terminate();
    }
}

fn send(worker: &Worker, outgoing: &Outgoing) -> Result<(), JsValue> {
    worker.post_message_with_transfer(&outgoing.message, &outgoing.transfer)
}

fn receive(shared: &Shared, message: &JsValue) {
    if web_codec::is_ready(message) {
        shared.ready.set(true);
        // Plain fields and buffers always post, so a failed post is dropped.
        for outgoing in shared.outbox.borrow_mut().drain(..) {
            let _ = send(&shared.worker, &outgoing);
        }
        return;
    }
    match web_codec::decode_event(message) {
        Ok(event) => {
            if matches!(
                event,
                Event::Finished { .. } | Event::Cancelled { .. } | Event::Failed { .. }
            ) {
                shared.in_flight.borrow_mut().remove(&event.id().get());
            }
            shared.push(event);
        }
        Err(error) => {
            let id = web_codec::lenient_id(message);
            shared.in_flight.borrow_mut().remove(&id);
            shared.push(Event::Failed {
                id: JobId(id),
                error: format!("bad message from the PDF worker: {error}"),
            });
        }
    }
}

/// The worker stopped. Every job still in flight fails, and later submits fail at once.
fn fail_all(shared: &Shared, message: &str) {
    shared.alive.set(false);
    let ids: Vec<u64> = shared
        .in_flight
        .borrow_mut()
        .drain()
        .map(|(id, _)| id)
        .collect();
    for id in ids {
        shared.push(Event::Failed {
            id: JobId(id),
            error: format!("the PDF worker stopped: {message}"),
        });
    }
}

fn describe(error: &JsValue) -> String {
    error.as_string().unwrap_or_else(|| format!("{error:?}"))
}

/// The worker side. Call it once from the worker entry module, after the wasm module is
/// initialized. It sets the message handler, posts `ready`, and returns.
#[wasm_bindgen]
pub fn pdf_worker_main() {
    let scope: DedicatedWorkerGlobalScope = js_sys::global().unchecked_into();
    let state = Rc::new(RefCell::new(WorkerState {
        scope: scope.clone(),
        services: None,
        pending: VecDeque::new(),
    }));
    let on_message = Closure::<dyn FnMut(MessageEvent)>::new(move |event: MessageEvent| {
        handle(&state, &event.data());
    });
    scope.set_onmessage(Some(on_message.as_ref().unchecked_ref()));
    on_message.forget();
    if let Ok(ready) = web_codec::ready() {
        let _ = scope.post_message_with_transfer(&ready.message, &ready.transfer);
    }
}

/// The worker's state: the scope it posts to, the services over the loaded file, and the jobs
/// that wait to run.
struct WorkerState {
    scope: DedicatedWorkerGlobalScope,
    services: Option<Services>,
    pending: VecDeque<(u64, Job)>,
}

fn handle(state: &Rc<RefCell<WorkerState>>, message: &JsValue) {
    match web_codec::command(message) {
        Ok(Command::Load { bytes, limits }) => {
            state.borrow_mut().services = Some(Services::inline(Arc::from(bytes), limits));
        }
        Ok(Command::Submit { id, job }) => {
            state.borrow_mut().pending.push_back((id, job));
            schedule(state);
        }
        Ok(Command::Cancel { id }) => cancel_queued(state, id),
        Err(error) => {
            let state = state.borrow();
            let id = JobId(web_codec::lenient_id(message));
            post(&state.scope, id, &Event::Failed { id, error });
        }
    }
}

/// Removes a job that has not started and reports it cancelled. A job that already ran is left
/// alone.
fn cancel_queued(state: &Rc<RefCell<WorkerState>>, id: u64) {
    let mut state = state.borrow_mut();
    if let Some(at) = state.pending.iter().position(|(queued, _)| *queued == id) {
        state.pending.remove(at);
        post(&state.scope, JobId(id), &Event::Cancelled { id: JobId(id) });
    }
}

/// Runs the next queued job in a later task, so that the worker reads messages such as cancel
/// between jobs.
fn schedule(state: &Rc<RefCell<WorkerState>>) {
    let next = Rc::clone(state);
    let callback = Closure::once_into_js(move || run_next(&next));
    let _ = state
        .borrow()
        .scope
        .set_timeout_with_callback(callback.unchecked_ref::<Function>());
}

fn run_next(state: &Rc<RefCell<WorkerState>>) {
    let mut state = state.borrow_mut();
    let Some((id, job)) = state.pending.pop_front() else {
        return;
    };
    let scope = state.scope.clone();
    let id = JobId(id);
    match state.services.as_ref() {
        Some(services) => {
            // The job runs inside `submit`. Its events carry the worker's own ids, and `post`
            // reports them under the host's id.
            services.submit(job);
            for event in services.poll() {
                post(&scope, id, &event);
            }
        }
        None => post(
            &scope,
            id,
            &Event::Failed {
                id,
                error: "the PDF worker has no file loaded".to_owned(),
            },
        ),
    }
}

/// Posts one event for job `id`. Encoding plain fields and buffers does not fail in practice, and
/// there is no other channel to report a failed post, so a failure is dropped.
fn post(scope: &DedicatedWorkerGlobalScope, id: JobId, event: &Event) {
    let Ok(outgoing) = web_codec::event(id, event) else {
        return;
    };
    let _ = scope.post_message_with_transfer(&outgoing.message, &outgoing.transfer);
}
