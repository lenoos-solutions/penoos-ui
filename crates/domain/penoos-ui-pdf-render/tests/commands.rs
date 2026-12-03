//! Draw command mapping: display list items become backend-neutral commands in painting order.

mod support;

use penoos_ui_pdf_core::{DisplayItem, FillRule, Limits, Matrix, PdfError, Rgb};
use penoos_ui_pdf_render::{DrawCommand, ImageRef, commands};

use support::display_list_of;

const RED: Rgb = Rgb {
    r: 1.0,
    g: 0.0,
    b: 0.0,
};
const BLUE: Rgb = Rgb {
    r: 0.0,
    g: 0.0,
    b: 1.0,
};

#[test]
fn rectangle_fill_then_text_map_in_painting_order() {
    let list = display_list_of("1 0 0 rg 10 10 100 50 re f BT /F1 12 Tf 72 700 Td (H) Tj ET");
    let cmds = commands(&list, &Limits::default()).unwrap();
    assert_eq!(
        cmds,
        vec![
            DrawCommand::SetTransform(Matrix::IDENTITY),
            DrawCommand::BeginPath,
            DrawCommand::MoveTo((10.0, 10.0)),
            DrawCommand::LineTo((110.0, 10.0)),
            DrawCommand::LineTo((110.0, 60.0)),
            DrawCommand::LineTo((10.0, 60.0)),
            DrawCommand::ClosePath,
            DrawCommand::Fill(FillRule::NonZero, RED),
            DrawCommand::SetTransform(Matrix::IDENTITY),
            DrawCommand::FillText {
                text: "H".into(),
                x: 72.0,
                y: 700.0,
                font_size: 12.0,
                color: RED,
                font_name: "F1".into(),
            },
        ]
    );
}

#[test]
fn text_glyphs_keep_their_order_and_origins() {
    let list = display_list_of("BT /F1 12 Tf 72 700 Td (Hi) Tj ET");
    let texts: Vec<(String, f64)> = commands(&list, &Limits::default())
        .unwrap()
        .into_iter()
        .filter_map(|c| match c {
            DrawCommand::FillText { text, y, .. } => Some((text, y)),
            _ => None,
        })
        .collect();
    assert_eq!(texts, vec![("H".into(), 700.0), ("i".into(), 700.0)]);
}

#[test]
fn stroke_clip_save_restore_and_image_map_with_their_state() {
    let list = display_list_of(
        "q 0 0 1 RG 4 w 1 J 2 j [3 2] 1 d 0 0 m 50 50 l S Q \
         0 0 200 200 re W n 0 0 m 5 5 l n \
         2 0 0 2 10 20 cm /Im0 Do",
    );
    let cmds = commands(&list, &Limits::default()).unwrap();

    let line = match cmds.iter().find(|c| matches!(c, DrawCommand::Stroke(..))) {
        Some(DrawCommand::Stroke(color, line)) => {
            assert_eq!(*color, BLUE);
            assert_eq!(
                (
                    line.width,
                    line.cap,
                    line.join,
                    line.dash.as_slice(),
                    line.dash_phase
                ),
                (4.0, 1, 2, [3.0, 2.0].as_slice(), 1.0)
            );
            line.clone()
        }
        other => panic!("expected a stroke, got {other:?}"),
    };
    let image = list
        .items
        .iter()
        .position(|i| matches!(i, DisplayItem::Image { .. }))
        .expect("the page draws one image");
    let identity = Matrix::IDENTITY;
    assert_eq!(
        cmds,
        vec![
            DrawCommand::SaveState,
            DrawCommand::SetTransform(identity),
            DrawCommand::BeginPath,
            DrawCommand::MoveTo((0.0, 0.0)),
            DrawCommand::LineTo((50.0, 50.0)),
            DrawCommand::Stroke(BLUE, line),
            DrawCommand::RestoreState,
            DrawCommand::SetTransform(identity),
            DrawCommand::BeginPath,
            DrawCommand::MoveTo((0.0, 0.0)),
            DrawCommand::LineTo((200.0, 0.0)),
            DrawCommand::LineTo((200.0, 200.0)),
            DrawCommand::LineTo((0.0, 200.0)),
            DrawCommand::ClosePath,
            DrawCommand::ClipPath(FillRule::NonZero),
            DrawCommand::SetTransform(Matrix::new(2.0, 0.0, 0.0, 2.0, 10.0, 20.0)),
            DrawCommand::DrawImage {
                width: 1,
                height: 1,
                data: ImageRef(image),
                color: Rgb::BLACK,
            },
        ]
    );
    let source = ImageRef(image).source(&list);
    assert!(matches!(
        source,
        Some(penoos_ui_pdf_core::ImageSource::XObject { name, .. }) if name == "Im0"
    ));
}

#[test]
fn invisible_text_produces_no_commands() {
    let list = display_list_of("3 Tr BT /F1 12 Tf 72 700 Td (Hidden) Tj ET");
    assert!(commands(&list, &Limits::default()).unwrap().is_empty());
}

#[test]
fn command_count_is_capped_by_the_limits() {
    let list = display_list_of("BT /F1 12 Tf 72 700 Td (Hello) Tj ET");
    let tight = Limits {
        max_display_items: 3,
        ..Limits::default()
    };
    assert!(matches!(commands(&list, &tight), Err(PdfError::Limit(_))));
    assert_eq!(commands(&list, &Limits::default()).unwrap().len(), 6);
}
