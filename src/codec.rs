//! The canonical JSON form of a constraint set.
//!
//! The form is a strict subset of JSON, read with the family's own reader
//! (`polyglot-conformance 0.1.0`): canonical integers only, printable
//! ASCII text only, no repeated keys. Those refusals are not pedantry — a
//! constraint set that two tools read differently is a constraint set that
//! two tools lint differently.
//!
//! ```json
//! {
//!   "version": "CVL1",
//!   "fields": [{"name": "spend", "kinds": ["int"]}],
//!   "predicates": [
//!     {"name": "record", "defined": true, "primitive": false,
//!      "facts": [{"predicate": "record", "about": "record",
//!                 "conditions": [{"declared": "record_id"}]}]}
//!   ],
//!   "rights": [
//!     {"id": "R-MAY-CONTEST", "permit": "may_contest", "exercise": "contest",
//!      "subject_kind": "record", "grounding": {"primitive": true}}
//!   ],
//!   "constraints": [
//!     {"id": "C-SPEND-CAP", "kind": "prohibition",
//!      "guards": [{"declared": "spend"}],
//!      "requirements": [],
//!      "forbids": [{"out_of_range": {"field": "spend", "min": 0, "max": 100}}],
//!      "group": null,
//!      "failure_mode": "a proposal that declares spend outside [0, 100]",
//!      "witness": {"fields": [{"field": "spend", "kind": "int", "value": 150}],
//!                  "predicates": [], "rights": []},
//!      "declared_unreachable": null}
//!   ]
//! }
//! ```

use core::fmt;

use polyglot_conformance::json::{parse, render, Json, JsonError};

use crate::model::{
    Constraint, ConstraintKind, ConstraintSet, FieldCondition, FieldDecl, GroundFact, Grounding,
    PredicateDecl, PredicateUse, RightDecl, Role, ValueKind, Witness, WitnessField, FORMAT_VERSION,
};

/// Why a constraint set could not be read or written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CodecError {
    /// The document is not in the JSON subset the family's reader accepts.
    Json(JsonError),
    /// A key the form requires is absent.
    Missing {
        /// Where the key was expected.
        context: String,
        /// The key.
        key: String,
    },
    /// A key holds a value of the wrong shape.
    Type {
        /// Where the value was expected.
        context: String,
        /// The key.
        key: String,
        /// What was expected there.
        expected: &'static str,
    },
    /// A key holds a value the form does not define.
    Unknown {
        /// Where the value was found.
        context: String,
        /// The key.
        key: String,
        /// The value that is not defined.
        value: String,
    },
    /// The document declares a format version this crate does not read.
    Version {
        /// The version the document declares.
        version: String,
    },
}

impl fmt::Display for CodecError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CodecError::Json(e) => write!(f, "malformed constraint set: {}", e),
            CodecError::Missing { context, key } => {
                write!(f, "{}: the key '{}' is missing", context, key)
            }
            CodecError::Type {
                context,
                key,
                expected,
            } => write!(f, "{}: the key '{}' must hold {}", context, key, expected),
            CodecError::Unknown {
                context,
                key,
                value,
            } => write!(
                f,
                "{}: the key '{}' holds the unknown value '{}'",
                context, key, value
            ),
            CodecError::Version { version } => write!(
                f,
                "the constraint set declares the format version '{}'; this crate reads '{}'",
                version, FORMAT_VERSION
            ),
        }
    }
}

impl std::error::Error for CodecError {}

/// Read a constraint set from its canonical JSON form.
pub fn parse_set(text: &str) -> Result<ConstraintSet, CodecError> {
    let json = parse(text).map_err(CodecError::Json)?;
    let root = as_pairs(&json, "the constraint set")?;
    let version = require(root, "version", "the constraint set")?;
    let version = as_str(version, "the constraint set's 'version'")?;
    if version != FORMAT_VERSION {
        return Err(CodecError::Version {
            version: version.to_string(),
        });
    }
    let mut set = ConstraintSet::new();
    if let Some(fields) = optional(root, "fields") {
        for (index, field) in as_array(fields, "the constraint set's 'fields'")?
            .iter()
            .enumerate()
        {
            let context = format!("field {}", index);
            let pairs = as_pairs(field, &context)?;
            let name = require(pairs, "name", &context)?;
            let name = as_str(name, &format!("{}'s 'name'", context))?;
            let kinds = require(pairs, "kinds", &context)?;
            let mut declared = Vec::new();
            for (kind_index, kind) in as_array(kinds, &format!("{}'s 'kinds'", context))?
                .iter()
                .enumerate()
            {
                let kind_context = format!("{} kind {}", context, kind_index);
                let code = as_str(kind, &kind_context)?;
                let kind = ValueKind::from_code(code).ok_or_else(|| CodecError::Unknown {
                    context: kind_context,
                    key: "kind".to_string(),
                    value: code.to_string(),
                })?;
                declared.push(kind);
            }
            set.fields.push(FieldDecl::new(name, declared));
        }
    }
    if let Some(predicates) = optional(root, "predicates") {
        for (index, predicate) in as_array(predicates, "the constraint set's 'predicates'")?
            .iter()
            .enumerate()
        {
            let context = format!("predicate {}", index);
            let pairs = as_pairs(predicate, &context)?;
            let name = require(pairs, "name", &context)?;
            let name = as_str(name, &format!("{}'s 'name'", context))?;
            let defined = optional_bool(pairs, "defined", &context)?.unwrap_or(true);
            let primitive = optional_bool(pairs, "primitive", &context)?.unwrap_or(false);
            let facts = read_facts(pairs, &context)?;
            set.predicates.push(PredicateDecl {
                name: name.to_string(),
                defined,
                primitive,
                facts,
            });
        }
    }
    if let Some(rights) = optional(root, "rights") {
        for (index, right) in as_array(rights, "the constraint set's 'rights'")?
            .iter()
            .enumerate()
        {
            let context = format!("right {}", index);
            let pairs = as_pairs(right, &context)?;
            let id = require(pairs, "id", &context)?;
            let id = as_str(id, &format!("{}'s 'id'", context))?;
            let permit = require(pairs, "permit", &context)?;
            let permit = as_str(permit, &format!("{}'s 'permit'", context))?;
            let exercise = match optional(pairs, "exercise") {
                Some(value) => {
                    Some(as_str(value, &format!("{}'s 'exercise'", context))?.to_string())
                }
                None => None,
            };
            let subject_kind = require(pairs, "subject_kind", &context)?;
            let subject_kind = as_str(subject_kind, &format!("{}'s 'subject_kind'", context))?;
            let grounding_value = require(pairs, "grounding", &context)?;
            let grounding_pairs = as_pairs(grounding_value, &format!("{}'s 'grounding'", context))?;
            let primitive = optional_bool(grounding_pairs, "primitive", &context)?.unwrap_or(false);
            let grounding = if primitive {
                Grounding::Primitive
            } else {
                Grounding::Derived {
                    facts: read_facts(grounding_pairs, &context)?,
                }
            };
            set.rights.push(RightDecl {
                id: id.to_string(),
                permit_predicate: permit.to_string(),
                exercise_predicate: exercise,
                subject_kind: subject_kind.to_string(),
                grounding,
            });
        }
    }
    if let Some(constraints) = optional(root, "constraints") {
        for (index, constraint) in as_array(constraints, "the constraint set's 'constraints'")?
            .iter()
            .enumerate()
        {
            let context = format!("constraint {}", index);
            let pairs = as_pairs(constraint, &context)?;
            let id = require(pairs, "id", &context)?;
            let id = as_str(id, &format!("{}'s 'id'", context))?;
            let kind_value = require(pairs, "kind", &context)?;
            let kind_code = as_str(kind_value, &format!("{}'s 'kind'", context))?;
            let kind = ConstraintKind::from_code(kind_code).ok_or_else(|| CodecError::Unknown {
                context: context.clone(),
                key: "kind".to_string(),
                value: kind_code.to_string(),
            })?;
            let guards = read_conditions(pairs, "guards", &context)?;
            let forbids = read_conditions(pairs, "forbids", &context)?;
            let requirements = read_uses(pairs, "requirements", &context)?;
            let predicate_forbids = read_uses(pairs, "predicate_forbids", &context)?;
            let forbidden_group = match optional(pairs, "group") {
                Some(group) => Some(read_use_array(group, &format!("{}'s 'group'", context))?),
                None => None,
            };
            let failure_mode = match optional(pairs, "failure_mode") {
                Some(value) => {
                    Some(as_str(value, &format!("{}'s 'failure_mode'", context))?.to_string())
                }
                None => None,
            };
            let witness = match optional(pairs, "witness") {
                Some(value) => Some(read_witness(value, &format!("{}'s 'witness'", context))?),
                None => None,
            };
            let declared_unreachable = match optional(pairs, "declared_unreachable") {
                Some(value) => Some(
                    as_str(value, &format!("{}'s 'declared_unreachable'", context))?.to_string(),
                ),
                None => None,
            };
            set.constraints.push(Constraint {
                id: id.to_string(),
                kind,
                guards,
                requirements,
                forbids,
                predicate_forbids,
                forbidden_group,
                failure_mode,
                witness,
                declared_unreachable,
            });
        }
    }
    Ok(set)
}

/// Write a constraint set in its canonical JSON form.
pub fn render_set(set: &ConstraintSet) -> String {
    let mut root: Vec<(String, Json)> = Vec::new();
    root.push(("version".to_string(), Json::Str(set.version.clone())));
    root.push((
        "fields".to_string(),
        Json::Array(
            set.fields
                .iter()
                .map(|field| {
                    let mut pairs: Vec<(String, Json)> =
                        vec![("name".to_string(), Json::Str(field.name.clone()))];
                    pairs.push((
                        "kinds".to_string(),
                        Json::Array(
                            field
                                .kinds
                                .iter()
                                .map(|kind| Json::Str(kind.code().to_string()))
                                .collect(),
                        ),
                    ));
                    Json::Object(pairs)
                })
                .collect(),
        ),
    ));
    root.push((
        "predicates".to_string(),
        Json::Array(
            set.predicates
                .iter()
                .map(|predicate| {
                    let mut pairs: Vec<(String, Json)> =
                        vec![("name".to_string(), Json::Str(predicate.name.clone()))];
                    pairs.push(("defined".to_string(), Json::Bool(predicate.defined)));
                    pairs.push(("primitive".to_string(), Json::Bool(predicate.primitive)));
                    pairs.push(("facts".to_string(), render_facts(&predicate.facts)));
                    Json::Object(pairs)
                })
                .collect(),
        ),
    ));
    root.push((
        "rights".to_string(),
        Json::Array(
            set.rights
                .iter()
                .map(|right| {
                    let mut pairs: Vec<(String, Json)> =
                        vec![("id".to_string(), Json::Str(right.id.clone()))];
                    pairs.push((
                        "permit".to_string(),
                        Json::Str(right.permit_predicate.clone()),
                    ));
                    pairs.push((
                        "exercise".to_string(),
                        match &right.exercise_predicate {
                            Some(exercise) => Json::Str(exercise.clone()),
                            None => Json::Null,
                        },
                    ));
                    pairs.push((
                        "subject_kind".to_string(),
                        Json::Str(right.subject_kind.clone()),
                    ));
                    let mut grounding: Vec<(String, Json)> = Vec::new();
                    grounding.push((
                        "primitive".to_string(),
                        Json::Bool(!right.grounding.is_derived()),
                    ));
                    if right.grounding.is_derived() {
                        grounding
                            .push(("facts".to_string(), render_facts(right.grounding.facts())));
                    }
                    pairs.push(("grounding".to_string(), Json::Object(grounding)));
                    Json::Object(pairs)
                })
                .collect(),
        ),
    ));
    root.push((
        "constraints".to_string(),
        Json::Array(
            set.constraints
                .iter()
                .map(|constraint| {
                    let mut pairs: Vec<(String, Json)> =
                        vec![("id".to_string(), Json::Str(constraint.id.clone()))];
                    pairs.push((
                        "kind".to_string(),
                        Json::Str(constraint.kind.code().to_string()),
                    ));
                    pairs.push((
                        "guards".to_string(),
                        Json::Array(constraint.guards.iter().map(render_condition).collect()),
                    ));
                    pairs.push((
                        "requirements".to_string(),
                        Json::Array(constraint.requirements.iter().map(render_use).collect()),
                    ));
                    pairs.push((
                        "forbids".to_string(),
                        Json::Array(constraint.forbids.iter().map(render_condition).collect()),
                    ));
                    pairs.push((
                        "predicate_forbids".to_string(),
                        Json::Array(
                            constraint
                                .predicate_forbids
                                .iter()
                                .map(render_use)
                                .collect(),
                        ),
                    ));
                    pairs.push((
                        "group".to_string(),
                        match &constraint.forbidden_group {
                            Some(group) => Json::Array(group.iter().map(render_use).collect()),
                            None => Json::Null,
                        },
                    ));
                    pairs.push((
                        "failure_mode".to_string(),
                        match &constraint.failure_mode {
                            Some(mode) => Json::Str(mode.clone()),
                            None => Json::Null,
                        },
                    ));
                    pairs.push((
                        "witness".to_string(),
                        match &constraint.witness {
                            Some(witness) => render_witness(witness),
                            None => Json::Null,
                        },
                    ));
                    pairs.push((
                        "declared_unreachable".to_string(),
                        match &constraint.declared_unreachable {
                            Some(label) => Json::Str(label.clone()),
                            None => Json::Null,
                        },
                    ));
                    Json::Object(pairs)
                })
                .collect(),
        ),
    ));
    render(&Json::Object(root))
}

fn read_facts(pairs: &[(String, Json)], context: &str) -> Result<Vec<GroundFact>, CodecError> {
    let facts = match optional(pairs, "facts") {
        Some(value) => as_array(value, &format!("{}'s 'facts'", context))?,
        None => return Ok(Vec::new()),
    };
    let mut out = Vec::new();
    for (index, fact) in facts.iter().enumerate() {
        let fact_context = format!("{} fact {}", context, index);
        let fact_pairs = as_pairs(fact, &fact_context)?;
        let predicate = require(fact_pairs, "predicate", &fact_context)?;
        let predicate = as_str(predicate, &format!("{}'s 'predicate'", fact_context))?;
        let about = require(fact_pairs, "about", &fact_context)?;
        let about = as_str(about, &format!("{}'s 'about'", fact_context))?;
        let conditions = read_conditions(fact_pairs, "conditions", &fact_context)?;
        out.push(GroundFact {
            predicate: predicate.to_string(),
            about: about.to_string(),
            conditions,
        });
    }
    Ok(out)
}

fn render_facts(facts: &[GroundFact]) -> Json {
    Json::Array(
        facts
            .iter()
            .map(|fact| {
                let mut pairs: Vec<(String, Json)> =
                    vec![("predicate".to_string(), Json::Str(fact.predicate.clone()))];
                pairs.push(("about".to_string(), Json::Str(fact.about.clone())));
                pairs.push((
                    "conditions".to_string(),
                    Json::Array(fact.conditions.iter().map(render_condition).collect()),
                ));
                Json::Object(pairs)
            })
            .collect(),
    )
}

fn read_conditions(
    pairs: &[(String, Json)],
    key: &str,
    context: &str,
) -> Result<Vec<FieldCondition>, CodecError> {
    let value = match optional(pairs, key) {
        Some(value) => value,
        None => return Ok(Vec::new()),
    };
    let array = as_array(value, &format!("{}'s '{}'", context, key))?;
    let mut out = Vec::new();
    for (index, condition) in array.iter().enumerate() {
        out.push(read_condition(
            condition,
            &format!("{}'s '{}' {}", context, key, index),
        )?);
    }
    Ok(out)
}

fn read_condition(json: &Json, context: &str) -> Result<FieldCondition, CodecError> {
    let pairs = as_pairs(json, context)?;
    if let Some((_, value)) = pairs.iter().find(|(key, _)| key == "declared") {
        let field = as_str(value, &format!("{}'s 'declared'", context))?;
        return Ok(FieldCondition::Declared {
            field: field.to_string(),
        });
    }
    if let Some((_, value)) = pairs.iter().find(|(key, _)| key == "absent") {
        let field = as_str(value, &format!("{}'s 'absent'", context))?;
        return Ok(FieldCondition::Absent {
            field: field.to_string(),
        });
    }
    if let Some((_, value)) = pairs.iter().find(|(key, _)| key == "equals") {
        let inner = as_pairs(value, &format!("{}'s 'equals'", context))?;
        let field = require(inner, "field", context)?;
        let field = as_str(field, &format!("{}'s 'equals' field", context))?;
        let number = require(inner, "value", context)?;
        let number = as_int(number, &format!("{}'s 'equals' value", context))?;
        return Ok(FieldCondition::Equals {
            field: field.to_string(),
            value: number,
        });
    }
    if let Some((_, value)) = pairs.iter().find(|(key, _)| key == "in_set") {
        let inner = as_pairs(value, &format!("{}'s 'in_set'", context))?;
        let field = require(inner, "field", context)?;
        let field = as_str(field, &format!("{}'s 'in_set' field", context))?;
        let values = require(inner, "values", context)?;
        let values = as_array(values, &format!("{}'s 'in_set' values", context))?;
        let mut numbers = Vec::new();
        for (index, number) in values.iter().enumerate() {
            numbers.push(as_int(
                number,
                &format!("{}'s 'in_set' value {}", context, index),
            )?);
        }
        return Ok(FieldCondition::InSet {
            field: field.to_string(),
            values: numbers,
        });
    }
    if let Some((_, value)) = pairs.iter().find(|(key, _)| key == "out_of_range") {
        let inner = as_pairs(value, &format!("{}'s 'out_of_range'", context))?;
        let field = require(inner, "field", context)?;
        let field = as_str(field, &format!("{}'s 'out_of_range' field", context))?;
        let min = require(inner, "min", context)?;
        let min = as_int(min, &format!("{}'s 'out_of_range' min", context))?;
        let max = require(inner, "max", context)?;
        let max = as_int(max, &format!("{}'s 'out_of_range' max", context))?;
        return Ok(FieldCondition::OutOfRange {
            field: field.to_string(),
            min,
            max,
        });
    }
    if let Some((_, value)) = pairs.iter().find(|(key, _)| key == "kind") {
        let inner = as_pairs(value, &format!("{}'s 'kind'", context))?;
        let field = require(inner, "field", context)?;
        let field = as_str(field, &format!("{}'s 'kind' field", context))?;
        let code = require(inner, "kind", context)?;
        let code = as_str(code, &format!("{}'s 'kind' kind", context))?;
        let kind = ValueKind::from_code(code).ok_or_else(|| CodecError::Unknown {
            context: context.to_string(),
            key: "kind".to_string(),
            value: code.to_string(),
        })?;
        return Ok(FieldCondition::Kind {
            field: field.to_string(),
            kind,
        });
    }
    Err(CodecError::Missing {
        context: context.to_string(),
        key: "a known field condition".to_string(),
    })
}

fn render_condition(condition: &FieldCondition) -> Json {
    let mut pairs: Vec<(String, Json)> = Vec::new();
    match condition {
        FieldCondition::Declared { field } => {
            pairs.push(("declared".to_string(), Json::Str(field.clone())));
        }
        FieldCondition::Absent { field } => {
            pairs.push(("absent".to_string(), Json::Str(field.clone())));
        }
        FieldCondition::Equals { field, value } => {
            let mut inner: Vec<(String, Json)> =
                vec![("field".to_string(), Json::Str(field.clone()))];
            inner.push(("value".to_string(), Json::Int(*value)));
            pairs.push(("equals".to_string(), Json::Object(inner)));
        }
        FieldCondition::InSet { field, values } => {
            let mut inner: Vec<(String, Json)> =
                vec![("field".to_string(), Json::Str(field.clone()))];
            inner.push((
                "values".to_string(),
                Json::Array(values.iter().map(|v| Json::Int(*v)).collect()),
            ));
            pairs.push(("in_set".to_string(), Json::Object(inner)));
        }
        FieldCondition::OutOfRange { field, min, max } => {
            let mut inner: Vec<(String, Json)> =
                vec![("field".to_string(), Json::Str(field.clone()))];
            inner.push(("min".to_string(), Json::Int(*min)));
            inner.push(("max".to_string(), Json::Int(*max)));
            pairs.push(("out_of_range".to_string(), Json::Object(inner)));
        }
        FieldCondition::Kind { field, kind } => {
            let mut inner: Vec<(String, Json)> =
                vec![("field".to_string(), Json::Str(field.clone()))];
            inner.push(("kind".to_string(), Json::Str(kind.code().to_string())));
            pairs.push(("kind".to_string(), Json::Object(inner)));
        }
    }
    Json::Object(pairs)
}

fn read_uses(
    pairs: &[(String, Json)],
    key: &str,
    context: &str,
) -> Result<Vec<PredicateUse>, CodecError> {
    let value = match optional(pairs, key) {
        Some(value) => value,
        None => return Ok(Vec::new()),
    };
    read_use_array(value, &format!("{}'s '{}'", context, key))
}

fn read_use_array(json: &Json, context: &str) -> Result<Vec<PredicateUse>, CodecError> {
    let array = as_array(json, context)?;
    let mut out = Vec::new();
    for (index, use_) in array.iter().enumerate() {
        let use_context = format!("{} {}", context, index);
        let pairs = as_pairs(use_, &use_context)?;
        let predicate = require(pairs, "predicate", &use_context)?;
        let predicate = as_str(predicate, &format!("{}'s 'predicate'", use_context))?;
        let role_value = require(pairs, "role", &use_context)?;
        let role_code = as_str(role_value, &format!("{}'s 'role'", use_context))?;
        let role = Role::from_code(role_code).ok_or_else(|| CodecError::Unknown {
            context: use_context.clone(),
            key: "role".to_string(),
            value: role_code.to_string(),
        })?;
        let negated = optional_bool(pairs, "negated", &use_context)?.unwrap_or(false);
        out.push(PredicateUse::new(predicate, role, negated));
    }
    Ok(out)
}

fn render_use(use_: &PredicateUse) -> Json {
    let mut pairs: Vec<(String, Json)> =
        vec![("predicate".to_string(), Json::Str(use_.predicate.clone()))];
    pairs.push(("role".to_string(), Json::Str(use_.role.code().to_string())));
    pairs.push(("negated".to_string(), Json::Bool(use_.negated)));
    Json::Object(pairs)
}

fn read_witness(json: &Json, context: &str) -> Result<Witness, CodecError> {
    let pairs = as_pairs(json, context)?;
    let fields_value = require(pairs, "fields", context)?;
    let fields = as_array(fields_value, &format!("{}'s 'fields'", context))?;
    let mut witness_fields = Vec::new();
    for (index, field) in fields.iter().enumerate() {
        let field_context = format!("{} field {}", context, index);
        let field_pairs = as_pairs(field, &field_context)?;
        let name = require(field_pairs, "field", &field_context)?;
        let name = as_str(name, &format!("{}'s 'field'", field_context))?;
        let kind_value = require(field_pairs, "kind", &field_context)?;
        let kind_code = as_str(kind_value, &format!("{}'s 'kind'", field_context))?;
        let kind = ValueKind::from_code(kind_code).ok_or_else(|| CodecError::Unknown {
            context: field_context.clone(),
            key: "kind".to_string(),
            value: kind_code.to_string(),
        })?;
        let value = require(field_pairs, "value", &field_context)?;
        let value = as_int(value, &format!("{}'s 'value'", field_context))?;
        witness_fields.push(WitnessField {
            field: name.to_string(),
            kind,
            value,
        });
    }
    let predicates = read_string_array(pairs, "predicates", context)?;
    let rights = read_string_array(pairs, "rights", context)?;
    Ok(Witness {
        fields: witness_fields,
        predicates,
        rights,
    })
}

fn render_witness(witness: &Witness) -> Json {
    let mut pairs: Vec<(String, Json)> = Vec::new();
    pairs.push((
        "fields".to_string(),
        Json::Array(
            witness
                .fields
                .iter()
                .map(|field| {
                    let mut inner: Vec<(String, Json)> =
                        vec![("field".to_string(), Json::Str(field.field.clone()))];
                    inner.push(("kind".to_string(), Json::Str(field.kind.code().to_string())));
                    inner.push(("value".to_string(), Json::Int(field.value)));
                    Json::Object(inner)
                })
                .collect(),
        ),
    ));
    pairs.push((
        "predicates".to_string(),
        Json::Array(
            witness
                .predicates
                .iter()
                .map(|p| Json::Str(p.clone()))
                .collect(),
        ),
    ));
    pairs.push((
        "rights".to_string(),
        Json::Array(
            witness
                .rights
                .iter()
                .map(|r| Json::Str(r.clone()))
                .collect(),
        ),
    ));
    Json::Object(pairs)
}

fn read_string_array(
    pairs: &[(String, Json)],
    key: &str,
    context: &str,
) -> Result<Vec<String>, CodecError> {
    let value = match optional(pairs, key) {
        Some(value) => value,
        None => return Ok(Vec::new()),
    };
    let array = as_array(value, &format!("{}'s '{}'", context, key))?;
    let mut out = Vec::new();
    for (index, item) in array.iter().enumerate() {
        out.push(as_str(item, &format!("{}'s '{}' {}", context, key, index))?.to_string());
    }
    Ok(out)
}

fn optional<'a>(pairs: &'a [(String, Json)], key: &str) -> Option<&'a Json> {
    pairs
        .iter()
        .find(|(k, _)| k == key)
        .map(|(_, value)| value)
        .filter(|value| !matches!(value, Json::Null))
}

fn optional_bool(
    pairs: &[(String, Json)],
    key: &str,
    context: &str,
) -> Result<Option<bool>, CodecError> {
    match optional(pairs, key) {
        Some(value) => Ok(Some(as_bool(value, &format!("{}'s '{}'", context, key))?)),
        None => Ok(None),
    }
}

fn require<'a>(
    pairs: &'a [(String, Json)],
    key: &str,
    context: &str,
) -> Result<&'a Json, CodecError> {
    optional(pairs, key).ok_or_else(|| CodecError::Missing {
        context: context.to_string(),
        key: key.to_string(),
    })
}

fn as_pairs<'a>(json: &'a Json, context: &str) -> Result<&'a Vec<(String, Json)>, CodecError> {
    match json {
        Json::Object(pairs) => Ok(pairs),
        _ => Err(CodecError::Type {
            context: context.to_string(),
            key: "the document".to_string(),
            expected: "an object",
        }),
    }
}

fn as_array<'a>(json: &'a Json, context: &str) -> Result<&'a Vec<Json>, CodecError> {
    match json {
        Json::Array(items) => Ok(items),
        _ => Err(CodecError::Type {
            context: context.to_string(),
            key: "the value".to_string(),
            expected: "an array",
        }),
    }
}

fn as_str<'a>(json: &'a Json, context: &str) -> Result<&'a str, CodecError> {
    match json {
        Json::Str(text) => Ok(text),
        _ => Err(CodecError::Type {
            context: context.to_string(),
            key: "the value".to_string(),
            expected: "a string",
        }),
    }
}

fn as_int(json: &Json, context: &str) -> Result<i64, CodecError> {
    match json {
        Json::Int(number) => Ok(*number),
        _ => Err(CodecError::Type {
            context: context.to_string(),
            key: "the value".to_string(),
            expected: "an integer",
        }),
    }
}

fn as_bool(json: &Json, context: &str) -> Result<bool, CodecError> {
    match json {
        Json::Bool(flag) => Ok(*flag),
        _ => Err(CodecError::Type {
            context: context.to_string(),
            key: "the value".to_string(),
            expected: "a boolean",
        }),
    }
}
