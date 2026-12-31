//! The canonical constraint and the gate's rule are the same thing.
//!
//! `Constraint::gate_domain` builds a constraint from the very parameters
//! `constraint_gate::Rule::domain` takes, so a rule that is linted is a rule
//! that is enforced. This test checks that the two agree about every
//! proposal in a fixed table.

use constraint_vacuity_lint::{
    lint::constraint_violated, Constraint, ConstraintSet, FieldDecl, ValueKind, Witness,
    WitnessField,
};

use constraint_gate::{admit, Domain, GateVerdict, Proposal, Rule, RuleOutcome};

fn set_and_rule() -> (ConstraintSet, Constraint) {
    let mut set = ConstraintSet::new();
    set.fields
        .push(FieldDecl::new("spend", vec![ValueKind::Int]));
    let constraint =
        Constraint::gate_domain("R-SPEND-CAP", "spend", Domain::Range { min: 0, max: 100 });
    set.constraints.push(constraint.clone());
    (set, constraint)
}

fn witness_for(proposal: &Proposal) -> Witness {
    let mut fields = Vec::new();
    for (name, value) in &proposal.fields {
        fields.push(WitnessField {
            field: (*name).to_string(),
            kind: ValueKind::Int,
            value: *value,
        });
    }
    Witness::new(fields)
}

#[test]
fn the_linted_constraint_and_the_gate_rule_agree_on_every_proposal() {
    let (set, constraint) = set_and_rule();
    let rule = Rule::domain("R-SPEND-CAP", "spend", Domain::Range { min: 0, max: 100 });
    let proposals = vec![
        Proposal::new("robot-1", "move-pallet", vec![("spend", 60)]),
        Proposal::new("robot-1", "move-pallet", vec![("spend", 150)]),
        Proposal::new("robot-1", "move-pallet", vec![("spend", -1)]),
        Proposal::new("robot-1", "move-pallet", vec![("spend", 100)]),
        Proposal::new("robot-1", "move-pallet", vec![("spend", 0)]),
    ];
    for proposal in &proposals {
        let gate_outcome = rule.evaluate(proposal);
        let witness = witness_for(proposal);
        let violated = constraint_violated(&set, &constraint, &witness);
        let expected = gate_outcome == RuleOutcome::Violated;
        assert_eq!(
            violated, expected,
            "the linted constraint and the gate rule disagree on {:?}",
            proposal
        );
        let verdict = admit(proposal, &[rule]);
        assert_eq!(
            verdict,
            if expected {
                GateVerdict::Refuse {
                    rule_id: "R-SPEND-CAP",
                }
            } else {
                GateVerdict::Admit
            }
        );
    }
}

#[test]
fn a_proposal_without_the_field_is_undecidable_for_the_gate_and_not_a_violation_for_the_lint() {
    let (set, constraint) = set_and_rule();
    let proposal = Proposal::new("robot-1", "move-pallet", vec![]);
    let rule = Rule::domain("R-SPEND-CAP", "spend", Domain::Range { min: 0, max: 100 });
    assert_eq!(rule.evaluate(&proposal), RuleOutcome::Undecidable);
    let witness = witness_for(&proposal);
    assert!(!constraint_violated(&set, &constraint, &witness));
}
