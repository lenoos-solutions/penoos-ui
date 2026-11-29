//! Behavior of `#[derive(Props)]`: required fields, optional fields, and defaults.

use penoos_macros::Props;
use penoos_view::PropsError;

#[derive(Props, Debug, PartialEq)]
struct ButtonProps {
    label: String,
    subtitle: Option<String>,
    #[prop(default = 3)]
    size: u32,
}

#[test]
fn build_fails_naming_the_first_missing_required_prop() {
    let error = ButtonProps::builder().size(4).build().unwrap_err();
    assert_eq!(error, PropsError::missing("ButtonProps", "label"));
    assert_eq!(
        error.to_string(),
        "component `ButtonProps` is missing required prop `label`"
    );
}

#[test]
fn optional_field_defaults_to_none_and_default_attribute_applies() {
    let props = ButtonProps::builder().label("Save".into()).build().unwrap();
    assert_eq!(
        props,
        ButtonProps {
            label: "Save".into(),
            subtitle: None,
            size: 3,
        }
    );
}

#[test]
fn set_values_override_optional_and_default_fields() {
    let props = ButtonProps::builder()
        .label("Save".into())
        .subtitle(Some("Ctrl+S".into()))
        .size(5)
        .build()
        .unwrap();
    assert_eq!(props.subtitle.as_deref(), Some("Ctrl+S"));
    assert_eq!(props.size, 5);
}
