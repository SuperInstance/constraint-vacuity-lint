# constraint-vacuity-lint

Some rules are decoration.

"Your code must never contain a float." "Every record must carry a right to
contest." "Only a revoked entry may be sealed." Each of those reads like
protection. Each of them can also be true of every input that ever arrives,
and then it protects nothing at all.

This crate reads a set of rules and tells you which ones can never fire.

## The five ways a rule ends up doing nothing

| | what the rule does | what is wrong with it |
|---|---|---|
| **D1** | names no failure mode | it never says what it is stopping, so there is nothing to check and nothing to show |
| **D2** | a right derived from its own subject | "you may contest this record" is *defined* as "this is a record", so every record already has the right and the rule that forbids its absence never fires |
| **D3** | negates a predicate nobody defined | the negation always succeeds, so the rule fires on everything its guards allow |
| **D4** | demands that a right be *used* | a right is a capability: you may forbid its absence, never require its exercise |
| **D5** | forbids what the type already forbids | the check is a no-op — the value cannot be constructed in the first place |

For each one the lint names the disease, the rule it found, and either a
**witness** — an actual input that breaks the rule — or the reason no such
input can be built. A witness it cannot build is itself a finding: a rule
that names a failure nobody can construct is D1.

## What it reads

A set of rules, written in a small JSON form (`CVL1`) or built in Rust.
`fields` says what a proposal may declare and which kinds of value each field
may carry — that list is what makes D5 detectable: a rule that forbids a float
in a field that cannot hold one is already guaranteed by the type system.
`rights` says which predicate means "the right is held" and which means "the
right is used", and whether the right is derived from something. `constraints`
are the rules themselves, each with the failure mode it names and a witness
that breaks it.

## Using it

```rust
use constraint_vacuity_lint::{
    lint, Constraint, ConstraintSet, Disease, FieldCondition, FieldDecl,
    ValueKind, Witness, WitnessField,
};

// A rule: no proposal may declare a spend above 100.
let mut set = ConstraintSet::new();
set.fields.push(FieldDecl::new("spend", vec![ValueKind::Int]));

let mut rule = Constraint::prohibition("C-SPEND-CAP");
rule.guards.push(FieldCondition::Declared { field: "spend".to_string() });
rule.forbids.push(FieldCondition::OutOfRange {
    field: "spend".to_string(),
    min: 0,
    max: 100,
});
rule.failure_mode = Some("a proposal that declares spend above 100".to_string());
rule.witness = Some(Witness::new(vec![WitnessField {
    field: "spend".to_string(),
    kind: ValueKind::Int,
    value: 150,
}]));
set.constraints.push(rule);

// The witness really does break the rule, so the rule is not vacuous.
let report = lint(&set);
assert!(report.findings.is_empty());

// Take the witness away and the rule names a failure it cannot show.
set.constraints[0].witness = None;
let report = lint(&set);
assert_eq!(report.findings.len(), 1);
assert_eq!(report.findings[0].disease, Disease::NoConstructibleFailureMode);
assert_eq!(report.findings[0].item, "C-SPEND-CAP");
```

## The answer it gives

| the lint says | meaning | what it maps onto |
|---|---|---|
| `Clean` | every rule names a failure it can forbid | `Accept` |
| `Vacuous` | at least one rule forbids nothing | `Refuse(Infeasible)`, with a certificate naming the count and the disease |
| `Undecidable` | the lint could not read what it needed | `Inconclusive` — never an acceptance |

A rule that the author *knows* cannot fire can say so, with
`declared_unreachable`. Such a rule is not reported as vacuous: it is
reported as a note, so the claim stays visible instead of hiding. This is the
difference between a declared defence in depth and a silent vacuity.

## Dependencies

`honest-core`, `constraint-gate`, and `polyglot-conformance` — all from the
same family, all resolved by version. No other dependencies. MSRV 1.70,
`#![forbid(unsafe_code)]`.

## License

MIT OR Apache-2.0
