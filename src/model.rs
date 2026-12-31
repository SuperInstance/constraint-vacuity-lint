//! The canonical constraint-set representation: the shape the lint reads.
//!
//! A *constraint set* is a list of constraints over *proposals* (the actions
//! a gate would admit), together with the declarations that make those
//! constraints decidable: which fields a proposal may declare, which kinds
//! of value those fields may carry, which predicates exist, and how each
//! right is grounded.
//!
//! The shape is deliberately small and deliberately typed. It is not Prolog
//! and it does not pretend to be: the semantics are stated here, exactly,
//! because a lint that inherits an ambiguous semantics inherits an
//! ambiguous verdict.
//!
//! ## The semantics, in one place
//!
//! A constraint is **violated** by a witness when
//!
//! 1. every *guard* condition holds (the constraint applies at all),
//! 2. every *requirement* holds (the constraint's precondition),
//! 3. every *forbidden* use's condition holds, and
//! 4. if a *forbidden group* is present, it fires: none of its members'
//!    conditions holds.
//!
//! A field condition *holds* on a witness when the witness's field carries
//! the value the condition describes. A predicate use's condition holds when
//! the named predicate holds — or does not hold, if the use is negated.
//! A negated use therefore fires when the predicate **fails**, which is the
//! negation-as-failure reading of the source dialectic, and the reason D3
//! exists: a predicate that is defined nowhere never fails.

/// The canonical constraint-set format version this crate reads and writes.
pub const FORMAT_VERSION: &str = "CVL1";

/// The kinds of value a proposal field can carry.
///
/// The kind list of a field is a *reachability* declaration: a field that
/// declares only `Int` cannot carry a `Float`, so a prohibition on a
/// float in that field is a no-op (disease D5). This is the whole lesson
/// of the integer-determinism island, made checkable: to forbid a thing
/// honestly you must first be able to be handed it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ValueKind {
    /// A canonical integer.
    Int,
    /// A floating-point value.
    Float,
    /// A boolean, carried as the integers 0 and 1.
    Bool,
    /// Printable-ASCII text, carried as its ASCII code.
    Text,
}

impl ValueKind {
    /// Every kind, in a fixed order.
    pub const ALL: [ValueKind; 4] = [
        ValueKind::Int,
        ValueKind::Float,
        ValueKind::Bool,
        ValueKind::Text,
    ];

    /// The stable wire code of this kind.
    pub const fn code(self) -> &'static str {
        match self {
            ValueKind::Int => "int",
            ValueKind::Float => "float",
            ValueKind::Bool => "bool",
            ValueKind::Text => "text",
        }
    }

    /// The kind a wire code names, if it names one.
    pub fn from_code(code: &str) -> Option<ValueKind> {
        match code {
            "int" => Some(ValueKind::Int),
            "float" => Some(ValueKind::Float),
            "bool" => Some(ValueKind::Bool),
            "text" => Some(ValueKind::Text),
            _ => None,
        }
    }
}

/// A field a proposal under lint may declare, and the kinds it may carry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldDecl {
    /// The field's name.
    pub name: String,
    /// The kinds this field can actually carry. A kind that is not listed
    /// here cannot be constructed, so a prohibition on it forbids nothing.
    pub kinds: Vec<ValueKind>,
}

impl FieldDecl {
    /// A field that may carry exactly the given kinds.
    pub fn new(name: impl Into<String>, kinds: Vec<ValueKind>) -> Self {
        Self {
            name: name.into(),
            kinds,
        }
    }

    /// Whether this field can carry the given kind.
    pub fn carries(&self, kind: ValueKind) -> bool {
        self.kinds.contains(&kind)
    }
}

/// A fact that grounds a predicate or a right.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GroundFact {
    /// The predicate the fact is an instance of.
    pub predicate: String,
    /// What the fact is *about* — the subject kind it ranges over. This is
    /// what makes circular grounding detectable: a right over a record that
    /// is grounded in "is a record" is grounded in its own subject matter.
    pub about: String,
    /// The field conditions that must hold for the fact to hold.
    pub conditions: Vec<FieldCondition>,
}

/// A set-level predicate: a statement over a proposal's fields.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PredicateDecl {
    /// The predicate's name.
    pub name: String,
    /// Whether the predicate is defined by a rule or a fact in this set.
    pub defined: bool,
    /// Whether the predicate is asserted by the field rather than derived.
    /// A primitive predicate cannot be derived from its own subject matter.
    pub primitive: bool,
    /// The facts that make the predicate hold.
    pub facts: Vec<GroundFact>,
}

impl PredicateDecl {
    /// A predicate that holds when one of its facts' conditions holds.
    pub fn new(name: impl Into<String>, facts: Vec<GroundFact>) -> Self {
        Self {
            name: name.into(),
            defined: true,
            primitive: false,
            facts,
        }
    }

    /// A primitive predicate: asserted by the field, never derived.
    pub fn primitive(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            defined: true,
            primitive: true,
            facts: Vec::new(),
        }
    }
}

/// How a right is grounded — whether it stands on its own or is derived.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Grounding {
    /// The right is underived: a primitive fact of the field. A right that
    /// is derived is a default setting, not an entrenched right.
    Primitive,
    /// The right is derived from the given facts.
    Derived {
        /// The facts the right is derived from.
        facts: Vec<GroundFact>,
    },
}

impl Grounding {
    /// The facts this grounding rests on (none for a primitive grounding).
    pub fn facts(&self) -> &[GroundFact] {
        match self {
            Grounding::Primitive => &[],
            Grounding::Derived { facts } => facts,
        }
    }

    /// Whether this grounding is derived.
    pub fn is_derived(&self) -> bool {
        matches!(self, Grounding::Derived { .. })
    }
}

/// A right: a capability, held by a party, over a subject.
///
/// A right has two predicates and they must not be confused. The *permit*
/// predicate says the right is held (`may_contest`); the *exercise*
/// predicate says the right is used (`contest`). A constraint may forbid
/// the *absence* of the permit — that is what a right is for — but a
/// constraint that requires the *exercise* has turned a capability into an
/// obligation (disease D4).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RightDecl {
    /// The right's id — the token a finding names.
    pub id: String,
    /// The predicate that holds when the right is held.
    pub permit_predicate: String,
    /// The predicate that holds when the right is exercised, if the right
    /// declares one.
    pub exercise_predicate: Option<String>,
    /// What the right is over — the subject kind it concerns.
    pub subject_kind: String,
    /// How the right is grounded.
    pub grounding: Grounding,
}

impl RightDecl {
    /// A primitive right: underived, held or not held as the field says.
    pub fn primitive(
        id: impl Into<String>,
        permit_predicate: impl Into<String>,
        subject_kind: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            permit_predicate: permit_predicate.into(),
            exercise_predicate: None,
            subject_kind: subject_kind.into(),
            grounding: Grounding::Primitive,
        }
    }

    /// Attach the predicate that holds when the right is exercised.
    pub fn with_exercise(mut self, exercise_predicate: impl Into<String>) -> Self {
        self.exercise_predicate = Some(exercise_predicate.into());
        self
    }
}

/// A condition over one proposal field.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FieldCondition {
    /// The field is declared.
    Declared {
        /// The field's name.
        field: String,
    },
    /// The field is not declared.
    Absent {
        /// The field's name.
        field: String,
    },
    /// The field's value equals a value.
    Equals {
        /// The field's name.
        field: String,
        /// The value it must equal.
        value: i64,
    },
    /// The field's value is one of a set of values.
    InSet {
        /// The field's name.
        field: String,
        /// The admissible values.
        values: Vec<i64>,
    },
    /// The field's value falls outside a range.
    OutOfRange {
        /// The field's name.
        field: String,
        /// The inclusive lower bound.
        min: i64,
        /// The inclusive upper bound.
        max: i64,
    },
    /// The field carries a value of a given kind.
    Kind {
        /// The field's name.
        field: String,
        /// The kind the value carries.
        kind: ValueKind,
    },
}

impl FieldCondition {
    /// The field this condition reads.
    pub fn field(&self) -> &str {
        match self {
            FieldCondition::Declared { field }
            | FieldCondition::Absent { field }
            | FieldCondition::Equals { field, .. }
            | FieldCondition::InSet { field, .. }
            | FieldCondition::OutOfRange { field, .. }
            | FieldCondition::Kind { field, .. } => field,
        }
    }

    /// The kind this condition names, if it names one. A condition on a kind
    /// the field cannot carry is unreachable by construction.
    pub fn kind(&self) -> Option<ValueKind> {
        match self {
            FieldCondition::Kind { kind, .. } => Some(*kind),
            _ => None,
        }
    }
}

/// Where a predicate mention sits in a constraint's body.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Role {
    /// The predicate must hold for the constraint to apply at all.
    Guard,
    /// The predicate must hold for the constraint to apply at all, and the
    /// constraint fires only where it holds.
    Requirement,
    /// The predicate is part of what the constraint forbids.
    Forbidden,
}

impl Role {
    /// The stable wire code of this role.
    pub const fn code(self) -> &'static str {
        match self {
            Role::Guard => "guard",
            Role::Requirement => "requirement",
            Role::Forbidden => "forbidden",
        }
    }

    /// The role a wire code names, if it names one.
    pub fn from_code(code: &str) -> Option<Role> {
        match code {
            "guard" => Some(Role::Guard),
            "requirement" => Some(Role::Requirement),
            "forbidden" => Some(Role::Forbidden),
            _ => None,
        }
    }
}

/// A mention of a set-level predicate in a constraint's body.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PredicateUse {
    /// The predicate's name.
    pub predicate: String,
    /// Where the mention sits.
    pub role: Role,
    /// Whether the mention appears under a negation. A negated mention
    /// fires when the predicate *fails* — negation-as-failure.
    pub negated: bool,
}

impl PredicateUse {
    /// A mention in a given role.
    pub fn new(predicate: impl Into<String>, role: Role, negated: bool) -> Self {
        Self {
            predicate: predicate.into(),
            role,
            negated,
        }
    }
}

/// What a constraint is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ConstraintKind {
    /// A prohibition: something must not happen. A prohibition is what the
    /// lint holds to the failure-mode discipline.
    Prohibition,
    /// A permission: something may happen. A permission names no failure
    /// mode, so the failure-mode discipline does not apply to it.
    Permission,
}

impl ConstraintKind {
    /// The stable wire code of this kind.
    pub const fn code(self) -> &'static str {
        match self {
            ConstraintKind::Prohibition => "prohibition",
            ConstraintKind::Permission => "permission",
        }
    }

    /// The kind a wire code names, if it names one.
    pub fn from_code(code: &str) -> Option<ConstraintKind> {
        match code {
            "prohibition" => Some(ConstraintKind::Prohibition),
            "permission" => Some(ConstraintKind::Permission),
            _ => None,
        }
    }
}

/// One field of a witness: a value a proposal declares.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WitnessField {
    /// The field's name.
    pub field: String,
    /// The kind of value the field carries.
    pub kind: ValueKind,
    /// The value. Integers only: a text witness carries the ASCII code and
    /// a boolean witness carries 0 or 1.
    pub value: i64,
}

/// A constructible witness for a constraint's failure mode.
///
/// A witness is the thing the constraint is supposed to forbid, written
/// down so that somebody else can build it. The lint does not take the
/// author's word for it: it constructs the witness from the set's own
/// declarations and checks that the constraint actually fires on it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Witness {
    /// The fields the witness's proposal declares.
    pub fields: Vec<WitnessField>,
    /// The predicates that hold on this witness.
    pub predicates: Vec<String>,
    /// The rights that are held on this witness.
    pub rights: Vec<String>,
}

impl Witness {
    /// A witness over the given fields, with no predicates and no rights.
    pub fn new(fields: Vec<WitnessField>) -> Self {
        Self {
            fields,
            predicates: Vec::new(),
            rights: Vec::new(),
        }
    }

    /// Declare that a predicate holds on this witness.
    pub fn with_predicate(mut self, predicate: impl Into<String>) -> Self {
        self.predicates.push(predicate.into());
        self
    }

    /// Declare that a right is held on this witness.
    pub fn with_right(mut self, right: impl Into<String>) -> Self {
        self.rights.push(right.into());
        self
    }

    /// The value the witness declares for a field, if it declares one.
    pub fn value(&self, field: &str) -> Option<&WitnessField> {
        self.fields.iter().find(|f| f.field == field)
    }
}

/// A constraint in the canonical set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Constraint {
    /// The constraint's id — the token a finding names.
    pub id: String,
    /// What the constraint is for.
    pub kind: ConstraintKind,
    /// Field conditions that must all hold for the constraint to apply.
    pub guards: Vec<FieldCondition>,
    /// Predicate mentions that must all hold for the constraint to apply.
    pub requirements: Vec<PredicateUse>,
    /// The field conditions that make up what the constraint forbids: a
    /// proposal that satisfies one of these has broken the constraint.
    pub forbids: Vec<FieldCondition>,
    /// The predicate mentions that make up what the constraint forbids.
    pub predicate_forbids: Vec<PredicateUse>,
    /// A negated group: the shape `not (A or B)`. It fires when none of
    /// its members' conditions holds.
    pub forbidden_group: Option<Vec<PredicateUse>>,
    /// The failure mode this constraint names, in words.
    pub failure_mode: Option<String>,
    /// A constructible witness for that failure mode.
    pub witness: Option<Witness>,
    /// An explicit label for a constraint the author knows cannot fire — a
    /// defence-in-depth fault that is declared rather than silent. A
    /// constraint carrying this label is not reported as vacuous.
    pub declared_unreachable: Option<String>,
}

impl Constraint {
    /// A prohibition over one field, with no failure mode and no witness.
    pub fn prohibition(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            kind: ConstraintKind::Prohibition,
            guards: Vec::new(),
            requirements: Vec::new(),
            forbids: Vec::new(),
            predicate_forbids: Vec::new(),
            forbidden_group: None,
            failure_mode: None,
            witness: None,
            declared_unreachable: None,
        }
    }

    /// A prohibition over one field, built from the single-action rule shape
    /// of `constraint-gate 0.1.0`: a field must be declared and its value
    /// must lie in a finite domain.
    ///
    /// The linted constraint and the gate's rule are then the same thing,
    /// written twice — once as a rule the gate enforces, once as a constraint
    /// the lint audits. `tests/gate_equivalence.rs` checks that they agree.
    pub fn gate_domain(id: &str, field: &str, domain: constraint_gate::Domain) -> Self {
        let forbids = match domain {
            constraint_gate::Domain::Range { min, max } => vec![FieldCondition::OutOfRange {
                field: field.to_string(),
                min,
                max,
            }],
            constraint_gate::Domain::Set(values) => vec![FieldCondition::InSet {
                field: field.to_string(),
                values: values.to_vec(),
            }],
        };
        let mut constraint = Self::prohibition(id);
        constraint.guards.push(FieldCondition::Declared {
            field: field.to_string(),
        });
        constraint.forbids = forbids;
        constraint
    }

    /// Name the failure mode this constraint forbids.
    pub fn with_failure_mode(mut self, failure_mode: impl Into<String>) -> Self {
        self.failure_mode = Some(failure_mode.into());
        self
    }

    /// Attach the witness for that failure mode.
    pub fn with_witness(mut self, witness: Witness) -> Self {
        self.witness = Some(witness);
        self
    }

    /// Label the constraint as one the author knows cannot fire.
    pub fn with_declared_unreachable(mut self, label: impl Into<String>) -> Self {
        self.declared_unreachable = Some(label.into());
        self
    }
}

/// A whole canonical constraint set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConstraintSet {
    /// The format version — `CVL1`.
    pub version: String,
    /// The fields a proposal under lint may declare.
    pub fields: Vec<FieldDecl>,
    /// The set-level predicates the constraints mention.
    pub predicates: Vec<PredicateDecl>,
    /// The rights the constraints depend on.
    pub rights: Vec<RightDecl>,
    /// The constraints themselves.
    pub constraints: Vec<Constraint>,
}

impl ConstraintSet {
    /// An empty set of the current format version.
    pub fn new() -> Self {
        Self {
            version: FORMAT_VERSION.to_string(),
            fields: Vec::new(),
            predicates: Vec::new(),
            rights: Vec::new(),
            constraints: Vec::new(),
        }
    }

    /// The declaration of a field, if the set declares it.
    pub fn field(&self, name: &str) -> Option<&FieldDecl> {
        self.fields.iter().find(|f| f.name == name)
    }

    /// The declaration of a predicate, if the set declares it.
    pub fn predicate(&self, name: &str) -> Option<&PredicateDecl> {
        self.predicates.iter().find(|p| p.name == name)
    }

    /// The right that declares the given permit predicate, if any.
    pub fn right_by_permit(&self, permit: &str) -> Option<&RightDecl> {
        self.rights.iter().find(|r| r.permit_predicate == permit)
    }

    /// The right that declares the given exercise predicate, if any.
    pub fn right_by_exercise(&self, exercise: &str) -> Option<&RightDecl> {
        self.rights
            .iter()
            .find(|r| r.exercise_predicate.as_deref() == Some(exercise))
    }

    /// The constraint with the given id, if the set has one.
    pub fn constraint(&self, id: &str) -> Option<&Constraint> {
        self.constraints.iter().find(|c| c.id == id)
    }
}

impl Default for ConstraintSet {
    fn default() -> Self {
        Self::new()
    }
}
