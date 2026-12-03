# penoos-ui-pdf-core

Parses PDF files, interprets page content, decodes fonts and images, and reads or writes the
standard security handler and signatures. It is `std` only and never panics on malformed input:
every read is bounded by `Limits` and returns `PdfError`.

| Feature | Status |
|---------|--------|
| Object parser, xref streams, object streams, repair mode | Supported |
| Content interpreter, display list, text and search | Supported (some colour spaces and graphics operators are missing) |
| Embedded fonts: TrueType, CFF, Type 1 outlines | Supported (see known limits) |
| Images: raw, Indexed, Gray, RGB, CMYK, DCT baseline, masks | Supported (progressive JPEG, JPX, JBIG2, CCITT, LZW refused) |
| Standard security handler, R2 to R6, decryption | Supported |
| Encryption on write | R4 only |
| Signatures: fields and byte-range digest | Supported; no CMS verification |
| Annotations, forms, outline, destinations, links | Supported (read) |

## Example

```rust
use penoos_ui_pdf_core::{Document, Limits};

let bytes = std::fs::read("file.pdf")?;
let doc = Document::open(&bytes, Limits::default())?;
let pages = doc.page_count()?;
```

Encrypted files that need a password fail with `PdfError::PasswordRequired`. Open them with
`Document::open_with_password`.

## Known limits

Open limits, with priorities and next steps, are in [docs/known-limits.md](./docs/known-limits.md).
The consolidated register is in [doc 13 §14](../../../docs/architecture/drafts/13-pdf-subsystem.md).
The plan for the PDF subsystem is in [docs/planning.md](../../../docs/planning.md).
