//! Digital signing through a caller-supplied [`Signer`].
//!
//! [`sign_document`] appends an incremental update that holds a signature dictionary and an
//! invisible signature field. The `/Contents` string is a zero-filled placeholder of a fixed size,
//! and `/ByteRange` covers every byte outside it. The SHA-256 of those bytes is passed to the
//! signer, and the blob the signer returns is written into the placeholder as hex.
//!
//! The library never holds a private key and does not check the CMS blob. The signer is trusted to
//! produce a valid PKCS#7 or CMS `SignedData` that embeds the digest, so a file signed here has no
//! validity claim from this crate. [`crate::SignatureStatus`] reports only the byte-range check.
//! The signature field is not placed on a page yet, so it is invisible; `request.page` is checked
//! to exist and nothing more.

use crate::crypto::sha2::sha256;
use crate::object::{Dict, ObjRef, Object};
use crate::object_text::{text_string_bytes, write_dict};
use crate::{Document, Limits, ObjectUpdate, PdfError, write_incremental_update};

/// The default size of the `/Contents` placeholder, in bytes of DER.
pub const DEFAULT_PLACEHOLDER_BYTES: usize = 16 * 1024;
/// The largest placeholder accepted, so a request cannot ask for an unbounded allocation.
const MAX_PLACEHOLDER_BYTES: usize = 1024 * 1024;
/// A fixed-width `/ByteRange` placeholder, so the offsets can be written after the bytes are laid
/// out without moving anything.
const BYTE_RANGE_PLACEHOLDER: &str = "0000000000 0000000000 0000000000 0000000000";

/// A signing request: the field to create and the text shown in the signature dictionary.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SigningRequest {
    /// Field name. It must not already exist in the document.
    pub field: String,
    /// Reason shown in the signature field. Empty to omit.
    pub reason: String,
    /// Location name. Empty to omit.
    pub location: String,
    /// The zero-based page the signature belongs to. It must exist.
    pub page: usize,
    /// Bytes of DER reserved for the signer's output. The blob must fit, or signing fails.
    pub placeholder_bytes: usize,
}

impl SigningRequest {
    /// A signing request with a field name and reason, on page 0 with the default placeholder size.
    pub fn new(field: &str, reason: &str) -> Self {
        Self {
            field: field.to_owned(),
            reason: reason.to_owned(),
            location: String::new(),
            page: 0,
            placeholder_bytes: DEFAULT_PLACEHOLDER_BYTES,
        }
    }
}

/// Produces the CMS signature for a document. Implementations hold the private key; the PDF core
/// never does.
pub trait Signer {
    /// Returns a DER-encoded CMS `SignedData` (PKCS#7) blob for `digest_input`.
    ///
    /// `digest_input` is the 32-byte SHA-256 of the bytes covered by `/ByteRange`, the digest a
    /// CMS `messageDigest` attribute carries. The signer must embed it in the blob. The blob may be
    /// at most `SigningRequest::placeholder_bytes` long.
    fn sign(&self, digest_input: &[u8]) -> Result<Vec<u8>, PdfError>;
}

/// A signer that uses a PKCS#11 token (a hardware token or an HSM).
///
/// Not implemented. Per OQ-PDF-02, PKCS#11 is the 1.0 plan for desktop Linux key storage. Until it
/// lands, [`Signer::sign`] fails with `PdfError::Invalid`, so no unsigned or partly signed output is
/// produced.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pkcs11Signer {
    /// Path of the PKCS#11 module, such as a vendor `.so` file.
    pub module_path: String,
    /// Label of the private key object on the token.
    pub key_label: String,
}

impl Signer for Pkcs11Signer {
    fn sign(&self, _digest_input: &[u8]) -> Result<Vec<u8>, PdfError> {
        Err(PdfError::Invalid(
            "PKCS#11 signing is not implemented yet (OQ-PDF-02)".to_owned(),
        ))
    }
}

/// A signing plan with reserved PDF byte ranges.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SigningPlan {
    /// The request.
    pub request: SigningRequest,
    /// Byte range `[start,end]` pairs reserved for the signature.
    pub ranges: Vec<(usize, usize)>,
}

impl SigningPlan {
    /// Creates a plan with one document byte range and one signature-content range.
    pub fn reserve(bytes: usize, request: SigningRequest) -> Result<Self, PdfError> {
        if bytes == 0 {
            return Err(PdfError::Invalid(
                "cannot sign an empty document".to_owned(),
            ));
        }
        Ok(Self {
            request,
            ranges: vec![(0, bytes), (bytes, bytes)],
        })
    }
}

/// Signs a document and returns the whole new file, which is the original bytes followed by an
/// incremental update.
///
/// The steps are: add the signature dictionary and field, fix `/ByteRange` around a placeholder of
/// `request.placeholder_bytes` zero bytes, hash the covered bytes with SHA-256, call
/// `signer.sign` with that digest, and write the returned blob into the placeholder.
///
/// Fails with `PdfError::Invalid` for an empty field name, a placeholder size of zero or over one
/// MiB, a page that does not exist, a field name already in use, an encrypted or repaired file (see
/// [`write_incremental_update`]), a signer error, an empty blob, or a blob larger than the
/// placeholder.
pub fn sign_document(
    bytes: &[u8],
    request: &SigningRequest,
    signer: &dyn Signer,
) -> Result<Vec<u8>, PdfError> {
    if request.field.is_empty() {
        return Err(invalid("the signature field needs a name"));
    }
    if request.placeholder_bytes == 0 || request.placeholder_bytes > MAX_PLACEHOLDER_BYTES {
        return Err(invalid("the signature placeholder must be 1 byte to 1 MiB"));
    }
    let doc = Document::open(bytes, Limits::default())?;
    if doc.is_encrypted() {
        return Err(invalid("signing an encrypted file is not supported"));
    }
    doc.page(request.page)?;
    if doc
        .terminal_fields()
        .iter()
        .any(|field| field.name == request.field)
    {
        return Err(invalid(&format!(
            "a field named {} already exists",
            request.field
        )));
    }

    let sig_num = next_object_number(&doc);
    let field_num = sig_num + 1;
    let sig_ref = ObjRef {
        num: sig_num,
        r#gen: 0,
    };
    let field_ref = ObjRef {
        num: field_num,
        r#gen: 0,
    };
    let hex_len = request.placeholder_bytes * 2;

    let mut updates = Vec::new();
    let (mut form, form_ref) = acroform(&doc)?;
    let mut fields = doc.array_of(form.get("Fields"));
    fields.push(Object::Ref(field_ref));
    form.insert(b"Fields".to_vec(), Object::Array(fields));
    form.insert(b"SigFlags".to_vec(), Object::Int(3));
    match form_ref {
        Some(r) => updates.push(ObjectUpdate {
            num: r.num,
            r#gen: r.r#gen,
            body: dict_text(&form)?,
        }),
        None => {
            let (mut catalog, root) = catalog_dict(&doc)?;
            catalog.insert(b"AcroForm".to_vec(), Object::Dict(form));
            updates.push(ObjectUpdate {
                num: root.num,
                r#gen: root.r#gen,
                body: dict_text(&catalog)?,
            });
        }
    }

    let mut sig = Dict::new();
    sig.insert(b"Type".to_vec(), Object::Name(b"Sig".to_vec()));
    sig.insert(b"Filter".to_vec(), Object::Name(b"Adobe.PPKLite".to_vec()));
    sig.insert(
        b"SubFilter".to_vec(),
        Object::Name(b"adbe.pkcs7.detached".to_vec()),
    );
    if !request.reason.is_empty() {
        sig.insert(
            b"Reason".to_vec(),
            Object::Str(text_string_bytes(&request.reason)),
        );
    }
    if !request.location.is_empty() {
        sig.insert(
            b"Location".to_vec(),
            Object::Str(text_string_bytes(&request.location)),
        );
    }
    // The dictionary text ends with " >>". The placeholders are appended before that close.
    let sig_text = dict_text(&sig)?;
    let inner = sig_text
        .strip_suffix(" >>")
        .ok_or_else(|| invalid("unexpected dictionary text"))?;
    updates.push(ObjectUpdate {
        num: sig_num,
        r#gen: 0,
        body: format!(
            "{inner} /ByteRange [{BYTE_RANGE_PLACEHOLDER}] /Contents <{}> >>",
            "0".repeat(hex_len)
        ),
    });

    let mut field = Dict::new();
    field.insert(b"Type".to_vec(), Object::Name(b"Annot".to_vec()));
    field.insert(b"Subtype".to_vec(), Object::Name(b"Widget".to_vec()));
    field.insert(b"FT".to_vec(), Object::Name(b"Sig".to_vec()));
    field.insert(
        b"T".to_vec(),
        Object::Str(text_string_bytes(&request.field)),
    );
    field.insert(b"V".to_vec(), Object::Ref(sig_ref));
    field.insert(b"Rect".to_vec(), Object::Array(vec![Object::Int(0); 4]));
    field.insert(b"F".to_vec(), Object::Int(4));
    updates.push(ObjectUpdate {
        num: field_num,
        r#gen: 0,
        body: dict_text(&field)?,
    });

    let mut out = write_incremental_update(bytes, &updates)?;
    fill_signature(&mut out, request.placeholder_bytes, signer)?;
    Ok(out)
}

/// Writes the byte range, hashes it, calls the signer, and writes the blob into the placeholder.
/// The placeholder has the same length before and after, so no offset moves.
fn fill_signature(
    out: &mut [u8],
    placeholder_bytes: usize,
    signer: &dyn Signer,
) -> Result<(), PdfError> {
    let contents = b"/Contents <";
    let at = rfind(out, contents).ok_or_else(|| invalid("signature placeholder is missing"))?;
    let lt = at + b"/Contents ".len();
    let gt = lt + 1 + 2 * placeholder_bytes;
    if out.get(gt) != Some(&b'>') {
        return Err(invalid("signature placeholder is malformed"));
    }
    let range_key = b"/ByteRange [";
    let range_at = rfind(out, range_key)
        .ok_or_else(|| invalid("signature byte range is missing"))?
        + range_key.len();
    let total = out.len();
    let range = format!(
        "{:010} {:010} {:010} {:010}",
        0,
        lt,
        gt + 1,
        total - (gt + 1)
    );
    out[range_at..range_at + range.len()].copy_from_slice(range.as_bytes());

    let mut signed = Vec::with_capacity(total);
    signed.extend_from_slice(&out[..lt]);
    signed.extend_from_slice(&out[gt + 1..]);
    let digest = sha256(&signed);

    let blob = signer.sign(&digest)?;
    if blob.is_empty() {
        return Err(invalid("the signer returned no bytes"));
    }
    if blob.len() > placeholder_bytes {
        return Err(invalid(&format!(
            "the signature is {} bytes, but the placeholder holds {placeholder_bytes}",
            blob.len()
        )));
    }
    let mut hex: String = blob.iter().map(|b| format!("{b:02X}")).collect();
    hex.extend(std::iter::repeat_n('0', 2 * placeholder_bytes - hex.len()));
    out[lt + 1..gt].copy_from_slice(hex.as_bytes());
    Ok(())
}

/// The AcroForm dictionary, and its reference when it is an indirect object. A new one is created
/// when the catalog has none.
fn acroform(doc: &Document<'_>) -> Result<(Dict, Option<ObjRef>), PdfError> {
    let (catalog, _) = catalog_dict(doc)?;
    match catalog.get("AcroForm") {
        Some(Object::Ref(r)) => {
            let dict = doc
                .object(*r)?
                .as_dict()
                .cloned()
                .ok_or_else(|| invalid("/AcroForm is not a dictionary"))?;
            Ok((dict, Some(*r)))
        }
        Some(Object::Dict(dict)) => Ok((dict.clone(), None)),
        None => Ok((Dict::new(), None)),
        Some(_) => Err(invalid("/AcroForm is not a dictionary")),
    }
}

/// The catalog dictionary and its reference, from the trailer's `/Root`.
fn catalog_dict(doc: &Document<'_>) -> Result<(Dict, ObjRef), PdfError> {
    let Some(Object::Ref(root)) = doc.trailer().get("Root") else {
        return Err(invalid("the trailer has no /Root reference"));
    };
    let dict = doc
        .object(*root)?
        .as_dict()
        .cloned()
        .ok_or_else(|| invalid("the catalog is not a dictionary"))?;
    Ok((dict, *root))
}

/// The first object number that no xref entry or trailer `/Size` uses.
fn next_object_number(doc: &Document<'_>) -> u32 {
    let highest = doc.xref.keys().copied().max().unwrap_or(0);
    let size = match doc.trailer().get("Size") {
        Some(Object::Int(n)) => u32::try_from(*n).unwrap_or(0),
        _ => 0,
    };
    highest.max(size.saturating_sub(1)) + 1
}

fn dict_text(dict: &Dict) -> Result<String, PdfError> {
    let mut text = String::new();
    write_dict(&mut text, dict)?;
    Ok(text)
}

fn rfind(haystack: &[u8], needle: &[u8]) -> Option<usize> {
    haystack.windows(needle.len()).rposition(|w| w == needle)
}

fn invalid(message: &str) -> PdfError {
    PdfError::Invalid(message.to_owned())
}
