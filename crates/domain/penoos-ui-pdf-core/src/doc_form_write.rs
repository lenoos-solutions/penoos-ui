//! Setting a form field's value. This builds the replacement object only; the file is changed by
//! [`crate::write_incremental_update`].

use crate::doc_forms::{FieldKind, field_kind};
use crate::object::{Dict, Object};
use crate::object_text::{text_string_bytes, write_dict};
use crate::{Document, ObjectUpdate, PdfError};

impl<'a> Document<'a> {
    /// Builds the object that sets the value of a form field, for an incremental update.
    ///
    /// `value` is text for a text or choice field, and a state name such as `Yes` or `Off` for a
    /// check box or radio button. The update is the field's dictionary with `/V` replaced. Only
    /// `/V` changes: appearance streams (`/AP`, `/AS`) are not regenerated.
    ///
    /// Fails with `PdfError::Invalid` for an unknown field, a read-only field, a kind that cannot
    /// take a value (signature, push button, or unknown), a field that is not an indirect object,
    /// and an encrypted file (an update would store plain text).
    pub fn set_field_value(&self, field_name: &str, value: &str) -> Result<ObjectUpdate, PdfError> {
        if self.is_encrypted() {
            return Err(PdfError::Invalid(
                "form values cannot be written to an encrypted file".to_owned(),
            ));
        }
        let field = self
            .terminal_fields()
            .into_iter()
            .find(|field| field.name == field_name)
            .ok_or_else(|| PdfError::Invalid(format!("no form field named {field_name}")))?;
        let kind = field_kind(field.ft.as_deref(), field.ff);
        if field.ff & 1 != 0 {
            return Err(PdfError::Invalid(format!(
                "field {field_name} is read only"
            )));
        }
        let new_value = match kind {
            FieldKind::Text | FieldKind::Choice => Object::Str(text_string_bytes(value)),
            FieldKind::Checkbox | FieldKind::Radio => Object::Name(value.as_bytes().to_vec()),
            _ => {
                return Err(PdfError::Invalid(format!(
                    "field {field_name} cannot take a value"
                )));
            }
        };
        let reference = field
            .reference
            .ok_or_else(|| PdfError::Invalid("field is not an indirect object".to_owned()))?;
        let mut dict: Dict = field.dict;
        dict.insert(b"V".to_vec(), new_value);
        let mut body = String::new();
        write_dict(&mut body, &dict)?;
        Ok(ObjectUpdate {
            num: reference.num,
            r#gen: reference.r#gen,
            body,
        })
    }
}
