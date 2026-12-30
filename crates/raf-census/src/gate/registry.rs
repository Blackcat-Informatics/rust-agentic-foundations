// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! The locked check over registry dependencies sealed by the lock file.

use std::collections::{BTreeMap, BTreeSet};
use std::io::Read as _;
use std::path::{Path, PathBuf};

use raf_source::{
    DeclaredCfg, DeclaredConfiguration, DependencyDeclaration, DependencySpec, LoadOptions,
    LockedCatalog, LockedEdge, LockedManifest, LockedPackageId, LockedPackageRoots,
    LockedSourceKind, LockedTree, MemoryTree, PackageId, RegistryArchiveTree, RegistryIndex,
    RelPath, TargetKind, Tree, Workspace,
};

use super::{DebtWrite, Gate, GateReport, read_ledger};
use crate::Error;
use crate::configuration::{ORDINARY, TESTING};

fn refusal(message: impl Into<String>) -> Error {
    Error::Options(format!("registry reference: {}", message.into()))
}

/// Where Cargo keeps the original `.crate` archives it downloaded, normally
/// `$CARGO_HOME/registry/cache`.
///
/// Only the bytes come from here. Each archive is authenticated against the
/// checksum in the workspace's lock file before any of it is read, so the
/// cache is a locator and never an authority. Nothing is fetched: an archive
/// that Cargo has not stored is a named refusal.
#[derive(Clone, Debug)]
pub struct ArchiveCache {
    directory: PathBuf,
}

impl ArchiveCache {
    /// The cache of the calling user's Cargo home: `CARGO_HOME` when set,
    /// otherwise `$HOME/.cargo`, then `registry/cache`.
    ///
    /// # Errors
    /// Refuses an environment that sets neither `CARGO_HOME` nor `HOME`.
    pub fn cargo_home() -> Result<Self, Error> {
        let home = std::env::var_os("CARGO_HOME").map_or_else(
            || {
                std::env::var_os("HOME")
                    .map(|home| PathBuf::from(home).join(".cargo"))
                    .ok_or_else(|| {
                        refusal(
                            "set CARGO_HOME or HOME: the registry archives are read from its registry/cache",
                        )
                    })
            },
            |home| Ok(PathBuf::from(home)),
        )?;
        Ok(Self::at(home.join("registry/cache")))
    }

    /// An explicit registry cache directory, whose children are the per-index
    /// directories that hold `NAME-VERSION.crate` files.
    #[must_use]
    pub fn at(directory: impl Into<PathBuf>) -> Self {
        Self {
            directory: directory.into(),
        }
    }

    /// The directory the archives are searched in.
    #[must_use]
    pub fn directory(&self) -> &Path {
        &self.directory
    }

    /// The bytes of the archive whose digest is `checksum`, never more than
    /// `limit` per candidate: the budget that `RegistryArchiveTree` applies to
    /// the same bytes, so an oversized entry is skipped before it is held in
    /// memory. Every index directory is searched in sorted order and the first
    /// candidate that matches the lock checksum wins; when none matches, the
    /// refusal names every candidate and why it was rejected.
    pub(super) fn read(
        &self,
        name: &str,
        version: &str,
        limit: usize,
        checksum: &[u8],
    ) -> Result<Vec<u8>, Error> {
        let file = format!("{name}-{version}.crate");
        let mut indexes: Vec<_> = std::fs::read_dir(&self.directory)
            .map_err(|error| {
                refusal(format!(
                    "{name} {version}: cannot read the registry archive cache {}: {error}; run `cargo fetch --locked` for the workspace lock file",
                    self.directory.display()
                ))
            })?
            .map(|entry| entry.map(|entry| entry.path()))
            .collect::<Result<_, _>>()
            .map_err(|error| {
                refusal(format!(
                    "{name} {version}: cannot list {}: {error}",
                    self.directory.display()
                ))
            })?;
        indexes.sort();
        let mut rejected = Vec::new();
        for path in indexes.into_iter().map(|index| index.join(&file)) {
            if !path.is_file() {
                continue;
            }
            match read_candidate(&path, limit) {
                Ok(bytes) if purrdf_core::ContentDigest::of(&bytes).as_bytes() == checksum => {
                    return Ok(bytes);
                }
                Ok(_) => rejected.push(format!(
                    "{} does not match the lock checksum",
                    path.display()
                )),
                Err(reason) => rejected.push(format!("{}: {reason}", path.display())),
            }
        }
        if rejected.is_empty() {
            return Err(refusal(format!(
                "{name} {version}: {file} is not in {}; run `cargo fetch --locked` for the workspace lock file so Cargo stores the locked archives (the check fetches nothing)",
                self.directory.display()
            )));
        }
        Err(refusal(format!(
            "{name} {version}: no cached archive is the locked source ({}); remove the rejected files and run `cargo fetch --locked`",
            rejected.join("; ")
        )))
    }
}

/// One candidate archive, refused when it is larger than `limit`.
fn read_candidate(path: &Path, limit: usize) -> Result<Vec<u8>, String> {
    let oversized = || format!("larger than the {limit} byte archive budget");
    let file = std::fs::File::open(path).map_err(|error| error.to_string())?;
    let length = file.metadata().map_err(|error| error.to_string())?.len();
    if length > u64::try_from(limit).unwrap_or(u64::MAX) {
        return Err(oversized());
    }
    // The length check is advisory: the bounded read also refuses a file that
    // grows while it is read.
    let mut bytes = Vec::new();
    file.take(length.saturating_add(1))
        .read_to_end(&mut bytes)
        .map_err(|error| error.to_string())?;
    if bytes.len() > limit {
        return Err(oversized());
    }
    Ok(bytes)
}

/// The registry dependencies that a locked check seals from the archive cache.
///
/// The sealed set is every registry package of the lock file that a workspace
/// package depends on directly and that the ledger's `reference` selectors or
/// the selectors added with [`Self::seal`] name. A selector is an exact package
/// name or a `prefix-*` family.
#[derive(Clone, Debug)]
pub struct LockedRegistry {
    cache: ArchiveCache,
    sealed: Vec<String>,
    referenced: Vec<String>,
    features: BTreeMap<String, Vec<String>>,
    require_features: bool,
    lock: Option<String>,
}

impl LockedRegistry {
    /// Seal the ledger's referenced registry packages from `cache`.
    #[must_use]
    pub const fn new(cache: ArchiveCache) -> Self {
        Self {
            cache,
            sealed: Vec::new(),
            referenced: Vec::new(),
            features: BTreeMap::new(),
            require_features: false,
            lock: None,
        }
    }

    /// Also seal the registry packages that `selector` names, such as a
    /// preferred provider's family, which the ledger names by another property.
    /// The package is read for provider proofs but is not a reference for the
    /// copy ban; [`Self::seal_reference`] makes it both.
    #[must_use]
    pub fn seal(mut self, selector: impl Into<String>) -> Self {
        self.sealed.push(selector.into());
        self
    }

    /// Seal the registry packages that `selector` names and also make them
    /// references for the copy ban, exactly as a ledger `reference` selector
    /// does: both feed one reference selection, so a copy of a body of such a
    /// package is a hard `REFERENCE-COPY` finding although the ledger does not
    /// name it.
    #[must_use]
    pub fn seal_reference(mut self, selector: impl Into<String>) -> Self {
        let selector = selector.into();
        self.referenced.push(selector.clone());
        self.sealed.push(selector);
        self
    }

    /// Declare the complete, already unified feature set that the workspace
    /// enables on the sealed package `package`, including its `default`
    /// feature and every feature those imply. Cargo's resolver is not run: a
    /// set that omits a requested, default or implied feature refuses.
    #[must_use]
    pub fn features(
        mut self,
        package: impl Into<String>,
        features: impl IntoIterator<Item = impl Into<String>>,
    ) -> Self {
        self.features.insert(
            package.into(),
            features.into_iter().map(Into::into).collect(),
        );
        self
    }

    /// Refuse a sealed package whose feature set was not declared with
    /// [`Self::features`], instead of judging it with no feature enabled.
    /// An empty declaration states that the workspace enables none.
    #[must_use]
    pub const fn require_declared_features(mut self) -> Self {
        self.require_features = true;
        self
    }

    /// Use this lock text instead of the workspace root's `Cargo.lock`, for a
    /// workspace that spans several lock files.
    #[must_use]
    pub fn with_lock(mut self, lock: impl Into<String>) -> Self {
        self.lock = Some(lock.into());
        self
    }
}

/// Whether `selector` (an exact name or a `prefix-*` family) names `package`.
fn selects(selector: &str, package: &str) -> bool {
    crate::report::reference_family(selector).map_or_else(
        || selector == package,
        |prefix| {
            package
                .strip_prefix(prefix)
                .is_some_and(|rest| !rest.is_empty())
        },
    )
}

impl Gate {
    /// Check the workspace root `tree` through the locked check, with the
    /// registry dependencies of `registry` sealed from the archive cache.
    ///
    /// A copied body of a sealed registry dependency is a hard `REFERENCE-COPY`
    /// finding exactly as for a path dependency. The lock file is the only
    /// authority for the sealed sources: each archive must match its checksum.
    /// Nothing is fetched and no process is started.
    ///
    /// # Errors
    /// Refuses an archive that is absent from the cache (naming the crate,
    /// version and directory searched), larger than the archive budget or not
    /// matching its lock checksum, and every refusal of [`Self::check_locked`].
    pub fn check_locked_registry(
        &self,
        tree: &impl Tree,
        registry: &LockedRegistry,
    ) -> Result<GateReport, Error> {
        with_registry(
            tree,
            registry,
            &self.load_options(),
            |catalog, local, sources, options| {
                self.finish_check(
                    tree,
                    self.evaluate_locked(
                        tree,
                        None,
                        &registry.referenced,
                        catalog,
                        local,
                        sources,
                    )?,
                    options,
                )
            },
        )
    }

    /// [`Self::check_locked_registry`] over this Gate's discovered disk root.
    ///
    /// # Errors
    /// The refusals of [`Self::check_locked_registry`] and of root discovery.
    pub fn check_registry(&self, registry: &LockedRegistry) -> Result<GateReport, Error> {
        let root = self.root()?;
        let tree = raf_source::DiskTree::new(&root).map_err(|source| Error::Tree {
            file: root.display().to_string(),
            source,
        })?;
        with_registry(
            &tree,
            registry,
            &self.load_options(),
            |catalog, local, sources, options| {
                self.finish_check(
                    &tree,
                    self.evaluate_locked(
                        &tree,
                        Some(&root),
                        &registry.referenced,
                        catalog,
                        local,
                        sources,
                    )?,
                    options,
                )
            },
        )
    }

    /// Record the present debt through the same registry-sealed evaluation as
    /// [`Self::check_locked_registry`], with the guarantees of
    /// [`Self::write_debt_locked`]. This explicit write belongs in a binary.
    ///
    /// # Errors
    /// The refusals of [`Self::check_locked_registry`] and of
    /// [`Self::write_debt_locked`].
    pub fn write_debt_registry(&self, registry: &LockedRegistry) -> Result<DebtWrite, Error> {
        let root = self.root()?;
        let tree = raf_source::DiskTree::new(&root).map_err(|source| Error::Tree {
            file: root.display().to_string(),
            source,
        })?;
        with_registry(
            &tree,
            registry,
            &self.load_options(),
            |catalog, local, sources, _options| {
                self.write_debt_with(|tree| {
                    self.evaluate_locked(
                        tree,
                        Some(&root),
                        &registry.referenced,
                        catalog,
                        local,
                        sources,
                    )
                })
            },
        )
    }
}

/// A registry declaration matched to its own outgoing lock row.
struct Matched<'a> {
    declaration: &'a DependencyDeclaration,
    row: LockedPackageId,
    /// The registry-name configuration and index of the row's source, or
    /// `None` when the declaration writes its own registry index.
    index: Option<(Option<&'a str>, String)>,
}

/// The declaration's effective specification: the workspace entry that an
/// inherited declaration names, otherwise its own.
pub(super) fn effective(dependency: &DependencyDeclaration) -> &DependencySpec {
    match &dependency.inherited {
        Some(inherited) if dependency.specification.workspace => &inherited.specification,
        _ => &dependency.specification,
    }
}

/// Check that every manifest edge selects a locked outgoing dependency.
pub(super) fn check_edges(
    catalog: &LockedCatalog,
    workspace: &Workspace,
    options: &LoadOptions,
    patches: &[DependencySpec],
) -> Result<(), Error> {
    for (id, owner) in workspace.package_ids().zip(owner_rows(catalog, workspace)?) {
        let declarations = workspace
            .dependency_declarations(id)
            .ok_or_else(|| refusal("missing declarations"))?;
        selected_edges(catalog, owner, declarations, options, patches)?;
    }
    Ok(())
}

pub(super) fn selected_edges<'a>(
    catalog: &LockedCatalog,
    owner: LockedPackageId,
    declarations: impl IntoIterator<Item = &'a DependencyDeclaration>,
    options: &LoadOptions,
    patches: &[DependencySpec],
) -> Result<Vec<(&'a DependencyDeclaration, LockedPackageId)>, Error> {
    let mut selected_rows = Vec::new();
    let mut registry = Vec::new();
    for dep in declarations {
        let spec = effective(dep);
        if spec.git.is_some() || spec.path.is_some() {
            selected_rows.push((dep, catalog.select_dependency(owner, dep, None, options)?));
        } else {
            let name = spec.package.as_deref().unwrap_or(&dep.name);
            let mut selected = false;
            for patch in patches.iter().filter(|patch| {
                spec.registry.is_none()
                    && spec.registry_index.is_none()
                    && patch.package.as_deref() == Some(name)
                    && (patch.path.is_some() || patch.git.is_some())
            }) {
                let mut replacement = dep.clone();
                replacement.inherited = None;
                replacement.specification.clone_from(patch);
                replacement.specification.version.clone_from(&spec.version);
                if let Ok(row) = catalog.select_dependency(owner, &replacement, None, options) {
                    if patch.version.is_some() {
                        replacement.specification.version.clone_from(&patch.version);
                        if !matches!(catalog.select_dependency(owner, &replacement, None, options), Ok(id) if id == row)
                        {
                            continue;
                        }
                    }
                    if selected {
                        return Err(refusal(format!("ambiguous patch for {name}")));
                    }
                    selected_rows.push((dep, row));
                    selected = true;
                }
            }
            if !selected {
                registry.push(dep);
            }
        }
    }
    let names: Vec<_> = registry
        .iter()
        .map(|dep| effective(dep).package.as_deref().unwrap_or(&dep.name))
        .collect();
    let rows = matches_of(catalog, registry, owner, &names, options)?;
    if rows.len() != names.len() {
        return Err(refusal(format!(
            "missing registry dependency in Cargo.lock for {names:?}, regenerate the lockfile"
        )));
    }
    selected_rows.extend(rows.into_iter().map(|m| (m.declaration, m.row)));
    Ok(selected_rows)
}

/// Match each registry declaration of one package, whose effective package name
/// a selector names, to its own outgoing row of `owner`: the row that the
/// locked selector picks for that declaration's version requirement and
/// registry. A declaration that no outgoing row of the owner carries stays unmatched
/// and unsealed; one whose candidate rows the locked selector all refuses is a
/// disagreement between manifest and lock, which refuses.
fn matches_of<'a>(
    catalog: &LockedCatalog,
    declarations: impl IntoIterator<Item = &'a DependencyDeclaration>,
    owner: LockedPackageId,
    selectors: &[&str],
    options: &LoadOptions,
) -> Result<Vec<Matched<'a>>, Error> {
    let Some(owner_row) = catalog.package(owner) else {
        return Ok(Vec::new());
    };
    let mut matched = Vec::new();
    for dependency in declarations {
        let spec = effective(dependency);
        let name = spec.package.as_deref().unwrap_or(&dependency.name);
        if spec.path.is_some()
            || spec.git.is_some()
            || !selectors.iter().any(|selector| selects(selector, name))
        {
            continue;
        }
        let mut refused = None;
        let mut found = false;
        let mut foreign = None;
        let before = matched.len();
        for id in owner_row.dependencies() {
            let Some(row) = catalog.package(*id) else {
                continue;
            };
            let Some(source) = row.source().filter(|source| {
                matches!(
                    source.kind(),
                    LockedSourceKind::Registry | LockedSourceKind::SparseRegistry
                )
            }) else {
                continue;
            };
            if row.name() != name {
                continue;
            }
            let named = spec.registry.is_some() || spec.registry_index.is_some();
            let identity = index_source(source.kind(), source.repository());
            if !named && !is_default_registry(&identity) {
                foreign = Some(identity);
                continue;
            }
            found = true;
            let index = if spec.registry_index.is_some() {
                None
            } else {
                Some((
                    spec.registry.as_deref(),
                    index_source(source.kind(), source.repository()),
                ))
            };
            let chosen = catalog.select_dependency(
                owner,
                dependency,
                index
                    .as_ref()
                    .map(|(name, source)| RegistryIndex::new(*name, source)),
                options,
            );
            match chosen {
                Ok(chosen) if chosen == *id => {
                    matched.push(Matched {
                        declaration: dependency,
                        row: *id,
                        index,
                    });
                    refused = None;
                    found = false;
                    break;
                }
                Ok(_) => {}
                Err(error) => refused = Some(error),
            }
        }
        if let (false, false, Some(identity)) = (matched.len() != before, found, foreign) {
            let selector = selectors
                .iter()
                .find(|selector| selects(selector, name))
                .copied()
                .unwrap_or(name);
            return Err(refusal(format!(
                "package {name}: selector {selector:?} selects declaration {}, but its only lock rows come from the non-default registry {identity}; add `registry = ...` to the declaration or depend on the default registry",
                dependency.key
            )));
        }
        if let (true, Some(error)) = (found, refused) {
            let selector = selectors
                .iter()
                .find(|selector| selects(selector, name))
                .copied()
                .unwrap_or(name);
            return Err(refusal(format!(
                "package {name}: selector {selector:?} selects declaration {}, but the lock file and the manifest disagree: {error}; update Cargo.lock or the declaration",
                dependency.key
            )));
        }
    }
    Ok(matched)
}

fn registry_matches<'a>(
    catalog: &LockedCatalog,
    workspace: &'a Workspace,
    owners: &[LockedPackageId],
    selectors: &[&str],
    options: &LoadOptions,
) -> Result<Vec<Vec<Matched<'a>>>, Error> {
    workspace
        .package_ids()
        .zip(owners)
        .map(|(id, owner)| {
            matches_of(
                catalog,
                workspace.dependency_declarations(id).unwrap_or_default(),
                *owner,
                selectors,
                options,
            )
        })
        .collect()
}

/// The outgoing edges whose rows have a checked source: contained path packages
/// and the matched registry declarations, each with the registry configuration
/// of its own lock row.
fn edges_of<'a>(
    workspace: &'a Workspace,
    id: PackageId,
    matched: &'a [Matched<'a>],
) -> Vec<LockedEdge<'a>> {
    workspace
        .dependency_declarations(id)
        .unwrap_or_default()
        .iter()
        .filter_map(|dependency| {
            let spec = effective(dependency);
            if spec.path.is_some() {
                return Some(LockedEdge::new(&dependency.key, None));
            }
            let found = matched
                .iter()
                .find(|entry| entry.declaration.key == dependency.key)?;
            Some(LockedEdge::new(
                &dependency.key,
                found
                    .index
                    .as_ref()
                    .map(|(name, source)| RegistryIndex::new(*name, source)),
            ))
        })
        .collect()
}

/// The declared context of every target of one package. A library is judged in
/// the ordinary mode that its other targets require of their own-library
/// companion, and `cargo test` also builds its unit tests; every other target is
/// built by `cargo test`, and a build script also names the ordinary configuration
/// as its host.
fn targets_of<'a>(
    workspace: &'a Workspace,
    package: &str,
    ordinary: DeclaredCfg<'a>,
    testing: DeclaredCfg<'a>,
) -> Vec<DeclaredConfiguration<'a>> {
    workspace
        .targets()
        .filter(|target| target.package == package)
        .map(|target| {
            let declared = if target.kind == TargetKind::Lib {
                ordinary
            } else {
                testing
            };
            let configuration =
                DeclaredConfiguration::new(declared, &[], target.kind, &target.name);
            match target.kind {
                TargetKind::BuildScript => configuration.with_host(ordinary),
                TargetKind::Lib => configuration.with_unit_tests(testing),
                _ => configuration,
            }
        })
        .collect()
}

/// The lock file's identity text of a registry row's index.
fn index_source(kind: LockedSourceKind, repository: &str) -> String {
    match kind {
        LockedSourceKind::SparseRegistry => format!("sparse+{repository}"),
        _ => format!("registry+{repository}"),
    }
}

/// Hand `action` the lock catalog, the first-party manifests with their
/// declared targets, and the registry sources sealed from archives
/// authenticated by the lock checksums. `options` limits each load: the catalog, the
/// workspace and every archive.
fn with_registry<T>(
    tree: &impl Tree,
    registry: &LockedRegistry,
    options: &LoadOptions,
    action: impl FnOnce(
        &LockedCatalog,
        &[LockedManifest<'_>],
        &[LockedPackageRoots<'_>],
        &LoadOptions,
    ) -> Result<T, Error>,
) -> Result<T, Error> {
    let ledger = read_ledger(tree)?;
    // The ledger's per-file limit governs every source load of the locked check.
    let mut options = options.clone();
    options.max_file_bytes = ledger.options().max_file_bytes;
    let options = &options;
    let selectors: Vec<&str> = ledger
        .reference()
        .iter()
        .chain(&registry.sealed)
        .map(String::as_str)
        .collect();
    if let Some(selector) = registry.sealed.iter().find(|selector| {
        selector.contains('*') && crate::report::reference_family(selector).is_none()
    }) {
        return Err(refusal(format!(
            "selector {selector:?}: a family selector is a package-name prefix followed by `-*`"
        )));
    }
    let catalog = load_catalog(tree, registry, options)?;
    let roots: Vec<&str> = ledger.roots().iter().map(String::as_str).collect();
    let workspace = Workspace::load_with(tree, &roots, options)?;

    let owners = owner_rows(&catalog, &workspace)?;
    let matched = registry_matches(&catalog, &workspace, &owners, &selectors, options)?;
    let sealed: BTreeSet<LockedPackageId> =
        matched.iter().flatten().map(|entry| entry.row).collect();
    let natives: Vec<_> = sealed
        .iter()
        .filter_map(|id| catalog.package(*id))
        .collect();
    check_declared_features(registry, &natives)?;

    let cfg = ORDINARY;
    let testing = TESTING;
    let edges: Vec<_> = workspace
        .package_ids()
        .zip(&matched)
        .map(|(id, matched)| edges_of(&workspace, id, matched))
        .collect();
    let configs: Vec<_> = workspace
        .package_ids()
        .map(|id| {
            let package = workspace
                .package(id)
                .ok_or_else(|| refusal("a workspace package vanished"))?;
            Ok::<_, Error>(targets_of(&workspace, &package.name, cfg, testing))
        })
        .collect::<Result<_, _>>()?;
    let mut local = Vec::new();
    for (index, id) in workspace.package_ids().enumerate() {
        let package = workspace
            .package(id)
            .ok_or_else(|| refusal("a workspace package vanished"))?;
        local.push(
            LockedManifest::new(owners[index], package.manifest.clone(), &edges[index])
                .with_configurations(&configs[index]),
        );
    }

    let trees = open_trees(&catalog, &natives, registry, options)?;
    let names = trees
        .iter()
        .zip(&natives)
        .map(|(tree, row)| library_name(tree, row.name(), options))
        .collect::<Result<Vec<_>, _>>()?;
    let enabled: Vec<Vec<&str>> = natives
        .iter()
        .map(|row| {
            registry
                .features
                .get(row.name())
                .map_or_else(Vec::new, |set| set.iter().map(String::as_str).collect())
        })
        .collect();
    let provider_configs: Vec<_> = names
        .iter()
        .zip(&enabled)
        .map(|(name, set)| [DeclaredConfiguration::new(cfg, set, TargetKind::Lib, name)])
        .collect();
    let manifests = natives
        .iter()
        .zip(&provider_configs)
        .map(|(row, config)| {
            Ok::<_, Error>([LockedManifest::new(
                row.id(),
                RelPath::new("Cargo.toml").map_err(|error| refusal(error.to_string()))?,
                &[],
            )
            .with_configurations(config)])
        })
        .collect::<Result<Vec<_>, _>>()?;
    let sources: Vec<_> = trees
        .iter()
        .zip(&manifests)
        .map(|(tree, manifest)| LockedPackageRoots::new(LockedTree::Registry(tree), manifest))
        .collect();
    action(&catalog, &local, &sources, options)
}

/// A feature declaration for a package that is not sealed is a misspelt
/// package, and a sealed package without one is refused when the registry
/// requires declarations.
fn check_declared_features(
    registry: &LockedRegistry,
    natives: &[&raf_source::LockedPackage],
) -> Result<(), Error> {
    if let Some(package) = registry
        .features
        .keys()
        .find(|package| !natives.iter().any(|row| row.name() == package.as_str()))
    {
        return Err(refusal(format!(
            "features declared for {package}, which is not a sealed registry package of this workspace; check the package name against the selectors"
        )));
    }
    if registry.require_features
        && let Some(row) = natives
            .iter()
            .find(|row| !registry.features.contains_key(row.name()))
    {
        return Err(refusal(format!(
            "{} {}: the sealed package has no declared feature set; declare the complete set the workspace enables (`--registry-features {}=FEATURE,...`, or `{}=` for none)",
            row.name(),
            row.version(),
            row.name(),
            row.name()
        )));
    }
    Ok(())
}

/// The library target name that the authenticated manifest of a sealed package
/// declares.
fn library_name(
    tree: &RegistryArchiveTree<'_>,
    package: &str,
    options: &LoadOptions,
) -> Result<String, Error> {
    raf_source::library_target_name(tree, options)?.ok_or_else(|| {
        refusal(format!(
            "{package}: the sealed package has no library target to compare"
        ))
    })
}

fn lock_path() -> Result<RelPath, Error> {
    RelPath::new("Cargo.lock").map_err(|error| refusal(error.to_string()))
}

/// The authenticated tree of every sealed row, read from the archive cache.
fn open_trees<'c>(
    catalog: &'c LockedCatalog,
    rows: &[&raf_source::LockedPackage],
    registry: &LockedRegistry,
    options: &LoadOptions,
) -> Result<Vec<RegistryArchiveTree<'c>>, Error> {
    let archives = rows
        .iter()
        .map(|row| {
            let checksum = row.checksum().ok_or_else(|| {
                refusal(format!(
                    "{} {}: the lock row has no archive checksum",
                    row.name(),
                    row.version()
                ))
            })?;
            registry
                .cache
                .read(row.name(), row.version(), options.max_total_bytes, checksum)
        })
        .collect::<Result<Vec<_>, _>>()?;
    rows.iter()
        .zip(&archives)
        .map(|(row, bytes)| {
            RegistryArchiveTree::from_bytes(catalog, row.id(), bytes, options).map_err(|error| {
                Error::Reference {
                    reference: format!(
                        "registry reference: {} {}: the cached archive did not load",
                        row.name(),
                        row.version()
                    ),
                    source: Box::new(error),
                }
            })
        })
        .collect()
}

/// The lock catalog of the workspace: the explicit lock text, or the root
/// `Cargo.lock` of `tree`, read within the load's file-size bound.
fn load_catalog(
    tree: &impl Tree,
    registry: &LockedRegistry,
    options: &LoadOptions,
) -> Result<LockedCatalog, Error> {
    let lock = match &registry.lock {
        Some(lock) => lock.clone(),
        None => tree
            .read(&lock_path()?, options.max_file_bytes)
            .map_err(|source| Error::Tree {
                file: "Cargo.lock".into(),
                source,
            })?,
    };
    let lock_tree = MemoryTree::from([("Cargo.lock", lock.as_str())]);
    Ok(LockedCatalog::load(&lock_tree, &lock_path()?, options)?)
}

/// The first-party lock row of every workspace package, in package order.
fn owner_rows(
    catalog: &LockedCatalog,
    workspace: &Workspace,
) -> Result<Vec<LockedPackageId>, Error> {
    workspace
        .package_ids()
        .map(|id| {
            let package = workspace
                .package(id)
                .ok_or_else(|| refusal("a workspace package vanished"))?;
            catalog
                .packages()
                .find(|row| row.name() == package.name && row.source().is_none())
                .map(raf_source::LockedPackage::id)
                .ok_or_else(|| {
                    refusal(format!(
                        "Cargo.lock has no first-party row for {}",
                        package.name
                    ))
                })
        })
        .collect()
}

/// Whether `source` is the default registry, crates.io, which a declaration
/// naming neither a registry nor an index depends on.
fn is_default_registry(source: &str) -> bool {
    matches!(
        source,
        "registry+https://github.com/rust-lang/crates.io-index" | "sparse+https://index.crates.io/"
    )
}
