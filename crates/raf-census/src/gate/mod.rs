// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! One production gate over the ledger, source workspace, rules and exact debt.

mod bounds;
mod context;
pub use bounds::{BoundClassification, BoundRole, NumericBound};
pub(crate) mod deps;
mod evaluate;
mod lints;
pub use lints::{MAX_LINT_BYTES, PRODUCTION_CLIPPY_ARGS, ProductionInputs, ProductionLintRun};
mod migrate;
mod module_paths;
mod owners;
mod patterns;
mod providers;
mod ratchet;
mod reference;
mod registry;
mod rules;
mod subjects;
mod visibility;

pub use migrate::{
    ForeignField, ForeignLedgerAdapter, MAX_INDEX_BYTES, Migration, MigrationInput, UnmappedRow,
    migrate_index, migrate_legacy, migrate_legacy_with_extensions,
};
pub use reference::{ExternalReference, ReferenceRoot};
pub use registry::{ArchiveCache, LockedRegistry};
pub use visibility::{visibility, visibility_demand};

use std::fmt;
use std::path::{Component, Path, PathBuf};

use purrdf_jsonschema::ecma::MatchLimits;

use raf_source::{
    DiskTree, LoadOptions, LockedCatalog, LockedManifest, LockedPackageRoots, ReferenceObservation,
    RelPath, SourceAuthorityId, Tree, Workspace, discover_root,
};

use crate::{
    Census, DebtRecord, Error, JobReport, Ledger, MAX_DEBT_BYTES, MAX_LEDGER_BYTES, NORMAL_FORM,
    Rule,
};

/// Source-item justification anchors carry an encoded canonical or alias path.
pub const SYMBOL_ANCHOR_PREFIX: &str = "urn:raf:code:";
/// The unified RDF ledger filename.
pub const LEDGER_FILE: &str = "helpers-ledger.ttl";
/// The exact recorded debt filename.
pub const DEBT_FILE: &str = "census-debt.ttl";

/// The exact record produced by the gate's one debt-writing path.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct DebtWrite {
    /// The record path.
    pub path: PathBuf,
    /// The number of present unsanctioned groups.
    pub groups: usize,
    /// The number of unenforced jobs with positive copy counts.
    pub jobs: usize,
    /// The number of distinct ratcheted site rows recorded.
    pub sites: usize,
}

impl fmt::Display for DebtWrite {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}: {} groups, {} jobs with copies",
            self.path.display(),
            self.groups,
            self.jobs
        )?;
        if self.sites > 0 {
            write!(f, ", {} ratcheted sites", self.sites)?;
        }
        Ok(())
    }
}

/// A repository's validator for its uniquely owned native extension closure.
pub trait LedgerExtension: Sync {
    /// `None` declines ownership; `Some` claims the closure and validates it.
    /// Exactly one registered extension must claim a nonempty extension.
    /// The consumer validates every field and evidence meaning it accepts.
    fn validate(
        &self,
        job: &str,
        graph: crate::LedgerExtensionGraph<'_>,
    ) -> Option<Result<(), String>>;
}

/// The source census, jobs and non-debt findings from one complete evaluation.
#[derive(Debug)]
pub struct GateReport {
    census: Census,
    jobs: Vec<JobReport>,
    findings: Vec<String>,
    debt: DebtRecord,
    numeric_bounds: Vec<NumericBound>,
    sites: std::collections::BTreeMap<crate::DebtSite, Vec<String>>,
}

impl GateReport {
    /// The physical numeric bounds observed when the ledger enables their inventory.
    #[must_use]
    pub fn numeric_bounds(&self) -> &[NumericBound] {
        &self.numeric_bounds
    }
    /// The collected workspace units and groups.
    #[must_use]
    pub const fn census(&self) -> &Census {
        &self.census
    }
    /// Extended job matches, with each matching unit counted once.
    #[must_use]
    pub fn jobs(&self) -> &[JobReport] {
        &self.jobs
    }
    /// Every finding, including debt changes when the gate checked a record.
    #[must_use]
    pub fn findings(&self) -> &[String] {
        &self.findings
    }
    /// Exact present debt; non-debt findings must be absent before recording it.
    #[must_use]
    pub const fn debt(&self) -> &DebtRecord {
        &self.debt
    }
    /// The hits behind a changed site, for a finding that names where to look.
    fn locations(&self, change: &crate::DebtChange) -> String {
        let crate::DebtChange::Site { site, .. } = change else {
            return String::new();
        };
        self.sites
            .get(site)
            .map_or_else(String::new, |hits| format!("; hits: {}", hits.join(" | ")))
    }
    fn with_findings(mut self, findings: Vec<String>) -> Self {
        self.findings.extend(findings);
        self
    }

    /// Whether all findings are absent.
    #[must_use]
    pub fn is_clean(&self) -> bool {
        self.findings.is_empty()
    }
}

/// The census builder used by repositories as a dev-dependency.
pub struct Gate {
    production_lints: lints::Enforcement,
    reference_roots: Vec<ReferenceRoot>,
    external_references: Vec<ExternalReference>,
    dir: PathBuf,
    rules: Vec<Box<dyn Rule>>,
    required_rules: Vec<String>,
    module_paths_in_package: bool,
    extensions: Vec<Box<dyn LedgerExtension>>,
    matching_limits: MatchLimits,
    max_item_bytes: usize,
}

impl fmt::Debug for Gate {
    fn fmt(&self, output: &mut fmt::Formatter<'_>) -> fmt::Result {
        output
            .debug_struct("Gate")
            .field("dir", &self.dir)
            .field("reference_roots", &self.reference_roots.len())
            .field("external_references", &self.external_references.len())
            .field("rules", &self.rules.len())
            .field("required_rules", &self.required_rules.len())
            .field("module_paths_in_package", &self.module_paths_in_package)
            .field("extensions", &self.extensions.len())
            .finish_non_exhaustive()
    }
}

impl Gate {
    /// Supply the production Clippy receipt from the calling build.
    #[must_use]
    pub fn with_production_lint_run(mut self, run: ProductionLintRun) -> Self {
        self.production_lints = lints::Enforcement::Supplied(run);
        self
    }

    /// Restrict checks to structural policy and debt. Explicit opt-out skips
    /// both the manifest policy check and the external compiler verdict.
    #[must_use]
    pub fn without_production_lints(mut self) -> Self {
        self.production_lints = lints::Enforcement::Disabled;
        self
    }

    /// Finish a check with its debt comparison and production-lint findings. The lint inputs
    /// are read under `options`, which a locked check sets from the ledger.
    fn finish_check(
        &self,
        tree: &impl Tree,
        report: GateReport,
        options: &LoadOptions,
    ) -> Result<GateReport, Error> {
        Ok(check_debt(tree, report)?.with_findings(self.production_lints.findings(tree, options)?))
    }

    /// Discover the actual workspace root used by this gate's disk operations.
    ///
    /// # Errors
    /// Refuses unavailable paths, invalid manifests and bounded root discovery failures.
    pub fn root(&self) -> Result<PathBuf, Error> {
        disk_root(&self.dir)
    }

    /// Create a canonical starter ledger at the workspace root, preserving any debt.
    ///
    /// # Errors
    /// Refuses an occupied ledger path, unavailable workspace sources, a busy
    /// publication lock, unsupported native publication or filesystem failure.
    pub fn init_ledger(&self) -> Result<PathBuf, Error> {
        #[cfg(target_os = "linux")]
        {
            use crate::publication::{Kind, Publication, PublicationMode};

            let root = self.root()?;
            if root.components().any(|part| part.as_os_str() == ".git")
                || raf_source::git::Repository::discover(&root)
                    .map_err(|source| Error::Io {
                        file: root.display().to_string(),
                        source: std::io::Error::other(source),
                    })?
                    .is_some_and(|repo| {
                        root.starts_with(repo.git_dir()) || root.starts_with(repo.common_dir())
                    })
            {
                return Err(Error::Options(format!(
                    "{LEDGER_FILE} cannot be created inside Git administration"
                )));
            }
            let tree = DiskTree::new(&root).map_err(|source| Error::Tree {
                file: root.display().to_string(),
                source,
            })?;
            let publication = Publication::acquire(&tree, Kind::Ledger)?;
            if publication.exists()? {
                return Err(Error::Options(format!(
                    "{LEDGER_FILE} already exists; inspect the existing policy"
                )));
            }
            // A missing target or #[path] module can name either write destination.
            // Resolve the starter policy's source tree before creating any entry.
            drop(Workspace::load(&tree, &["."])?);
            publication.publish(&Ledger::starter_turtle()?, PublicationMode::Create)?;
            Ok(root.join(LEDGER_FILE))
        }
        #[cfg(not(target_os = "linux"))]
        Err(Error::Options(
            "ledger initialization requires native Linux retained-directory locking".into(),
        ))
    }

    /// Find the workspace containing this directory when the gate is run.
    #[must_use]
    pub fn workspace(dir: impl AsRef<Path>) -> Self {
        Self {
            production_lints: lints::Enforcement::Required,
            reference_roots: Vec::new(),
            external_references: Vec::new(),
            dir: dir.as_ref().to_path_buf(),
            rules: Vec::new(),
            required_rules: Vec::new(),
            module_paths_in_package: false,
            extensions: Vec::new(),
            matching_limits: MatchLimits::default(),
            max_item_bytes: raf_source::Budget::ItemBytes.limit(),
        }
    }

    /// Supply explicit locally available reference repositories/directories.
    /// Path declarations inside the selected Tree need no extra locator.
    /// Nothing searches a shared package cache or acquires data from the network.
    #[must_use]
    pub fn reference_roots(mut self, roots: impl IntoIterator<Item = ReferenceRoot>) -> Self {
        self.reference_roots.extend(roots);
        self
    }

    /// Compare with caller-declared reference trees: a pinned commit of a
    /// repository, or an unpinned directory. Every package discovered from
    /// each tree's root is a reference package; the lock graph does not select
    /// them. A relative location is resolved from the main checkout of the
    /// workspace's Git repository, which requires the disk gate.
    #[must_use]
    pub fn external_references(
        mut self,
        references: impl IntoIterator<Item = ExternalReference>,
    ) -> Self {
        self.external_references.extend(references);
        self
    }

    /// Set the native step/state grant for witnesses, names, non-token ledger patterns and
    /// the normalization of each file a tokens pattern admits.
    ///
    /// Witness pairs, retained states, storage growth and pending pattern hits draw on
    /// this grant. Each admitted file is normalized within a fresh copy of it, and each tokens pattern matches
    /// within its own allowance, as the capability document states. Source loading keeps
    /// its separate original limits; exhausted matching is an error.
    #[must_use]
    pub const fn matching_limits(mut self, limits: MatchLimits) -> Self {
        self.matching_limits = limits;
        self
    }

    /// Set the most bytes of index records that one source load may charge, as
    /// [`LoadOptions::max_item_bytes`] states. The default is the limit of
    /// [`Budget::ItemBytes`](raf_source::Budget::ItemBytes).
    ///
    /// The limit applies to each load of the evaluation, also to the load of the
    /// production lint inputs. With registry options, the workspace, its path references
    /// and its sealed packages share one load. Without them, the references that a ledger
    /// selects share one total of their own. Memory grows with the sources, not with this
    /// limit. A load that passes the limit is an error, and no finding is reported.
    #[must_use]
    pub const fn max_item_bytes(mut self, bytes: usize) -> Self {
        self.max_item_bytes = bytes;
        self
    }

    /// The limits of each source load of this Gate.
    #[must_use]
    pub fn load_options(&self) -> LoadOptions {
        let mut options = LoadOptions::default();
        options.max_item_bytes = self.max_item_bytes;
        options
    }

    /// Register executable repository rules and their admission fixtures.
    #[must_use]
    pub fn rules(mut self, rules: impl IntoIterator<Item = Box<dyn Rule>>) -> Self {
        self.rules.extend(rules);
        self
    }

    /// Require rules independently of ledger jobs.
    ///
    /// Their findings cannot be exempted by a home, variant or debt record.
    /// Each detector retains its documented source eligibility.
    /// Execution refuses unknown rules and detectors that need a job's home.
    #[must_use]
    pub fn require_rules(mut self, rules: impl IntoIterator<Item = impl Into<String>>) -> Self {
        self.required_rules
            .extend(rules.into_iter().map(Into::into));
        self
    }

    /// Require every module `path` attribute to resolve inside its own package.
    ///
    /// A `path` on a `mod` declaration, plain or inside `cfg_attr`, followed by
    /// any target of a censused package, whose resolved file lies outside that
    /// package's directory or inside a package nested below it, is a hard
    /// finding naming the declaring file, the line and the resolved file. No
    /// ledger job, home or debt record can exempt it, and it is never recorded
    /// as debt.
    #[must_use]
    pub const fn require_module_paths_in_package(mut self) -> Self {
        self.module_paths_in_package = true;
        self
    }

    /// Register validators for repository extension nodes.
    #[must_use]
    pub fn extensions(
        mut self,
        extensions: impl IntoIterator<Item = Box<dyn LedgerExtension>>,
    ) -> Self {
        self.extensions.extend(extensions);
        self
    }

    /// Validate the ledger's executable registrations in the supplied tree.
    ///
    /// Reads the workspace ledger, admits registered rule fixtures, and checks
    /// required rules, job rule dependencies and extension validators. Source
    /// matching, references and debt belong to the full Gate evaluation.
    ///
    /// # Errors
    /// Refuses an unreadable or invalid ledger, unavailable or invalid rule
    /// registrations, and extensions carrying data without exactly one
    /// accepting validator.
    pub fn validate_tree_registrations(&self, tree: &impl Tree) -> Result<(), Error> {
        let ledger = read_ledger(tree)?;
        let admitted = rules::admit(&self.rules)?;
        let mut registered: std::collections::BTreeSet<&str> =
            admitted.iter().map(|(id, _)| *id).collect();
        rules::requested(&ledger, &self.required_rules, &registered)?;
        for id in crate::detectors::ids() {
            registered.insert(id);
        }
        evaluate::register_pattern_ids(&ledger, |id| registered.insert(id))?;
        for row in ledger.jobs() {
            evaluate::validate_job_registration(
                &ledger,
                row,
                |id| registered.contains(id),
                &self.extensions,
            )?;
        }
        Ok(())
    }

    /// Check the real workspace through bounded source-tree reads.
    ///
    /// # Errors
    /// Refuses root discovery, ledger/debt/schema failures, missing executable
    /// dependencies and rule admission or ownership failures.
    pub fn check(&self) -> Result<GateReport, Error> {
        let root = self.root()?;
        let tree = DiskTree::new(&root).map_err(|source| Error::Tree {
            file: root.display().to_string(),
            source,
        })?;
        self.finish_check(
            &tree,
            self.evaluate_reference_tree(&tree, Some(&root), &[])?,
            &self.load_options(),
        )
    }

    /// Check a caller-owned workspace-root tree through the production path.
    /// This is the same evaluation used by the disk gate, without filesystem
    /// discovery. It never writes the tree.
    ///
    /// # Errors
    /// The ledger, source, rules and debt failures of [`Self::check`].
    pub fn check_tree(&self, tree: &impl Tree) -> Result<GateReport, Error> {
        self.finish_check(tree, self.evaluate_tree(tree)?, &self.load_options())
    }

    /// Evaluate caller-owned reference observations through the ordinary Gate.
    /// Each observation must match a reachable exact row in this Tree's lock file.
    ///
    /// # Errors
    /// Refuses incomplete acquisition and every source, policy, report or debt
    /// failure of [`Self::check_tree`]. Observations cannot authorize provider proof.
    pub fn check_tree_with_references(
        &self,
        tree: &impl Tree,
        references: &[ReferenceObservation],
    ) -> Result<GateReport, Error> {
        self.finish_check(
            tree,
            self.evaluate_reference_tree(tree, None, references)?,
            &self.load_options(),
        )
    }

    /// Check the ledger's complete first-party roots with supplied locked sources.
    ///
    /// Loads one source workspace, reusing its exact package and definition IDs
    /// for Census and policy execution. Every first-party package discovered under
    /// the ledger roots must have a checked local manifest association. Sealed Git
    /// and registry dependencies remain available for definition lookup and are excluded from
    /// first-party unit collection and registered-rule execution.
    ///
    /// # Errors
    /// Refuses missing or extra manifest associations, invalid locked evidence,
    /// source limits and every ledger, rule and debt failure of [`Self::check_tree`].
    pub fn check_locked(
        &self,
        tree: &impl Tree,
        catalog: &LockedCatalog,
        local: &[LockedManifest<'_>],
        sources: &[LockedPackageRoots<'_>],
    ) -> Result<GateReport, Error> {
        self.finish_check(
            tree,
            self.evaluate_locked(tree, None, &[], catalog, local, sources)?,
            &self.load_options(),
        )
    }

    /// Prove that this build of the census still finds what it is built to find.
    ///
    /// Runs the fixed engine cases and every built-in detector's positive and
    /// negative fixtures through [`Self::check_tree`] over in-memory workspaces,
    /// then each registered rule's fixtures, under this Gate's matching grant.
    /// Required rules, extensions and reference roots do not apply. It needs no
    /// workspace: it never reads this Gate's directory and writes nothing.
    pub fn self_test(&self) -> crate::SelfTest {
        crate::selftest::run(&self.rules, self.matching_limits)
    }

    /// Assert that the actual workspace has no findings.
    ///
    /// # Panics
    /// Panics with all findings, or the actionable failure that prevented a
    /// verdict. Missing tools, files and executable rules never count as clean.
    #[expect(
        clippy::panic,
        reason = "assert_clean is the explicit assertion API and promises a panic on a failed or unavailable verdict"
    )]
    pub fn assert_clean(&self) {
        match self.check() {
            Ok(report) if report.is_clean() => {}
            Ok(report) => panic!("census gate failed:\n{}", report.findings.join("\n")),
            Err(error) => panic!("census gate could not run: {error}"),
        }
    }

    /// Write exactly the present debt after every non-debt check succeeds.
    /// An existing record may only shrink. Creation and replacement of a record
    /// from a different normal form are the explicit adoption exceptions.
    /// This operation belongs in a repository binary, never a test.
    /// On native Linux, an exclusive nonblocking lock on the retained workspace
    /// directory covers evaluation through publication without creating a
    /// coordination file. Unsupported filesystem locking is a hard failure.
    /// Older writers using a file lock do not participate in this protocol.
    /// Publication requires this native Linux capability; other adapters refuse.
    ///
    /// # Errors
    /// Refuses all non-debt findings, growth into an existing current-version
    /// record, malformed existing data, a busy publication lock and any
    /// filesystem failure. The target is replaced only after a complete
    /// canonical record has been written.
    pub fn write_debt(&self) -> Result<DebtWrite, Error> {
        let root = self.root()?;
        self.write_debt_with(|tree| self.evaluate_reference_tree(tree, Some(&root), &[]))
    }

    /// Write present debt after complete configured locked-source evaluation.
    ///
    /// First-party inputs are read from this Gate's discovered disk root. The
    /// supplied catalog, manifest associations and sealed sources retain the
    /// same authority and configuration contract as [`Self::check_locked`].
    /// Rules, extensions and provider proofs run before the shared debt ratchet.
    /// The same native Linux retained-directory lock as [`Self::write_debt`]
    /// covers evaluation, prior-record comparison and publication.
    /// This explicit write belongs in a repository binary or xtask.
    ///
    /// # Errors
    /// Refuses invalid locked evidence, incomplete or failing policy, malformed
    /// prior debt, same-form growth, a busy publication lock and filesystem or
    /// storage failures. A refusal preserves prior debt; publication uses
    /// atomic replacement.
    pub fn write_debt_locked(
        &self,
        catalog: &LockedCatalog,
        local: &[LockedManifest<'_>],
        sources: &[LockedPackageRoots<'_>],
    ) -> Result<DebtWrite, Error> {
        let root = self.root()?;
        self.write_debt_with(|tree| {
            self.evaluate_locked(tree, Some(&root), &[], catalog, local, sources)
        })
    }

    fn write_debt_with(
        &self,
        evaluate: impl FnOnce(&DiskTree) -> Result<GateReport, Error>,
    ) -> Result<DebtWrite, Error> {
        if self
            .external_references
            .iter()
            .any(ExternalReference::is_unpinned)
        {
            return Err(Error::Options(
                "reference scan: an unpinned reference comparison cannot record debt, because a debt record cannot carry its unpinned label; pin the reference to a commit".into(),
            ));
        }
        #[cfg(target_os = "linux")]
        {
            let root = self.root()?;
            let tree = DiskTree::new(&root).map_err(|source| Error::Tree {
                file: root.display().to_string(),
                source,
            })?;
            let publication = crate::publication::Publication::acquire(
                &tree,
                crate::publication::Kind::WholeBody,
            )?;
            let report = evaluate(&tree)?;
            if !report.findings.is_empty() {
                return Err(Error::Findings(report.findings));
            }
            let previous = publication
                .read_existing()?
                .map(|text| decode_debt(&text))
                .transpose()?;
            if let Some(previous) = &previous
                && previous.normal_form() == NORMAL_FORM
            {
                let growth: Vec<_> = previous
                    .compare(&report.debt)?
                    .into_iter()
                    .filter(crate::DebtChange::is_growth)
                    .map(|change| {
                        format!(
                            "{DEBT_FILE}: growth cannot be recorded: {change:?}{}",
                            report.locations(&change)
                        )
                    })
                    .collect();
                if !growth.is_empty() {
                    return Err(Error::Findings(growth));
                }
            }
            let path = root.join(DEBT_FILE);
            if previous.as_ref() != Some(&report.debt) {
                let text = report.debt.to_turtle()?;
                let mode = if previous.is_none() {
                    crate::publication::PublicationMode::Create
                } else {
                    crate::publication::PublicationMode::Replace
                };
                publication.publish(&text, mode)?;
            }
            Ok(DebtWrite {
                path,
                groups: report.debt.groups().len(),
                jobs: report.debt.job_copies().len(),
                sites: report.debt.sites().len(),
            })
        }
        #[cfg(not(target_os = "linux"))]
        {
            let _ = evaluate;
            Err(Error::Options(
                "debt publication requires native Linux retained-directory locking".into(),
            ))
        }
    }

    fn evaluate_locked(
        &self,
        tree: &impl Tree,
        host: Option<&Path>,
        sealed: &[String],
        catalog: &LockedCatalog,
        local: &[LockedManifest<'_>],
        sources: &[LockedPackageRoots<'_>],
    ) -> Result<GateReport, Error> {
        self.evaluate_locked_within(tree, host, sealed, catalog, local, sources)
            .map_err(|error| {
                reference::acquire::report_configured_total(error, &self.load_options())
            })
    }

    /// The locked evaluation under the options that the shared reference total reduces. A
    /// refusal that leaves this function is restated by [`Self::evaluate_locked`].
    fn evaluate_locked_within(
        &self,
        tree: &impl Tree,
        host: Option<&Path>,
        sealed: &[String],
        catalog: &LockedCatalog,
        local: &[LockedManifest<'_>],
        sources: &[LockedPackageRoots<'_>],
    ) -> Result<GateReport, Error> {
        let ledger = read_ledger(tree)?.with_reference_selectors(sealed);
        let mut options = self.load_options();
        options.max_file_bytes = ledger.options().max_file_bytes;
        let roots = ledger
            .roots()
            .iter()
            .map(|root| RelPath::new(root).map_err(|error| Error::Options(error.to_string())))
            .collect::<Result<Vec<_>, _>>()?;
        let workspace =
            Workspace::load_locked_sources_under(catalog, tree, &roots, local, sources, &options)?;
        let consumers: std::collections::BTreeSet<_> = workspace
            .package_ids()
            .filter(|id| {
                workspace.package(*id).is_some_and(|package| {
                    package.manifest.authority() == SourceAuthorityId::FIRST_PARTY
                })
            })
            .collect();
        let external = self.external(tree, host, &ledger)?;
        let mut references = if ledger.reference().is_empty() {
            reference::References::empty(&workspace)
        } else {
            reference::References::prepare(&ledger, &workspace, catalog, &[], &[])?
        };
        references.extend_external(&external, &ledger)?;
        let consumers = consumers
            .intersection(&references.consumers)
            .copied()
            .collect();
        let paths = self.module_path_findings(&workspace, &consumers);
        let mut census = Census::from_packages(&workspace, ledger.options(), &consumers)?;
        let mut limits = self.matching_limits;
        references.attach(&mut census, &mut limits)?;
        evaluate::evaluate(
            &ledger,
            (&workspace, tree),
            census,
            rules::Selected {
                registered: &self.rules,
                required: &self.required_rules,
            },
            &self.extensions,
            (limits, self.matching_limits),
            &references,
        )
        .map(|report| report.with_findings(paths))
    }

    fn module_path_findings(
        &self,
        workspace: &Workspace,
        selected: &std::collections::BTreeSet<raf_source::PackageId>,
    ) -> Vec<String> {
        if self.module_paths_in_package {
            module_paths::findings(workspace, selected)
        } else {
            Vec::new()
        }
    }

    fn external(
        &self,
        tree: &impl Tree,
        host: Option<&Path>,
        ledger: &Ledger,
    ) -> Result<Vec<reference::external::ExternalTree>, Error> {
        let mut options = self.load_options();
        options.max_file_bytes = ledger.options().max_file_bytes;
        self.external_references
            .iter()
            .map(|declared| reference::external::load(declared, tree, host, &options))
            .collect()
    }

    fn evaluate_tree(&self, tree: &impl Tree) -> Result<GateReport, Error> {
        self.evaluate_reference_tree(tree, None, &[])
    }

    fn evaluate_reference_tree(
        &self,
        tree: &impl Tree,
        host: Option<&Path>,
        supplied: &[ReferenceObservation],
    ) -> Result<GateReport, Error> {
        self.evaluate_reference_within(tree, host, supplied)
            .map_err(|error| {
                reference::acquire::report_configured_total(error, &self.load_options())
            })
    }

    /// The evaluation under the options that the shared reference total reduces. A refusal
    /// that leaves this function is restated by [`Self::evaluate_reference_tree`].
    fn evaluate_reference_within(
        &self,
        tree: &impl Tree,
        host: Option<&Path>,
        supplied: &[ReferenceObservation],
    ) -> Result<GateReport, Error> {
        let ledger = read_ledger(tree)?;
        let mut options = self.load_options();
        options.max_file_bytes = ledger.options().max_file_bytes;
        let roots: Vec<_> = ledger.roots().iter().map(String::as_str).collect();
        let workspace = Workspace::load_with(tree, &roots, &options)?;
        let mut acquired = if ledger.reference().is_empty() {
            None
        } else {
            Some(reference::acquire::acquire(
                &ledger,
                &workspace,
                tree,
                host,
                &self.reference_roots,
                supplied,
                options,
            )?)
        };
        let enum_inventory = self
            .required_rules
            .iter()
            .map(String::as_str)
            .chain(ledger.jobs().iter().flat_map(rules::job_rule_ids))
            .any(|id| id == crate::detectors::ENUM_CATCH_ALL);
        if let Some(acquired) = &mut acquired
            && (enum_inventory
                || !ledger.enum_usage.is_empty()
                || ledger.patterns().iter().any(|pattern| {
                    matches!(
                        pattern.matcher,
                        crate::PatternMatcher::Call(_)
                            | crate::PatternMatcher::Path(_)
                            | crate::PatternMatcher::Macro(_)
                            | crate::PatternMatcher::Type(_)
                            | crate::PatternMatcher::MethodOn { .. }
                    )
                }))
        {
            acquired.prepare_namespace(tree, host, &roots)?;
        }
        let namespace = acquired
            .as_ref()
            .and_then(|acquired| acquired.namespace.as_ref());
        let workspace = namespace.map_or(&workspace, |namespace| &namespace.workspace);
        let mut observed = Vec::new();
        if let Some(acquired) = &acquired {
            observed.extend(acquired.references.iter());
        }
        observed.extend(supplied.iter());
        // The owned acquired observations and caller observations share one
        // borrowed view; neither can contribute configured provider bindings.
        let external = self.external(tree, host, &ledger)?;
        let mut references = if let Some(acquired) = &acquired {
            reference::References::prepare_borrowed(
                &ledger,
                workspace,
                &acquired.catalog,
                &observed,
                &acquired.owners,
                namespace.map(|namespace| &namespace.consumers),
            )?
        } else {
            reference::References::empty(workspace)
        };
        references.extend_external(&external, &ledger)?;
        let paths = self.module_path_findings(workspace, &references.consumers);
        let mut census = Census::from_packages(workspace, ledger.options(), &references.consumers)?;
        let mut limits = self.matching_limits;
        references.attach(&mut census, &mut limits)?;
        evaluate::evaluate(
            &ledger,
            (workspace, tree),
            census,
            rules::Selected {
                registered: &self.rules,
                required: &self.required_rules,
            },
            &self.extensions,
            (limits, self.matching_limits),
            &references,
        )
        .map(|report| report.with_findings(paths))
    }
}

fn read_ledger(tree: &impl Tree) -> Result<Ledger, Error> {
    let path = RelPath::new(LEDGER_FILE).map_err(|error| evaluate::policy(&error.to_string()))?;
    let text = tree
        .read(&path, MAX_LEDGER_BYTES as u64)
        .map_err(|source| Error::Tree {
            file: path.to_string(),
            source,
        })?;
    let ledger = Ledger::from_turtle(&text).map_err(|source| Error::Input {
        file: LEDGER_FILE.into(),
        source: Box::new(source),
    })?;
    Ok(ledger)
}

fn check_debt(tree: &impl Tree, mut report: GateReport) -> Result<GateReport, Error> {
    // An absent record states no debt under the present scope, so a scope
    // alone never requires a record.
    let previous = match read_debt(tree)? {
        Some(previous) => previous,
        None => DebtRecord::new(NORMAL_FORM, [], std::collections::BTreeMap::default())?
            .scoped(report.debt.scope().clone()),
    };
    for change in previous.compare(&report.debt)? {
        let direction = if change.is_growth() {
            "growth cannot be recorded"
        } else if matches!(change, crate::DebtChange::Site { present: 0, .. }) {
            "stale site: run cargo raf-census debt --write or the matching Gate::write_debt or Gate::write_debt_locked to lower the record"
        } else if matches!(change, crate::DebtChange::Adopt { .. }) {
            "run cargo raf-census debt --write or the matching Gate::write_debt or Gate::write_debt_locked to adopt the newly ratcheted rule into the record"
        } else if matches!(change, crate::DebtChange::Scope { .. }) {
            "run cargo raf-census debt --write or the matching Gate::write_debt or Gate::write_debt_locked to record the present grouping scope"
        } else {
            "run cargo raf-census debt --write or the matching Gate::write_debt or Gate::write_debt_locked to lower the record"
        };
        report.findings.push(format!(
            "{DEBT_FILE}: {change:?}; {direction}{}",
            report.locations(&change)
        ));
    }
    Ok(report)
}

fn read_debt(tree: &impl Tree) -> Result<Option<DebtRecord>, Error> {
    let path = RelPath::new(DEBT_FILE).map_err(|error| evaluate::policy(&error.to_string()))?;
    if tree
        .entry(&path)
        .map_err(|source| Error::Tree {
            file: path.to_string(),
            source,
        })?
        .is_none()
    {
        return Ok(None);
    }
    let text = tree
        .read(&path, MAX_DEBT_BYTES as u64)
        .map_err(|source| Error::Tree {
            file: path.to_string(),
            source,
        })?;
    decode_debt(&text).map(Some)
}

fn decode_debt(text: &str) -> Result<DebtRecord, Error> {
    DebtRecord::from_turtle(text).map_err(|source| Error::Input {
        file: DEBT_FILE.into(),
        source: Box::new(source),
    })
}

fn disk_root(dir: &Path) -> Result<PathBuf, Error> {
    let canonical = std::fs::canonicalize(dir).map_err(|source| Error::Io {
        file: dir.display().to_string(),
        source,
    })?;
    let boundary = canonical
        .ancestors()
        .last()
        .ok_or_else(|| evaluate::policy("canonical workspace path has no filesystem root"))?;
    let tree = DiskTree::new(boundary).map_err(|source| Error::Tree {
        file: boundary.display().to_string(),
        source,
    })?;
    let relative = canonical
        .strip_prefix(boundary)
        .map_err(|cause| Error::Io {
            file: canonical.display().to_string(),
            source: std::io::Error::other(cause),
        })?;
    let components = relative
        .components()
        .map(|component| match component {
            Component::Normal(value) => value
                .to_str()
                .map(str::to_owned)
                .ok_or_else(|| evaluate::policy("workspace path is not UTF-8")),
            _ => Err(evaluate::policy(
                "workspace discovery requires normal path components",
            )),
        })
        .collect::<Result<Vec<_>, _>>()?;
    let relative = if components.is_empty() {
        ".".into()
    } else {
        components.join("/")
    };
    let start = RelPath::new(&relative).map_err(|error| evaluate::policy(&error.to_string()))?;
    Ok(boundary.join(discover_root(&tree, &start)?.to_string()))
}
