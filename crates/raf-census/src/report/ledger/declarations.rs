// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! Closed declarations; executable policy is supplied by the gate.

use super::PatternScope;
use super::{
    E, Error, LedgerJob, NamePattern, at_row, ecma, fields, node_at, required_text, scope, strings,
    targets,
};
use raf_rdf::{Graph, Node};
use std::collections::{BTreeMap, BTreeSet};
use syn::ext::IdentExt;
use syn::parse::Parser;

/// One declared syntactic matcher. Declaration does not establish executable support.
#[derive(Clone, Debug)]
pub enum PatternMatcher {
    /// A called function path.
    Call(String),
    /// Any use of a path.
    Path(String),
    /// A macro invocation path.
    Macro(String),
    /// A named type path.
    Type(String),
    /// A dot call on a local binding with a written nominal receiver type.
    MethodOn {
        /// The fully qualified indexed receiver type.
        receiver: String,
        /// The method identifier without a raw identifier prefix.
        method: String,
    },
    /// A bounded native ECMA expression over ordinary string literals.
    LiteralRegex(NamePattern),
    /// Normalized tokens with one-token or balanced-group `$_` wildcards.
    Tokens(String),
}

/// A unique named pattern and exactly one matcher.
#[derive(Clone, Debug)]
pub struct LedgerPattern {
    /// The id referenced by jobs.
    pub id: String,
    /// One-line description of the prohibited construction.
    pub summary: String,
    /// The declared matcher.
    pub matcher: PatternMatcher,
    /// Where the pattern applies; the default applies everywhere.
    pub scope: PatternScope,
    /// True when the hits are recorded as counted sites in the debt record and
    /// held by the two-sided ratchet instead of being findings.
    pub ratcheted: bool,
}

/// A functionality's preferred dependency and APIs, resolved by executable policy.
/// A package selector is not an identity proof; the executor must resolve one
/// exact locked source and every actual definition before accepting delegation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PreferredProvider {
    /// Cargo package selector, including any dependency alias used by the consumer.
    pub package: String,
    /// Allowed provider API paths, including public reexports.
    pub entry_points: Vec<String>,
    /// Local consumer paths whose actual delegation must be checked.
    pub consumers: Vec<String>,
}

pub(super) fn provider(
    graph: &Graph,
    job: &Node<'_>,
    reached: &mut BTreeSet<String>,
) -> Result<Option<PreferredProvider>, Error> {
    let ids = targets(job, "preferredProvider")?;
    if ids.len() > 1 {
        return Err(E::Repeated("job preferredProvider".into()).into());
    }
    let Some(id) = ids.first() else {
        return Ok(None);
    };
    if !reached.insert(id.clone()) {
        return Err(E::Repeated(format!("provider {id}")).into());
    }
    let node = node_at(graph, id, "PreferredProvider")?;
    fields(&node, id, "PreferredProvider")?;
    Ok(Some(PreferredProvider {
        package: required_text(&node, "package")?,
        entry_points: nonempty(&node, "entryPoint")?,
        consumers: nonempty(&node, "consumer")?,
    }))
}

fn nonempty(node: &Node<'_>, key: &str) -> Result<Vec<String>, E> {
    let values = strings(node, key)?;
    if values.is_empty() {
        return at_row(node, || Err(E::Missing(format!("provider {key}"))));
    }
    Ok(values)
}

pub(super) fn patterns(
    graph: &Graph,
    root: &Node<'_>,
    reached: &mut BTreeSet<String>,
    jobs: &[LedgerJob],
) -> Result<Vec<LedgerPattern>, Error> {
    let mut result = Vec::new();
    let mut ids = BTreeSet::new();
    for node_id in targets(root, "pattern")? {
        if !reached.insert(node_id.clone()) {
            return Err(E::Repeated(format!("pattern {node_id}")).into());
        }
        let node = node_at(graph, &node_id, "Pattern")?;
        fields(&node, &node_id, "Pattern")?;
        let id = required_text(&node, "patternId")?;
        crate::RuleId::new(&id).map_err(|error| E::Value(error.to_string()))?;
        if !ids.insert(id.clone())
            || crate::rule::BUILTIN_RULE_IDS.contains(&id.as_str())
            || super::bounds::IDS.contains(&id.as_str())
        {
            return Err(E::Value(format!(
                "pattern {id:?}: id must be unique and must not replace a built-in"
            ))
            .into());
        }
        let summary = required_text(&node, "summary")?;
        if summary.contains(['\r', '\n']) {
            return Err(E::Value(format!("pattern {id:?}: summary must be one line")).into());
        }
        let pattern_scope = scope::read(&node, &id)?;
        let ratcheted = super::flag::true_only(
            &node,
            "ratcheted",
            &format!("pattern {id:?}"),
            "omit it for a forbidden pattern",
        )?;
        result.push(LedgerPattern {
            id,
            summary,
            matcher: matcher(&node)?,
            scope: pattern_scope,
            ratcheted,
        });
    }
    let used: BTreeSet<_> = jobs.iter().flat_map(|job| job.patterns.iter()).collect();
    for id in &used {
        if !ids.contains(*id) {
            return Err(E::Value(format!("unknown pattern {id:?}")).into());
        }
    }
    for pattern in &result {
        if !used.contains(&pattern.id) {
            return Err(E::Value(format!("unused pattern {:?}", pattern.id)).into());
        }
    }
    // The first job that is not enforced, for each id such a job references.
    let mut unenforced = BTreeMap::new();
    for job in jobs.iter().filter(|job| !job.enforced) {
        for id in job.referenced() {
            unenforced.entry(id).or_insert(job);
        }
    }
    for pattern in result.iter().filter(|pattern| pattern.ratcheted) {
        if let Some(job) = unenforced.get(pattern.id.as_str()) {
            return Err(E::Value(format!(
                "pattern {:?} is ratcheted but job {:?} is not enforced; set enforced to true or drop ratcheted",
                pattern.id, job.job.id
            ))
            .into());
        }
    }
    result.sort_by(|a, b| a.id.cmp(&b.id));
    Ok(result)
}

pub(crate) fn matcher(node: &Node<'_>) -> Result<PatternMatcher, E> {
    let mut selected = None;
    for key in [
        "call",
        "path",
        "macro",
        "typePath",
        "methodOn",
        "literalRegex",
        "tokens",
    ] {
        if node.values(&super::shape::property(key)).next().is_none() {
            continue;
        }
        if selected.is_some() {
            return Err(E::Value("pattern requires exactly one matcher".into()));
        }
        let source = required_text(node, key)?;
        selected = Some(match key {
            "call" => PatternMatcher::Call(source),
            "path" => PatternMatcher::Path(source),
            "macro" => PatternMatcher::Macro(source),
            "typePath" => PatternMatcher::Type(source),
            "methodOn" => method_on(&source)?,
            "tokens" => PatternMatcher::Tokens(source),
            "literalRegex" => {
                let compiled = ecma::compile(&source)
                    .map_err(|error| E::Value(format!("literalRegex: {error}")))?;
                PatternMatcher::LiteralRegex(NamePattern { source, compiled })
            }
            _ => unreachable!("closed matcher set"),
        });
    }
    selected.ok_or_else(|| E::Missing("pattern matcher".into()))
}

fn method_on(source: &str) -> Result<PatternMatcher, E> {
    const METHOD_ON_FORM: &str =
        "methodOn requires an indexed type path and method, such as demo::Type::run";
    let (receiver, written_method) = source
        .rsplit_once("::")
        .ok_or_else(|| E::Value(METHOD_ON_FORM.into()))?;
    let invalid_syntax = |cause: syn::Error| E::Value(format!("{METHOD_ON_FORM}: {cause}"));
    let path = syn::Path::parse_mod_style
        .parse_str(receiver)
        .map_err(invalid_syntax)?;
    let method = syn::parse_str::<syn::Ident>(written_method).map_err(invalid_syntax)?;
    let segments = receiver.strip_prefix("::").unwrap_or(receiver).split("::");
    if path.segments.len() < 2
        || !segments.eq(path
            .segments
            .iter()
            .map(|segment| segment.ident.to_string()))
        || method != written_method
    {
        return Err(E::Value(METHOD_ON_FORM.into()));
    }
    Ok(PatternMatcher::MethodOn {
        receiver: receiver.to_owned(),
        method: method.unraw().to_string(),
    })
}

/// Check every job's `ratchetedRule` ids: each is a rule the job forbids, the
/// job is enforced, the detector is not job-scoped, and no other job forbids
/// the same rule outright.
pub(super) fn ratcheted_rules(jobs: &[LedgerJob], patterns: &[LedgerPattern]) -> Result<(), Error> {
    // A ledger can hold a hundred thousand of these ids, so each check is one set lookup.
    let patterns: BTreeSet<_> = patterns.iter().map(|pattern| pattern.id.as_str()).collect();
    for job in jobs {
        let forbidden: BTreeSet<_> = job.forbidden_rules().collect();
        for id in &job.ratcheted_rules {
            let name = &job.job.id;
            let reason = if patterns.contains(id.as_str()) {
                "it is a pattern; state ratcheted on the pattern instead"
            } else if !forbidden.contains(id.as_str()) {
                "the job does not forbid it; add forbiddenFingerprint rule:ID first"
            } else if !job.enforced {
                "the job is not enforced; set enforced to true or drop ratchetedRule"
            } else if crate::detectors::job_scoped(id) {
                "this detector judges one job's home and context and cannot be ratcheted"
            } else {
                continue;
            };
            return Err(E::Value(format!("job {name:?} ratchetedRule {id:?}: {reason}")).into());
        }
    }
    let ratcheted: BTreeSet<_> = jobs
        .iter()
        .flat_map(|job| job.ratcheted_rules.iter().map(String::as_str))
        .collect();
    for job in jobs {
        let own: BTreeSet<_> = job.ratcheted_rules.iter().map(String::as_str).collect();
        if let Some(id) = job
            .forbidden_rules()
            .find(|id| ratcheted.contains(id) && !own.contains(id))
        {
            return Err(E::Value(format!(
                "rule {id:?} is ratcheted by one job but job {:?} forbids it outright; ratchet it there too or drop it everywhere",
                job.job.id
            ))
            .into());
        }
    }
    Ok(())
}
