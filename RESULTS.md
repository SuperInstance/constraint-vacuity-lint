# constraint-vacuity-lint 0.1.0 — Stage 1 RESULTS

PRE-REGISTRATION NOTE: the kill below was written into this file BEFORE any
implementation compiled and BEFORE any test was run. It is never re-tuned.
Measured sections are appended after the fact and labelled [measured]; the
kill statement itself is frozen.

## The pre-registered kill (FROZEN — written before testing)

**The lint must itself be NON-VACUOUS.** A tool that detects vacuous
constraints and cannot detect any of them is worse than no tool: it would
certify the exact disease it exists to find.

**Kill:** for each disease D1..D5, a constraint set that exhibits that
disease must be FLAGGED with that disease named, and the offending item
named with it. A clean constraint set must PASS (no findings at all).

The five diseases, as named in the brief:

| id | disease |
|---|---|
| D1 | a constraint naming no constructible failure mode |
| D2 | a right derived from its own subject matter (circular grounding) |
| D3 | an undefined predicate under negation-as-failure |
| D4 | an inverted permission (permit-vs-require confusion) |
| D5 | a prohibition unreachable by construction (the type system already forbids it, so the check is a no-op) |

**Negative controls (constructible, deterministic):**

1. A constraint that names a real, constructible failure mode — a prohibition
   with a named failure mode and a witness that actually violates it — is
   NOT flagged D1.
2. A primitive (non-derived) right is NOT flagged D2.
3. A derived right whose grounding is NOT about its own subject kind is NOT
   flagged D2 (the control for "derived" alone).
4. A genuinely-unreachable-but-DECLARED defence-in-depth fault (a
   prohibition on a value kind the field's declared domain cannot carry,
   carrying an explicit `declared_unreachable` label) is NOT flagged — not
   D5 and not D1.
5. A constraint set with no findings maps to `Verdict::Accept`; a set with
   findings maps to `Verdict::Refuse(Refusal::Infeasible)` carrying a
   `Cert`; a set the lint cannot decide maps to `Verdict::Inconclusive`
   and NEVER to `Verdict::Accept`.

**Failure condition (kill does NOT fire):** any of the five disease fixtures
passes with no finding, or any fixture is flagged with the WRONG disease, or
the clean constraint set produces any finding, or a declared-unreachable
defence-in-depth fault is flagged as vacuous.

**Companion requirements (also frozen):**

- Every disease detector ships a firing fixture (the lint's own vacuity
  audit): one fixture per disease, each asserted to produce a finding naming
  that disease, and each fixture asserted to produce NO other disease.
- A finding names the disease, the offending item, and either a constructible
  witness or the reason why no witness exists.
- Two runs of the lint over the same set produce byte-identical output, and
  the pinned golden matches a real run.
- The canonical JSON form round-trips: parse -> render -> parse is stable.

## Composition (not duplication)

- `honest-core 0.1.2` (by version): the closed `Verdict`/`Refusal`
  vocabulary the lint's three-valued output maps onto, and the typed
  `Cert`/`Value` the refusal carries.
- `constraint-gate 0.1.0` (by version): the single-action admission organ
  whose finite-domain rule shape (`Rule::domain(id, field, Domain)`) is the
  shape the canonical form is built from, so the linted constraint and the
  enforced rule are the same thing. Its `Domain` is the source of the
  canonical `Constraint::gate_domain` builder.
- `polyglot-conformance 0.1.0` (by version): the strict-subset JSON reader
  and writer for the canonical constraint-set form. The family already ships
  a JSON reader that refuses floats, duplicate keys and non-ASCII text;
  writing a second one here would duplicate a mechanism.
- `policy-chain 0.1.0`: EXAMINED, NOT COMPOSED — see "Deferred" in
  DISCOVERY.md. Its rules are ordered sequence patterns; the canonical form
  here is single-action, and a sequence layer would need a chain-shaped
  witness that the five diseases do not require.
- Zero third-party dependencies beyond our own crates.
  `forbid(unsafe_code)`, `warn(missing_docs)`, MSRV 1.70, edition 2021,
  `publish = false` (root flips this to `true` when it publishes).
- Constants: canonical format tag `CVL1`; certificate kind
  `constraint-vacuity-lint`, unit `vacuous-constraints`.

## Name availability

`constraint-vacuity-lint` verified FREE on crates.io at build time
(2026-12-30: `crates.io/api/v1/crates/constraint-vacuity-lint` → HTTP 404
with a `User-Agent` header, which is what crates.io requires for a
meaningful 404).
