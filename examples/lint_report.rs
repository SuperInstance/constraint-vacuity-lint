//! Print the lint report for every fixture, so the goldens can be pinned
//! from a real run rather than written by hand.
//!
//! ```text
//! cargo run --example lint_report
//! ```

use constraint_vacuity_lint::{lint, parse_set, render_report};

const FIXTURES: [&str; 8] = [
    "clean.json",
    "d1_no_failure_mode.json",
    "d1_witness_does_not_fire.json",
    "d2_derived_right.json",
    "d3_undefined_predicate.json",
    "d4_inverted_permission.json",
    "d5_unreachable_by_construction.json",
    "d5_declared_unreachable.json",
];

fn main() {
    for name in FIXTURES {
        let path = format!("{}/examples/{}", env!("CARGO_MANIFEST_DIR"), name);
        let text = std::fs::read_to_string(&path).expect("the fixture ships with the crate");
        let set = parse_set(&text).expect("the fixture parses");
        let report = lint(&set);
        println!("=== {}", name);
        print!("{}", render_report(&set, &report));
    }
}
