//! The vacuity audit of the lint itself, and the pre-registered kill.
//!
//! Every detector ships a fixture that fires it, and only it. A lint that
//! cannot detect the disease it exists to detect would certify exactly the
//! failure it was built to find.

mod common;

use common::load;

use constraint_vacuity_lint::{
    lint, Constraint, ConstraintSet, Disease, GroundFact, Grounding, LintVerdict, PredicateUse,
    Role, Witness, WitnessField,
};

#[test]
fn d1_a_constraint_that_names_no_failure_mode_is_flagged() {
    let set = load("d1_no_failure_mode.json");
    let report = lint(&set);
    assert_eq!(
        report.findings.len(),
        1,
        "expected exactly one finding, got {:?}",
        report.findings
    );
    let finding = &report.findings[0];
    assert_eq!(finding.disease, Disease::NoConstructibleFailureMode);
    assert_eq!(finding.disease.code(), "D1");
    assert_eq!(finding.item, "C-NO-FAILURE-MODE");
    assert!(
        finding.witness.is_none(),
        "no witness can exist for a failure mode that is not named"
    );
    assert_eq!(report.verdict(), LintVerdict::Vacuous);
}

#[test]
fn d1_a_constraint_whose_witness_does_not_break_it_is_flagged() {
    let set = load("d1_witness_does_not_fire.json");
    let report = lint(&set);
    assert_eq!(report.findings.len(), 1, "{:?}", report.findings);
    let finding = &report.findings[0];
    assert_eq!(finding.disease, Disease::NoConstructibleFailureMode);
    assert_eq!(finding.item, "C-WITNESS-DOES-NOT-FIRE");
    assert!(
        finding.witness.is_some(),
        "the witness exists and is constructible; it simply does not break the rule"
    );
}

#[test]
fn d2_a_right_derived_from_its_own_subject_is_flagged() {
    let set = load("d2_derived_right.json");
    let report = lint(&set);
    assert_eq!(report.findings.len(), 1, "{:?}", report.findings);
    let finding = &report.findings[0];
    assert_eq!(finding.disease, Disease::DerivedRight);
    assert_eq!(finding.disease.code(), "D2");
    assert_eq!(finding.item, "R-MAY-CONTEST-DERIVED");
    assert!(
        finding
            .related
            .contains(&"C-CONTEST-RIGHT-HELD".to_string()),
        "the constraint that depends on the circular right is named: {:?}",
        finding.related
    );
}

#[test]
fn d3_an_undefined_predicate_under_negation_is_flagged() {
    let set = load("d3_undefined_predicate.json");
    let report = lint(&set);
    assert_eq!(report.findings.len(), 1, "{:?}", report.findings);
    let finding = &report.findings[0];
    assert_eq!(finding.disease, Disease::UndefinedPredicate);
    assert_eq!(finding.disease.code(), "D3");
    assert_eq!(finding.item, "C-REVOKED");
    assert!(finding.reason.contains("revoked"));
}

#[test]
fn d4_an_inverted_permission_is_flagged() {
    let set = load("d4_inverted_permission.json");
    let report = lint(&set);
    assert_eq!(report.findings.len(), 1, "{:?}", report.findings);
    let finding = &report.findings[0];
    assert_eq!(finding.disease, Disease::InvertedPermission);
    assert_eq!(finding.disease.code(), "D4");
    assert_eq!(finding.item, "C-INVERTED");
    assert!(finding.related.contains(&"R-MAY-CONTEST".to_string()));
}

#[test]
fn d5_a_prohibition_unreachable_by_construction_is_flagged() {
    let set = load("d5_unreachable_by_construction.json");
    let report = lint(&set);
    assert_eq!(report.findings.len(), 1, "{:?}", report.findings);
    let finding = &report.findings[0];
    assert_eq!(finding.disease, Disease::UnreachableByConstruction);
    assert_eq!(finding.disease.code(), "D5");
    assert_eq!(finding.item, "C-NO-FLOAT");
    assert!(finding.reason.contains("float"));
}

#[test]
fn the_clean_constraint_set_passes() {
    let set = load("clean.json");
    let report = lint(&set);
    assert!(
        report.findings.is_empty(),
        "the clean set must pass, got {:?}",
        report.findings
    );
    assert_eq!(report.verdict(), LintVerdict::Clean);
    assert!(report.to_verdict().accepted());
    assert!(report.undecidable.is_none());
}

// ---------------------------------------------------------------------------
// The negative controls, frozen with the kill.
// ---------------------------------------------------------------------------

#[test]
fn negative_control_a_rule_naming_a_real_failure_mode_is_not_flagged_d1() {
    let set = load("clean.json");
    let report = lint(&set);
    assert!(report
        .findings_of(Disease::NoConstructibleFailureMode)
        .is_empty());
    // The rule names its failure mode and its witness really breaks it.
    let rule = set
        .constraint("C-SPEND-CAP")
        .expect("the clean set has the rule");
    assert!(rule.failure_mode.is_some());
    assert!(rule.witness.is_some());
}

#[test]
fn negative_control_a_primitive_right_is_not_flagged_d2() {
    let set = load("clean.json");
    let report = lint(&set);
    let d2 = report.findings_of(Disease::DerivedRight);
    assert!(d2.is_empty(), "{:?}", d2);
    let right = set
        .right_by_permit("may_contest")
        .expect("the clean set has the right");
    assert!(!right.grounding.is_derived());
}

#[test]
fn negative_control_a_right_derived_from_another_subject_is_not_flagged_d2() {
    let set = load("clean.json");
    let report = lint(&set);
    let d2 = report.findings_of(Disease::DerivedRight);
    assert!(d2.is_empty(), "{:?}", d2);
    let right = set.right_by_permit("may_exit").expect("the right is there");
    assert!(right.grounding.is_derived(), "it IS derived...");
    assert_ne!(
        right.subject_kind, "agent",
        "...but it is derived over a different subject kind, so the grounding is not circular"
    );
}

#[test]
fn negative_control_a_declared_unreachable_defence_in_depth_is_not_flagged() {
    let set = load("d5_declared_unreachable.json");
    let report = lint(&set);
    assert!(
        report.findings.is_empty(),
        "a declared defence in depth is not a silent vacuity: {:?}",
        report.findings
    );
    assert!(report
        .findings_of(Disease::UnreachableByConstruction)
        .is_empty());
    assert!(report
        .findings_of(Disease::NoConstructibleFailureMode)
        .is_empty());
    assert_eq!(report.notes.len(), 1);
    assert!(report.notes[0].text.contains("declared unreachable"));
    assert_eq!(report.verdict(), LintVerdict::Clean);
}

#[test]
fn negative_control_a_declared_unreachable_rule_inside_a_clean_set_is_noted_not_flagged() {
    let set = load("clean.json");
    let report = lint(&set);
    assert!(report.findings.is_empty());
    assert_eq!(report.notes.len(), 1);
    assert_eq!(report.notes[0].item, "C-NO-FLOAT-DECLARED");
}

#[test]
fn a_set_the_lint_cannot_read_is_never_an_acceptance() {
    let set = load("undecidable.json");
    let report = lint(&set);
    assert_eq!(report.verdict(), LintVerdict::Undecidable);
    assert!(!report.to_verdict().accepted());
    assert_eq!(
        report.to_verdict(),
        constraint_vacuity_lint::Verdict::Inconclusive
    );
    assert!(report.undecidable.is_some());
}

#[test]
fn a_vacuous_set_refuses_and_names_the_disease() {
    let set = load("d1_no_failure_mode.json");
    let report = lint(&set);
    let verdict = report.to_verdict();
    assert!(!verdict.accepted());
    assert_eq!(
        verdict.refusal(),
        Some(constraint_vacuity_lint::Refusal::Infeasible)
    );
    let cert = match verdict {
        constraint_vacuity_lint::Verdict::Refuse { cert, .. } => {
            cert.expect("the refusal carries a certificate")
        }
        _ => panic!("expected a refusal"),
    };
    assert_eq!(cert.kind, constraint_vacuity_lint::lint::CERT_KIND);
    assert_eq!(cert.unit, constraint_vacuity_lint::lint::CERT_UNIT);
    assert_eq!(cert.rule, Some("D1"));
    assert_eq!(cert.bound.num(), 1);
}

// ---------------------------------------------------------------------------
// The consequence chains: what the diseases do to the rules around them.
// ---------------------------------------------------------------------------

#[test]
fn a_circular_right_makes_the_rule_that_forbids_its_absence_a_no_op() {
    // The rule forbids the absence of a right that is derived from its own
    // subject matter, so the right always holds and the rule never fires.
    let mut set = ConstraintSet::new();
    set.predicates
        .push(constraint_vacuity_lint::PredicateDecl::new(
            "record",
            vec![GroundFact {
                predicate: "record".to_string(),
                about: "record".to_string(),
                conditions: vec![constraint_vacuity_lint::FieldCondition::Declared {
                    field: "record_id".to_string(),
                }],
            }],
        ));
    set.rights.push(constraint_vacuity_lint::RightDecl {
        id: "R-DERIVED".to_string(),
        permit_predicate: "may_contest".to_string(),
        exercise_predicate: None,
        subject_kind: "record".to_string(),
        grounding: Grounding::Derived {
            facts: vec![GroundFact {
                predicate: "record".to_string(),
                about: "record".to_string(),
                conditions: vec![constraint_vacuity_lint::FieldCondition::Declared {
                    field: "record_id".to_string(),
                }],
            }],
        },
    });
    let mut rule = Constraint::prohibition("C-ENTRENCH");
    rule.guards
        .push(constraint_vacuity_lint::FieldCondition::Declared {
            field: "record_id".to_string(),
        });
    rule.predicate_forbids
        .push(PredicateUse::new("may_contest", Role::Forbidden, true));
    rule.failure_mode = Some("a record that holds no right to contest".to_string());
    rule.witness = Some(Witness::new(vec![WitnessField {
        field: "record_id".to_string(),
        kind: constraint_vacuity_lint::ValueKind::Int,
        value: 1,
    }]));
    set.constraints.push(rule);

    let report = lint(&set);
    let diseases: Vec<Disease> = report.findings.iter().map(|f| f.disease).collect();
    assert!(
        diseases.contains(&Disease::DerivedRight),
        "the circular right is reported: {:?}",
        report.findings
    );
    assert!(
        diseases.contains(&Disease::NoConstructibleFailureMode),
        "and the rule that depends on it is a no-op: {:?}",
        report.findings
    );
}

#[test]
fn a_witness_that_cannot_be_built_is_not_a_witness() {
    let mut set = ConstraintSet::new();
    set.fields.push(constraint_vacuity_lint::FieldDecl::new(
        "spend",
        vec![constraint_vacuity_lint::ValueKind::Int],
    ));
    let mut rule = Constraint::prohibition("C-NO-FLOAT");
    rule.forbids
        .push(constraint_vacuity_lint::FieldCondition::Kind {
            field: "spend".to_string(),
            kind: constraint_vacuity_lint::ValueKind::Float,
        });
    rule.failure_mode = Some("a proposal that declares a fractional spend".to_string());
    rule.witness = Some(Witness::new(vec![WitnessField {
        field: "spend".to_string(),
        kind: constraint_vacuity_lint::ValueKind::Float,
        value: 1,
    }]));
    set.constraints.push(rule);

    let report = lint(&set);
    assert_eq!(report.findings.len(), 1);
    assert_eq!(
        report.findings[0].disease,
        Disease::UnreachableByConstruction
    );
    assert!(report.findings[0].reason.contains("no-op"));
}
