use penoos_pdf_core::{page_text, Document, Limits, Match};
use penoos_pdf_render::{render_page_with_layers, RasterImage};

use crate::event::Event;
use crate::rotate::turn_clockwise;
use crate::worker::{Ctx, Stop};

/// The largest scale a render accepts. At 8 the output of a 612-point page is about 4900 pixels
/// wide.
const MAX_SCALE: f64 = 8.0;

/// Searches `page_count` pages from `first_page` (to the end when `None`). Each page with matches
/// emits a `Found` event, and each page searched emits `Progress`.
pub(crate) fn find(
    doc: &Document<'_>,
    limits: &Limits,
    ctx: &Ctx<'_>,
    query: &str,
    case_sensitive: bool,
    first_page: usize,
    page_count: Option<usize>,
) -> Result<(), Stop> {
    if query.is_empty() {
        return Err(Stop::Failed("the search query is empty".to_owned()));
    }
    let count = doc.page_count()?;
    check_page(count, first_page)?;
    let end = match page_count {
        Some(pages) => first_page.saturating_add(pages).min(count),
        None => count,
    };
    let total = end - first_page;
    for (done, page) in (first_page..end).enumerate() {
        ctx.check()?;
        let text = page_text(doc, page, limits)?;
        let matches: Vec<Match> = text.search(query, case_sensitive);
        ctx.check()?;
        if !matches.is_empty() {
            ctx.emit_payload(Event::Found {
                id: ctx.id,
                matches,
            })?;
        }
        ctx.emit(Event::Progress {
            id: ctx.id,
            done: done + 1,
            total,
        });
    }
    Ok(())
}

/// Renders one page, turns it by `quarters`, and emits `Rendered`.
pub(crate) fn render(
    doc: &Document<'_>,
    limits: &Limits,
    ctx: &Ctx<'_>,
    page: usize,
    scale: f64,
    quarters: u32,
) -> Result<(), Stop> {
    check_scale(scale)?;
    check_page(doc.page_count()?, page)?;
    let image = rendered(doc, limits, page, scale, quarters)?;
    ctx.emit_payload(Event::Rendered {
        id: ctx.id,
        page,
        image,
    })
}

/// Renders each page in `pages`, emitting `Rendered` for those that succeed.
pub(crate) fn prefetch(
    doc: &Document<'_>,
    limits: &Limits,
    ctx: &Ctx<'_>,
    pages: &[usize],
    scale: f64,
) -> Result<(), Stop> {
    check_scale(scale)?;
    for (done, &page) in pages.iter().enumerate() {
        ctx.check()?;
        if let Ok(image) = rendered(doc, limits, page, scale, 0) {
            ctx.emit_payload(Event::Rendered {
                id: ctx.id,
                page,
                image,
            })?;
        }
        ctx.emit(Event::Progress {
            id: ctx.id,
            done: done + 1,
            total: pages.len(),
        });
    }
    Ok(())
}

fn rendered(
    doc: &Document<'_>,
    limits: &Limits,
    page: usize,
    scale: f64,
    quarters: u32,
) -> Result<RasterImage, Stop> {
    let image = render_page_with_layers(doc, page, scale, limits, &[])?;
    turn_clockwise(image, quarters).map_err(Stop::Failed)
}

/// Fails unless `page` is below `count`.
fn check_page(count: usize, page: usize) -> Result<(), Stop> {
    if page < count {
        Ok(())
    } else {
        Err(Stop::Failed(format!(
            "page {page} does not exist; the document has {count} pages"
        )))
    }
}

fn check_scale(scale: f64) -> Result<(), Stop> {
    if scale.is_finite() && scale > 0.0 && scale <= MAX_SCALE {
        Ok(())
    } else {
        Err(Stop::Failed(format!(
            "scale {scale} is not above 0 and at most {MAX_SCALE}"
        )))
    }
}
