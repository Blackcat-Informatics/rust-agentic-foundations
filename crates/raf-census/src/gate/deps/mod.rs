// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! Standalone dependency checks, sharing the Census collectors and source index.

mod document;
mod freshness;
pub(crate) mod guidance;
mod matching;
mod providers;

use super::lints::file_error as tree_error;
use crate::Error;
use document::Row;
use providers::Offer;
use raf_source::{DiskTree, LoadOptions, RelPath, Tree, Workspace};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::PathBuf,
};

type Result<T> = std::result::Result<T, Error>;
pub(crate) const DEBT: &str = "raf-deps-debt.ttl";
const SNAPSHOT: &str = "raf-deps-snapshot.ttl";

fn invalid(message: impl std::fmt::Display) -> Error {
    Error::Options(format!("dependency policy: {message}"))
}
fn path(input: &str) -> Result<RelPath> {
    RelPath::new(input).map_err(|e| invalid(e.to_string()))
}
fn join(root: &RelPath, file: &str) -> Result<RelPath> {
    root.join(file).map_err(|e| invalid(e.to_string()))
}
fn read(tree: &dyn Tree, file: &RelPath) -> Result<String> {
    tree.read(file, 8 * 1024 * 1024)
        .map_err(|e| tree_error(file, e))
}
fn optional(tree: &dyn Tree, file: &RelPath) -> Result<Option<String>> {
    tree.entry(file)
        .map_err(|e| tree_error(file, e))?
        .map(|_| read(tree, file))
        .transpose()
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Level {
    Suggested,
    Required,
    Ratchet,
}
impl Level {
    fn parse(value: &str) -> Result<Self> {
        match value {
            "suggested" => Ok(Self::Suggested),
            "required" => Ok(Self::Required),
            "ratchet" => Ok(Self::Ratchet),
            _ => Err(invalid(format!("unknown enforcement {value}"))),
        }
    }
    fn label(self) -> &'static str {
        match self {
            Self::Suggested => "suggested",
            Self::Required => "required",
            Self::Ratchet => "ratchet",
        }
    }
}

/// Consumer-selected dependency rules and pinned supplier definitions.
#[derive(Debug, Default)]
pub struct DependencyGate {
    inputs: BTreeMap<RelPath, String>,
    offers: BTreeMap<String, Offer>,
    policy: BTreeMap<String, Row>,
    settings: Row,
    roots: Vec<RelPath>,
    git: BTreeMap<String, Row>,
    internal: bool,
}

/// Ordered dependency observations and policy findings.
#[derive(Debug, Default)]
pub struct DependencyReport {
    rows: BTreeMap<String, Row>,
    debt: BTreeMap<String, usize>,
    failures: usize,
}
impl DependencyReport {
    /// Whether the selected check has no blocking findings.
    #[must_use]
    pub const fn is_clean(&self) -> bool {
        self.failures == 0
    }

    /// Project all findings into one canonical RDF report.
    ///
    /// # Errors
    /// Returns a report error on invalid terms or unavailable storage.
    pub fn graph(&self) -> Result<raf_rdf::Graph> {
        let mut header = document::root("raf-dependency-report-1");
        header.put("failures", self.failures.to_string());
        document::graph(&header, &self.rows)
    }

    fn push(&mut self, mut row: Row, level: Level) -> Result<()> {
        if self.rows.len() >= 100_000 {
            return Err(invalid("over 100000 findings, narrow the policy"));
        }
        row.put("level", level.label());
        if level == Level::Required {
            self.failures += 1;
        }
        self.rows
            .insert(format!("#finding-{:06}", self.rows.len()), row);
        Ok(())
    }
    fn failure(&mut self, reason: String) -> Result<()> {
        let mut row = Row::default();
        row.put("summary", reason);
        self.push(row, Level::Required)
    }
}

impl std::fmt::Display for DependencyReport {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for row in self.rows.values() {
            write!(f, "[{}] {}", row.join("level"), row.join("summary"))?;
            for key in [
                "workspace",
                "owner",
                "file",
                "line",
                "package",
                "locked",
                "resolved",
                "available",
                "lockedRevision",
                "resolvedRevision",
                "candidateLine",
                "symbol",
                "evidence",
                "provider",
                "entryPoint",
                "caveat",
                "guide",
            ] {
                let value = row.join(key);
                if !value.is_empty() {
                    write!(f, " {key}={value}")?;
                }
            }
            writeln!(f)?;
        }
        writeln!(
            f,
            "{} findings, {} blocking",
            self.rows.len(),
            self.failures
        )
    }
}

fn validate_kind(row: &Row) -> Result<()> {
    if row
        .many("kind")
        .any(|v| !matches!(v, "normal" | "build" | "dev"))
    {
        return Err(invalid("dependency kind must be normal, dev or build"));
    }
    Ok(())
}

impl DependencyGate {
    /// Admit private offers for an explicitly internal standalone scan.
    #[must_use]
    pub fn for_scan(internal: bool) -> Self {
        Self {
            internal,
            ..Self::default()
        }
    }

    /// Load policy from the inspected tree. External paths come only from the host.
    /// Private offers require both internal policy and explicit internal admission.
    ///
    /// # Errors
    /// Refuses missing inputs, unknown rules, inconsistent scopes and invalid pins.
    pub fn load(
        tree: &dyn Tree,
        locations: &BTreeMap<String, PathBuf>,
        internal: bool,
    ) -> Result<Self> {
        let input = read(tree, &path("raf-deps.ttl")?)?;
        let (settings, rows, _) = document::read(&input, "raf-deps-1", true)?;
        settings.closed(&[
            "schema", "root", "catalog", "updates", "held", "pins", "internal",
        ])?;
        if let Some(value) = settings.optional("internal")?
            && (value != "true" || !internal)
        {
            return Err(invalid(
                "private policy requires an internal release and explicit --internal",
            ));
        }
        let mut gate = Self {
            inputs: BTreeMap::from([(path("raf-deps.ttl")?, input)]),
            internal: settings.optional("internal")?.is_some(),
            settings,
            ..Self::default()
        };
        for key in ["updates", "held", "pins"] {
            gate.freshness_level(key)?;
        }
        gate.roots = gate
            .settings
            .many("root")
            .map(path)
            .collect::<Result<_>>()?;
        if gate.roots.is_empty() {
            return Err(invalid("declare at least one workspace root"));
        }
        for file in gate
            .settings
            .many("catalog")
            .map(path)
            .collect::<Result<Vec<_>>>()?
        {
            let text = read(tree, &file)?;
            gate.catalog(&text)?;
            gate.inputs.insert(file, text);
        }
        for (id, fields) in rows {
            if fields.optional("location")?.is_some() {
                gate.source(tree, &fields, locations)?;
            } else if let Some(repo) = fields.optional("repository")? {
                fields.closed(&["repository", "branch", "revision"])?;
                if fields.optional("branch")?.is_some() == fields.optional("revision")?.is_some() {
                    return Err(invalid("select exactly one branch or approved revision"));
                }
                if let Some(pin) = fields.optional("revision")? {
                    freshness::revision(pin)?;
                }
                if gate.git.insert(repo.into(), fields).is_some() {
                    return Err(invalid("duplicate git policy"));
                }
            } else {
                fields.closed(&["level", "owner", "package", "kind", "target"])?;
                Level::parse(fields.one("level")?)?;
                validate_kind(&fields)?;
                gate.policy
                    .insert(id.trim_start_matches('#').into(), fields);
            }
        }
        gate.validate_policy()?;
        Ok(gate)
    }

    fn validate_policy(&self) -> Result<()> {
        for (id, rule) in &self.policy {
            let offer = self
                .offers
                .get(id)
                .ok_or_else(|| invalid(format!("missing provider definition {id}")))?;
            if offer.fields.many("package").next().is_none()
                && ["kind", "target"]
                    .iter()
                    .any(|key| rule.many(key).next().is_some())
            {
                return Err(invalid(format!("no declaration to scope in {id}")));
            }
            if rule
                .many("package")
                .any(|name| !offer.fields.many("package").any(|p| p == name))
            {
                return Err(invalid(format!("unknown package selector for {id}")));
            }
            if offer.fields.optional("internal")?.is_some() && !self.internal {
                return Err(invalid("private rule in public policy"));
            }
            if rule.one("level")? != "suggested"
                && offer.matcher.is_none()
                && ["package", "detector", "fingerprint"]
                    .iter()
                    .all(|key| offer.fields.many(key).next().is_none())
            {
                return Err(invalid(format!("{id} has no replacement matcher")));
            }
            if offer.fields.optional("action")? == Some("adopt")
                && rule.one("level")? != "suggested"
            {
                return Err(invalid(
                    "use a Census preferred provider proof for required helper adoption",
                ));
            }
        }
        Ok(())
    }

    fn ratchets(&self) -> BTreeSet<String> {
        self.policy
            .iter()
            .filter(|(_, rule)| rule.join("level") == "ratchet")
            .map(|(id, _)| id.clone())
            .collect()
    }

    /// Suggest replacements in configured workspaces, or the repository root for a standalone scan.
    /// No lockfile or freshness claim is required.
    ///
    /// ```
    /// use raf_census::DependencyGate;
    /// use raf_source::MemoryTree;
    /// let tree = MemoryTree::from([
    ///     ("Cargo.toml", "[workspace]\n[package]\nname='app'\nversion='1.0.0'\n[dependencies]\nold='1'"),
    ///     ("src/lib.rs", ""),
    /// ]);
    /// let mut gate = DependencyGate::default();
    /// gate.catalog(r#"VERSION "1.2"
    /// PREFIX raf: <https://blackcatinformatics.ca/raf/report/1#>
    /// <> raf:schema "raf-providers-1" .
    /// <#codec> raf:provider "small" ; raf:package "old" ; raf:summary "Try small" ;
    ///     raf:guide "guide" ; raf:caveat "Check features" ."#)?;
    /// let report = gate.scan(&tree)?;
    /// assert!(report.is_clean() && report.to_string().contains("Try small"));
    /// # Ok::<(), raf_census::Error>(())
    /// ```
    ///
    /// # Errors
    /// Returns source, matcher or provider errors without a partial report.
    pub fn scan(&self, tree: &dyn Tree) -> Result<DependencyReport> {
        let mut report = DependencyReport::default();
        let default_root = [RelPath::root()];
        let roots = if self.roots.is_empty() {
            &default_root[..]
        } else {
            &self.roots[..]
        };
        for root in roots {
            self.matches(
                &Workspace::load_members(tree, root, &LoadOptions::default())?,
                root,
                &mut report,
            )?;
        }
        report.failures = 0;
        report.debt.clear();
        for row in report.rows.values_mut() {
            row.suggest();
        }
        Ok(report)
    }

    fn current_policy(&self, tree: &dyn Tree) -> Result<()> {
        if self.inputs.is_empty() {
            return Err(invalid("load the repository policy before evaluation"));
        }
        for (file, text) in &self.inputs {
            if read(tree, file)? != *text {
                return Err(invalid(format!("{file} changed, reload the policy")));
            }
        }
        Ok(())
    }

    fn evaluate(&self, tree: &dyn Tree) -> Result<DependencyReport> {
        self.current_policy(tree)?;
        let mut report = DependencyReport::default();
        self.verify_snapshot(tree, &mut report)?;
        for root in &self.roots {
            let ws = Workspace::load_members(tree, root, &LoadOptions::default())?;
            freshness::check_edges(tree, &ws, root)?;
            self.matches(&ws, root, &mut report)?;
        }
        Ok(report)
    }

    /// Check every selected workspace against its snapshot and exact adopted debt.
    ///
    /// # Errors
    /// Refuses invalid, unavailable or stale evidence and malformed debt.
    pub fn check(&self, tree: &dyn Tree) -> Result<DependencyReport> {
        let mut report = self.evaluate(tree)?;
        let previous = optional(tree, &path(DEBT)?)?;
        let (adopted, old) = debt(previous.as_deref())?;
        if !self.ratchets().is_subset(&adopted) {
            report.failure("ratcheted rules changed, run deps debt --write".into())?;
        }
        for (key, count) in &old {
            if report.debt.get(key).copied().unwrap_or_default() < *count {
                report.failure(format!("debt shrank at {key}, run deps debt --write"))?;
            }
        }
        let growth: Vec<_> = report
            .debt
            .iter()
            .filter(|(key, count)| old.get(*key).unwrap_or(&0) < *count)
            .map(|(key, _)| key.clone())
            .collect();
        for key in growth {
            report.failure(format!("new dependency debt at {key}"))?;
        }
        Ok(report)
    }

    /// Adopt existing ratcheted sites or lower the existing record on Linux.
    ///
    /// # Errors
    /// Refuses growth, blocking findings, unsupported hosts or unsafe publication.
    #[cfg(target_os = "linux")]
    pub fn write_debt(&self, tree: &DiskTree) -> Result<()> {
        use crate::publication::{Kind, Publication, PublicationMode};
        let publication = Publication::acquire(tree, Kind::Dependencies)?;
        let previous = publication.read_existing()?;
        let (adopted, old) = debt(previous.as_deref())?;
        let report = self.evaluate(tree)?;
        if !report.is_clean() {
            return Err(invalid(format!(
                "{report}repair blocking findings before adopting debt"
            )));
        }
        let mut rows = BTreeMap::new();
        for (key, count) in &report.debt {
            let (rule, _) = key
                .split_once(':')
                .ok_or_else(|| invalid("missing debt rule"))?;
            if adopted.contains(rule) && old.get(key).unwrap_or(&0) < count {
                return Err(invalid(format!("refusing debt growth at {key}")));
            }
            let mut row = Row::default();
            row.put("site", key);
            row.put("count", count.to_string());
            rows.insert(format!("#site-{}", rows.len()), row);
        }
        let mut header = document::root("raf-dependency-debt-1");
        for rule in adopted.union(&self.ratchets()) {
            header.put("adopted", rule);
        }
        let text = document::render(&header, &rows)?;
        self.current_policy(tree)?;
        if previous.as_ref() != Some(&text) {
            publication.publish(
                &text,
                if previous.is_some() {
                    PublicationMode::Replace
                } else {
                    PublicationMode::Create
                },
            )?;
        }
        Ok(())
    }
    /// Refuse debt publication on hosts without native publication support.
    ///
    /// # Errors
    /// Always returns an unsupported host error.
    #[cfg(not(target_os = "linux"))]
    pub fn write_debt(&self, _tree: &DiskTree) -> Result<()> {
        Err(invalid("write dependency debt on Linux"))
    }
}

fn debt(input: Option<&str>) -> Result<(BTreeSet<String>, BTreeMap<String, usize>)> {
    let mut adopted = BTreeSet::new();
    let mut entries = BTreeMap::new();
    if let Some(input) = input {
        let (header, rows, _) = document::read(input, "raf-dependency-debt-1", false)?;
        header.closed(&["schema", "adopted"])?;
        adopted.extend(header.many("adopted").map(str::to_owned));
        for row in rows.values() {
            row.closed(&["site", "count"])?;
            if !row
                .one("site")?
                .split_once(':')
                .is_some_and(|(rule, _)| adopted.contains(rule))
            {
                return Err(invalid("missing rule in dependency debt"));
            }
            let count = row.one("count")?.parse().map_err(invalid)?;
            if count == 0 || entries.insert(row.one("site")?.into(), count).is_some() {
                return Err(invalid("duplicate or empty debt site"));
            }
        }
    }
    Ok((adopted, entries))
}
