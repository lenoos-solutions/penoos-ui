# penoos-ui-pdf-core: known limits

Each limit has an ID, a priority, and the next step. Work is taken from the highest priority
first, as [AGENTS.md §3.5](../../../../AGENTS.md) requires.

| Priority | Meaning |
|----------|---------|
| P0 | Blocks a documented P0 requirement in [doc 13 §1](../../../../docs/architecture/drafts/13-pdf-subsystem.md), or is a correctness or safety defect. |
| P1 | A documented requirement that is not blocking. |
| P2 | A later stage, or a convenience. |

The consolidated register, with every crate, is [doc 13 §14](../../../../docs/architecture/drafts/13-pdf-subsystem.md#14-known-limits-and-implementation-priority).

| ID | Priority | Area | Limit | Next step |
|----|----------|------|-------|-----------|
| KL-PDF-01 | P0 | Images | Progressive JPEG (SOF2), lossless, arithmetic, and 12-bit JPEG are refused. | Progressive decoder (spectral selection and successive approximation), then 12-bit. |
| KL-PDF-02 | P0 | Images | JPEG 2000 (JPXDecode), JBIG2Decode, and CCITTFaxDecode are refused. | One decoder per filter, each tested against a reference encoder's output. |
| KL-PDF-03 | P0 | Filters | LZWDecode is not implemented. | LZW decoder with EarlyChange, shared with content streams. |
| KL-PDF-04 | P1 | Fonts | Type 0 fonts with a non-Identity CMap read codes as two bytes. | Parse predefined and embedded CMaps. |
| KL-PDF-05 | P1 | Fonts | Vertical writing (vertical CMaps, W2 and DW2 metrics, text rise) is not supported. | Vertical metrics and writing mode. |
| KL-PDF-06 | P1 | Fonts | CFF custom Encoding and Expert charsets are not read; CharstringType 1 is rejected. | Read the custom encoding; add Expert charsets. |
| KL-PDF-07 | P1 | Fonts | TrueType composite glyphs treat point-matching arguments as a zero offset; no post glyph names. | Implement point matching. |
| KL-PDF-08 | P1 | Fonts | Type 1 flex is drawn from its end points; hint-replacement OtherSubrs pass through; FontMatrix uses only its scale term. | Full flex and FontMatrix. |
| KL-PDF-09 | P1 | Colour | Separation, DeviceN, and Lab colour spaces paint black. | Tint transforms through functions; Lab conversion. |
| KL-PDF-10 | P1 | Colour | ICC profiles are not parsed; CMYK is a polynomial estimate. | Parse ICC profiles for ICCBased and colour-managed CMYK. |
| KL-PDF-11 | P1 | Graphics | Shading (`sh`), patterns, alpha, and blend modes are not supported. | Transparency from ExtGState first, then shading and patterns. |
| KL-PDF-12 | P1 | Security | The public-key security handler (`/Adobe.PubSec`) is not supported. | Recipient decryption, after OQ-PDF-04. |
| KL-PDF-13 | P1 | Security | Encryption on write covers R4 (AES-128) only. | R6 writer, using the existing AES and SHA-2 code. |
| KL-PDF-14 | P1 | Security | SASLprep does not apply NFKC; the bidi check approximates letter classes. | Unicode normalisation data. |
| KL-PDF-15 | P1 | Security | AES and hash code is table-based and not constant-time. | Constant-time implementation, or an accepted and documented threat model. |
| KL-PDF-16 | P1 | Signatures | No CMS/PKCS#7 verification and no certificate chain. The status reports both as unverified. | CMS parser and verifier, after OQ-PDF-04. |
| KL-PDF-17 | P1 | Signatures | The signature field is not attached to a page; no `/M` date; `Pkcs11Signer` is a stub. | Attach to the page; PKCS#11 as decided in OQ-PDF-02. |
| KL-PDF-18 | P1 | Forms | Form writes set values through an incremental text fragment; appearance streams are not regenerated. | Generate appearance streams. |
| KL-PDF-19 | P2 | Forms | XFA is detected but not rendered. | Read-only fallback in 1.x (OQ-PDF-01). |
| KL-PDF-20 | P1 | Annotations | The annotation writer returns object text; no save path writes an incremental update for annotations. | Incremental-update writer used by the viewer's save path. |
| KL-PDF-21 | P2 | Multimedia | RichMedia, Screen, Sound, and Movie annotations are not rendered; there is no media player. | Media follow-up with a sandboxed player. |

Last reviewed: 2026-12-02.
