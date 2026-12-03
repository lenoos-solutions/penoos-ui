//! Behaviour of penoos-ui-validate: complete error collection, paths, rules, and the error tree.

use penoos_ui_json::{Segment, Value, parse, to_json_string};
use penoos_ui_validate::{Issue, Rule, Schema, array, boolean, custom, integer, string};

fn field(name: &str) -> Segment {
    Segment::Field(name.to_owned())
}

fn user_schema() -> Schema {
    Schema::new()
        .required("username", string().min_len(3).max_len(12))
        .required("email", string().email())
        .optional("age", integer().range(18..=120))
}

#[test]
fn valid_input_passes() {
    let input = parse(r#"{"username":"ada","email":"ada@example.com","age":36}"#).unwrap();
    assert_eq!(user_schema().validate(&input), Ok(()));
}

#[test]
fn collects_every_field_error_not_only_the_first() {
    let input = parse(r#"{"email":"nope","age":5}"#).unwrap();
    let errors = user_schema().validate(&input).unwrap_err();
    assert_eq!(errors.len(), 3);
    assert_eq!(errors.at(&[field("username")])[0].code, "VAL-REQUIRED");
    assert_eq!(errors.at(&[field("email")])[0].kind, "email_rule");
    assert_eq!(errors.at(&[field("age")])[0].code, "VAL-RANGE");
}

#[test]
fn optional_members_may_be_absent_or_null_but_required_ones_may_not() {
    let input = parse(r#"{"username":"ada","email":null,"age":null}"#).unwrap();
    let errors = user_schema().validate(&input).unwrap_err();
    assert_eq!(errors.len(), 1);
    assert_eq!(errors.at(&[field("email")])[0].code, "VAL-REQUIRED");
    assert!(errors.at(&[field("age")]).is_empty());
}

#[test]
fn wrong_json_type_is_a_type_error() {
    let input = parse(r#"{"username":"ada","email":42}"#).unwrap();
    let errors = user_schema().validate(&input).unwrap_err();
    let email = &errors.at(&[field("email")])[0];
    assert_eq!((email.code, email.kind), ("VAL-TYPE", "type_rule"));
    assert_eq!(email.message, "validation.expected_string");
}

#[test]
fn email_shape_boundaries() {
    let rule = string().email();
    for good in ["a@b.co", "first.last@sub.example.org"] {
        assert!(
            rule.check(&Value::String(good.to_owned())).is_empty(),
            "{good}"
        );
    }
    for bad in ["a@b", "@b.co", "a b@c.d", "a@@b.co", "a@b..co", "a@b."] {
        assert!(
            !rule.check(&Value::String(bad.to_owned())).is_empty(),
            "{bad}"
        );
    }
}

#[test]
fn lengths_count_characters_not_bytes() {
    let rule = string().max_len(2);
    assert!(rule.check(&Value::String("éé".to_owned())).is_empty());
    assert!(!rule.check(&Value::String("ééé".to_owned())).is_empty());
}

#[test]
fn array_items_are_addressed_by_index_and_rendered_with_null_gaps() {
    let schema = Schema::new().required(
        "products",
        array(Schema::new().required("name", string().min_len(1))),
    );
    let input =
        parse(r#"{"products":[{"name":"a"},{"name":"b"},{"name":"c"},{"name":""}]}"#).unwrap();
    let errors = schema.validate(&input).unwrap_err();
    let path = [field("products"), Segment::Index(3), field("name")];
    assert_eq!(errors.at(&path)[0].code, "VAL-MIN-LENGTH");
    assert_eq!(errors.at(&path)[0].field, "name");

    let tree = errors.to_value();
    let products = tree.get("products").and_then(Value::as_array).unwrap();
    assert_eq!(products.len(), 4);
    assert_eq!(products[0], Value::Null);
    assert!(products[3].get("name").is_some());
}

#[test]
fn error_tree_matches_the_documented_shape() {
    let input = parse(r#"{"email":"ada@example.com"}"#).unwrap();
    let errors = user_schema().validate(&input).unwrap_err();
    assert_eq!(
        to_json_string(&errors.to_value()).unwrap(),
        r#"{"username":{"errors":[{"code":"VAL-REQUIRED","type":"required_rule","field":"username","message":"validation.required"}]}}"#
    );
}

#[test]
fn custom_rules_plug_into_schemas() {
    struct NotReserved;
    impl Rule for NotReserved {
        fn check(&self, value: &Value) -> Vec<Issue> {
            if value.as_str() == Some("admin") {
                vec![Issue::new(
                    "VAL-RESERVED",
                    "custom_rule",
                    "validation.reserved",
                )]
            } else {
                Vec::new()
            }
        }
    }
    let schema = Schema::new().required("username", NotReserved);
    let input = parse(r#"{"username":"admin"}"#).unwrap();
    let errors = schema.validate(&input).unwrap_err();
    assert_eq!(errors.at(&[field("username")])[0].code, "VAL-RESERVED");

    let even = custom("VAL-EVEN", "custom_rule", "validation.odd", |v| {
        v.as_f64().is_some_and(|n| n % 2.0 == 0.0)
    });
    assert!(even.check(&Value::Number(3.0)).len() == 1);
    assert!(boolean().check(&Value::Bool(true)).is_empty());
}
