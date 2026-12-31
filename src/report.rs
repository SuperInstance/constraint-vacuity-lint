//! Rendering a lint report as stable text.
//!
//! The rendering is deterministic: the same set always produces the same
//! bytes. That is what makes a golden possible, and a golden is what makes
//! a lint reviewable.

use crate::lint::Report;
use crate::model::ConstraintSet;

/// Render a report as stable, line-oriented text.
pub fn render_report(set: &ConstraintSet, report: &Report) -> String {
    let mut out = String::new();
    out.push_str("constraint-vacuity-lint ");
    out.push_str(crate::VERSION);
    out.push_str(" — ");
    out.push_str(&set.version);
    out.push('\n');
    out.push_str(&format!(
        "set: {} rights, {} constraints, {} fields\n",
        set.rights.len(),
        set.constraints.len(),
        set.fields.len()
    ));
    for finding in &report.findings {
        out.push_str(&format!(
            "{} {}: {} — {}\n",
            finding.disease.code(),
            finding.item,
            finding.disease.title(),
            finding.reason
        ));
        if let Some(witness) = &finding.witness {
            out.push_str(&format!("  witness: {}\n", witness));
        }
        if !finding.related.is_empty() {
            out.push_str(&format!(
                "  also involves: {}\n",
                finding.related.join(", ")
            ));
        }
    }
    for note in &report.notes {
        out.push_str(&format!("note {}: {}\n", note.item, note.text));
    }
    if let Some(reason) = &report.undecidable {
        out.push_str(&format!("undecidable: {}\n", reason));
    }
    out.push_str(&format!(
        "verdict: {} ({} finding(s), {} note(s))\n",
        report.to_verdict().code(),
        report.findings.len(),
        report.notes.len()
    ));
    out
}
