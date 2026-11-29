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

fn non_empty(value: &str) -> Result<(), String> {
    if value.is_empty() {
        Err("must not be empty".into())
    } else {
        Ok(())
    }
}

fn at_most_ten(value: &u32) -> Result<(), String> {
    if *value <= 10 {
        Ok(())
    } else {
        Err(format!("{value} is above 10"))
    }
}

#[derive(Props, Debug)]
struct FieldProps {
    #[prop(validate = non_empty)]
    name: String,
    #[prop(default = 1, validate = at_most_ten)]
    count: u32,
}

#[test]
fn validator_rejects_a_value_and_names_the_prop() {
    let error = FieldProps::builder()
        .name(String::new())
        .build()
        .unwrap_err();
    assert_eq!(error.component(), "FieldProps");
    assert_eq!(error.prop(), "name");
    assert_eq!(error.reason(), Some("must not be empty"));
    assert_eq!(
        error.to_string(),
        "component `FieldProps` rejected prop `name`: must not be empty"
    );
}

#[test]
fn validator_runs_on_the_default_and_accepts_valid_values() {
    let error = FieldProps::builder()
        .name("a".into())
        .count(11)
        .build()
        .unwrap_err();
    assert_eq!(error.prop(), "count");
    assert_eq!(error.reason(), Some("11 is above 10"));

    let props = FieldProps::builder().name("a".into()).build().unwrap();
    assert_eq!(props.name, "a");
    assert_eq!(props.count, 1);
}
