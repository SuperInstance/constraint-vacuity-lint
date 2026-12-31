//! The canonical JSON form: it round-trips, and it refuses what it does
//! not define.

mod common;

use constraint_vacuity_lint::{parse_set, render_set, CodecError};

#[test]
fn every_fixture_round_trips_through_the_canonical_form() {
    for name in common::FIXTURES {
        let set = common::load(name);
        let rendered = render_set(&set);
        let again = parse_set(&rendered).unwrap_or_else(|e| panic!("{}: {}", name, e));
        assert_eq!(again, set, "the round trip changed {}", name);
        assert_eq!(render_set(&again), rendered, "the rendering is not stable");
    }
}

#[test]
fn a_document_with_the_wrong_version_is_refused() {
    let text = r#"{"version": "CVL2", "constraints": []}"#;
    match parse_set(text) {
        Err(CodecError::Version { version }) => assert_eq!(version, "CVL2"),
        other => panic!("expected a version refusal, got {:?}", other),
    }
}

#[test]
fn a_document_that_is_not_json_is_refused() {
    assert!(parse_set("not json at all").is_err());
}

#[test]
fn a_float_in_the_canonical_form_is_refused() {
    let text = r#"{"version": "CVL1", "constraints": [{"id": "C", "kind": "prohibition",
        "forbids": [{"equals": {"field": "spend", "value": 1.5}}]}]}"#;
    assert!(parse_set(text).is_err(), "a float must not enter the form");
}

#[test]
fn a_repeated_key_is_refused() {
    let text = r#"{"version": "CVL1", "version": "CVL1"}"#;
    assert!(
        parse_set(text).is_err(),
        "a repeated key must not enter the form"
    );
}

#[test]
fn an_unknown_value_kind_is_refused_with_a_named_error() {
    let text = r#"{"version": "CVL1", "fields": [{"name": "spend", "kinds": ["decimal"]}]}"#;
    match parse_set(text) {
        Err(CodecError::Unknown { value, .. }) => assert_eq!(value, "decimal"),
        other => panic!("expected an unknown-value refusal, got {:?}", other),
    }
}

#[test]
fn a_missing_key_is_refused_with_a_named_error() {
    let text = r#"{"version": "CVL1", "constraints": [{"kind": "prohibition"}]}"#;
    match parse_set(text) {
        Err(CodecError::Missing { key, .. }) => assert_eq!(key, "id"),
        other => panic!("expected a missing-key refusal, got {:?}", other),
    }
}
