// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! The census policy model over a closed native RDF graph.

pub(crate) mod bounds;
mod declarations;
pub(crate) use declarations::matcher;
mod enum_usage;
mod extensions;
mod flag;
mod scope;
pub use declarations::{LedgerPattern, PatternMatcher, PreferredProvider};
pub use extensions::LedgerExtensionGraph;
pub use scope::PatternScope;

use std::collections::{BTreeMap, BTreeSet};

use purrdf_jsonschema::ecma::{self, CompiledPattern};
use raf_rdf::{Builder, Format, Graph, Node, TermValue, Triple};
use raf_source::RelPath;

use super::{ReportError as E, shape};
use crate::{
    CensusOptions, DebtGroup, Error, Fingerprint, GroupKind, Job, JobForbidden, check_normal_form,
};

/// The maximum size of a ledger source: sixteen MiB.
pub const MAX_LEDGER_BYTES: usize = 16 * 1024 * 1024;

/// A compiled forbidden-name expression in the native bounded ECMA engine.
#[derive(Clone, Debug)]
pub struct NamePattern {
    /// The exact ECMA-262 Unicode-mode expression from the ledger.
    source: String,
    compiled: CompiledPattern,
}

impl NamePattern {
    /// The exact expression whose compiled matcher this value owns.
    #[must_use]
    pub fn source(&self) -> &str {
        &self.source
    }

    /// Match a name through the native engine and the caller's shared budget.
    ///
    /// # Errors
    /// Returns the native resource refusal rather than reporting no match.
    pub fn is_match(
        &self,
        name: &str,
        limits: &mut ecma::MatchLimits,
    ) -> Result<bool, ecma::PatternError> {
        self.compiled.is_match(name, limits)
    }
}

/// A deliberately different implementation and the documentation that explains it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LedgerVariant {
    /// The item's source-index path.
    pub symbol: String,
    /// Its repository-relative source file.
    pub file: String,
    /// The detector whose match this variant sanctions.
    pub detector: String,
    /// The criterion that distinguishes this implementation.
    pub criterion: String,
    /// Absolute IRI of its documented justification.
    pub anchor: String,
    /// Why the variant is needed.
    pub reason: String,
}

/// A bench target named by a job: the package and the Cargo bench target.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct BenchLink {
    /// The Cargo package name that owns the target.
    pub package: String,
    /// The Cargo name of the bench target.
    pub target: String,
}

impl std::fmt::Display for BenchLink {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}:{}", self.package, self.target)
    }
}

/// One ledger job and the additional matches and justifications it declares.
#[derive(Clone, Debug)]
pub struct LedgerJob {
    /// The fingerprint/constant matcher, with unresolved source-index paths.
    pub job: Job,
    /// A nonempty description of the functionality.
    pub summary: String,
    /// Whether copies fail the gate rather than contribute to debt.
    pub enforced: bool,
    /// Forbidden function and constant names, compiled by `PurRDF`.
    pub names: Vec<NamePattern>,
    /// Declarative pattern ids; the gate must resolve every one before running.
    pub patterns: Vec<String>,
    /// The built-in detector and registered rule ids whose hits this job records
    /// as counted sites instead of findings; each is a forbidden rule fingerprint
    /// of this job, and the list is sorted and free of repeats.
    pub ratcheted_rules: Vec<String>,
    /// Sanctioned implementations and their reasons.
    pub variants: Vec<LedgerVariant>,
    /// The native graph node offered to a registered extension, when present.
    pub extension: Option<String>,
    /// Declared preferred provider; execution requires grounded source policy.
    pub preferred_provider: Option<PreferredProvider>,
    /// Workspace-relative test-vector files that pin the home's behaviour.
    pub vectors: Vec<String>,
    /// Bench targets that measure the home, each a package and a target name.
    pub benches: Vec<BenchLink>,
    /// The specification the home implements; stored, never resolved.
    pub specification: Option<String>,
}

impl LedgerJob {
    /// The ids of every rule or pattern this job references: forbidden rule
    /// fingerprints, then its declared patterns.
    pub(crate) fn referenced(&self) -> impl Iterator<Item = &str> {
        self.forbidden_rules()
            .chain(self.patterns.iter().map(String::as_str))
    }

    /// The ids of this job's forbidden rule fingerprints.
    fn forbidden_rules(&self) -> impl Iterator<Item = &str> {
        self.job
            .forbidden
            .fingerprints
            .iter()
            .filter_map(|fingerprint| match fingerprint {
                Fingerprint::Rule(id) => Some(id.as_str()),
                _ => None,
            })
    }
}

/// One exact sanctioned member set and its documentation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LedgerDistinct {
    /// The exact member set; a new member invalidates the sanction.
    pub group: DebtGroup,
    /// The criterion that distinguishes these items.
    pub criterion: String,
    /// Absolute IRI of the documented justification.
    pub anchor: String,
    /// Why this set is deliberately distinct.
    pub reason: String,
}

/// The one validated ledger shape. Native storage retains extension assertions.
#[derive(Clone, Debug)]
pub struct Ledger {
    graph: Graph,
    /// The census normalization and source-read limits.
    options: CensusOptions,
    /// Repository-relative scan roots; `.` when not stated.
    roots: Vec<String>,
    /// Reference packages to load for detector comparison.
    reference: Vec<String>,
    /// Jobs, ordered by id.
    jobs: Vec<LedgerJob>,
    /// Sanctioned exact member sets.
    distinct: Vec<LedgerDistinct>,
    patterns: Vec<LedgerPattern>,
    pub(crate) numeric_bounds: Option<bounds::BoundRegistry>,
    pub(crate) enum_usage: enum_usage::Declarations,
    extensions: BTreeMap<String, BTreeSet<String>>,
}

impl Ledger {
    /// Canonical starter policy scanning the entire workspace with default options.
    pub(crate) fn starter_turtle() -> Result<String, E> {
        let mut graph = Builder::new();
        super::write::root(&mut graph, "Ledger", crate::NORMAL_FORM)?;
        super::write::text(&mut graph, "", "root", ".")?;
        graph
            .finish()
            .and_then(|graph| graph.to_text(Format::Turtle))
            .map_err(E::Ground)
    }

    /// Borrow the uniquely owned extension with this normalized local root id.
    /// Absolute snapshot aliases and ids outside an extension return `None`.
    #[must_use]
    pub fn extension(&self, root: &str) -> Option<LedgerExtensionGraph<'_>> {
        let (root, members) = self.extensions.get_key_value(root)?;
        Some(LedgerExtensionGraph::new(&self.graph, root, members))
    }

    /// The validated declared patterns, in id order.
    #[must_use]
    pub fn patterns(&self) -> &[LedgerPattern] {
        &self.patterns
    }

    /// The ids of every built-in detector and registered rule that some job ratchets.
    pub(crate) fn ratcheted_rules(&self) -> BTreeSet<&str> {
        self.jobs
            .iter()
            .flat_map(|row| row.ratcheted_rules.iter().map(String::as_str))
            .collect()
    }
    /// The census normalization and source-read limits.
    #[must_use]
    pub const fn options(&self) -> &CensusOptions {
        &self.options
    }

    /// Repository-relative scan roots, in lexical order.
    #[must_use]
    pub fn roots(&self) -> &[String] {
        &self.roots
    }

    /// Reference selectors, in lexical order: exact package names and
    /// name families such as `acme-*`.
    #[must_use]
    pub fn reference(&self) -> &[String] {
        &self.reference
    }

    /// This ledger with `selectors` also declared as reference selectors, in
    /// lexical order without repeats: the caller's sealed packages are
    /// references for the ban exactly as the ledger's own are.
    #[must_use]
    pub(crate) fn with_reference_selectors(mut self, selectors: &[String]) -> Self {
        self.reference.extend(selectors.iter().cloned());
        self.reference.sort();
        self.reference.dedup();
        self
    }

    /// Jobs, ordered by id.
    #[must_use]
    pub fn jobs(&self) -> &[LedgerJob] {
        &self.jobs
    }

    /// Exact member sets that the ledger deliberately sanctions.
    #[must_use]
    pub fn distinct(&self) -> &[LedgerDistinct] {
        &self.distinct
    }

    /// Read the closed canonical Turtle 1.2 ledger profile.
    ///
    /// # Errors
    /// Refuses oversized input, native RDF errors, a different normal form,
    /// unknown fields, invalid cardinalities, names or values.
    pub fn from_turtle(text: &str) -> Result<Self, Error> {
        Self::read(text, Format::Turtle)
    }

    /// Re-seal an edited canonical Turtle ledger: render it with the BASE that
    /// names the digest of its content, after checking that the result reads
    /// back as a valid ledger. Rows are verified by that read-back, so a row that
    /// does not verify refuses the whole ledger.
    ///
    /// # Errors
    /// Refuses oversized input, native RDF errors, a different normal form,
    /// unknown fields, invalid cardinalities, names or values, and any row that
    /// does not verify.
    pub fn reseal_turtle(text: &str) -> Result<String, Error> {
        check_size(text, MAX_LEDGER_BYTES)?;
        let sealed = Graph::reseal_text(text, Format::Turtle).map_err(E::Ground)?;
        Self::from_turtle(&sealed)?;
        Ok(sealed)
    }

    /// Read the equivalent closed canonical N-Triples 1.2 ledger profile.
    ///
    /// # Errors
    /// Refuses oversized input, native RDF errors, a different normal form,
    /// unknown fields, invalid cardinalities, names or values.
    pub fn from_ntriples(text: &str) -> Result<Self, Error> {
        Self::read(text, Format::NTriples)
    }

    /// Combine reusable job sets into one canonical Turtle ledger.
    ///
    /// Each set has the ordinary Ledger header and may add jobs and their
    /// patterns. The base supplies workspace policy such as roots, scope and
    /// reference selectors. Import each set with its complete owned job data.
    ///
    /// # Errors
    /// Refuses a set that declares workspace policy, colliding node or
    /// declaration identities, an invalid combined ledger or oversized output.
    pub fn compose_jobs(&self, sets: &[&Self]) -> Result<String, Error> {
        self.compose_within(sets, MAX_LEDGER_BYTES)
    }

    fn compose_within(&self, sets: &[&Self], max_bytes: usize) -> Result<String, Error> {
        let inputs = std::iter::once(&self.graph).chain(sets.iter().map(|set| &set.graph));
        let mut graph = Builder::for_import(inputs).map_err(E::Ground)?;
        for assertion in self.graph.assertions() {
            graph.insert(assertion).map_err(E::Ground)?;
        }
        let header = ["type", "normalForm", "reportForm"].map(shape::property);
        let additions = ["job", "pattern"].map(shape::property);
        let mut occupied: BTreeSet<_> = self.graph.nodes().map(|(id, _)| id).collect();
        for set in sets {
            for (id, _) in set.graph.nodes() {
                if occupied.contains(&id) && !id.is_empty() {
                    return Err(E::Repeated(format!("ledger job set node {id}")).into());
                }
                occupied.insert(id);
            }
            for assertion in set.graph.assertions() {
                if assertion.subject.as_iri() == Some("") {
                    let predicate = assertion.predicate.as_iri().ok_or_else(|| {
                        E::Value("ledger job set root predicate requires an IRI".into())
                    })?;
                    if header.iter().any(|field| field == predicate) {
                        continue;
                    }
                    if !additions.iter().any(|field| field == predicate) {
                        return Err(E::Value(format!(
                            "ledger job set root property {predicate}: declare workspace policy in the base ledger"
                        ))
                        .into());
                    }
                }
                graph.insert(assertion).map_err(E::Ground)?;
            }
        }
        let ledger = Self::from_graph(graph.finish().map_err(E::Ground)?)?;
        Ok(ledger
            .graph
            .to_text_bounded(Format::Turtle, max_bytes)
            .map_err(E::Ground)?)
    }

    /// The authoritative native RDF graph, including extension assertions.
    #[must_use]
    pub fn graph(&self) -> &Graph {
        &self.graph
    }

    fn read(text: &str, format: Format) -> Result<Self, Error> {
        let (graph, nf) = Self::parse(text, format, MAX_LEDGER_BYTES)?;
        // Version refusal precedes inspection of jobs or extension content.
        check_normal_form(nf)?;
        Self::from_graph(graph)
    }

    pub(crate) fn import_index_ledger(text: &str) -> Result<(Self, u32), Error> {
        let (graph, old) = Self::parse(text, Format::Turtle, MAX_LEDGER_BYTES)?;
        if old >= crate::NORMAL_FORM {
            return Err(E::Value(format!(
                "ledger normal form {old} is not older than {}; nothing to migrate",
                crate::NORMAL_FORM
            ))
            .into());
        }
        let mut updated = Builder::from_graph(&graph);
        if !updated
            .remove(Triple {
                subject: TermValue::iri(""),
                predicate: TermValue::iri(shape::property("normalForm")),
                object: shape::integer(u128::from(old)),
            })
            .map_err(E::Ground)?
        {
            return Err(E::Missing("ledger normalForm".into()).into());
        }
        super::write::put(
            &mut updated,
            "",
            "normalForm",
            shape::integer(u128::from(crate::NORMAL_FORM)),
        )?;
        Ok((Self::from_graph(updated.finish().map_err(E::Ground)?)?, old))
    }

    fn parse(text: &str, format: Format, max_bytes: usize) -> Result<(Graph, u32), Error> {
        check_size(text, max_bytes)?;
        let graph = Graph::from_text(text, format).map_err(E::Ground)?;
        let nf = shape::nf(&graph, "Ledger")?;
        Ok((graph, nf))
    }

    pub(super) fn from_graph(graph: Graph) -> Result<Self, Error> {
        let root = graph
            .get("")
            .ok_or_else(|| E::Missing("ledger root".into()))?;
        fields(&root, "", "Ledger")?;
        let mut options = CensusOptions::default();
        if let Some(value) = optional_count(&root, "minTokens")? {
            options = options.min_tokens(value)?;
        }
        if root
            .values(&shape::property("maxFileBytes"))
            .next()
            .is_some()
        {
            options.max_file_bytes = u64::try_from(shape::number(&root, "maxFileBytes")?)
                .map_err(|cause| E::Value(format!("ledger maxFileBytes exceeds u64: {cause}")))?;
        }
        options.scope = shape::scope(&root)?;
        let mut roots = strings(&root, "root")?;
        if roots.is_empty() {
            roots.push(".".into());
        }
        let reference = strings(&root, "reference")?;
        if let Some(value) = reference
            .iter()
            .find(|value| value.contains('*') && reference_family(value).is_none())
        {
            return Err(E::Value(format!(
                "ledger reference {value:?}: a family selector is a package-name prefix followed by `-*`"
            ))
            .into());
        }
        let mut reached = BTreeSet::from([String::new()]);
        let mut jobs = Vec::new();
        let mut job_ids = BTreeSet::new();
        for id in targets(&root, "job")? {
            reached.insert(id.clone());
            let job = read_job(&graph, &id, &mut reached)?;
            if !job_ids.insert(job.job.id.clone()) {
                return Err(E::DuplicateJob(job.job.id).into());
            }
            jobs.push(job);
        }
        jobs.sort_by(|a, b| a.job.id.cmp(&b.job.id));
        let patterns = declarations::patterns(&graph, &root, &mut reached, &jobs)?;
        declarations::ratcheted_rules(&jobs, &patterns)?;
        let mut distinct = Vec::new();
        let mut distinct_sets = BTreeSet::new();
        for id in targets(&root, "distinct")? {
            reached.insert(id.clone());
            let node = node_at(&graph, &id, "Distinct")?;
            fields(&node, &id, "Distinct")?;
            let kind = match required_text(&node, "kind")?.as_str() {
                "body" => GroupKind::Body,
                "shim" => GroupKind::Shim,
                other => return Err(E::Value(format!("{id}: distinct kind {other:?}")).into()),
            };
            let group = read_distinct_members(&graph, &node, kind, &mut reached)?;
            if !distinct_sets.insert(group.clone()) {
                return Err(E::Repeated("ledger distinct member set".into()).into());
            }
            distinct.push(LedgerDistinct {
                group,
                criterion: required_text(&node, "criterion")?,
                anchor: anchor(&node)?,
                reason: required_text(&node, "reason")?,
            });
        }
        let numeric_bounds = bounds::read(&graph, &root, &mut reached)?;
        let enum_usage = enum_usage::read(&graph, &root, &mut reached)?;
        let extensions = extensions::collect(&graph, &jobs, &reached)?;
        Ok(Self {
            graph,
            options,
            roots,
            reference,
            jobs,
            distinct,
            patterns,
            numeric_bounds,
            enum_usage,
            extensions,
        })
    }
}

fn read_distinct_members(
    graph: &Graph,
    node: &Node<'_>,
    kind: GroupKind,
    reached: &mut BTreeSet<String>,
) -> Result<DebtGroup, Error> {
    let mut counts: BTreeMap<_, _> = strings(node, "memberSymbol")?
        .into_iter()
        .map(|symbol| (symbol, 1))
        .collect();
    for id in targets(node, "multiplicity")? {
        if !reached.insert(id.clone()) {
            return Err(E::Repeated(format!("distinct multiplicity {id}")).into());
        }
        let row = node_at(graph, &id, "MemberMultiplicity")?;
        fields(&row, &id, "MemberMultiplicity")?;
        let symbol = required_text(&row, "symbol")?;
        at_row(&row, || {
            let count = shape::count(&row, "copies")?;
            let member = counts
                .get_mut(&symbol)
                .ok_or_else(|| E::Value(format!("multiplicity names absent member {symbol:?}")))?;
            if *member != 1 || count < 2 {
                return Err(E::Value(format!(
                    "distinct multiplicity {symbol:?} requires one count greater than one"
                )));
            }
            *member = count;
            Ok(())
        })?;
    }
    DebtGroup::with_counts(kind, counts)
}

fn read_job(graph: &Graph, id: &str, reached: &mut BTreeSet<String>) -> Result<LedgerJob, Error> {
    let node = node_at(graph, id, "LedgerJob")?;
    fields(&node, id, "LedgerJob")?;
    let job_id = required_text(&node, "jobId")?;
    let names = read_names(&node, &job_id)?;
    let preferred_provider = declarations::provider(graph, &node, reached)?;
    let fingerprints = strings(&node, "forbiddenFingerprint")?
        .into_iter()
        .map(|text| {
            text.parse::<Fingerprint>()
                .map_err(|error| E::Value(format!("job {job_id:?}: {error}")))
        })
        .collect::<Result<Vec<_>, _>>()?;
    let constants = node
        .values(&shape::property("forbiddenConstant"))
        .map(|value| {
            shape::integer_value(value).ok_or_else(|| {
                E::Value(format!(
                    "job {job_id:?}: forbiddenConstant requires a canonical u128"
                ))
            })
        })
        .collect::<Result<Vec<_>, _>>()?;
    let mut variants = Vec::new();
    for variant in targets(&node, "variant")? {
        if !reached.insert(variant.clone()) {
            return Err(E::Repeated(format!("ledger variant {variant}")).into());
        }
        let row = node_at(graph, &variant, "Variant")?;
        fields(&row, &variant, "Variant")?;
        variants.push(LedgerVariant {
            symbol: required_text(&row, "symbol")?,
            file: required_text(&row, "file")?,
            detector: required_text(&row, "detector")?,
            criterion: required_text(&row, "criterion")?,
            anchor: anchor(&row)?,
            reason: required_text(&row, "reason")?,
        });
    }
    let extension = targets(&node, "extension")?;
    if extension.len() > 1 {
        return Err(E::Repeated(format!("job {job_id:?}: extension")).into());
    }
    if let Some(id) = extension.first() {
        // Ownership is settled after every core subject and extension root is
        // known, so input/job order cannot conceal an ownership conflict.
        node_at(graph, id, "Extension")?;
    }
    let enforced = at_row(&node, || {
        shape::one(&node, "enforced").and_then(|value| {
            shape::boolean_value(value).ok_or_else(|| {
                E::Value(format!(
                    "job {job_id:?}: enforced requires a canonical boolean"
                ))
            })
        })
    })?;
    let job = Job::new(job_id, required_text(&node, "homeSymbol")?)
        .entry_points(strings(&node, "entryPoint")?)
        .variants(variants.iter().map(|variant| variant.symbol.clone()))
        .forbidding(JobForbidden {
            fingerprints,
            constants,
        });
    let summary = required_text(&node, "summary")?;
    if summary.contains(['\r', '\n']) {
        return Err(E::Value(format!("job {:?}: summary must be one line", job.id)).into());
    }
    let ratcheted_rules = strings(&node, "ratchetedRule")?;
    let vectors = read_vectors(&node, &job.id)?;
    let benches = read_benches(&node, &job.id)?;
    let specification = read_specification(&node)?;
    Ok(LedgerJob {
        job,
        summary,
        enforced,
        names,
        patterns: strings(&node, "forbiddenPattern")?,
        ratcheted_rules,
        variants,
        extension: extension.into_iter().next(),
        preferred_provider,
        vectors,
        benches,
        specification,
    })
}

fn read_vectors(node: &Node<'_>, job_id: &str) -> Result<Vec<String>, E> {
    strings(node, "vectorPath")?
        .into_iter()
        .map(|text| {
            RelPath::new(&text)
                .map(|path| path.to_string())
                .map_err(|error| E::Value(format!("job {job_id:?} vectorPath {text:?}: {error}")))
        })
        .collect()
}

fn read_benches(node: &Node<'_>, job_id: &str) -> Result<Vec<BenchLink>, E> {
    strings(node, "benchTarget")?
        .into_iter()
        .map(|text| match text.split_once(':') {
            Some((package, target))
                if !package.is_empty() && !target.is_empty() && !target.contains(':') =>
            {
                Ok(BenchLink {
                    package: package.to_owned(),
                    target: target.to_owned(),
                })
            }
            _ => Err(E::Value(format!(
                "job {job_id:?} benchTarget {text:?}: use package:target"
            ))),
        })
        .collect()
}

fn read_specification(node: &Node<'_>) -> Result<Option<String>, E> {
    if node.values(&shape::property("specRef")).next().is_none() {
        return Ok(None);
    }
    required_text(node, "specRef").map(Some)
}

fn read_names(node: &Node<'_>, job_id: &str) -> Result<Vec<NamePattern>, E> {
    strings(node, "forbiddenName")?
        .into_iter()
        .map(|source| {
            let compiled = ecma::compile(&source).map_err(|error| {
                E::Value(format!("job {job_id:?} forbiddenName {source:?}: {error}"))
            })?;
            Ok(NamePattern { source, compiled })
        })
        .collect()
}

fn node_at<'a>(graph: &'a Graph, id: &str, class: &str) -> Result<Node<'a>, E> {
    let node = graph.get(id).ok_or_else(|| E::Dangling(id.into()))?;
    if shape::class(&node)? != class {
        return Err(E::Class(format!("ledger {id}: expected {class}")));
    }
    Ok(node)
}

fn owned<'a>(
    graph: &'a Graph,
    id: &str,
    class: &str,
    reached: &mut BTreeSet<String>,
) -> Result<Node<'a>, E> {
    if !reached.insert(id.to_owned()) {
        return Err(E::Repeated(format!("ledger node {id}")));
    }
    let node = node_at(graph, id, class)?;
    fields(&node, id, class)?;
    Ok(node)
}

/// Refuse a property of `node` outside the closed shape of its Ledger `class`.
fn fields(node: &Node<'_>, id: &str, class: &str) -> Result<(), E> {
    let Some((_, allowed)) = super::vocab::LEDGER_FIELDS
        .iter()
        .find(|(name, _)| *name == class)
    else {
        return Err(E::Class(format!(
            "ledger census:{class} has no closed shape"
        )));
    };
    for property in node.properties() {
        if property != raf_rdf::vocab::TYPE
            && !allowed.iter().any(|key| property == shape::property(key))
        {
            let row = if id.is_empty() { "root" } else { id };
            return Err(E::UnknownPredicate(format!("{property} on {class} {row}")));
        }
    }
    Ok(())
}

/// The hyphen-terminated prefix of a `reference` family selector.
///
/// A family is a nonempty package-name prefix followed by `-*`, such as
/// `acme-*`. Package names cannot contain `*`, so an exact name is never a
/// family.
pub(crate) fn reference_family(value: &str) -> Option<&str> {
    value
        .strip_suffix('*')
        .filter(|prefix| prefix.len() > 1 && prefix.ends_with('-') && !prefix.contains('*'))
}

/// Run a value check on `node` and name its row in any refusal it returns, so that
/// every refusal of a row says which row it is. The root is named `root`.
fn at_row<T>(node: &Node<'_>, check: impl FnOnce() -> Result<T, E>) -> Result<T, E> {
    check().map_err(|error| {
        let name = node.name();
        let row = if name.is_empty() { "root" } else { name };
        match error {
            E::Missing(message) => E::Missing(format!("{message} on row {row}")),
            E::Repeated(message) => E::Repeated(format!("{message} on row {row}")),
            E::Value(message) => E::Value(format!("{message} on row {row}")),
            other => other,
        }
    })
}

fn required_text(node: &Node<'_>, key: &str) -> Result<String, E> {
    at_row(node, || {
        let value = shape::string(node, key)?;
        if value.trim().is_empty() {
            return Err(E::Value(format!("ledger {key}: nonempty string required")));
        }
        Ok(value)
    })
}

fn strings(node: &Node<'_>, key: &str) -> Result<Vec<String>, E> {
    at_row(node, || {
        let mut values = node
            .values(&shape::property(key))
            .map(|value| {
                let (text, datatype) = value
                    .literal()
                    .ok_or_else(|| E::Value(format!("ledger {key}: string required")))?;
                if datatype != raf_rdf::vocab::STRING || text.trim().is_empty() {
                    return Err(E::Value(format!("ledger {key}: nonempty string required")));
                }
                Ok(text.to_owned())
            })
            .collect::<Result<Vec<_>, _>>()?;
        values.sort();
        Ok(values)
    })
}

fn targets(node: &Node<'_>, key: &str) -> Result<Vec<String>, E> {
    at_row(node, || {
        node.values(&shape::property(key))
            .map(|value| {
                value
                    .iri()
                    .filter(|iri| iri.starts_with('#'))
                    .map(str::to_owned)
                    .ok_or_else(|| E::Value(format!("ledger {key}: owned node required")))
            })
            .collect()
    })
}

fn anchor(node: &Node<'_>) -> Result<String, E> {
    at_row(node, || {
        shape::one(node, "anchor")?
            .iri()
            .filter(|iri| !iri.is_empty() && !iri.starts_with('#'))
            .map(str::to_owned)
            .ok_or_else(|| E::Value("ledger anchor: absolute documentation IRI required".into()))
    })
}

fn optional_count(node: &Node<'_>, key: &str) -> Result<Option<usize>, E> {
    if node.values(&shape::property(key)).next().is_none() {
        Ok(None)
    } else {
        shape::count(node, key).map(Some)
    }
}

/// Refuse a ledger text of more than `max_bytes` bytes.
fn check_size(text: &str, max_bytes: usize) -> Result<(), E> {
    if text.len() > max_bytes {
        return Err(E::Value(format!(
            "ledger is {} bytes; maximum is {max_bytes}",
            text.len()
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{E, Error, Format, Ledger};
    use raf_rdf::Error as RdfError;

    /// INVARIANT: a ledger is read and composed at the byte limit and refused one
    /// byte over it.
    #[test]
    #[expect(
        clippy::unwrap_used,
        reason = "a failed fixture operation is a test failure at the point of use"
    )]
    fn a_ledger_is_read_and_composed_at_its_byte_limit_and_refused_one_byte_over() {
        let text = Ledger::starter_turtle().unwrap();
        assert!(Ledger::parse(&text, Format::Turtle, text.len()).is_ok());
        let error = Ledger::parse(&text, Format::Turtle, text.len() - 1)
            .unwrap_err()
            .to_string();
        assert!(error.contains("maximum is"), "{error}");
        let ledger = Ledger::from_turtle(&text).unwrap();
        assert_eq!(ledger.compose_within(&[], text.len()).unwrap(), text);
        assert!(matches!(
            ledger.compose_within(&[], text.len() - 1),
            Err(Error::Report(E::Ground(RdfError::OutputLimit { max_bytes })))
                if max_bytes == text.len() - 1
        ));
    }
}
