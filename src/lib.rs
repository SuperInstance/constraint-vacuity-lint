//! # constraint-vacuity-lint
//!
//! **A prohibition that cannot fire is not a prohibition.**
//!
//! A rule that forbids something nobody can do forbids nothing. It looks
//! like safety, it reads like safety, and it passes every review — while
//! the thing it was supposed to stop walks straight past it. This crate
//! finds those rules and names what is wrong with each one.
//!
//! The five diseases it detects:
//!
//! | id | disease | what it looks like |
//! |---|---|---|
//! | D1 | no constructible failure mode | the rule names a failure nobody can build, or names none at all |
//! | D2 | right derived from its own subject | "you may contest this record" is *defined* as "this is a record" |
//! | D3 | undefined predicate under negation | the rule negates a predicate nobody ever defined |
//! | D4 | inverted permission | the rule demands that a right be *used*, not merely held |
//! | D5 | unreachable by construction | the type system already forbids it, so the check is a no-op |
//!
//! ## What it reads
//!
//! A *constraint set*: the constraints, the fields a proposal may declare,
//! the kinds those fields may carry, the predicates the rules mention, and
//! the rights those predicates come from. The set is written in a small
//! canonical JSON form ([`codec`]) and can also be built in Rust
//! ([`model`]).
//!
//! ## What it says
//!
//! For each rule it finds, the lint names the disease, the offending rule,
//! and either a witness — a proposal that actually breaks the rule — or the
//! reason no witness could be built. A rule that names no constructible
//! failure mode is the disease this whole family of tools exists to catch,
//! so the lint holds itself to the same standard: every detector ships a
//! fixture that fires it.
//!
//! ## Example
//!
//! ```
//! use constraint_vacuity_lint::{
//!     lint, Constraint, ConstraintSet, Disease, FieldCondition, FieldDecl, ValueKind, Witness,
//!     WitnessField,
//! };
//!
//! // A set that says: no proposal may declare a spend above 100.
//! let mut set = ConstraintSet::new();
//! set.fields.push(FieldDecl::new("spend", vec![ValueKind::Int]));
//!
//! let mut rule = Constraint::prohibition("C-SPEND-CAP");
//! rule.guards.push(FieldCondition::Declared {
//!     field: "spend".to_string(),
//! });
//! rule.forbids.push(FieldCondition::OutOfRange {
//!     field: "spend".to_string(),
//!     min: 0,
//!     max: 100,
//! });
//! rule.failure_mode = Some("a proposal that declares spend above 100".to_string());
//! rule.witness = Some(Witness::new(vec![WitnessField {
//!     field: "spend".to_string(),
//!     kind: ValueKind::Int,
//!     value: 150,
//! }]));
//! set.constraints.push(rule);
//!
//! // The witness really does break the rule, so the rule is not vacuous.
//! let report = lint(&set);
//! assert!(report.findings.is_empty());
//!
//! // Now remove the witness: the rule names a failure it cannot show.
//! set.constraints[0].witness = None;
//! let report = lint(&set);
//! assert_eq!(report.findings.len(), 1);
//! assert_eq!(report.findings[0].disease, Disease::NoConstructibleFailureMode);
//! assert_eq!(report.findings[0].item, "C-SPEND-CAP");
//! ```
//!
//! ## The three-valued answer
//!
//! | lint verdict | meaning | honest-core `Verdict` |
//! |---|---|---|
//! | `Clean` | every rule names a failure it can forbid | `Accept` |
//! | `Vacuous` | at least one rule forbids nothing | `Refuse(Refusal::Infeasible)`, with a `Cert` naming the count and the disease |
//! | `Undecidable` | the lint could not read what it needed | `Inconclusive` — never an acceptance |
//!
//! ## Composition (not duplication)
//!
//! - `honest-core 0.1.2` (by version): the closed `Verdict`/`Refusal`
//!   vocabulary and the typed `Cert` the refusal carries.
//! - `constraint-gate 0.1.0` (by version): the single-action rule shape
//!   the canonical form is built from, so a linted constraint and the rule
//!   a gate enforces are the same thing written twice.
//! - `polyglot-conformance 0.1.0` (by version): the strict-subset JSON
//!   reader and writer the canonical form is carried in.
//! - Zero third-party dependencies beyond our own crates.
//!
//! ## What it does not do
//!
//! - It does not judge whether a constraint is *wise*, only whether it can
//!   fire.
//! - It does not parse a logic program. The canonical form is a typed
//!   description of rules, not a dialect; the semantics are stated in
//!   `model` and are not Prolog's.
//! - It does not run the rules. It reports on the rules, and it checks its
//!   own reports against witnesses it builds itself.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod codec;
pub mod lint;
pub mod model;
pub mod report;

/// The version of this crate.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub use codec::{parse_set, render_set, CodecError};
pub use honest_core::{Cert, Refusal, Value, Verdict};
pub use lint::{lint, Disease, Finding, LintVerdict, Note, Report};
pub use model::{
    Constraint, ConstraintKind, ConstraintSet, FieldCondition, FieldDecl, GroundFact, Grounding,
    PredicateDecl, PredicateUse, RightDecl, Role, ValueKind, Witness, WitnessField, FORMAT_VERSION,
};
pub use report::render_report;

#[cfg(doctest)]
#[doc = include_str!("../README.md")]
pub struct ReadmeDoctests;
