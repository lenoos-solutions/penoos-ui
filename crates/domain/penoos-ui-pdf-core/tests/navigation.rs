//! Outline, destination, link and form-field reading on inline-built PDF files.

use penoos_ui_pdf_core::{
    Destination, Document, FieldKind, FormField, Limits, LinkDest, LinkTarget, ObjRef, Object,
    OutlineItem,
};

/// A PDF from `(object number, body)` pairs, with an xref table and a trailer whose `/Root` is 1.
/// Numbers without a body are free entries.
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

fn fixture() -> Vec<u8> {
    file(&[
        (
            1,
            "<< /Type /Catalog /Pages 2 0 R /Outlines 10 0 R /Names 20 0 R /Dests 25 0 R /AcroForm 30 0 R >>",
        ),
        (2, "<< /Type /Pages /Kids [3 0 R 4 0 R 5 0 R] /Count 3 >>"),
        (
            3,
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Annots [40 0 R 41 0 R 42 0 R 43 0 R 44 0 R 45 0 R] >>",
        ),
        (
            4,
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 300 400] /Annots [46 0 R 47 0 R 48 0 R 49 0 R 50 0 R 51 0 R] >>",
        ),
        (
            5,
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 500 200] /Rotate 90 >>",
        ),
        // Outline: Intro (open, with Detail), a closed Chapter with Deep.
        (
            10,
            "<< /Type /Outlines /First 11 0 R /Last 12 0 R /Count 3 >>",
        ),
        (
            11,
            "<< /Title (Intro) /Parent 10 0 R /Next 12 0 R /First 13 0 R /Last 13 0 R /Count 1 /Dest [3 0 R /XYZ 0 700 0] >>",
        ),
        (
            12,
            "<< /Title <FEFF0043006800610070007400650072> /Parent 10 0 R /Dest /chapter2 /Count -1 /First 14 0 R >>",
        ),
        (
            13,
            "<< /Title (Detail) /Parent 11 0 R /Dest [4 0 R /Fit] /Count 0 >>",
        ),
        (
            14,
            "<< /Title (Deep) /Parent 12 0 R /Dest [5 0 R /FitH 100] >>",
        ),
        // Named destinations: a name tree with kids, and the PDF 1.1 dictionary.
        (20, "<< /Dests 21 0 R >>"),
        (21, "<< /Kids [23 0 R 24 0 R] >>"),
        (22, "<< /D [4 0 R /XYZ null 500 0] >>"),
        (
            23,
            "<< /Names [(chapter2) [5 0 R /XYZ 10 300 0] (appendix) 22 0 R] >>",
        ),
        (24, "<< /Names [(zeta) [4 0 R /FitR 0 0 0 250]] >>"),
        (25, "<< /legacy [4 0 R /Fit] >>"),
        // Links on page 0: internal, URI, javascript, GoTo by name, text note (skipped), Launch.
        (
            40,
            "<< /Type /Annot /Subtype /Link /Rect [200 150 100 100] /Dest [4 0 R /XYZ 0 400 0] >>",
        ),
        (
            41,
            "<< /Type /Annot /Subtype /Link /Rect [10 700 50 720] /A << /S /URI /URI (https://example.com/a) >> >>",
        ),
        (
            42,
            "<< /Type /Annot /Subtype /Link /Rect [0 0 10 10] /A << /S /URI /URI (javascript:alert(1)) >> >>",
        ),
        (
            43,
            "<< /Type /Annot /Subtype /Link /Rect [20 20 30 30] /A << /S /GoTo /D /chapter2 >> >>",
        ),
        (
            44,
            "<< /Type /Annot /Subtype /Text /Rect [0 0 5 5] /Contents (note) >>",
        ),
        (
            45,
            "<< /Type /Annot /Subtype /Link /Rect [1 1 2 2] /A << /S /Launch /F (x.exe) >> >>",
        ),
        // URI schemes on page 1.
        (
            46,
            "<< /Subtype /Link /Rect [0 0 1 1] /A << /S /URI /URI (mailto:someone@example.com) >> >>",
        ),
        (
            47,
            "<< /Subtype /Link /Rect [0 0 1 1] /A << /S /URI /URI (HTTP://EXAMPLE.org/x) >> >>",
        ),
        (
            48,
            "<< /Subtype /Link /Rect [0 0 1 1] /A << /S /URI /URI (ftp://example.com) >> >>",
        ),
        (
            49,
            "<< /Subtype /Link /Rect [0 0 1 1] /A << /S /URI /URI (/relative/path) >> >>",
        ),
        (
            50,
            "<< /Subtype /Link /Rect [0 0 1 1] /A << /S /URI /URI (vbscript:msgbox) >> >>",
        ),
        (
            51,
            "<< /Subtype /Link /Rect [0 0 1 1] /A << /S /URI /URI (   https://x.test/  ) >> >>",
        ),
        // AcroForm: a text field, a group with a choice, a check box, a radio group, a signature,
        // a field that inherits /FT, /V and read-only from its parent, and a push button.
        (
            30,
            "<< /Fields [31 0 R 32 0 R 34 0 R 35 0 R 38 0 R 39 0 R 61 0 R] >>",
        ),
        (
            31,
            "<< /FT /Tx /T (name) /V (Ada Lovelace) /Ff 1 /P 3 0 R >>",
        ),
        (32, "<< /T (person) /Kids [33 0 R] >>"),
        (33, "<< /T (city) /FT /Ch /V [(Paris) (Oslo)] /P 4 0 R >>"),
        (34, "<< /FT /Btn /T (agree) /V /Yes /P 3 0 R >>"),
        (
            35,
            "<< /FT /Btn /Ff 32768 /T (choice) /V /A /Kids [36 0 R 37 0 R] >>",
        ),
        (
            36,
            "<< /Type /Annot /Subtype /Widget /Parent 35 0 R /AS /A /P 3 0 R /Rect [0 0 1 1] >>",
        ),
        (
            37,
            "<< /Type /Annot /Subtype /Widget /Parent 35 0 R /AS /Off /Rect [2 2 3 3] >>",
        ),
        (38, "<< /FT /Sig /T (sig) /V 70 0 R >>"),
        (
            39,
            "<< /T (grp) /FT /Tx /V (inherited) /Ff 1 /Kids [60 0 R] >>",
        ),
        (60, "<< /T (leaf) /P 3 0 R >>"),
        (61, "<< /FT /Btn /Ff 65536 /T (go) >>"),
        (70, "<< /Type /Sig >>"),
    ])
}

fn open(bytes: &[u8]) -> Document<'_> {
    Document::open(bytes, Limits::default()).unwrap()
}

fn reference(num: u32) -> Object {
    Object::Ref(ObjRef { num, r#gen: 0 })
}

fn name(text: &str) -> Object {
    Object::Name(text.as_bytes().to_vec())
}

fn item(title: &str, page: Option<usize>, depth: usize, children_open: bool) -> OutlineItem {
    OutlineItem {
        title: title.to_owned(),
        page,
        depth,
        children_open,
    }
}

#[test]
fn outline_nests_items_and_reads_titles_pages_and_open_state() {
    let bytes = fixture();
    assert_eq!(
        open(&bytes).outline(),
        [
            item("Intro", Some(0), 0, true),
            item("Detail", Some(1), 1, false),
            item("Chapter", Some(2), 0, false),
            item("Deep", Some(2), 1, false),
        ]
    );
}

#[test]
fn outline_is_bounded_by_depth_and_item_count() {
    // A chain of 40 items, each the child of the one before. Depth 0 to 31 is kept.
    let mut chain = vec![
        (
            1,
            "<< /Type /Catalog /Pages 2 0 R /Outlines 3 0 R >>".to_owned(),
        ),
        (2, "<< /Type /Pages /Kids [4 0 R] /Count 1 >>".to_owned()),
        (
            3,
            "<< /Type /Outlines /First 10 0 R /Count 40 >>".to_owned(),
        ),
        (
            4,
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] >>".to_owned(),
        ),
    ];
    for k in 0..40u32 {
        let first = if k < 39 {
            format!(" /First {} 0 R", 11 + k)
        } else {
            String::new()
        };
        chain.push((
            10 + k,
            format!("<< /Title (L{k}) /Dest [4 0 R /Fit] /Count 1{first} >>"),
        ));
    }
    let deep = file(&chain);
    let items = open(&deep).outline();
    assert_eq!(items.len(), 32);
    assert_eq!(items.last().map(|i| i.depth), Some(31));

    // 10005 siblings: the walk stops at 10000 items.
    let mut flat = vec![
        (
            1,
            "<< /Type /Catalog /Pages 2 0 R /Outlines 3 0 R >>".to_owned(),
        ),
        (2, "<< /Type /Pages /Kids [4 0 R] /Count 1 >>".to_owned()),
        (
            3,
            "<< /Type /Outlines /First 10 0 R /Count 10005 >>".to_owned(),
        ),
        (
            4,
            "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] >>".to_owned(),
        ),
    ];
    for k in 0..10_005u32 {
        let next = if k < 10_004 {
            format!(" /Next {} 0 R", 11 + k)
        } else {
            String::new()
        };
        flat.push((
            10 + k,
            format!("<< /Title (I{k}) /Dest [4 0 R /Fit]{next} >>"),
        ));
    }
    let wide = file(&flat);
    assert_eq!(open(&wide).outline().len(), 10_000);
}

#[test]
fn explicit_and_named_destinations_resolve_to_page_and_top() {
    let bytes = fixture();
    let doc = open(&bytes);
    let array = |items: Vec<Object>| Object::Array(items);
    assert_eq!(
        doc.resolve_destination(&array(vec![
            reference(3),
            name("XYZ"),
            Object::Int(0),
            Object::Int(700),
            Object::Int(0),
        ])),
        Some(Destination {
            page: 0,
            top: Some(700.0)
        })
    );
    assert_eq!(
        doc.resolve_destination(&array(vec![
            reference(4),
            name("XYZ"),
            Object::Null,
            Object::Int(500)
        ])),
        Some(Destination {
            page: 1,
            top: Some(500.0)
        })
    );
    assert_eq!(
        doc.resolve_destination(&array(vec![reference(4), name("Fit")])),
        Some(Destination { page: 1, top: None })
    );
    assert_eq!(
        doc.resolve_destination(&array(vec![reference(99), name("Fit")])),
        None,
        "a reference to no page of the file"
    );
    assert_eq!(
        doc.resolve_destination(&name("chapter2")),
        Some(Destination {
            page: 2,
            top: Some(300.0)
        }),
        "a name is looked up as a named destination"
    );

    assert_eq!(
        doc.named_destination(b"chapter2"),
        Some(Destination {
            page: 2,
            top: Some(300.0)
        })
    );
    assert_eq!(
        doc.named_destination(b"zeta"),
        Some(Destination {
            page: 1,
            top: Some(250.0)
        }),
        "found through a kid of the name tree"
    );
    assert_eq!(
        doc.named_destination(b"appendix"),
        Some(Destination {
            page: 1,
            top: Some(500.0)
        }),
        "a named destination with a /D dictionary"
    );
    assert_eq!(
        doc.named_destination(b"legacy"),
        Some(Destination { page: 1, top: None }),
        "the PDF 1.1 /Dests dictionary"
    );
    assert_eq!(doc.named_destination(b"missing"), None);
}

fn link(rect: [f64; 4], target: LinkDest) -> LinkTarget {
    LinkTarget { rect, target }
}

#[test]
fn page_links_report_destinations_uris_and_rejected_actions() {
    let bytes = fixture();
    let doc = open(&bytes);
    assert_eq!(
        doc.page_links(0),
        [
            link([100.0, 100.0, 200.0, 150.0], LinkDest::Page(1, Some(400.0))),
            link(
                [10.0, 700.0, 50.0, 720.0],
                LinkDest::Uri("https://example.com/a".to_owned())
            ),
            link(
                [0.0, 0.0, 10.0, 10.0],
                LinkDest::Rejected("javascript:alert(1)".to_owned())
            ),
            link([20.0, 20.0, 30.0, 30.0], LinkDest::Page(2, Some(300.0))),
            link(
                [1.0, 1.0, 2.0, 2.0],
                LinkDest::Rejected("action Launch".to_owned())
            ),
        ],
        "the text note is not a link"
    );
    let targets: Vec<LinkDest> = doc.page_links(1).into_iter().map(|l| l.target).collect();
    assert_eq!(
        targets,
        [
            LinkDest::Uri("mailto:someone@example.com".to_owned()),
            LinkDest::Uri("HTTP://EXAMPLE.org/x".to_owned()),
            LinkDest::Rejected("ftp://example.com".to_owned()),
            LinkDest::Rejected("/relative/path".to_owned()),
            LinkDest::Rejected("vbscript:msgbox".to_owned()),
            LinkDest::Uri("https://x.test/".to_owned()),
        ]
    );
    assert!(doc.page_links(9).is_empty());
}

fn field(
    name: &str,
    kind: FieldKind,
    value: &str,
    read_only: bool,
    page: Option<usize>,
) -> FormField {
    FormField {
        name: name.to_owned(),
        kind,
        value: value.to_owned(),
        read_only,
        page,
    }
}

#[test]
fn form_fields_walk_the_tree_with_dotted_names_and_inherited_attributes() {
    let bytes = fixture();
    assert_eq!(
        open(&bytes).form_fields(),
        [
            field("name", FieldKind::Text, "Ada Lovelace", true, Some(0)),
            field(
                "person.city",
                FieldKind::Choice,
                "Paris, Oslo",
                false,
                Some(1)
            ),
            field("agree", FieldKind::Checkbox, "Yes", false, Some(0)),
            field("choice", FieldKind::Radio, "A", false, Some(0)),
            field("sig", FieldKind::Signature, "", false, None),
            field("grp.leaf", FieldKind::Text, "inherited", true, Some(0)),
            field("go", FieldKind::Button, "", false, None),
        ]
    );
}

#[test]
fn a_file_without_an_acroform_has_no_fields_and_no_outline() {
    let bytes = file(&[
        (1, "<< /Type /Catalog /Pages 2 0 R >>"),
        (2, "<< /Type /Pages /Kids [3 0 R] /Count 1 >>"),
        (3, "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] >>"),
    ]);
    let doc = open(&bytes);
    assert!(doc.form_fields().is_empty());
    assert!(doc.outline().is_empty());
    assert!(doc.page_links(0).is_empty());
}
