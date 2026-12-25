// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! The complete content and binding policy of every workplan check.
//!
//! The complete check judges these rules after the document-model checks.
//! Loading documents retains its own findings without judging these rules;
//! every complete check applies them, without a policy switch.
//!
//! The findings that a repository has not yet paid can be recorded in the debt
//! record ([`crate::debt`]): [`Workplan::check`] reports, of the findings of this
//! module and of the ceilings of reverse coverage, only those the record does not
//! hold, and reports the rows of the record that are paid.
//!
//! # Examples, the matrix and the sections
//!
//! For each loaded `delivered` capability:
//!
//! * `strict-example-missing` at the key `bindings`: `bindings.examples` is
//!   empty. That a bound example runs is proven where the default rules prove
//!   it, by `verify` and condition 5 of the completion gate, which refuse a
//!   documentation test that is `no_run` or `compile_fail`.
//! * `strict-matrix-missing` at the section Verification: the Verification
//!   section holds no `verification-matrix` generated block.
//! * `strict-section-thin` at the section: one of the seven sections holds
//!   fewer than [`MIN_SECTION_WORDS`] words of prose. The prose of a section
//!   is its lines below its heading outside fenced code, HTML comments, code
//!   spans, PROPOSED blocks and generated blocks, cut into words as the tense
//!   scan of reconcile cuts them: runs of letters, digits and `_`, with the
//!   destination of a link left out.
//! * `strict-usage-unbound` at the section Usage: no path of
//!   `bindings.examples` substantiates Usage, that is, none is named in a code
//!   span of the Usage section outside an HTML comment, so the verification
//!   matrix lists Usage for no example that `verify` runs.
//! * `strict-limitations-missing` at the section Constraints: the Constraints
//!   section holds no list item with text or a code span after its marker; an
//!   empty item and a thematic break such as `* * *` are none.
//!
//! # Measured evidence
//!
//! A capability that states `measured_evidence_required: true` needs an
//! evidence record whose `for` lists it, that states a measurement
//! ([`raf_okf::EvidenceRecord::states_measurement`]): measured values, a unit
//! for each and the conditions they were taken under, whose verdict is `pass`
//! and whose inputs digest as recorded. Without one, the capability is refused at
//! the key `measured_evidence_required`: each measured record that covers it with
//! the verdict `fail` is its own `measured-evidence-failed` finding, naming it;
//! a passing record that is stale or refused adds `measured-evidence-missing`
//! (one finding for all such records) after them; and with no failing record and no
//! such passing record, `measured-evidence-missing` is raised alone. A failing record beside no stale
//! or refused passing record yields only its own finding. A refusal by the source
//! index is reported with its error, not as a changed input. The findings are not
//! debt, and a capability that does not state the key is judged as before.
//!
//! # Claims
//!
//! A claim is a unit of the authored prose of the Contract and the
//! Constraints of a delivered capability, read outside fenced code, PROPOSED
//! blocks and generated blocks. In the Contract it is a clause: it starts at a
//! paragraph whose first line opens with a bold run (`**The setting.**`) or
//! at a `###` or `####` heading outside fenced code, and runs to the next
//! clause start or the end of the section; text before the first clause start
//! is one clause, the opening, and the statement of a heading clause is its
//! heading line. In the Constraints it is each top-level list item and each
//! paragraph or table outside a list; a thematic break and a list item with
//! nothing after its marker are none. A blank line, a comment line, a heading of
//! any level, a fence and a hidden block each end a paragraph, and a list item
//! goes on after a blank or a comment line only with the lines indented to its
//! content.
//!
//! Its key, `cap:<slug>#<section>/<key>` ([`ClaimCoverage::key`]), takes the
//! kebab slug of the bold lead or the heading, `opening` for the opening, and
//! for a Constraints unit `c-` and the first 16 hexadecimal digits of the
//! SHA-256 digest of its text with its comments left out and each run of
//! whitespace read as one space; a key that repeats in its section takes the
//! first of `-2`, `-3` and on that no other unit of the section has or takes, in
//! document order, so the keys of a section are distinct.
//!
//! A Contract clause is covered by a tested-by marker on any of its lines, a
//! Constraints unit by a marker whose statement starts in it. Under strict:
//!
//! * `strict-claim-uncovered` at the first line of each claim that no marker
//!   covers, its message naming the key and the first 60 characters of its
//!   lead or item;
//! * `strict-claim-unit-collapsed` at the Contract when it has no clause start
//!   and holds more than [`MIN_SECTION_WORDS`] words, as the section rule counts
//!   them, whether or not a marker covers it.
//!
//! [`Workplan::claims_report`] lists every claim of every delivered capability
//! on every complete check. That a marker names only paths the capability
//! binds in `tests` or `examples` is a rule of the load, `claim-test-unbound`.
//!
//! # Explained items
//!
//! The code and the tests directions of two-way coverage
//! ([`crate::coverage`]) are enforced for every package that holds an item a
//! `code`, `tests` or `examples` binding of a loaded capability resolves to and
//! that the coverage record's `scope` does not name, with the kinds the
//! default rule gives a gap: `coverage-item-unbound`,
//! `coverage-reexport-unbound` and `coverage-test-unbound` at the file and line
//! of the gap, and `coverage-surface-unreadable` at the key `bindings` of the
//! capability whose binding reaches the package. The message names that
//! capability and the path it binds, the first binding of the graph that
//! reaches the package, as the reason the complete policy enforces it. The exclusions
//! of the coverage record apply as they do to `scope`, and a repository whose
//! coverage record is missing or does not load has no gap of this rule, as it
//! has none of `scope`: the record's own finding fails the check. A package that no
//! binding reaches and `scope` does not name is not enforced, and while a
//! capability document does not load no gap is reported, as for `scope`. This
//! coverage is computed here: the default coverage check is the same under
//! every complete check.

mod claims;
mod content;
#[cfg(test)]
pub(crate) mod tests;

pub use claims::{ClaimCoverage, ClaimsReport};

use std::collections::{BTreeMap, BTreeSet};

use raf_okf::{EvidenceRecord, EvidenceVerdict, Location};

use crate::coverage::{self, Computed};
use crate::debt::{self, Owed};
use crate::digest::{InputRefusal, stale_inputs};
use crate::finding::kind;
use crate::graph::{Binding, ScopeEdge};
use crate::observe::{CheckPart, Observer};
use crate::work::{Work, add};
use crate::{Finding, Loaded, Workplan};

/// The fewest words of prose a section of a delivered capability holds under
/// the complete policy. The number is part of the contract and is not configurable.
pub const MIN_SECTION_WORDS: usize = 20;

/// The findings of the rules of the complete policy that a debt record can hold, in
/// order: the content rules of each delivered capability in the order of the
/// capabilities, then the claim rules of each in the same order, then the
/// coverage gaps of the packages that the complete policy alone enforces. Each carries
/// the key it is held against ([`Owed`]). The flag tells whether every coverage gap was
/// judged; without it, a gap that is not listed can still be present.
pub(crate) fn owed(plan: &Workplan<'_>, observe: &mut Observer<'_>) -> (Vec<Owed>, bool) {
    let mut out = content::check(plan);
    observe(CheckPart::Content);
    out.extend(claims::check(plan));
    observe(CheckPart::Claims);
    let (gaps, judged) = explained(plan);
    out.extend(gaps);
    observe(CheckPart::Explained);
    (out, judged)
}

/// The findings of the complete policy, after the debt record: see [`crate::debt`].
pub(crate) fn check(plan: &Workplan<'_>, observe: &mut Observer<'_>) -> Vec<Finding> {
    let mut findings = debt::judge(plan, observe).reported;
    // An explicit review requirement is never waived by unrelated prose debt.
    for capability in plan.capabilities() {
        if capability.value().measured_evidence_required {
            findings.extend(measured_evidence(plan, capability));
        }
        let result = plan.required_reviews(capability);
        match result {
            Ok(owed) => findings.extend(owed.into_iter().map(|owed| {
                let kind = match owed.kind {
                    crate::obligation::ObligationKind::ReviewMissing => kind::REVIEW_MISSING,
                    _ => kind::REVIEW_STALE,
                };
                Finding::new(kind, capability.path(), Location::Key("review_required".to_string()),
                    owed.evidence.to_string(),
                    "record a completed current review of the required kind for this capability's bound code; a capability that states `review_strict` needs a clean verdict")
            })),
            Err(error) => findings.push(Finding::new(
                kind::REVIEW_UNAVAILABLE, capability.path(), Location::Key("review_required".to_string()),
                error.to_string(), "repair the review records and source scope so the required review can be evaluated completely",
            )),
        }
    }
    observe(CheckPart::Evidence);
    findings
}

/// The findings of the measured-evidence requirement of `capability`.
///
/// The requirement is satisfied by an evidence record that covers the
/// capability, states a measurement, has the verdict `pass`, and whose inputs
/// all digest as they did when it was recorded. Without one, each measured
/// record that covers the capability and fails is its own
/// `measured-evidence-failed` finding, naming the record. A passing record that
/// is stale or refused adds a single `measured-evidence-missing` finding, shared by all
/// such records, after the failing ones; with no failing record and no such passing record the
/// measurement is missing, and with only failing records nothing else is raised.
fn measured_evidence(
    plan: &Workplan<'_>,
    capability: &Loaded<raf_okf::Capability>,
) -> Vec<Finding> {
    let id = &capability.value().header.id;
    let measured: Vec<&Loaded<EvidenceRecord>> = plan
        .evidence()
        .iter()
        .filter(|record| record.value().states_measurement() && record.value().covers.contains(id))
        .collect();
    let at = || Location::Key("measured_evidence_required".to_string());
    let currency: Vec<Currency> = measured
        .iter()
        .map(|record| currency(plan, record.value()))
        .collect();
    if measured.iter().zip(&currency).any(|(record, now)| {
        record.value().verdict == EvidenceVerdict::Pass && *now == Currency::Current
    }) {
        return Vec::new();
    }
    let failing: Vec<Finding> = measured
        .iter()
        .filter(|record| record.value().verdict == EvidenceVerdict::Fail)
        .map(|record| {
            Finding::new(
                kind::MEASURED_EVIDENCE_FAILED,
                capability.path(),
                at(),
                format!(
                    "`{id}` requires measured evidence, and `{}` covers it with the verdict `fail`",
                    record.value().header.id
                ),
                "fix what the record measured and record it again with the verdict `pass`, or record a passing measurement beside it",
            )
        })
        .collect();
    let reasons: Vec<String> = measured
        .iter()
        .zip(&currency)
        .filter(|(record, _)| record.value().verdict == EvidenceVerdict::Pass)
        .filter_map(|(record, now)| {
            let record_id = &record.value().header.id;
            match now {
                Currency::Current => None,
                Currency::Stale(changed) => Some(format!(
                    "`{record_id}` was recorded at digests that no longer match the source: {changed}"
                )),
                Currency::Refused { refusal, .. } => Some(format!(
                    "`{record_id}` could not be checked against the source: {refusal}"
                )),
            }
        })
        .collect();
    let detail = if reasons.is_empty() {
        "no evidence record that covers it states measured values with a unit for each and the conditions they were taken under".to_string()
    } else {
        reasons.join("; ")
    };
    if !failing.is_empty() && reasons.is_empty() {
        return failing;
    }
    let refused = |artifact: bool| {
        measured.iter().zip(&currency).any(|(record, now)| {
            record.value().verdict == EvidenceVerdict::Pass
                && matches!(now, Currency::Refused { artifact: was, .. } if *was == artifact)
        })
    };
    let fix = if refused(false) {
        "repair the source or raise the query allowance of the load so the source index can check the record's inputs; recording the evidence again cannot clear a refusal"
    } else if refused(true) {
        "read the workspace through a tree that returns bytes, such as the disk tree, and repair the failure the artifact read reports; recording the evidence again cannot clear a refusal"
    } else {
        "record an evidence record whose `for` lists this capability with the verdict `pass`, current input digests, `values`, a unit for each value under `units`, and `conditions`"
    };
    let mut out = failing;
    out.push(Finding::new(
        kind::MEASURED_EVIDENCE_MISSING,
        capability.path(),
        at(),
        format!("`{id}` requires measured evidence, and {detail}"),
        fix,
    ));
    out
}

/// Whether the symbol and artifact inputs of an evidence record digest now as they were recorded.
#[derive(Debug, PartialEq, Eq)]
enum Currency {
    /// Every symbol and artifact input digests as recorded.
    Current,
    /// At least one symbol or artifact input changed or no longer resolves; the text names each
    /// and why.
    Stale(String),
    /// The source index refused a query, or the tree refused or failed an artifact
    /// read, so no currency was established; the text is the refusal. Reporting it
    /// as a mismatch would hide its real cause.
    Refused {
        /// What refused.
        refusal: String,
        /// Whether an artifact read, rather than a source-index query, refused.
        artifact: bool,
    },
}

/// The currency of `record`'s symbol and artifact inputs, a refusal by the source index being
/// refused rather than stale.
fn currency(plan: &Workplan<'_>, record: &EvidenceRecord) -> Currency {
    match stale_inputs(plan, &record.inputs) {
        Ok(stale) if stale.is_empty() => Currency::Current,
        Ok(stale) => Currency::Stale(stale.join(", ")),
        Err(refusal) => Currency::Refused {
            artifact: matches!(refusal, InputRefusal::Artifact(_)),
            refusal: refusal.to_string(),
        },
    }
}

/// The gaps of two-way coverage of the packages a binding reaches and `scope`
/// does not name, and whether all of them were judged. Without a coverage record that
/// loads there are none: the record's absence, or its own findings, fail the check first.
/// A repository without the record and without a capability has nothing to judge, so its gaps
/// are all judged.
fn explained(plan: &Workplan<'_>) -> (Vec<Owed>, bool) {
    // A capability document that did not load binds nothing in the graph, so
    // every item and test it binds would read as a gap, as for `scope`.
    let capability_unloaded = plan.hides_a_capability();
    let Some(record) = plan.coverage() else {
        let retired = !plan.is_present("coverage:default") && !plan.has_capability_files();
        return (Vec::new(), retired && !capability_unloaded);
    };
    // A binding that does not resolve may be the one that reaches a package.
    let resolved = plan
        .graph()
        .bindings()
        .iter()
        .all(|binding| binding.resolution().is_ok());
    let reasons = reaching_bindings(plan);
    if reasons.is_empty() {
        return (Vec::new(), !capability_unloaded && resolved);
    }
    add(Work::StrictUnits, reasons.len());
    let packages: BTreeSet<&str> = reasons.keys().copied().collect();
    let Computed { report, .. } =
        coverage::compute(plan.source(), plan.graph(), Some(record.value()), &packages);
    let mut out = Vec::new();
    for error in report.errors() {
        let Some(binding) = reasons.get(error.package()) else {
            continue;
        };
        // An unreadable surface is an error and no debt: no row can hold it.
        out.push(Owed::unheld(Finding::new(
            kind::COVERAGE_SURFACE_UNREADABLE,
            capability_path(plan, binding.capability()),
            Location::Key("bindings".to_string()),
            format!(
                "`{}` binds `{}` of `{}`, which the complete policy therefore enforces, and {error}",
                binding.capability(),
                binding.path(),
                error.package()
            ),
            "make every public name of the crate resolve to one item (the error names the file and line), or raise the item-bytes budget of the load; under the complete policy a package that a binding reaches is not judged covered while its surface cannot be read",
        )));
    }
    if capability_unloaded {
        return (out, false);
    }
    let judged = resolved && report.errors().is_empty();
    for gap in report.code().iter().chain(report.tests()) {
        let Some(binding) = reasons.get(gap.package()) else {
            continue;
        };
        let enforced = format!(
            "the complete policy enforces because `{}` binds `{}`",
            binding.capability(),
            binding.path()
        );
        out.push(Owed::held(
            coverage::gap_finding(gap, &enforced),
            gap.path(),
        ));
    }
    (out, judged)
}

/// Each package outside `scope` that a binding of a loaded capability
/// reaches, with the first binding of the graph that reaches it.
fn reaching_bindings<'p>(plan: &'p Workplan<'_>) -> BTreeMap<&'p str, &'p Binding> {
    let source = plan.source();
    let scope: BTreeSet<&str> = plan
        .graph()
        .scope()
        .iter()
        .map(ScopeEdge::package)
        .collect();
    let mut reasons = BTreeMap::new();
    for binding in plan.graph().bindings() {
        for id in binding.items() {
            let Some(target) = source.item(*id).and_then(|item| source.target(item.target)) else {
                continue;
            };
            let package = target.package.as_str();
            if !scope.contains(package) {
                reasons.entry(package).or_insert(binding);
            }
        }
    }
    reasons
}

/// A line that opens a list item, as the content and the claim rules read it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ListItem<'t> {
    /// The column its content starts at, its indentation of spaces included.
    column: usize,
    /// The text after the marker and its space, empty for an item with none.
    content: &'t str,
}

/// The list item `raw` opens: after an indentation of spaces, `-`, `*` or
/// `+`, or one to nine digits and `.` or `)`, then a space or the end of the
/// line. A thematic break such as `* * *` opens one too; [`is_thematic_break`]
/// tells it apart.
fn list_item(raw: &str) -> Option<ListItem<'_>> {
    let text = raw.trim_start_matches(' ');
    let indent = raw.len() - text.len();
    let (after, width) = if let Some(after) = text.strip_prefix(['-', '*', '+']) {
        (after, 1)
    } else {
        let digits = text.bytes().take_while(u8::is_ascii_digit).count();
        if !(1..=9).contains(&digits) {
            return None;
        }
        let after = text.get(digits..)?.strip_prefix(['.', ')'])?;
        (after, digits + 1)
    };
    let content = if after.is_empty() {
        after
    } else {
        after.strip_prefix(' ')?
    };
    Some(ListItem {
        column: indent + width + 1,
        content,
    })
}

/// Whether a line is a thematic break: three or more of one of `-`, `*` or `_`
/// and nothing else but spaces and tabs.
fn is_thematic_break(raw: &str) -> bool {
    let marks: Vec<char> = raw.chars().filter(|c| !matches!(c, ' ' | '\t')).collect();
    marks.len() >= 3
        && ['-', '*', '_']
            .iter()
            .any(|mark| marks.iter().all(|c| c == mark))
}

/// Whether `raw` opens a list item that states something: an item with text
/// or a code span after its marker, and not a thematic break.
fn states_an_item(raw: &str) -> bool {
    list_item(raw).is_some_and(|item| !item.content.trim().is_empty()) && !is_thematic_break(raw)
}

/// The path of the loaded capability document `id`; the id itself when no
/// loaded document has it, which a binding of the graph never lacks.
fn capability_path<'p>(plan: &'p Workplan<'_>, id: &'p str) -> &'p str {
    plan.capabilities()
        .iter()
        .find(|capability| capability.value().header.id == id)
        .map_or(id, Loaded::path)
}
