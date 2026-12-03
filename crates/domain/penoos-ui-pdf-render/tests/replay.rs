//! Replay of draw commands on a Canvas 2D target: the exact call sequence for a simple page.

mod support;

use penoos_ui_pdf_core::Limits;
use penoos_ui_pdf_render::{RecordingCanvas, commands, replay};

use support::display_list_of;

fn recorded(content: &str) -> Vec<String> {
    let list = display_list_of(content);
    let cmds = commands(&list, &Limits::default()).unwrap();
    let mut canvas = RecordingCanvas::new();
    replay(&cmds, &mut canvas);
    canvas.calls().to_vec()
}

fn calls(expected: &[&str]) -> Vec<String> {
    expected.iter().map(|c| c.to_string()).collect()
}

#[test]
fn replays_a_filled_rectangle_and_text_in_order() {
    let got = recorded("1 0 0 rg 10 10 100 50 re f BT /F1 12 Tf 72 700 Td (H) Tj ET");
    assert_eq!(
        got,
        calls(&[
            "setTransform(1,0,0,1,0,0)",
            "beginPath",
            "moveTo(10,10)",
            "lineTo(110,10)",
            "lineTo(110,60)",
            "lineTo(10,60)",
            "closePath",
            "fillStyle(rgb(1,0,0))",
            "fill(nonzero)",
            "setTransform(1,0,0,1,0,0)",
            "fillStyle(rgb(1,0,0))",
            "font(12,F1)",
            "fillText(\"H\",72,700)",
        ])
    );
}

#[test]
fn replays_stroke_style_and_image_with_their_transform() {
    let got =
        recorded("0 0 1 RG 4 w 1 J 2 j 5 M [3 2] 1 d 0 0 m 50 50 l S 2 0 0 2 10 20 cm /Im0 Do");
    assert_eq!(
        got,
        calls(&[
            "setTransform(1,0,0,1,0,0)",
            "beginPath",
            "moveTo(0,0)",
            "lineTo(50,50)",
            "strokeStyle(rgb(0,0,1))",
            "lineWidth(4)",
            "lineCap(round)",
            "lineJoin(bevel)",
            "miterLimit(5)",
            "setLineDash([3,2])",
            "lineDashOffset(1)",
            "stroke",
            "setTransform(2,0,0,2,10,20)",
            "fillStyle(rgb(0,0,0))",
            "drawImage(1,1,#1)",
        ])
    );
}
