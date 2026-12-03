//! Local AI consent, licence and budget tests.

use penoos_ui_local_ai::{Budget, Consent, Licence, Model, Registry};

fn model(id: &str) -> Model {
    Model {
        id: id.into(),
        name: "Test model".into(),
        sha256: "a".repeat(64),
        bytes: 10_000_000,
        licence: Licence::Allowed,
    }
}

#[test]
fn consent_is_required_before_a_model_runs() {
    let mut registry = Registry::new();
    registry.register(model("tiny")).unwrap();
    assert_eq!(
        registry.allowed("tiny").unwrap_err().to_string(),
        "model `tiny` is blocked by consent or licence"
    );
    registry.consent("tiny", Consent::Granted).unwrap();
    assert_eq!(registry.allowed("tiny").unwrap().id, "tiny");
    registry.consent("tiny", Consent::Denied).unwrap();
    assert!(registry.allowed("tiny").is_err());
}

#[test]
fn bad_hashes_duplicates_and_denied_licences_are_rejected() {
    let mut registry = Registry::new();
    let mut bad = model("bad");
    bad.sha256 = "short".into();
    assert!(registry.register(bad).is_err());
    let mut denied = model("secret");
    denied.licence = Licence::Denied;
    assert!(registry.register(denied).is_err());
    registry.register(model("tiny")).unwrap();
    assert!(registry.register(model("tiny")).is_err());
}

#[test]
fn the_budget_is_explicit_and_bounded() {
    let budget = Budget::default();
    assert_eq!(budget.max_memory_mib, 1024);
    assert_eq!(budget.max_ms, 5_000);
}
