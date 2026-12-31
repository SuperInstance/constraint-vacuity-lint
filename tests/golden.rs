//! The pinned goldens: the lint's output for every fixture, byte for byte.
//!
//! The goldens were pinned from a real run (`cargo run --example
//! lint_report`), not written by hand. If a change to the lint moves the
//! output, this test says so.

mod common;

use common::FIXTURES;

/// The golden directory.
const GOLDEN_DIR: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/golden");

#[test]
fn every_fixture_matches_its_pinned_golden() {
    for name in FIXTURES {
        let path = format!("{}/{}", GOLDEN_DIR, name.replace(".json", ".txt"));
        let expected = std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("cannot read the golden {}: {}", path, e));
        let actual = common::rendered(name);
        assert_eq!(
            actual, expected,
            "the golden for {} moved; re-pin it from a real run if the change is intended",
            name
        );
    }
}
