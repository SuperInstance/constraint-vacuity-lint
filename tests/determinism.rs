//! Two runs of the lint over the same set produce the same bytes.

mod common;

#[test]
fn linting_twice_produces_the_same_bytes() {
    for name in common::FIXTURES {
        let first = common::rendered(name);
        let second = common::rendered(name);
        assert_eq!(
            first, second,
            "the report for {} is not deterministic",
            name
        );
    }
}

#[test]
fn two_independently_parsed_copies_of_a_set_produce_the_same_bytes() {
    for name in common::FIXTURES {
        let first = common::rendered(name);
        let set = common::load(name);
        let again = constraint_vacuity_lint::parse_set(&constraint_vacuity_lint::render_set(&set))
            .expect("the rendered set parses again");
        let report = constraint_vacuity_lint::lint(&again);
        let second = constraint_vacuity_lint::render_report(&again, &report);
        assert_eq!(first, second, "the report for {} is not stable", name);
    }
}
