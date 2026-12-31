//! The lint: five detectors, each naming one way a constraint forbids
//! nothing.
//!
//! A constraint is only as strong as the failure mode it names. This module
//! turns that sentence into five mechanical tests over a canonical
//! constraint set:
//!
//! | disease | what it catches |
//! |---|---|
//! | D1 | a constraint that names no constructible failure mode |
//! | D2 | a right derived from its own subject matter |
//! | D3 | an undefined predicate used under negation |
//! | D4 | an inverted permission — a right whose exercise is required |
//! | D5 | a prohibition unreachable by construction |
//!
//! Every detector is mechanical: it reads declarations and evaluates them.
//! Nothing here asks whether a constraint is *wise*.

use crate::model::{
    Constraint, ConstraintKind, ConstraintSet, FieldCondition, FieldDecl, Grounding, PredicateUse,
    RightDecl, Witness,
};

/// The certificate kind the lint's refusal carries.
pub const CERT_KIND: &str = "constraint-vacuity-lint";

/// The certificate unit the lint's refusal carries.
pub const CERT_UNIT: &str = "vacuous-constraints";

/// One way a constraint can forbid nothing.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Disease {
    /// D1: the constraint names no constructible failure mode. It has no
    /// witness, its witness cannot be constructed, or its witness does not
    /// violate it.
    NoConstructibleFailureMode,
    /// D2: the right is derived from its own subject matter. The right holds
    /// for every subject of that kind, so a prohibition that forbids its
    /// absence can never fire.
    DerivedRight,
    /// D3: the predicate is used under a negation but is defined nowhere.
    /// Under negation-as-failure the negation always succeeds, so the
    /// constraint fires on everything its guards allow.
    UndefinedPredicate,
    /// D4: the constraint requires the *exercise* of a right. A right is a
    /// capability: its absence may be forbidden, its exercise may not be
    /// required.
    InvertedPermission,
    /// D5: the prohibition is unreachable by construction — the field's
    /// declared domain cannot carry the value kind it forbids, so the type
    /// system has already forbidden it and the check is a no-op.
    UnreachableByConstruction,
}

impl Disease {
    /// The stable code of this disease.
    pub const fn code(self) -> &'static str {
        match self {
            Disease::NoConstructibleFailureMode => "D1",
            Disease::DerivedRight => "D2",
            Disease::UndefinedPredicate => "D3",
            Disease::InvertedPermission => "D4",
            Disease::UnreachableByConstruction => "D5",
        }
    }

    /// The one-line name of this disease.
    pub const fn title(self) -> &'static str {
        match self {
            Disease::NoConstructibleFailureMode => "no constructible failure mode",
            Disease::DerivedRight => "right derived from its own subject matter",
            Disease::UndefinedPredicate => "undefined predicate under negation-as-failure",
            Disease::InvertedPermission => "inverted permission",
            Disease::UnreachableByConstruction => "unreachable by construction",
        }
    }

    /// Every disease, in code order.
    pub const ALL: [Disease; 5] = [
        Disease::NoConstructibleFailureMode,
        Disease::DerivedRight,
        Disease::UndefinedPredicate,
        Disease::InvertedPermission,
        Disease::UnreachableByConstruction,
    ];
}

/// A disease found in a constraint set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    /// The disease.
    pub disease: Disease,
    /// The offending item — a constraint's id, or a right's id for D2.
    pub item: String,
    /// The other items involved: the constraints that depend on a right
    /// found circular (D2), or the right an inversion turns on (D4).
    pub related: Vec<String>,
    /// Why the item is vacuous, in words.
    pub reason: String,
    /// A constructible witness for the failure mode, if one exists.
    pub witness: Option<String>,
}

/// A note the lint makes without raising a finding: a constraint the author
/// labelled as knowingly unreachable.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Note {
    /// The item the note is about.
    pub item: String,
    /// What the note says.
    pub text: String,
}

/// The lint's three-valued verdict over a constraint set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LintVerdict {
    /// Nothing vacuous was found.
    Clean,
    /// At least one constraint forbids nothing.
    Vacuous,
    /// The lint could not decide: a declaration it needs is missing.
    Undecidable,
}

/// What the lint found.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Report {
    /// The findings, in declaration order: rights first, then constraints.
    pub findings: Vec<Finding>,
    /// The notes: declared-unreachable constraints that were not flagged.
    pub notes: Vec<Note>,
    /// Why the lint could not decide, if it could not.
    pub undecidable: Option<String>,
}

impl Report {
    /// The lint's three-valued verdict.
    pub fn verdict(&self) -> LintVerdict {
        if self.undecidable.is_some() {
            LintVerdict::Undecidable
        } else if self.findings.is_empty() {
            LintVerdict::Clean
        } else {
            LintVerdict::Vacuous
        }
    }

    /// The findings that carry a given disease.
    pub fn findings_of(&self, disease: Disease) -> Vec<&Finding> {
        self.findings
            .iter()
            .filter(|f| f.disease == disease)
            .collect()
    }

    /// The verdict mapped onto the family's closed vocabulary.
    ///
    /// | lint verdict | honest-core `Verdict` |
    /// |---|---|
    /// | `Clean` | `Accept` |
    /// | `Vacuous` | `Refuse(Refusal::Infeasible)` with a `Cert` naming the count and the disease |
    /// | `Undecidable` | `Inconclusive` — never an acceptance |
    pub fn to_verdict(&self) -> honest_core::Verdict {
        match self.verdict() {
            LintVerdict::Clean => honest_core::Verdict::Accept,
            LintVerdict::Undecidable => honest_core::Verdict::Inconclusive,
            LintVerdict::Vacuous => {
                let rule = self
                    .findings
                    .first()
                    .map(|f| f.disease.code())
                    .unwrap_or("D1");
                let cert = honest_core::Cert {
                    kind: CERT_KIND,
                    unit: CERT_UNIT,
                    bound: honest_core::Value::int(self.findings.len() as i64),
                    rule: Some(rule),
                };
                honest_core::Verdict::Refuse {
                    why: honest_core::Refusal::Infeasible,
                    cert: Some(cert),
                }
            }
        }
    }
}

/// Lint a constraint set.
pub fn lint(set: &ConstraintSet) -> Report {
    let mut report = Report::default();

    // Well-formedness first: a condition over a field the set never declares
    // cannot be decided, and the lint refuses to certify what it cannot read.
    if let Some(reason) = undecidable_reason(set) {
        report.undecidable = Some(reason);
    }

    for right in &set.rights {
        if let Some(finding) = derived_right_finding(set, right) {
            report.findings.push(finding);
        }
    }

    for constraint in &set.constraints {
        let (finding, note) = constraint_finding(set, constraint);
        if let Some(note) = note {
            report.notes.push(note);
        }
        if let Some(finding) = finding {
            report.findings.push(finding);
        }
    }

    report
}

/// Why the lint cannot decide about this set, if it cannot.
fn undecidable_reason(set: &ConstraintSet) -> Option<String> {
    for constraint in &set.constraints {
        let conditions = constraint.guards.iter().chain(constraint.forbids.iter());
        for condition in conditions {
            let field = condition.field();
            if set.field(field).is_none() {
                return Some(format!(
                    "constraint '{}' reads the field '{}', which the set never declares",
                    constraint.id, field
                ));
            }
        }
        if let Some(group) = &constraint.forbidden_group {
            for use_ in group {
                if use_.predicate.is_empty() {
                    return Some(format!(
                        "constraint '{}' names an empty predicate",
                        constraint.id
                    ));
                }
            }
        }
    }
    None
}

/// The D2 finding for a right, if it has one.
fn derived_right_finding(set: &ConstraintSet, right: &RightDecl) -> Option<Finding> {
    if !right.grounding.is_derived() {
        return None;
    }
    let circular = right
        .grounding
        .facts()
        .iter()
        .find(|f| f.about == right.subject_kind)?;
    let related: Vec<String> = set
        .constraints
        .iter()
        .filter(|c| mentions_predicate(c, &right.permit_predicate))
        .map(|c| c.id.clone())
        .collect();
    let reason = format!(
        "the right '{}' is derived from '{}', which is about '{}' — the right's own subject kind; \
         the right therefore holds for every subject of that kind, so a prohibition that forbids \
         its absence can never fire",
        right.id, circular.predicate, circular.about
    );
    Some(Finding {
        disease: Disease::DerivedRight,
        item: right.id.clone(),
        related,
        reason,
        witness: None,
    })
}

/// The finding for a constraint, and the note that may come with it.
///
/// At most one finding per constraint: the first applicable disease in the
/// order D3, D4, D5, D1 wins, so a finding never has to be read against
/// another one.
fn constraint_finding(
    set: &ConstraintSet,
    constraint: &Constraint,
) -> (Option<Finding>, Option<Note>) {
    if let Some(finding) = undefined_predicate_finding(set, constraint) {
        return (Some(finding), None);
    }
    if let Some(finding) = inverted_permission_finding(set, constraint) {
        return (Some(finding), None);
    }
    let declared = constraint.declared_unreachable.is_some();
    if let Some(finding) = unreachable_finding(set, constraint) {
        if declared {
            return (None, Some(declared_note(constraint)));
        }
        return (Some(finding), None);
    }
    if let Some(finding) = failure_mode_finding(set, constraint) {
        if declared {
            return (None, Some(declared_note(constraint)));
        }
        return (Some(finding), None);
    }
    (None, None)
}

fn declared_note(constraint: &Constraint) -> Note {
    Note {
        item: constraint.id.clone(),
        text: format!(
            "declared unreachable and not flagged: {}",
            constraint
                .declared_unreachable
                .as_deref()
                .unwrap_or("no reason given")
        ),
    }
}

/// The D3 finding for a constraint, if it has one.
fn undefined_predicate_finding(set: &ConstraintSet, constraint: &Constraint) -> Option<Finding> {
    for use_ in uses_of(constraint) {
        if !use_.negated {
            continue;
        }
        if predicate_defined(set, &use_.predicate) {
            continue;
        }
        let reason = format!(
            "the predicate '{}' is used under a negation but is defined nowhere; under \
             negation-as-failure the negation always succeeds, so the constraint fires on \
             everything its guards allow and forbids nothing specific",
            use_.predicate
        );
        return Some(Finding {
            disease: Disease::UndefinedPredicate,
            item: constraint.id.clone(),
            related: Vec::new(),
            reason,
            witness: None,
        });
    }
    None
}

/// The D4 finding for a constraint, if it has one.
fn inverted_permission_finding(set: &ConstraintSet, constraint: &Constraint) -> Option<Finding> {
    // A negated forbidden use fires when the predicate fails, so forbidding
    // the absence of a right's EXERCISE requires the exercise.
    for use_ in &constraint.predicate_forbids {
        if !use_.negated {
            continue;
        }
        if let Some(right) = set.right_by_exercise(&use_.predicate) {
            return Some(inversion_finding(
                constraint,
                right,
                "the constraint fires when the right is not exercised, so the exercise of the right is required",
            ));
        }
    }
    // A requirement naming a right's exercise requires it too.
    for use_ in &constraint.requirements {
        if let Some(right) = set.right_by_exercise(&use_.predicate) {
            return Some(inversion_finding(
                constraint,
                right,
                "the constraint requires the exercise of the right as a precondition",
            ));
        }
    }
    // A negated group can only be satisfied by exercising the right, unless
    // the group also offers the right's PERMIT as a way out.
    if let Some(group) = &constraint.forbidden_group {
        let positive: Vec<&PredicateUse> = group.iter().filter(|u| !u.negated).collect();
        for use_ in &positive {
            if let Some(right) = set.right_by_exercise(&use_.predicate) {
                let offers_permit = positive
                    .iter()
                    .any(|u| u.predicate == right.permit_predicate);
                if !offers_permit {
                    return Some(inversion_finding(
                        constraint,
                        right,
                        "the negated group offers no way out but exercising the right, so the exercise of the right is required",
                    ));
                }
            }
        }
    }
    None
}

fn inversion_finding(constraint: &Constraint, right: &RightDecl, why: &str) -> Finding {
    let reason = format!(
        "the right '{}' is exercised by '{}'; {} — a right is a capability, so its absence \
         may be forbidden but its exercise may not be required",
        right.id,
        right.exercise_predicate.as_deref().unwrap_or(""),
        why
    );
    Finding {
        disease: Disease::InvertedPermission,
        item: constraint.id.clone(),
        related: vec![right.id.clone()],
        reason,
        witness: None,
    }
}

/// The D5 finding for a constraint, if it has one.
fn unreachable_finding(set: &ConstraintSet, constraint: &Constraint) -> Option<Finding> {
    let conditions = constraint.guards.iter().chain(constraint.forbids.iter());
    for condition in conditions {
        let kind = condition.kind()?;
        let field = condition.field();
        let decl = set.field(field)?;
        if decl.carries(kind) {
            continue;
        }
        let reason = format!(
            "the constraint names the kind '{}' on the field '{}', whose declared domain carries \
             only {}; the type system already forbids it, so this check is a no-op",
            kind.code(),
            field,
            describe_kinds(decl)
        );
        return Some(Finding {
            disease: Disease::UnreachableByConstruction,
            item: constraint.id.clone(),
            related: Vec::new(),
            reason,
            witness: None,
        });
    }
    None
}

fn describe_kinds(decl: &FieldDecl) -> String {
    if decl.kinds.is_empty() {
        return "nothing".to_string();
    }
    let codes: Vec<&str> = decl.kinds.iter().map(|k| k.code()).collect();
    codes.join(", ")
}

/// The D1 finding for a constraint, if it has one.
fn failure_mode_finding(set: &ConstraintSet, constraint: &Constraint) -> Option<Finding> {
    if constraint.kind != ConstraintKind::Prohibition {
        return None;
    }
    let failure_mode = constraint.failure_mode.as_deref();
    let witness = constraint.witness.as_ref();
    if failure_mode.is_none() {
        return Some(Finding {
            disease: Disease::NoConstructibleFailureMode,
            item: constraint.id.clone(),
            related: Vec::new(),
            reason: "the constraint names no failure mode; without one there is nothing for it to forbid, and no witness exists that could construct the failure it does not name".to_string(),
            witness: None,
        });
    }
    let witness = match witness {
        Some(witness) => witness,
        None => {
            return Some(Finding {
                disease: Disease::NoConstructibleFailureMode,
                item: constraint.id.clone(),
                related: Vec::new(),
                reason: "the constraint names a failure mode but carries no witness; no constructible witness exists, so nothing shows the constraint can fire".to_string(),
                witness: None,
            })
        }
    };
    if let Err(reason) = witness_is_constructible(set, witness) {
        return Some(Finding {
            disease: Disease::NoConstructibleFailureMode,
            item: constraint.id.clone(),
            related: Vec::new(),
            reason: format!(
                "the constraint's witness cannot be constructed: {}; no constructible witness exists for the failure mode it names",
                reason
            ),
            witness: None,
        });
    }
    if !constraint_violated(set, constraint, witness) {
        return Some(Finding {
            disease: Disease::NoConstructibleFailureMode,
            item: constraint.id.clone(),
            related: Vec::new(),
            reason: "the constraint names a failure mode but its own witness does not violate it; the failure mode it names is not the one the constraint forbids".to_string(),
            witness: Some(render_witness(witness)),
        });
    }
    None
}

/// Every predicate mention in a constraint's body.
fn uses_of(constraint: &Constraint) -> Vec<&PredicateUse> {
    let mut uses: Vec<&PredicateUse> = Vec::new();
    uses.extend(constraint.requirements.iter());
    uses.extend(constraint.predicate_forbids.iter());
    if let Some(group) = &constraint.forbidden_group {
        uses.extend(group.iter());
    }
    uses
}

/// Whether a constraint mentions a predicate anywhere in its body.
fn mentions_predicate(constraint: &Constraint, predicate: &str) -> bool {
    uses_of(constraint).iter().any(|u| u.predicate == predicate)
}

/// Whether a predicate is defined anywhere in the set.
pub fn predicate_defined(set: &ConstraintSet, predicate: &str) -> bool {
    if set.right_by_permit(predicate).is_some() || set.right_by_exercise(predicate).is_some() {
        return true;
    }
    match set.predicate(predicate) {
        Some(decl) => decl.defined || decl.primitive,
        None => false,
    }
}

/// Whether a field condition holds on a witness.
pub fn condition_holds(condition: &FieldCondition, witness: &Witness) -> bool {
    match condition {
        FieldCondition::Declared { field } => witness.value(field).is_some(),
        FieldCondition::Absent { field } => witness.value(field).is_none(),
        FieldCondition::Equals { field, value } => {
            witness.value(field).is_some_and(|f| f.value == *value)
        }
        FieldCondition::InSet { field, values } => witness
            .value(field)
            .is_some_and(|f| values.contains(&f.value)),
        FieldCondition::OutOfRange { field, min, max } => witness
            .value(field)
            .is_some_and(|f| f.value < *min || f.value > *max),
        FieldCondition::Kind { field, kind } => {
            witness.value(field).is_some_and(|f| f.kind == *kind)
        }
    }
}

/// Whether a predicate holds on a witness.
///
/// A right's permit predicate holds when the right is held (a primitive
/// right) or when its grounding facts hold (a derived right — and a right
/// derived from its own subject matter holds for every subject, which is
/// exactly what D2 reports). A set-level predicate holds when one of its
/// facts' conditions holds. A witness may also declare a predicate
/// outright.
pub fn predicate_holds(set: &ConstraintSet, predicate: &str, witness: &Witness) -> bool {
    if witness.predicates.iter().any(|p| p == predicate) {
        return true;
    }
    if let Some(right) = set.right_by_permit(predicate) {
        return match &right.grounding {
            Grounding::Primitive => witness.rights.iter().any(|r| r == &right.id),
            Grounding::Derived { facts } => facts
                .iter()
                .any(|f| f.conditions.iter().all(|c| condition_holds(c, witness))),
        };
    }
    if let Some(decl) = set.predicate(predicate) {
        return decl
            .facts
            .iter()
            .any(|f| f.conditions.iter().all(|c| condition_holds(c, witness)));
    }
    false
}

/// Whether a predicate use's condition holds on a witness.
pub fn use_holds(set: &ConstraintSet, use_: &PredicateUse, witness: &Witness) -> bool {
    let holds = predicate_holds(set, &use_.predicate, witness);
    if use_.negated {
        !holds
    } else {
        holds
    }
}

/// Whether a constraint is violated by a witness.
pub fn constraint_violated(
    set: &ConstraintSet,
    constraint: &Constraint,
    witness: &Witness,
) -> bool {
    if !constraint
        .guards
        .iter()
        .all(|c| condition_holds(c, witness))
    {
        return false;
    }
    if !constraint
        .requirements
        .iter()
        .all(|u| use_holds(set, u, witness))
    {
        return false;
    }
    if !constraint
        .forbids
        .iter()
        .all(|c| condition_holds(c, witness))
    {
        return false;
    }
    if !constraint
        .predicate_forbids
        .iter()
        .all(|u| use_holds(set, u, witness))
    {
        return false;
    }
    if let Some(group) = &constraint.forbidden_group {
        if group.iter().any(|u| use_holds(set, u, witness)) {
            return false;
        }
    }
    true
}

/// Whether a witness can be built from the set's own declarations, and if
/// not, why.
///
/// The lint does not take the author's word for a witness: a witness that
/// declares a field the set never declares, or a kind the field cannot
/// carry, is not constructible, and a constraint whose only witness is not
/// constructible names no failure mode it can show.
pub fn witness_is_constructible(set: &ConstraintSet, witness: &Witness) -> Result<(), String> {
    for field in &witness.fields {
        let decl = match set.field(&field.field) {
            Some(decl) => decl,
            None => {
                return Err(format!(
                    "the field '{}' is never declared by the set",
                    field.field
                ))
            }
        };
        if !decl.carries(field.kind) {
            return Err(format!(
                "the field '{}' cannot carry a value of kind '{}'",
                field.field,
                field.kind.code()
            ));
        }
    }
    Ok(())
}

/// Render a witness as a stable one-line description.
pub fn render_witness(witness: &Witness) -> String {
    let mut parts: Vec<String> = Vec::new();
    for field in &witness.fields {
        parts.push(format!(
            "{}={}:{}",
            field.field,
            field.value,
            field.kind.code()
        ));
    }
    for predicate in &witness.predicates {
        parts.push(format!("+{}", predicate));
    }
    for right in &witness.rights {
        parts.push(format!("@{}", right));
    }
    parts.join(" ")
}
