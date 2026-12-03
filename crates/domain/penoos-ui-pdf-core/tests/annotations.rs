//! Markup annotation reading and writing on inline-built PDF files.

use penoos_ui_pdf_core::{
    AnnotationSpec, Document, Limits, PageAnnotation, PdfError, Rgb, ShapeKind,
    create_annotation_dict,
};

/// A PDF from `(object number, body)` pairs, with an xref table and a trailer whose `/Root` is 1.
fn file<S: AsRef<str>>(objects: &[(u32, S)]) -> Vec<u8> {
    let max = objects.iter().map(|(num, _)| *num).max().unwrap_or(0);
    let mut out = b"%PDF-1.7\n".to_vec();
    let mut offsets = vec![None; max as usize + 1];
    for (num, body) in objects {
        offsets[*num as usize] = Some(out.len());
        out.extend(format!("{num} 0 obj\n{}\nendobj\n", body.as_ref()).as_bytes());
    }
    let xref = out.len();
    out.extend(format!("xref\n0 {}\n0000000000 65535 f \n", max + 1).as_bytes());
    for offset in &offsets[1..] {
        match offset {
            Some(offset) => out.extend(format!("{offset:010} 00000 n \n").as_bytes()),
            None => out.extend(b"0000000000 65535 f \n"),
        }
    }
    out.extend(
        format!(
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n",
            max + 1
        )
        .as_bytes(),
    );
    out
}

/// A one-page file whose page lists `annots` (object bodies) as objects 10, 11, and so on.
fn page_with(annots: &[String]) -> Vec<u8> {
    let refs: Vec<String> = (0..annots.len())
        .map(|i| format!("{} 0 R", 10 + i))
        .collect();
    let mut objects: Vec<(u32, String)> = vec![
        (1, "<< /Type /Catalog /Pages 2 0 R >>".to_owned()),
        (2, "<< /Type /Pages /Kids [3 0 R] /Count 1 >>".to_owned()),
        (
            3,
            format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Annots [{}] >>",
                refs.join(" ")
            ),
        ),
    ];
    for (i, body) in annots.iter().enumerate() {
        objects.push((10 + i as u32, body.clone()));
    }
    file(&objects)
}

fn annotations_of(annots: &[String]) -> Vec<PageAnnotation> {
    let bytes = page_with(annots);
    let doc = Document::open(&bytes, Limits::default()).unwrap();
    doc.page_annotations(0)
}

#[test]
fn highlights_ink_notes_shapes_and_popups_are_read_with_colours() {
    let annots = [
        "<< /Type /Annot /Subtype /Highlight /Rect [10 10 30 20] /QuadPoints [10 20 30 20 10 10 30 10] /C [1 1 0] >>".to_owned(),
        "<< /Type /Annot /Subtype /Ink /Rect [0 0 50 50] /InkList [[1 2 3 4 5] [7 8]] /C [0 0 1] >>".to_owned(),
        "<< /Type /Annot /Subtype /Text /Rect [80 700 100 720] /Contents (Check this) >>".to_owned(),
        "<< /Type /Annot /Subtype /Square /Rect [5 5 1 1] /C [0.5] >>".to_owned(),
        "<< /Type /Annot /Subtype /Popup /Rect [1 2 3 4] /Open true >>".to_owned(),
        "<< /Type /Annot /Subtype /Link /Rect [0 0 1 1] /Dest [3 0 R /Fit] >>".to_owned(),
    ];
    assert_eq!(
        annotations_of(&annots),
        [
            PageAnnotation::Highlight {
                rect: [10.0, 10.0, 30.0, 20.0],
                quads: vec![[10.0, 20.0, 30.0, 20.0, 10.0, 10.0, 30.0, 10.0]],
                color: Some(Rgb {
                    r: 1.0,
                    g: 1.0,
                    b: 0.0
                }),
            },
            PageAnnotation::Ink {
                paths: vec![vec![(1.0, 2.0), (3.0, 4.0)], vec![(7.0, 8.0)]],
                color: Some(Rgb {
                    r: 0.0,
                    g: 0.0,
                    b: 1.0
                }),
            },
            PageAnnotation::Note {
                rect: [80.0, 700.0, 100.0, 720.0],
                contents: "Check this".to_owned(),
            },
            PageAnnotation::Shape {
                kind: ShapeKind::Square,
                rect: [1.0, 1.0, 5.0, 5.0],
                color: Some(Rgb {
                    r: 0.5,
                    g: 0.5,
                    b: 0.5
                }),
            },
            PageAnnotation::Popup {
                rect: [1.0, 2.0, 3.0, 4.0],
                open: true,
            },
        ],
        "the link is left to page_links"
    );
}

#[test]
fn quad_points_are_bounded_and_partial_quads_are_dropped() {
    let numbers = "1 ".repeat(8 * 1100 + 3);
    let annots = [format!(
        "<< /Subtype /Highlight /Rect [0 0 1 1] /QuadPoints [{numbers}] >>"
    )];
    match annotations_of(&annots).as_slice() {
        [PageAnnotation::Highlight { quads, color, .. }] => {
            assert_eq!(quads.len(), 1024);
            assert_eq!(*color, None);
        }
        other => panic!("expected one highlight, got {other:?}"),
    }
}

#[test]
fn an_annotation_without_a_rect_or_with_unusable_geometry_is_skipped() {
    let annots = [
        "<< /Subtype /Square /C [1 0 0] >>".to_owned(),
        "<< /Subtype /Highlight /Rect [0 0 1 1] /QuadPoints [1 2 3] >>".to_owned(),
        "<< /Subtype /Ink /Rect [0 0 1 1] /InkList [[1 (x)]] >>".to_owned(),
    ];
    assert!(annotations_of(&annots).is_empty());
    assert!(
        Document::open(&page_with(&annots), Limits::default())
            .unwrap()
            .page_annotations(9)
            .is_empty()
    );
}

fn written(spec: AnnotationSpec) -> String {
    String::from_utf8(create_annotation_dict(&spec).unwrap()).unwrap()
}

#[test]
fn written_annotations_round_trip_through_the_parser() {
    let red = Rgb {
        r: 1.0,
        g: 0.0,
        b: 0.0,
    };
    let annots = [
        written(AnnotationSpec::Highlight {
            quads: vec![[10.0, 20.0, 30.0, 20.0, 10.0, 10.0, 30.0, 10.0]],
            color: Rgb {
                r: 1.0,
                g: 1.0,
                b: 0.0,
            },
        }),
        written(AnnotationSpec::Ink {
            paths: vec![vec![(1.0, 2.0), (3.0, 4.0)]],
            color: Rgb {
                r: 0.0,
                g: 0.0,
                b: 1.0,
            },
            width: 2.0,
        }),
        written(AnnotationSpec::Note {
            rect: [100.0, 700.0, 80.0, 680.0],
            contents: "Déjà vu (draft)".to_owned(),
            color: red,
        }),
        written(AnnotationSpec::Shape {
            kind: ShapeKind::Circle,
            rect: [5.0, 5.0, 1.0, 1.0],
            color: red,
            width: 1.0,
        }),
    ];
    assert_eq!(
        annotations_of(&annots),
        [
            PageAnnotation::Highlight {
                rect: [10.0, 10.0, 30.0, 20.0],
                quads: vec![[10.0, 20.0, 30.0, 20.0, 10.0, 10.0, 30.0, 10.0]],
                color: Some(Rgb {
                    r: 1.0,
                    g: 1.0,
                    b: 0.0
                }),
            },
            PageAnnotation::Ink {
                paths: vec![vec![(1.0, 2.0), (3.0, 4.0)]],
                color: Some(Rgb {
                    r: 0.0,
                    g: 0.0,
                    b: 1.0
                }),
            },
            PageAnnotation::Note {
                rect: [80.0, 680.0, 100.0, 700.0],
                contents: "Déjà vu (draft)".to_owned(),
            },
            PageAnnotation::Shape {
                kind: ShapeKind::Circle,
                rect: [1.0, 1.0, 5.0, 5.0],
                color: Some(red),
            },
        ]
    );
}

#[test]
fn writer_escapes_ascii_text_and_writes_a_line_from_its_rectangle() {
    let note = written(AnnotationSpec::Note {
        rect: [0.0, 0.0, 10.0, 10.0],
        contents: "a (b) \\c".to_owned(),
        color: Rgb {
            r: 0.0,
            g: 0.0,
            b: 0.0,
        },
    });
    assert!(note.contains(r"/Contents (a \(b\) \\c)"), "{note}");
    let line = written(AnnotationSpec::Shape {
        kind: ShapeKind::Line,
        rect: [0.0, 0.0, 10.0, 4.0],
        color: Rgb {
            r: 0.0,
            g: 0.0,
            b: 0.0,
        },
        width: 1.0,
    });
    assert!(
        line.contains("/Subtype /Line") && line.contains("/L [0 0 10 4]"),
        "{line}"
    );
    assert!(line.ends_with("/F 4 >>"));
}

#[test]
fn writer_rejects_non_finite_and_unbounded_input() {
    let black = Rgb {
        r: 0.0,
        g: 0.0,
        b: 0.0,
    };
    let bad = [
        AnnotationSpec::Highlight {
            quads: vec![[f64::NAN, 0.0, 1.0, 0.0, 1.0, 1.0, 0.0, 1.0]],
            color: black,
        },
        AnnotationSpec::Highlight {
            quads: Vec::new(),
            color: black,
        },
        AnnotationSpec::Ink {
            paths: vec![Vec::new()],
            color: black,
            width: 1.0,
        },
        AnnotationSpec::Shape {
            kind: ShapeKind::Square,
            rect: [0.0, 0.0, 1.0, 1.0],
            color: black,
            width: -1.0,
        },
        AnnotationSpec::Shape {
            kind: ShapeKind::Square,
            rect: [0.0, 0.0, f64::INFINITY, 1.0],
            color: black,
            width: 1.0,
        },
    ];
    for spec in &bad {
        assert!(
            matches!(create_annotation_dict(spec), Err(PdfError::Invalid(_))),
            "{spec:?}"
        );
    }
    let long = AnnotationSpec::Note {
        rect: [0.0, 0.0, 1.0, 1.0],
        contents: "x".repeat(9 * 1024),
        color: black,
    };
    assert!(matches!(
        create_annotation_dict(&long),
        Err(PdfError::Limit(_))
    ));
}
