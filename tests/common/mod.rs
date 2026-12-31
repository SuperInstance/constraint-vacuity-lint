//! Shared helpers for the integration tests.

#![allow(dead_code)]

use constraint_vacuity_lint::{parse_set, ConstraintSet};

/// The fixture files, in the order the goldens are pinned.
pub const FIXTURES: [&str; 8] = [
    "clean.json",
    "d1_no_failure_mode.json",
    "d1_witness_does_not_fire.json",
    "d2_derived_right.json",
    "d3_undefined_predicate.json",
    "d4_inverted_permission.json",
    "d5_unreachable_by_construction.json",
    "d5_declared_unreachable.json",
];

/// Read a fixture and parse it into a constraint set.
pub fn load(name: &str) -> ConstraintSet {
    let path = format!("{}/examples/{}", env!("CARGO_MANIFEST_DIR"), name);
    let text =
        std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {}: {}", path, e));
    parse_set(&text).unwrap_or_else(|e| panic!("cannot parse {}: {}", name, e))
}

/// The rendered report for a fixture.
pub fn rendered(name: &str) -> String {
    let set = load(name);
    let report = constraint_vacuity_lint::lint(&set);
    constraint_vacuity_lint::render_report(&set, &report)
}
