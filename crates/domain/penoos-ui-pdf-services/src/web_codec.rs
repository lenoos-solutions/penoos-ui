//! The message format between [`WorkerServices`](crate::WorkerServices) and the worker. Messages
//! are plain JavaScript objects. Byte vectors travel as `ArrayBuffer`s, and the sender lists each
//! one in the transfer list, so the bytes move to the other thread without a copy.

use js_sys::{Array, ArrayBuffer, Object, Reflect, Uint8Array};
use penoos_ui_pdf_core::{Limits, LinkDest, Match, Rect};
use penoos_ui_pdf_render::RasterImage;
use wasm_bindgen::{JsCast, JsValue};

use crate::{Event, Job, JobId};

/// A message the worker receives.
pub(crate) enum Command {
    Load { bytes: Vec<u8>, limits: Limits },
    Submit { id: u64, job: Job },
    Cancel { id: u64 },
}

/// A message to post and the buffers it transfers.
pub(crate) struct Outgoing {
    pub(crate) message: Object,
    pub(crate) transfer: Array,
}

/// Largest integer a JavaScript number holds exactly. Job ids stay below it.
const MAX_SAFE: f64 = 9_007_199_254_740_991.0;

pub(crate) fn load(bytes: &[u8], limits: Limits) -> Result<Outgoing, JsValue> {
    let message = object();
    let buffer = to_buffer(bytes);
    set(&message, "type", "load")?;
    set(&message, "bytes", buffer.clone())?;
    set(&message, "limits", limits_object(limits)?)?;
    Ok(Outgoing::with(message, &[buffer]))
}

pub(crate) fn submit(id: JobId, job: &Job) -> Result<Outgoing, JsValue> {
    let message = object();
    set(&message, "type", "submit")?;
    set(&message, "id", id.get() as f64)?;
    set_job(&message, job)?;
    Ok(Outgoing::with(message, &[]))
}

/// Sent by the worker once its message handler is set. Until then, the host holds its messages,
/// because a message that arrives before the handler is set is dropped.
pub(crate) fn ready() -> Result<Outgoing, JsValue> {
    let message = object();
    set(&message, "type", "ready")?;
    Ok(Outgoing::with(message, &[]))
}

pub(crate) fn is_ready(message: &JsValue) -> bool {
    text(message, "type").is_ok_and(|kind| kind == "ready")
}

pub(crate) fn cancel(id: JobId) -> Result<Outgoing, JsValue> {
    let message = object();
    set(&message, "type", "cancel")?;
    set(&message, "id", id.get() as f64)?;
    Ok(Outgoing::with(message, &[]))
}

/// Encodes `event` as a message for job `id`. The event's own id is not used, because the worker
/// runs jobs under its own ids and reports them under the id the host knows.
pub(crate) fn event(id: JobId, event: &Event) -> Result<Outgoing, JsValue> {
    let message = object();
    set(&message, "id", id.get() as f64)?;
    let mut buffers = Vec::new();
    match event {
        Event::Progress { done, total, .. } => {
            set(&message, "type", "progress")?;
            set(&message, "done", *done as f64)?;
            set(&message, "total", *total as f64)?;
        }
        Event::Found { matches, .. } => {
            set(&message, "type", "found")?;
            let items = Array::new();
            for found in matches {
                items.push(&match_object(found)?.into());
            }
            set(&message, "matches", items)?;
        }
        Event::Rendered { page, image, .. } => {
            set(&message, "type", "rendered")?;
            set(&message, "page", *page as f64)?;
            buffers.push(image_fields(&message, image)?);
        }
        Event::Thumbnail { page, image, .. } => {
            set(&message, "type", "thumbnail")?;
            set(&message, "page", *page as f64)?;
            buffers.push(image_fields(&message, image)?);
        }
        Event::Navigated { dest, .. } => {
            set(&message, "type", "navigated")?;
            set(&message, "dest", dest_object(dest)?)?;
        }
        Event::FormWritten { bytes, .. } => {
            set(&message, "type", "form_written")?;
            let buffer = to_buffer(bytes);
            set(&message, "bytes", buffer.clone())?;
            buffers.push(buffer);
        }
        Event::PageFailed { page, error, .. } => {
            set(&message, "type", "page_failed")?;
            set(&message, "page", *page as f64)?;
            set(&message, "error", error.as_str())?;
        }
        Event::Failed { error, .. } => {
            set(&message, "type", "failed")?;
            set(&message, "error", error.as_str())?;
        }
        Event::Cancelled { .. } => set(&message, "type", "cancelled")?,
        Event::Finished { .. } => set(&message, "type", "finished")?,
    }
    Ok(Outgoing::with(message, &buffers))
}

/// Decodes a message the worker received. The error text names the field that is wrong.
pub(crate) fn command(message: &JsValue) -> Result<Command, String> {
    match text(message, "type")?.as_str() {
        "load" => Ok(Command::Load {
            bytes: bytes(message, "bytes")?,
            limits: limits(&field(message, "limits")?)?,
        }),
        "submit" => Ok(Command::Submit {
            id: id(message)?,
            job: job(message)?,
        }),
        "cancel" => Ok(Command::Cancel { id: id(message)? }),
        other => Err(format!("unknown message type {other}")),
    }
}

/// Decodes an event the worker posted.
pub(crate) fn decode_event(message: &JsValue) -> Result<Event, String> {
    let id = JobId(id(message)?);
    let kind = text(message, "type")?;
    Ok(match kind.as_str() {
        "progress" => Event::Progress {
            id,
            done: index(message, "done")?,
            total: index(message, "total")?,
        },
        "found" => Event::Found {
            id,
            matches: array(&field(message, "matches")?)?
                .iter()
                .map(|item| decode_match(&item))
                .collect::<Result<_, _>>()?,
        },
        "rendered" => Event::Rendered {
            id,
            page: index(message, "page")?,
            image: decode_image(message)?,
        },
        "thumbnail" => Event::Thumbnail {
            id,
            page: index(message, "page")?,
            image: decode_image(message)?,
        },
        "navigated" => Event::Navigated {
            id,
            dest: decode_dest(&field(message, "dest")?)?,
        },
        "form_written" => Event::FormWritten {
            id,
            bytes: bytes(message, "bytes")?,
        },
        "page_failed" => Event::PageFailed {
            id,
            page: index(message, "page")?,
            error: text(message, "error")?,
        },
        "failed" => Event::Failed {
            id,
            error: text(message, "error")?,
        },
        "cancelled" => Event::Cancelled { id },
        "finished" => Event::Finished { id },
        other => return Err(format!("unknown event type {other}")),
    })
}

/// The id of a message, or 0 when it has none. Used to report a message that does not decode.
pub(crate) fn lenient_id(message: &JsValue) -> u64 {
    id(message).unwrap_or(0)
}

impl Outgoing {
    fn with(message: Object, buffers: &[ArrayBuffer]) -> Self {
        let transfer = Array::new();
        for buffer in buffers {
            transfer.push(buffer);
        }
        Self { message, transfer }
    }
}

fn object() -> Object {
    Object::new()
}

fn set(target: &Object, key: &str, value: impl Into<JsValue>) -> Result<(), JsValue> {
    Reflect::set(target, &JsValue::from_str(key), &value.into()).map(|_| ())
}

fn to_buffer(bytes: &[u8]) -> ArrayBuffer {
    Uint8Array::from(bytes).buffer()
}

/// Writes the job's kind and fields into `message`.
fn set_job(message: &Object, job: &Job) -> Result<(), JsValue> {
    match job {
        Job::Find {
            query,
            case_sensitive,
            first_page,
            page_count,
        } => {
            set(message, "kind", "find")?;
            set(message, "query", query.as_str())?;
            set(message, "case_sensitive", *case_sensitive)?;
            set(message, "first_page", *first_page as f64)?;
            set(message, "page_count", opt(*page_count))?;
        }
        Job::Render {
            page,
            scale,
            rotation,
        } => {
            set(message, "kind", "render")?;
            set(message, "page", *page as f64)?;
            set(message, "scale", *scale)?;
            set(message, "rotation", opt(rotation.map(f64::from)))?;
        }
        Job::Thumbnail { page, max_side } => {
            set(message, "kind", "thumbnail")?;
            set(message, "page", *page as f64)?;
            set(message, "max_side", f64::from(*max_side))?;
        }
        Job::Navigate { target } => {
            set(message, "kind", "navigate")?;
            set(message, "target", target.as_str())?;
        }
        Job::FormSet { field, value } => {
            set(message, "kind", "form_set")?;
            set(message, "field", field.as_str())?;
            set(message, "value", value.as_str())?;
        }
        Job::Prefetch { pages, scale } => {
            set(message, "kind", "prefetch")?;
            let items: Array = pages
                .iter()
                .map(|page| JsValue::from_f64(*page as f64))
                .collect();
            set(message, "pages", items)?;
            set(message, "scale", *scale)?;
        }
    }
    Ok(())
}

/// Reads the job's kind and fields from a submit message.
fn job(message: &JsValue) -> Result<Job, String> {
    Ok(match text(message, "kind")?.as_str() {
        "find" => Job::Find {
            query: text(message, "query")?,
            case_sensitive: flag(message, "case_sensitive")?,
            first_page: index(message, "first_page")?,
            page_count: opt_index(message, "page_count")?,
        },
        "render" => Job::Render {
            page: index(message, "page")?,
            scale: number(message, "scale")?,
            rotation: opt_index(message, "rotation")?
                .map(|turn| u16::try_from(turn).map_err(|_| "rotation is out of range".to_owned()))
                .transpose()?,
        },
        "thumbnail" => Job::Thumbnail {
            page: index(message, "page")?,
            max_side: u32::try_from(index(message, "max_side")?)
                .map_err(|_| "max_side is out of range".to_owned())?,
        },
        "navigate" => Job::Navigate {
            target: text(message, "target")?,
        },
        "form_set" => Job::FormSet {
            field: text(message, "field")?,
            value: text(message, "value")?,
        },
        "prefetch" => Job::Prefetch {
            pages: array(&field(message, "pages")?)?
                .iter()
                .map(|item| to_index(item.as_f64().unwrap_or(-1.0), "pages"))
                .collect::<Result<_, _>>()?,
            scale: number(message, "scale")?,
        },
        other => return Err(format!("unknown job kind {other}")),
    })
}

fn limits_object(limits: Limits) -> Result<Object, JsValue> {
    let object = object();
    set(&object, "max_bytes", limits.max_bytes as f64)?;
    set(&object, "max_objects", limits.max_objects as f64)?;
    set(&object, "max_stream_bytes", limits.max_stream_bytes as f64)?;
    set(
        &object,
        "max_attachment_bytes",
        limits.max_attachment_bytes as f64,
    )?;
    set(&object, "max_pages", limits.max_pages as f64)?;
    set(&object, "max_depth", limits.max_depth as f64)?;
    set(&object, "max_ops_per_page", limits.max_ops_per_page as f64)?;
    set(
        &object,
        "max_display_items",
        limits.max_display_items as f64,
    )?;
    set(&object, "max_form_depth", limits.max_form_depth as f64)?;
    set(&object, "max_gstate_depth", limits.max_gstate_depth as f64)?;
    set(&object, "max_image_pixels", limits.max_image_pixels as f64)?;
    set(
        &object,
        "honor_optional_content",
        limits.honor_optional_content,
    )?;
    Ok(object)
}

fn limits(value: &JsValue) -> Result<Limits, String> {
    Ok(Limits {
        max_bytes: index(value, "max_bytes")?,
        max_objects: index(value, "max_objects")?,
        max_stream_bytes: index(value, "max_stream_bytes")?,
        max_attachment_bytes: index(value, "max_attachment_bytes")?,
        max_pages: index(value, "max_pages")?,
        max_depth: index(value, "max_depth")?,
        max_ops_per_page: index(value, "max_ops_per_page")?,
        max_display_items: index(value, "max_display_items")?,
        max_form_depth: index(value, "max_form_depth")?,
        max_gstate_depth: index(value, "max_gstate_depth")?,
        max_image_pixels: index(value, "max_image_pixels")?,
        honor_optional_content: flag(value, "honor_optional_content")?,
    })
}

/// Writes the pixel size and the transferred pixel buffer of a raster image into `message`.
fn image_fields(message: &Object, image: &RasterImage) -> Result<ArrayBuffer, JsValue> {
    set(message, "width", f64::from(image.width))?;
    set(message, "height", f64::from(image.height))?;
    let buffer = to_buffer(&image.pixels);
    set(message, "pixels", buffer.clone())?;
    Ok(buffer)
}

fn decode_image(message: &JsValue) -> Result<RasterImage, String> {
    Ok(RasterImage {
        width: u32::try_from(index(message, "width")?)
            .map_err(|_| "width is out of range".to_owned())?,
        height: u32::try_from(index(message, "height")?)
            .map_err(|_| "height is out of range".to_owned())?,
        pixels: bytes(message, "pixels")?,
    })
}

fn match_object(found: &Match) -> Result<Object, JsValue> {
    let object = object();
    set(&object, "page", found.page as f64)?;
    set(&object, "x0", found.rect.x0)?;
    set(&object, "y0", found.rect.y0)?;
    set(&object, "x1", found.rect.x1)?;
    set(&object, "y1", found.rect.y1)?;
    set(&object, "offset", found.offset as f64)?;
    Ok(object)
}

fn decode_match(value: &JsValue) -> Result<Match, String> {
    Ok(Match {
        page: index(value, "page")?,
        rect: Rect {
            x0: number(value, "x0")?,
            y0: number(value, "y0")?,
            x1: number(value, "x1")?,
            y1: number(value, "y1")?,
        },
        offset: index(value, "offset")?,
    })
}

fn dest_object(dest: &LinkDest) -> Result<Object, JsValue> {
    let object = object();
    match dest {
        LinkDest::Page(page, top) => {
            set(&object, "kind", "page")?;
            set(&object, "page", *page as f64)?;
            set(&object, "top", opt(*top))?;
        }
        LinkDest::Uri(uri) => {
            set(&object, "kind", "uri")?;
            set(&object, "text", uri.as_str())?;
        }
        LinkDest::Rejected(text) => {
            set(&object, "kind", "rejected")?;
            set(&object, "text", text.as_str())?;
        }
    }
    Ok(object)
}

fn decode_dest(value: &JsValue) -> Result<LinkDest, String> {
    Ok(match text(value, "kind")?.as_str() {
        "page" => {
            let top = match field(value, "top")? {
                top if top.is_null() || top.is_undefined() => None,
                top => Some(top.as_f64().ok_or("top is not a number")?),
            };
            LinkDest::Page(index(value, "page")?, top)
        }
        "uri" => LinkDest::Uri(text(value, "text")?),
        "rejected" => LinkDest::Rejected(text(value, "text")?),
        other => return Err(format!("unknown link kind {other}")),
    })
}

/// `None` becomes `null`, so the field is always present.
fn opt<T: Into<JsValue>>(value: Option<T>) -> JsValue {
    value.map_or(JsValue::NULL, Into::into)
}

fn field(message: &JsValue, key: &str) -> Result<JsValue, String> {
    js_sys::Reflect::get(message, &JsValue::from_str(key))
        .map_err(|_| format!("the message has no {key}"))
}

fn text(message: &JsValue, key: &str) -> Result<String, String> {
    field(message, key)?
        .as_string()
        .ok_or_else(|| format!("{key} is not a string"))
}

fn number(message: &JsValue, key: &str) -> Result<f64, String> {
    field(message, key)?
        .as_f64()
        .ok_or_else(|| format!("{key} is not a number"))
}

fn flag(message: &JsValue, key: &str) -> Result<bool, String> {
    field(message, key)?
        .as_bool()
        .ok_or_else(|| format!("{key} is not a boolean"))
}

fn index(message: &JsValue, key: &str) -> Result<usize, String> {
    to_index(number(message, key)?, key)
}

fn opt_index(message: &JsValue, key: &str) -> Result<Option<usize>, String> {
    let value = field(message, key)?;
    if value.is_null() || value.is_undefined() {
        return Ok(None);
    }
    to_index(number(message, key)?, key).map(Some)
}

fn id(message: &JsValue) -> Result<u64, String> {
    let value = number(message, "id")?;
    if (0.0..=MAX_SAFE).contains(&value) && value.fract() == 0.0 {
        Ok(value as u64)
    } else {
        Err("id is not a job id".to_owned())
    }
}

fn to_index(value: f64, key: &str) -> Result<usize, String> {
    if value >= 0.0 && value.fract() == 0.0 && value <= usize::MAX as f64 {
        Ok(value as usize)
    } else {
        Err(format!("{key} is not a valid index"))
    }
}

fn bytes(message: &JsValue, key: &str) -> Result<Vec<u8>, String> {
    let buffer = field(message, key)?
        .dyn_into::<ArrayBuffer>()
        .map_err(|_| format!("{key} is not a buffer"))?;
    Ok(Uint8Array::new(&buffer).to_vec())
}

fn array(value: &JsValue) -> Result<Array, String> {
    value
        .dyn_ref::<Array>()
        .cloned()
        .ok_or_else(|| "expected a list".to_owned())
}
