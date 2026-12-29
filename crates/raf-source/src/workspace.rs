// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! The loaded workspace: packages, targets and the files of every module tree.

mod locked;
mod module_paths;
mod selected;
pub use locked::{
    LockedBinding, LockedEdge, LockedManifest, LockedPackageRoots, LockedTree, ReferenceBinding,
    ReferenceObservation, ReferencePackageRoots, ReferenceRequest, ReferenceTree,
};
pub use module_paths::ForeignModulePath;

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};
use std::convert::Infallible;
use std::rc::Rc;

use purrdf_lex::allocation::Memory;
use purrdf_lex::walk::{try_equal_range_by, try_sort_unstable_by};

use crate::discovery::{Found, discover};
use crate::error::{LoadError, LoadErrorKind, Origin};
use crate::exports::{ExportError, ExportOptions, Exports, Surface};
use crate::facts::{FileFacts, TestRole};
use crate::index::{DependencyInfo, Index, LOAD_BASE_BYTES, PackageInfo};
use crate::item::{ImplBlock, ImplId, Item, ItemId, Namespace, UnresolvedImpl};
use crate::manifest::{
    self, Dependency, DependencyDeclaration, EditionDecl, InheritedDependency, Manifest,
    PackageDecl, PathSource, VersionDecl, WorkspaceDependency,
};
use crate::members::members;
use crate::meter::{ItemAdmission, Meter, Usage};
use crate::modtree::{Reach, TargetId, Visited, WalkConfiguration, Walked, Walker, tidy};
use crate::options::LoadOptions;
#[cfg(target_os = "linux")]
use crate::parse::{Candidate, ConfigurationKey, Inspected};
use crate::path::{PathError, RelPath};
use crate::reach::{Node, ReachError, ReachWalk, Reachability};
use crate::resolve::{Resolution, ResolutionAttempt, ResolveError};
use crate::target::TargetKind;
use crate::target::{Context, Package, PackageId, Target, check_crate_paths, derive_targets};
use crate::tree::Tree;

#[derive(Clone, Copy)]
enum SyntaxLoad<'a> {
    Ordinary(Option<&'a dyn crate::parse::Parser>),
    ShippingMembers,
    Configured(crate::DeclaredConfiguration<'a>),
    #[cfg(target_os = "linux")]
    ConfiguredParallel(crate::DeclaredConfiguration<'a>, &'a crate::ParallelOptions),
    #[cfg(target_os = "linux")]
    LockedParallel(&'a crate::ParallelOptions),
}

impl<'a> SyntaxLoad<'a> {
    fn declared(self) -> Option<crate::DeclaredConfiguration<'a>> {
        match self {
            Self::Ordinary(_) | Self::ShippingMembers => None,
            Self::Configured(configuration) => Some(configuration),
            #[cfg(target_os = "linux")]
            Self::ConfiguredParallel(configuration, _) => Some(configuration),
            #[cfg(target_os = "linux")]
            Self::LockedParallel(_) => None,
        }
    }
}

struct SourceWalk {
    walked: Walked,
    #[cfg(target_os = "linux")]
    parallel_usage: Option<crate::ParallelUsage>,
}

/// A source file of the workspace, parsed once.
///
/// The facts the index is built from stay inside the crate; the items of a
/// file are read through [`Workspace::items_in`] and the other accessors.
///
/// The struct is `#[non_exhaustive]`: adding a field is not a breaking change,
/// so a pattern names the fields it reads and ends in `..`.
///
/// ```compile_fail,E0638
/// # fn names(file: &raf_source::SourceFile) {
/// let raf_source::SourceFile { path, package, shipping, test, text, reached } = file;
/// # }
/// ```
#[derive(Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct SourceFile {
    /// The path, relative to the tree root.
    pub path: RelPath,
    /// The name of the package of the first target that reaches the file.
    pub package: String,
    /// True when some target that ships (library, binary, build script)
    /// reaches the file other than through test code.
    pub shipping: bool,
    /// True when every way of reaching the file goes through test code.
    pub test: bool,
    /// The exact text that was parsed.
    pub text: String,
    /// The facts read from it.
    pub(crate) facts: FileFacts,
    /// Every way a module tree reaches the file, in the order the walk
    /// found them.
    pub reached: Vec<Reach>,
}

impl SourceFile {
    /// True when every way of reaching the file goes through test code. The
    /// items of such a file are test code whatever their own attributes say.
    #[must_use]
    pub fn reached_only_through_tests(&self) -> bool {
        self.reached.iter().all(|reach| reach.test)
    }
}

/// The packages, targets and source files found under a set of roots.
///
/// Two workspaces are equal when their packages, targets, files and index are;
/// what the loads spent ([`Workspace::usage`]) can differ between backends
/// that hold the same files, as a disk identity holds no text.
#[derive(Debug)]
pub struct Workspace {
    packages: Vec<Package>,
    dependencies: Vec<Vec<DependencyDeclaration>>,
    /// The version each package declares, retained from the load's own read.
    versions: Vec<DeclaredVersion>,
    locked: Vec<LockedBinding>,
    references: Vec<LockedBinding>,
    selected_configuration: Option<crate::ActiveConfiguration>,
    /// Package IDs sorted by display name, then by their exact load-local ID.
    package_names: Vec<PackageId>,
    targets: Vec<Target>,
    files: BTreeMap<RelPath, SourceFile>,
    index: Index,
    usage: Usage,
    #[cfg(target_os = "linux")]
    parallel_usage: Option<crate::ParallelUsage>,
    /// The options of the load, whose budgets also bound what a query such
    /// as [`Workspace::exported_items`] or [`Workspace::reachable`] holds.
    pub(crate) options: LoadOptions,
}

impl PartialEq for Workspace {
    fn eq(&self, other: &Self) -> bool {
        self.packages == other.packages
            && self.dependencies == other.dependencies
            && self.versions == other.versions
            && self.locked == other.locked
            && self.references == other.references
            && self.selected_configuration == other.selected_configuration
            && self.package_names == other.package_names
            && self.targets == other.targets
            && self.files == other.files
            && self.index == other.index
    }
}

impl Eq for Workspace {}

/// One workspace member with Cargo inheritance applied, before target selection.
#[derive(Debug)]
#[non_exhaustive]
pub struct MemberDependencies {
    /// Member name and manifest location.
    pub package: Package,
    /// Effective package version.
    pub version: String,
    /// Direct dependencies including target, development and build declarations.
    pub dependencies: Vec<DependencyDeclaration>,
}

impl Workspace {
    /// The separately retained declaration of an exact-target load.
    pub(crate) fn selected_configuration(&self) -> Option<&crate::ActiveConfiguration> {
        self.selected_configuration.as_ref()
    }

    /// Prepare module-level code lookup from actual source owner identities.
    /// The retained reading table is admitted under this load's original limit.
    /// This does not classify lexical shadows or prove provider delegation.
    ///
    /// # Errors
    /// Refuses exhausted original item allowance or native storage admission.
    pub fn code_resolver(&self) -> Result<crate::CodeResolver<'_>, LoadError> {
        crate::CodeResolver::new(self, &self.index, &self.options, self.usage)
    }

    /// Load the packages under `roots` with the default [`LoadOptions`].
    ///
    /// A root is a directory path relative to the tree root; `"."` is the tree
    /// root itself. There are no default roots: each caller names its own, and
    /// an empty list is a [`LoadErrorKind::NoRoots`] error.
    ///
    /// # Errors
    ///
    /// Returns the first [`LoadError`] the walk meets; see
    /// [`Workspace::load_with`].
    pub fn load(tree: &dyn Tree, roots: &[&str]) -> Result<Self, LoadError> {
        Self::load_with(tree, roots, &LoadOptions::default())
    }

    /// Load the packages under `roots`.
    ///
    /// Discovery finds every package, then each package's targets are derived
    /// and each target's module tree is followed. The load returns the first
    /// error, in the order discovery, targets, module walk, index, and does not
    /// collect errors; the error names the file, the line when there is one,
    /// and the module, attribute or manifest key that led to it.
    ///
    /// # Errors
    ///
    /// Returns a [`LoadError`] for an empty `roots` list, a root that is missing or
    /// not a directory, a manifest that cannot be read, a target problem, an
    /// unresolved or ambiguous `mod`, a path that leaves the tree, a module cycle,
    /// a file over `max_file_bytes`, a load over a [`Budget`](crate::Budget) (the
    /// byte budgets as `options` sets them), or a syntax error.
    ///
    /// Of the items that syn has no node for, a `use` group with a member that
    /// starts with `::`, a function with no body and a type with no definition
    /// are indexed. Other opaque module or associated declarations qualify
    /// for [`Self::disabled_syntax`] when an outer `cfg(any())` proves them
    /// disabled. Otherwise they return [`LoadErrorKind::UnsupportedItem`]
    /// with the file and the first line of the item.
    pub fn load_with(
        tree: &dyn Tree,
        roots: &[&str],
        options: &LoadOptions,
    ) -> Result<Self, LoadError> {
        let mut root_paths = Vec::new();
        for root in roots {
            let path = RelPath::new(root).map_err(|error| {
                LoadError::tree(
                    &RelPath::root(),
                    None,
                    &Origin::Discovery,
                    crate::error::TreeError::from(error),
                )
            })?;
            root_paths.push(path);
        }
        Self::load_from(tree, &root_paths, options)
    }

    /// Load a stable native Linux Tree with bounded parallel parsing.
    ///
    /// The coordinator retains Tree access and canonical fact/index admission.
    /// Source observations and failures must be independent of read order.
    /// Native ASTs and spans stay on fresh 64 MiB parser threads; the additional
    /// scheduler ownership grant is not a complete native parser heap bound.
    ///
    /// # Errors
    /// Returns the canonical input errors of [`Self::load_with`], or actionable
    /// scheduler-storage and worker-start failures. All workers are joined.
    ///
    /// # Panics
    /// Resumes the first canonically reached parser panic after worker cleanup.
    #[cfg(target_os = "linux")]
    pub fn par_load(
        tree: &dyn crate::ParallelTree,
        roots: &[&str],
        options: &LoadOptions,
        parallel: &crate::ParallelOptions,
    ) -> Result<Self, LoadError> {
        let mut root_paths = Vec::new();
        for root in roots {
            root_paths.push(RelPath::new(root).map_err(|error| {
                LoadError::tree(&RelPath::root(), None, &Origin::Discovery, error.into())
            })?);
        }
        let resources = crate::parse::parallel::Resources::new(parallel)?;
        std::thread::scope(|scope| {
            let parser = crate::parse::parallel::Executor::new(scope, &resources, parallel, None)?;
            let meter = Meter::new(options);
            let result = Self::load_meter_with_syntax(
                tree,
                &root_paths,
                options,
                &meter,
                None,
                SyntaxLoad::Ordinary(Some(&parser)),
            );
            let usage = parser.finish();
            result.map(|mut workspace| {
                workspace.parallel_usage = Some(usage);
                workspace
            })
        })
    }

    /// Load explicit roots, retaining each path's selected source authority.
    ///
    /// [`crate::SourceTrees`] dispatches independently rooted sources. This is
    /// physical source selection, not locked dependency or configuration proof.
    /// Ordinary [`Workspace::load_with`] calls this same loader with first-party
    /// roots. Paths returned on packages, targets and items retain their source.
    ///
    /// # Errors
    ///
    /// As [`Workspace::load_with`], including an unavailable source authority.
    pub fn load_from(
        tree: &dyn Tree,
        roots: &[RelPath],
        options: &LoadOptions,
    ) -> Result<Self, LoadError> {
        let meter = Meter::new(options);
        Self::load_meter(tree, roots, options, &meter, None)
    }

    /// Load the declared members at one selected Cargo workspace root.
    ///
    /// The membership walk applies Cargo's members, exclusions and local path
    /// dependency membership rules. A standalone package selects itself.
    ///
    /// # Errors
    /// Refuses missing or malformed member manifests and the ordinary
    /// workspace load's source, resolution and resource failures.
    pub fn load_members(
        tree: &dyn Tree,
        root: &RelPath,
        options: &LoadOptions,
    ) -> Result<Self, LoadError> {
        Self::members_with_syntax(tree, root, options, SyntaxLoad::Ordinary(None))
    }

    /// Read each member's package, effective version and dependency declarations
    /// without parsing target source. Omitted versions use Cargo's `0.0.0`.
    ///
    /// # Errors
    /// Refuses ambiguous membership, broken inheritance and exhausted input budgets.
    pub fn member_dependencies(
        tree: &dyn Tree,
        root: &RelPath,
        options: &LoadOptions,
    ) -> Result<Vec<MemberDependencies>, LoadError> {
        let meter = Meter::new(options);
        let selected = crate::discovery::workspace_members(tree, root, &meter)?;
        let found = &selected.packages;
        let dirs = package_directory_index(found, &meter)?;
        let reader = Reader {
            tree,
            meter: &meter,
            dirs: &dirs,
            found,
        };
        let mut caches = Caches::default();
        let versions = declared_versions(&reader, found, &mut caches)?;
        found
            .iter()
            .zip(versions)
            .map(|(entry, version)| {
                let package = &entry.package;
                package_info(
                    &reader,
                    package,
                    &entry.declared,
                    &entry.manifest,
                    &mut caches,
                )?;
                let version = match version {
                    DeclaredVersion::Value(version) => version,
                    DeclaredVersion::Unset => "0.0.0".to_owned(),
                    DeclaredVersion::Unresolved => {
                        return Err(manifest_error(
                            &package.manifest,
                            "package.version",
                            "missing inherited package version".to_owned(),
                        ));
                    }
                };
                Ok(MemberDependencies {
                    package: package.clone(),
                    version,
                    dependencies: dependency_declarations(
                        &reader,
                        package,
                        &entry.manifest,
                        &mut caches,
                    )?,
                })
            })
            .collect()
    }

    /// List the Cargo member manifests without loading target source.
    ///
    /// # Errors
    /// Refuses missing, malformed or ambiguous workspace membership and exhausted budgets.
    pub fn member_packages(
        tree: &dyn Tree,
        root: &RelPath,
        options: &LoadOptions,
    ) -> Result<Vec<Package>, LoadError> {
        let selected = crate::discovery::workspace_members(tree, root, &Meter::new(options))?;
        Ok(selected
            .packages
            .into_iter()
            .map(|found| found.package)
            .collect())
    }

    /// Load the workspace members' libraries, binaries and build scripts.
    ///
    /// Uses the membership rules of [`Self::load_members`]. Selects the shipping
    /// target roots before parsing their module trees. Test, example and bench
    /// targets do not contribute roots to this load.
    ///
    /// # Errors
    /// Refuses member discovery, target declaration and selected source errors.
    pub fn load_shipping_members(
        tree: &dyn Tree,
        root: &RelPath,
        options: &LoadOptions,
    ) -> Result<Self, LoadError> {
        Self::members_with_syntax(tree, root, options, SyntaxLoad::ShippingMembers)
    }

    fn members_with_syntax(
        tree: &dyn Tree,
        root: &RelPath,
        options: &LoadOptions,
        syntax: SyntaxLoad<'_>,
    ) -> Result<Self, LoadError> {
        let meter = Meter::new(options);
        meter.items(LOAD_BASE_BYTES, root, None)?;
        let selected = crate::discovery::workspace_members(tree, root, &meter)?;
        Self::build_discovered_with_syntax(tree, options, &meter, None, &selected, syntax)
    }

    fn load_meter(
        tree: &dyn Tree,
        roots: &[RelPath],
        options: &LoadOptions,
        meter: &Meter,
        binding: Option<&locked::BindingLoad<'_>>,
    ) -> Result<Self, LoadError> {
        Self::load_meter_with_syntax(
            tree,
            roots,
            options,
            meter,
            binding,
            SyntaxLoad::Ordinary(None),
        )
    }

    fn load_meter_with_syntax(
        tree: &dyn Tree,
        roots: &[RelPath],
        options: &LoadOptions,
        meter: &Meter,
        binding: Option<&locked::BindingLoad<'_>>,
        syntax: SyntaxLoad<'_>,
    ) -> Result<Self, LoadError> {
        let root = RelPath::root();
        if roots.is_empty() {
            return Err(LoadError::new(&root, None, LoadErrorKind::NoRoots));
        }
        meter.items(LOAD_BASE_BYTES, &root, None)?;
        let discovered = discover(tree, roots, meter)?;
        Self::build_discovered_with_syntax(tree, options, meter, binding, &discovered, syntax)
    }

    fn build_discovered(
        tree: &dyn Tree,
        options: &LoadOptions,
        meter: &Meter,
        binding: Option<&locked::BindingLoad<'_>>,
        discovered: &crate::discovery::Discovered,
    ) -> Result<Self, LoadError> {
        Self::build_discovered_with_syntax(
            tree,
            options,
            meter,
            binding,
            discovered,
            SyntaxLoad::Ordinary(None),
        )
    }

    fn build_discovered_with_syntax(
        tree: &dyn Tree,
        options: &LoadOptions,
        meter: &Meter,
        binding: Option<&locked::BindingLoad<'_>>,
        discovered: &crate::discovery::Discovered,
        syntax: SyntaxLoad<'_>,
    ) -> Result<Self, LoadError> {
        let root = RelPath::root();
        let found = &discovered.packages;
        let dirs = package_directory_index(found, meter)?;
        let mut infos = Vec::new();
        let mut admission = ItemAdmission::new(meter, &root);
        Memory::new(&mut admission)
            .reserve(&mut infos, found.len())
            .map_err(|error| admission.error(error))?;
        let mut caches = Caches::default();
        let reader = Reader {
            tree,
            meter,
            dirs: &dirs,
            found,
        };
        let mut locked = binding.map_or_else(
            || Ok(Vec::new()),
            |binding| locked::bind_found(binding, &reader, &mut caches),
        )?;
        let (mut packages, mut derived) = (Vec::new(), Vec::new());
        let mut dependencies = Vec::new();
        let mut dependency_admission = ItemAdmission::new(meter, &root);
        Memory::new(&mut dependency_admission)
            .reserve(&mut dependencies, found.len())
            .map_err(|error| dependency_admission.error(error))?;
        for (package_index, entry) in found.iter().enumerate() {
            let context = Context {
                package_id: PackageId(package_index),
                tree,
                manifest_path: &entry.package.manifest,
                dir: &entry.package.dir,
                manifest: &entry.manifest,
                package: &entry.declared,
            };
            for target in derive_targets(&context)? {
                derived.push((&entry.package.manifest, target));
            }
            infos.push(package_info(
                &reader,
                &entry.package,
                &entry.declared,
                &entry.manifest,
                &mut caches,
            )?);
            dependencies.push(dependency_declarations(
                &reader,
                &entry.package,
                &entry.manifest,
                &mut caches,
            )?);
            packages.push(entry.package.clone());
        }
        let selected = configure_targets(
            &reader,
            &dependencies,
            binding,
            &mut locked,
            &mut infos,
            &mut derived,
            syntax,
        )?;
        let versions = declared_versions(&reader, found, &mut caches)?;
        let package_names = package_name_index(&packages, meter)?;
        let (targets, origins) = selected_targets(derived)?;
        let source = walk_source_syntax(
            tree,
            &targets,
            &origins,
            &locked,
            selected.as_ref(),
            meter,
            syntax,
        )?;
        let files = source_files(source.walked.files, &targets)?;
        reader.install_edges(binding, &dependencies, &locked, &targets, &mut infos)?;
        let index = Index::build(
            &targets,
            &files,
            &source.walked.visits,
            &infos,
            source.walked.paths,
            meter,
        )?;
        let (locked, references) = binding_sets(binding, locked);
        Ok(Self {
            packages,
            dependencies,
            versions,
            locked,
            references,
            selected_configuration: selected,
            package_names,
            targets,
            files,
            index,
            usage: meter.usage(),
            #[cfg(target_os = "linux")]
            parallel_usage: source.parallel_usage,
            options: options.clone(),
        })
    }

    /// The index, for the tests of the crate.
    #[cfg(test)]
    pub(crate) fn index(&self) -> &Index {
        &self.index
    }

    /// What the load spent against its budgets: the bytes it read, kept in the
    /// index and in the facts of its files, the most tokens of one file and
    /// the deepest directory it entered.
    #[must_use]
    pub fn usage(&self) -> Usage {
        self.usage
    }

    /// Scheduler high-water counts after all parallel workers have joined.
    ///
    /// Serial loads return `None`. These counts are separate from semantic
    /// [`Usage`] and are excluded from workspace structural equality.
    #[cfg(target_os = "linux")]
    #[must_use]
    pub fn parallel_usage(&self) -> Option<crate::ParallelUsage> {
        self.parallel_usage
    }

    /// The packages, sorted by manifest path.
    #[must_use]
    pub fn packages(&self) -> &[Package] {
        &self.packages
    }

    /// Written dependency constraints for an exact load-local package.
    ///
    /// Includes normal, development and build dependencies under all target
    /// conditions. Inheritance retains both declarations and their manifest base;
    /// this does not establish active features, a lock edge or source provenance.
    /// An unknown package identity returns `None` rather than another package's data.
    #[must_use]
    pub fn dependency_declarations(&self, package: PackageId) -> Option<&[DependencyDeclaration]> {
        self.dependencies.get(package.index()).map(Vec::as_slice)
    }

    /// Checked source/manifest identity of a package admitted by a locked load.
    /// This records provenance, not active cfg/features or provider-policy acceptance.
    #[must_use]
    pub fn locked_binding(&self, package: PackageId) -> Option<&LockedBinding> {
        self.locked.get(package.index())
    }

    /// A package by its load-local identity.
    #[must_use]
    pub fn package(&self, id: PackageId) -> Option<&Package> {
        self.packages.get(id.index())
    }

    /// The version that package `id` declares, explicit or inherited from its
    /// workspace, read once by the load that built this workspace. `None` is a
    /// manifest that sets no version, which Cargo reads as `0.0.0`.
    ///
    /// # Errors
    /// Refuses a package whose inherited version the nearest workspace manifest
    /// does not supply, and an identity this workspace does not hold.
    pub fn package_version(&self, id: PackageId) -> Result<Option<&str>, LoadError> {
        match self.versions.get(id.index()) {
            Some(DeclaredVersion::Value(version)) => Ok(Some(version)),
            Some(DeclaredVersion::Unset) => Ok(None),
            Some(DeclaredVersion::Unresolved) | None => {
                let manifest = self
                    .packages
                    .get(id.index())
                    .map_or_else(RelPath::root, |package| package.manifest.clone());
                Err(manifest_error(
                    &manifest,
                    "package.version",
                    "the package inherits its version and the nearest workspace manifest supplies none".to_owned(),
                ))
            }
        }
    }

    /// Package identities in the manifest order of [`Workspace::packages`].
    pub fn package_ids(&self) -> impl Iterator<Item = PackageId> {
        (0..self.packages.len()).map(PackageId)
    }

    /// The targets, grouped by package: library, binaries, tests, benches,
    /// examples and build script of each.
    pub fn targets(&self) -> impl Iterator<Item = &Target> {
        self.targets.iter()
    }

    /// A target by id.
    #[must_use]
    pub fn target(&self, id: TargetId) -> Option<&Target> {
        self.targets.get(id.index())
    }

    /// The target's declared edition: the one of its own table, or else the one of its
    /// package, including workspace inheritance and Cargo's 2015 default when the manifest
    /// omits it.
    ///
    /// This observes the loaded manifest, not a compiler or standard library.
    /// IDs are load-local, as with [`Self::target`]. Missing target slots return
    /// `None`. A manifest can declare a year
    /// this consumer does not support; the consumer must validate its profile.
    #[must_use]
    pub fn target_edition(&self, id: TargetId) -> Option<u16> {
        self.index.target_editions.get(id.index()).copied()
    }

    /// The ids of the targets, in the order of [`Workspace::targets`].
    pub fn target_ids(&self) -> impl Iterator<Item = TargetId> {
        (0..self.targets.len()).map(TargetId)
    }

    /// Borrow the indexed dependencies in a library's non-test extern prelude.
    ///
    /// An ordinary structural load exposes its normal dependency edges.
    /// A configured load uses its admitted target context. A package can appear
    /// under multiple aliases. An unknown or nonlibrary target returns `None`.
    pub fn library_prelude_dependencies(
        &self,
        library: TargetId,
    ) -> Option<impl Iterator<Item = PackageId> + '_> {
        self.target(library)
            .filter(|target| target.kind == TargetKind::Lib)?;
        self.target_prelude_dependencies(library, false)
    }

    /// Borrow workspace packages available through a target's extern prelude.
    /// Include development edges when reading a test context. Aliases may name
    /// the same package. An unknown target returns `None`.
    #[must_use]
    pub fn target_prelude_dependencies(
        &self,
        target: TargetId,
        test: bool,
    ) -> Option<impl Iterator<Item = PackageId> + '_> {
        Some(
            self.index
                .preludes
                .get(target.index())?
                .values()
                .flat_map(move |name| name.roots(test))
                .map(move |module| {
                    self.targets[self.index.modules[module].target.index()].package_id
                }),
        )
    }

    /// Every source file, once, sorted by path.
    pub fn files(&self) -> impl Iterator<Item = &SourceFile> {
        self.files.values()
    }

    /// One source file.
    #[must_use]
    pub fn file(&self, path: &RelPath) -> Option<&SourceFile> {
        self.files.get(path)
    }

    /// The exact text that was parsed for `path`.
    #[must_use]
    pub fn source(&self, path: &RelPath) -> Option<&str> {
        self.files.get(path).map(|file| file.text.as_str())
    }

    /// Every item, sorted by path, then name space, file and position.
    pub fn items(&self) -> impl Iterator<Item = &Item> {
        self.index
            .order
            .iter()
            .map(|id| &self.index.items[id.index()])
    }

    /// Unexpanded module-level macro occurrences in the selected syntax, sorted
    /// by file, byte position, module and target. These define no index names.
    #[must_use]
    pub fn unexpanded(&self) -> &[crate::Unexpanded] {
        &self.index.unexpanded
    }

    /// Opaque declarations under an outer `cfg(any())`, sorted by file,
    /// byte position, module and target. These observations bind no names.
    #[must_use]
    pub fn disabled_syntax(&self) -> &[crate::DisabledSyntax] {
        &self.index.disabled_syntax
    }

    /// The items at `prefix` or below it, in the order of [`Workspace::items`].
    /// The prefix matches whole path segments: `demo::a` selects `demo::a` and
    /// `demo::a::b`, not `demo::ab`. An empty prefix selects every item.
    pub fn items_under<'a>(&'a self, prefix: &'a str) -> impl Iterator<Item = &'a Item> {
        let order = &self.index.order;
        let start = order.partition_point(|id| self.index.items[id.index()].path.as_str() < prefix);
        order[start..]
            .iter()
            .map(|id| &self.index.items[id.index()])
            .take_while(move |item| item.path.starts_with(prefix))
            .filter(move |item| {
                prefix.is_empty()
                    || item
                        .path
                        .strip_prefix(prefix)
                        .is_some_and(|rest| rest.is_empty() || rest.starts_with("::"))
            })
    }

    /// One item by id.
    #[must_use]
    pub fn item(&self, id: ItemId) -> Option<&Item> {
        self.index.items.get(id.index())
    }

    /// A conservative platform guard for one indexed item's retained source site.
    ///
    /// This observes source facts without filtering the index or assuming the
    /// compiler's host. Unsupported owner/path ancestry remains unknown.
    ///
    /// # Errors
    /// Returns a typed load error for an invalid item, inconsistent retained
    /// source context, malformed cfg metadata, or the original storage/work limit.
    pub fn test_platform_guard(
        &self,
        id: ItemId,
    ) -> Result<crate::TestPlatformGuard<'_>, LoadError> {
        crate::platform::guard(self, id, &self.index, &self.options, self.usage.item_bytes)
    }

    /// The items defined in `file`, ordered by the byte offset of their span.
    pub fn items_in<'a>(&'a self, file: &RelPath) -> impl Iterator<Item = &'a Item> {
        self.index
            .by_file
            .get(file)
            .into_iter()
            .flatten()
            .map(|id| &self.index.items[id.index()])
    }

    /// The number of indexed items in `file`, without scanning their spans.
    ///
    /// Includes crate roots and every distinct source reach, as
    /// [`Workspace::items_in`] does. An unindexed file has zero items.
    #[must_use]
    pub fn item_count_in(&self, file: &RelPath) -> usize {
        self.index.by_file.get(file).map_or(0, Vec::len)
    }

    /// The innermost items of `file` whose span holds the byte `offset`. More
    /// than one item is returned when the file is reached under several paths.
    #[must_use]
    pub fn item_at(&self, file: &RelPath, offset: usize) -> Vec<&Item> {
        let holding: Vec<&Item> = self
            .items_in(file)
            .filter(|item| item.span.start_byte <= offset && offset < item.span.end_byte)
            .collect();
        let smallest = holding
            .iter()
            .map(|item| item.span.end_byte - item.span.start_byte)
            .min();
        holding
            .into_iter()
            .filter(|item| Some(item.span.end_byte - item.span.start_byte) == smallest)
            .collect()
    }

    /// The `mod name;` items whose declaration led the module walk to `file`.
    /// The top-level code of an out-of-line module file lies in no item of its
    /// own, so these items own it. A declaration reaches only the files it
    /// names: of two `mod` items for one module path under different
    /// configurations, each owns its own `path` file. Empty for a file that no
    /// `mod` item declares; a crate root that no other target declares has only
    /// its own whole-file item.
    #[must_use]
    pub fn declaring_modules(&self, file: &RelPath) -> Vec<&Item> {
        self.index
            .module_file_items
            .get(file)
            .into_iter()
            .flatten()
            .map(|id| &self.index.items[id.index()])
            .collect()
    }

    /// True when the item is in a shipping target and is not test code.
    #[must_use]
    pub fn is_shipping(&self, item: &Item) -> bool {
        item.test == TestRole::None
            && self
                .targets
                .get(item.target.index())
                .is_some_and(|target| target.shipping)
    }

    /// Resolve a canonical path such as `demo::inner::go`, trying the type,
    /// value and macro name spaces in that order.
    ///
    /// # Errors
    ///
    /// Returns [`ResolveError::NotFound`] when the workspace defines nothing at
    /// the path (a dependency item and a macro-generated item both end here),
    /// [`ResolveError::UnresolvedSelf`] when it defines nothing there and the
    /// path goes through the self type of an inherent impl that the index
    /// cannot see, [`ResolveError::Ambiguous`] when it names several symbols
    /// or starts with a crate path that targets of several packages share
    /// (see [`Workspace::resolve_in_package`]), [`ResolveError::Cyclic`] when
    /// the imports on the way form a cycle,
    /// [`ResolveError::UnresolvedGlob`] when a lookup on the way reads a glob
    /// whose path names nothing past its first segment, and
    /// [`ResolveError::Invalid`] when the text is not a path, a path keyword
    /// among its segments included.
    pub fn resolve(&self, path: &str) -> Result<Resolution, ResolveError> {
        self.index
            .resolve(path, None, None, &Meter::query(&self.options))
    }

    /// Resolve a canonical path in one name space.
    ///
    /// # Errors
    ///
    /// As [`Workspace::resolve`].
    pub fn resolve_in(&self, path: &str, namespace: Namespace) -> Result<Resolution, ResolveError> {
        self.index
            .resolve(path, Some(namespace), None, &Meter::query(&self.options))
    }

    /// Resolve once while observing the native indexed targets of missing routes.
    ///
    /// Private aliases participate. Missing dependency items and generated items
    /// remain unresolved; their attempted routes never establish a definition or
    /// provider identity. Ordinary [`Self::resolve_in`] behavior is unchanged.
    /// Observation storage and work share this lookup's original query budgets.
    ///
    /// # Errors
    /// Preserves ambiguity, cycles, broken globs, invalid paths and resource
    /// refusals. Only ordinary not-found results become observations.
    pub fn resolve_in_observed(
        &self,
        path: &str,
        namespace: Namespace,
    ) -> Result<ResolutionAttempt, ResolveError> {
        self.index
            .resolve_observed(path, namespace, &Meter::query(&self.options))
    }

    /// Resolve a canonical path among the crates of one package, named by its
    /// Cargo package name: the path starts with the crate path of one of the
    /// package's targets. Two packages whose libraries share a crate name
    /// are told apart this way.
    ///
    /// # Errors
    ///
    /// Returns [`ResolveError::UnknownPackage`] when no package of the
    /// workspace has that name, [`ResolveError::AmbiguousPackageName`] when
    /// several have it, and otherwise as [`Workspace::resolve`].
    pub fn resolve_in_package(
        &self,
        package: &str,
        path: &str,
    ) -> Result<Resolution, ResolveError> {
        let matching = try_equal_range_by(&self.package_names, |id| {
            Ok::<_, Infallible>(self.packages[id.index()].name.as_str().cmp(package))
        })
        .unwrap_or_else(|never| match never {});
        if matching.is_empty() {
            return Err(ResolveError::UnknownPackage(package.to_owned()));
        }
        if matching.len() > 1 {
            return Err(ResolveError::AmbiguousPackageName(package.to_owned()));
        }
        self.resolve_in_package_id(self.package_names[matching.start], path)
    }

    /// Resolve a canonical path among the crates of an exact load-local package.
    ///
    /// Displayed crate and symbol paths are unchanged; the identity chooses
    /// which package's roots the ordinary resolver walks.
    ///
    /// # Errors
    ///
    /// Returns [`ResolveError::UnknownPackageId`] for an identity absent from
    /// this workspace, and otherwise as [`Workspace::resolve`].
    pub fn resolve_in_package_id(
        &self,
        package: PackageId,
        path: &str,
    ) -> Result<Resolution, ResolveError> {
        if self.package(package).is_none() {
            return Err(ResolveError::UnknownPackageId(package));
        }
        self.index
            .resolve(path, None, Some(package), &Meter::query(&self.options))
    }

    /// Resolve the path of a `use` declaration written in the module `module`
    /// (a canonical module path such as `demo::inner`), trying the type, value
    /// and macro name spaces in that order. The reading module is the viewer:
    /// the path starts as code of that module starts it (`crate`, `self`,
    /// `super`, a name the module binds, or a crate of the extern prelude)
    /// and each segment counts only the bindings the module can access, as
    /// rustc settles an import.
    ///
    /// # Errors
    ///
    /// Returns [`ResolveError::UnknownModule`] when `module` is not a module
    /// of the workspace, and otherwise as [`Workspace::resolve`]: a path
    /// that names nothing the module can access is
    /// [`ResolveError::NotFound`], and one that names several symbols is
    /// [`ResolveError::Ambiguous`]. So is a `module` that starts with a
    /// crate path that targets of several packages share (two libraries with
    /// one crate name), as for [`Workspace::resolve`]: the answer lists the
    /// crate roots of those packages, and a module of any other crate reads
    /// as before. Nothing names the package here, so such a module cannot be
    /// read from.
    ///
    /// # Examples
    ///
    /// ```
    /// use raf_source::{MemoryTree, Workspace};
    ///
    /// let tree: MemoryTree = [
    ///     ("Cargo.toml", "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"),
    ///     ("src/lib.rs", "mod a { pub fn go() {} fn hidden() {} }\nmod b {}\n"),
    /// ]
    /// .into_iter()
    /// .collect();
    /// let ws = Workspace::load(&tree, &["."])?;
    /// assert_eq!(ws.resolve_from("demo::b", "crate::a::go")?.path, "demo::a::go");
    /// assert!(ws.resolve_from("demo::b", "crate::a::hidden").is_err());
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn resolve_from(&self, module: &str, path: &str) -> Result<Resolution, ResolveError> {
        self.index
            .resolve_from(module, path, None, None, &Meter::query(&self.options))
    }

    /// [`Workspace::resolve_from`] in one name space.
    ///
    /// # Errors
    ///
    /// As [`Workspace::resolve_from`].
    pub fn resolve_from_in(
        &self,
        module: &str,
        path: &str,
        namespace: Namespace,
    ) -> Result<Resolution, ResolveError> {
        self.index.resolve_from(
            module,
            path,
            Some(namespace),
            None,
            &Meter::query(&self.options),
        )
    }

    /// Resolve a relative import path from a module of an exact load-local package.
    ///
    /// The package selects the reading module's crate roots, even when another
    /// package has the same displayed crate and module paths. Resolution then
    /// uses the ordinary import traversal and the reading module's visibility.
    /// The result can name a dependency of that package; it is not restricted
    /// to definitions in the reading package.
    ///
    /// # Errors
    ///
    /// Returns [`ResolveError::UnknownPackageId`] for an identity absent from
    /// this workspace, [`ResolveError::UnknownModule`] when the module is absent
    /// from the selected package, and otherwise as [`Self::resolve_from`].
    pub fn resolve_from_package_id(
        &self,
        package: PackageId,
        module: &str,
        path: &str,
    ) -> Result<Resolution, ResolveError> {
        if self.package(package).is_none() {
            return Err(ResolveError::UnknownPackageId(package));
        }
        self.index.resolve_from(
            module,
            path,
            None,
            Some(package),
            &Meter::query(&self.options),
        )
    }

    /// What the import of `name` in the module `module` of `target` brings into the value
    /// name space, with the usage of this query.
    ///
    /// An import of the form `path::{self}` brings in no value, whatever its path names. Any
    /// other answer than [`ImportedValue::Open`](crate::ImportedValue::Open) needs one import
    /// whose written path names an item directly through unconditional modules, and a home
    /// module in which nothing unexpanded, conditional or globbed can declare another value of
    /// that name. The path starts at `crate`, `self` or `super`, or in the crate root at a
    /// module of the root. One that starts at a crate is open, because Cargo decides which
    /// library has that name. Built-in derives declare no value, and a derive is built in only
    /// when neither the home module nor the crate root can bring in another.
    ///
    /// An import is also open when an attribute can replace it, its module or a module around
    /// that one, and when its module has a name that is not ASCII. The answer does
    /// not consider what the caller reads in the module itself: a condition on the import, an
    /// unexpanded macro and an attribute macro on another item.
    ///
    /// # Errors
    /// Returns [`ResolveError::Budget`] or [`ResolveError::Storage`] when the query runs out
    /// of its resources. A module that is not indexed gives
    /// [`ImportedValue::Open`](crate::ImportedValue::Open).
    pub fn imported_value(
        &self,
        target: TargetId,
        module: &str,
        name: &str,
    ) -> Result<(crate::ImportedValue, Usage), ResolveError> {
        let meter = Meter::query(&self.options);
        let value = self
            .index
            .imported_value(&self.files, target, module, name, false, &meter)?;
        Ok((value, meter.usage()))
    }

    /// Whether the unique named import in this module proves that it brings
    /// in no macro of this name, including in test code. The same restrictions
    /// on paths and home modules apply as for [`Self::imported_value`].
    /// An unresolved name alone never establishes absence.
    ///
    /// # Errors
    /// Returns [`ResolveError::Budget`] or [`ResolveError::Storage`] when
    /// the query exhausts its work or storage.
    pub fn import_excludes_macro(
        &self,
        target: TargetId,
        module: &str,
        name: &str,
    ) -> Result<(bool, Usage), ResolveError> {
        let meter = Meter::query(&self.options);
        let value = self
            .index
            .imported_value(&self.files, target, module, name, true, &meter)?;
        Ok((value != crate::ImportedValue::Open, meter.usage()))
    }

    /// Whether every call in module item position at this crate root adds
    /// only implementations. Direct dependency exports require an unconditional
    /// definition and restricted input. Calls within impls and traits are
    /// associated items and do not declare names in the enclosing module.
    ///
    /// # Errors
    /// Returns [`ResolveError::Budget`] or [`ResolveError::Storage`] on resource refusal.
    pub fn root_calls_only_implement(
        &self,
        target: TargetId,
    ) -> Result<(bool, Usage), ResolveError> {
        let meter = Meter::query(&self.options);
        let Some(&root) = self.index.target_roots.get(target.index()) else {
            return Ok((false, meter.usage()));
        };
        let proved = self.index.only_known_macros(&self.files, root, &meter)?;
        Ok((proved, meter.usage()))
    }

    /// What a call of the macro `name` in `file` adds to its scope, when the definition that
    /// the call names is proved.
    ///
    /// `reach` is one way that a module tree reaches the file, and `scope` states where the
    /// name is looked up. A condition, a macro or an attribute that can add or remove a
    /// definition between the found one and the call leaves the answer empty. So do an import
    /// by another route, a second definition of an imported or exported name, and a definition
    /// whose own effect is unknown.
    ///
    /// # Errors
    /// Returns [`ResolveError::Budget`] or [`ResolveError::Storage`] on resource refusal.
    pub fn called_macro(
        &self,
        file: &SourceFile,
        reach: &Reach,
        name: &str,
        scope: crate::MacroScope<'_>,
    ) -> Result<(Option<&crate::MacroEffect<String>>, Usage), ResolveError> {
        let meter = Meter::query(&self.options);
        let effect = match self.files.get(&file.path) {
            Some(file) => self
                .index
                .called_macro(&self.files, file, reach, name, scope, &meter)?,
            None => None,
        };
        Ok((effect, meter.usage()))
    }

    /// Whether a path in the module `module` of `target` that starts at `name` can only start
    /// at a crate or a tool that the toolchain supplies, such as `core` or `rustfmt`.
    ///
    /// An item of the type name space, an import of another path, an `extern crate` alias or a
    /// dependency of that name makes the answer false, whatever condition is on it. So does a
    /// loaded crate of that name in any package, when a dependency of the target has no loaded
    /// package, and so do edition 2015 and a module that is not indexed.
    /// Glob imports and unexpanded macros of the module are not considered.
    #[must_use]
    pub fn name_is_unclaimed(&self, target: TargetId, module: &str, name: &str) -> bool {
        self.index.name_is_unclaimed(target, module, name)
    }

    /// [`Self::resolve_from_package_id`] in one name space.
    ///
    /// # Errors
    ///
    /// As [`Self::resolve_from_package_id`].
    pub fn resolve_from_package_id_in(
        &self,
        package: PackageId,
        module: &str,
        path: &str,
        namespace: Namespace,
    ) -> Result<Resolution, ResolveError> {
        if self.package(package).is_none() {
            return Err(ResolveError::UnknownPackageId(package));
        }
        self.index.resolve_from(
            module,
            path,
            Some(namespace),
            Some(package),
            &Meter::query(&self.options),
        )
    }

    /// Resolve a definition only through a declared, cfg-filtered locked load.
    ///
    /// Every returned definition belongs to an actual admitted package with its
    /// retained compilation context. This does not expand macros, observe a
    /// Cargo invocation or decide preferred-provider policy.
    /// Filtering selects modeled declaration headers, not function-body
    /// expressions/statements, fields or enum variants; source bytes are intact.
    ///
    /// # Errors
    /// Refuses an absent package, structural-only context or unconfigured site;
    /// missing/inactive names and ordinary resolver failures remain hard errors.
    pub fn resolve_active_from_package_id_in(
        &self,
        package: PackageId,
        module: &str,
        path: &str,
        namespace: Namespace,
    ) -> Result<Resolution, ResolveError> {
        if self.package(package).is_none() {
            return Err(ResolveError::UnknownPackageId(package));
        }
        if self
            .locked_binding(package)
            .is_none_or(|binding| binding.configurations().is_empty())
        {
            return Err(ResolveError::UnconfiguredPackage(package));
        }
        let resolved = self.resolve_from_package_id_in(package, module, path, namespace)?;
        if resolved.sites.is_empty() {
            return Err(ResolveError::NotFound(path.to_owned()));
        }
        for site in &resolved.sites {
            let valid = self
                .item(*site)
                .and_then(|item| self.target(item.target))
                .and_then(|target| {
                    self.locked_binding(target.package_id)?
                        .configuration_for(target.kind, &target.name)
                })
                .is_some();
            if !valid {
                return Err(ResolveError::UnconfiguredDefinition(*site));
            }
        }
        Ok(resolved)
    }

    /// The inherent impl blocks whose self type names no struct, enum or
    /// union the index can see, once for each module path their file is
    /// reached under, sorted by path, file and position. Their members are
    /// items marked [`SelfType::Unresolved`](crate::SelfType::Unresolved), so a
    /// consumer that needs every impl placed can refuse them.
    pub fn unresolved_impls(&self) -> impl Iterator<Item = &UnresolvedImpl> {
        self.index.unresolved.iter()
    }

    /// Every `impl` block of every target, inherent and of a trait alike, once
    /// for each module path its file is reached under, in file order: sorted
    /// by file, the byte offset where the block starts, module path and
    /// target. A block's [`ImplId`] is its place in this order. Each carries
    /// its span from its first attribute or the `impl` keyword to its closing
    /// brace, the module that holds it, its written self type and trait, the
    /// key of its self type (the struct, enum or union the self type path
    /// names from that module, none when it names nothing of the workspace or
    /// a type the index cannot place) and its members; a negative impl keeps
    /// its `!` in its trait path. An impl block inside a
    /// function body or any other block expression, such as
    /// `const _: () = { .. };`, is not an item of a module and is not listed,
    /// nor is one that a macro invocation would generate.
    ///
    /// ```
    /// use raf_source::{MemoryTree, Workspace};
    ///
    /// let tree = MemoryTree::from([
    ///     ("Cargo.toml", "[package]\nname = \"demo\"\nversion = \"0.1.0\"\n"),
    ///     ("src/lib.rs", "pub struct S;\nimpl S { pub fn new() {} }\nimpl Clone for S { fn clone(&self) -> S { S } }\n"),
    /// ]);
    /// let ws = Workspace::load(&tree, &["."])?;
    /// let blocks: Vec<_> = ws.impls().collect();
    /// assert_eq!(blocks.len(), 2);
    /// assert_eq!((blocks[0].line, blocks[1].line), (2, 3));
    /// let s = ws.resolve("demo::S")?.sites[0];
    /// assert!(blocks.iter().all(|block| block.self_items == [s]));
    /// assert_eq!(blocks[1].trait_path.as_deref(), Some("Clone"));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn impls(&self) -> impl Iterator<Item = &ImplBlock> {
        self.index.impl_blocks.iter()
    }

    /// The impl blocks of this file in source order, once per reading context.
    #[must_use]
    pub fn impls_in(&self, file: &RelPath) -> &[ImplBlock] {
        let blocks = &self.index.impl_blocks;
        let start = blocks.partition_point(|block| &block.file < file);
        let end = blocks.partition_point(|block| &block.file <= file);
        &blocks[start..end]
    }

    /// One impl block by id.
    #[must_use]
    pub fn impl_block(&self, id: ImplId) -> Option<&ImplBlock> {
        self.index.impl_blocks.get(id.index())
    }

    /// The items and impl blocks of every target that `roots` reach over
    /// three edges: contains (a struct, enum or union to its methods and
    /// associated items, a trait to its members, a module to its items and
    /// impl blocks, a crate root to nothing), impl-of (a struct, enum or
    /// union to the impl blocks whose self type it is, and a block to its
    /// members) and references (an item or a block to each item that a path
    /// in its own tokens names from its module). A module is opened only
    /// when it is a root or is reached by contains from one that is opened:
    /// a module that a path names reaches nothing below it.
    ///
    /// A path is an `Ident (:: Ident)*` run of the tokens that no `.`
    /// precedes, read as code of the module reads it: each proper prefix in
    /// the type name space and the whole run in each name space, each walked
    /// as the resolver walks a path, as code reads it where
    /// [`Workspace::resolve_from_in`] reads a `use` path (without the reading
    /// module's visibility, and in edition 2015 from the module), naming the
    /// sites it reaches when they are one symbol; a path that names nothing
    /// of the workspace (a local, a generic, an item of a dependency or one
    /// that a macro generates) reaches nothing. Keywords are those of the
    /// edition of the package of the reached item. A path that `Self` starts
    /// in an impl block or a trait, and a method called on `self` there,
    /// name the members of that name of the block's self type, of the block
    /// and of its trait, or of the trait. The own tokens of an item are those
    /// of its span outside the items and blocks below it; a module's are its
    /// declaration before its body. The tokens of test code are read as test
    /// code, which names the dev-dependencies too.
    ///
    /// Each reached node is listed once, with the edge it was first reached
    /// by, breadth first from the roots in the order of their nodes, so the
    /// answer does not depend on the order of `roots`. Each file is lexed
    /// once per package edition, and each path is resolved at most once for
    /// each module it is read from. What the walk holds is charged to the
    /// item-bytes budget of the load, on from what the load holds.
    ///
    /// ```
    /// use raf_source::{MemoryTree, Node, Workspace};
    ///
    /// let tree = MemoryTree::from([
    ///     ("Cargo.toml", "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"),
    ///     ("src/lib.rs", "pub fn run() { helper() }\nfn helper() {}\nfn unused() {}\n"),
    /// ]);
    /// let ws = Workspace::load(&tree, &["."])?;
    /// let site = |path: &str| ws.resolve(path).map(|found| found.sites[0]);
    /// let reached = ws.reachable(&[Node::Item(site("demo::run")?)])?;
    /// assert!(reached.contains(Node::Item(site("demo::helper")?)));
    /// assert!(!reached.contains(Node::Item(site("demo::unused")?)));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`ReachError::UnknownItem`] or [`ReachError::UnknownImpl`] for
    /// a root past the items or the impl blocks of this workspace (an id is
    /// a place, so an id of another workspace that is in range reads as the
    /// node of this one at that place), [`ReachError::Source`] when a file
    /// does not lex, which a file the load parsed does not do, when it is
    /// longer than 4 GiB, or when the thread that lexes it cannot start, and [`ReachError::Budget`] when what the
    /// walk holds passes the item-bytes budget, when the scratch of a query
    /// and the nodes that one item or block leads to pass the glob-bytes
    /// budget together, or when the walk passes the query-work limit.
    pub fn reachable(&self, roots: &[Node]) -> Result<Reachability, ReachError> {
        Ok(self.reach_walk().extend(roots)?.into_found())
    }

    /// A walk of [`Workspace::reachable`] that has reached nothing yet, to be
    /// given its roots in several steps with [`ReachWalk::extend`].
    ///
    /// A caller whose next roots depend on what the first ones reach continues
    /// one walk instead of starting another: each file is lexed and each path
    /// is resolved once for all the steps together.
    #[must_use]
    pub fn reach_walk(&self) -> ReachWalk<'_> {
        ReachWalk::new(
            &self.index,
            &self.files,
            &self.options,
            self.usage.item_bytes,
        )
    }

    /// The items that share a source item, grouped by its identity: the file
    /// and the byte offset where its span starts. A source item that several
    /// module paths reach appears as several items, and the group holds them
    /// all, sorted by path. Groups come in the order of file and offset. Crate
    /// roots represent whole files and are excluded from these source groups.
    pub fn items_by_source(&self) -> impl Iterator<Item = (&RelPath, usize, &[ItemId])> {
        self.index
            .by_source
            .iter()
            .map(|((file, offset), ids)| (file, *offset, ids.as_slice()))
    }

    /// The items that share a source item with `item`, itself included. A crate
    /// root represents a whole file rather than a source item and returns an
    /// empty slice, including when its first written item also starts at byte 0.
    #[must_use]
    pub fn same_source(&self, item: &Item) -> &[ItemId] {
        if self.index.is_root(item.id) {
            return &[];
        }
        self.index
            .by_source
            .get(&(item.file.clone(), item.span.start_byte))
            .map_or(&[][..], Vec::as_slice)
    }

    /// The public surface of a library or binary target, with the items that
    /// `#[doc(hidden)]` hides left out: see [`Workspace::exported_items_with`].
    ///
    /// ```rust
    /// use raf_source::{MemoryTree, Workspace};
    ///
    /// let tree = MemoryTree::from([
    ///     ("Cargo.toml", "[package]\nname = \"demo\"\nversion = \"0.1.0\"\n"),
    ///     ("src/lib.rs", "mod inner;\npub use inner::go as run;\npub(crate) fn helper() {}\n"),
    ///     ("src/inner.rs", "pub fn go() {}\npub fn unused() {}\n"),
    /// ]);
    /// let ws = Workspace::load(&tree, &["."])?;
    /// let lib = ws.target_ids().next().expect("the library");
    /// let exports = ws.exported_items(lib)?;
    /// let paths: Vec<(&str, &str)> = exports
    ///     .items
    ///     .iter()
    ///     .map(|export| (export.path.as_str(), ws.item(export.item).map_or("", |item| item.path.as_str())))
    ///     .collect();
    /// assert_eq!(paths, [("demo::run", "demo::inner::go")]);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// As [`Workspace::exported_items_with`].
    pub fn exported_items(&self, target: TargetId) -> Result<Exports, ExportError> {
        self.exported_items_with(target, &ExportOptions::default())
    }

    /// The public surface of a library or binary target: the items another
    /// crate can name through its crate root, each under the path it is
    /// named by, and the public re-exports that name nothing the target
    /// defines.
    ///
    /// An item is exported when a chain of `pub` declarations reaches it from
    /// the crate root: `pub` modules, and `pub use` re-exports, named or glob,
    /// renamed or not, through modules of any visibility. A `pub` item of a
    /// private module is exported only through such a re-export, and a
    /// `pub(crate)`, `pub(super)`, `pub(in path)` or private item never is,
    /// nor is one that a re-export that is not `pub` carries on the way.
    /// Test code is never exported. The members of an exported type or trait
    /// are listed under its path: each member of a trait, and each `pub`
    /// member of an inherent impl of a type; the members of trait impls are
    /// not. A binary's surface is read the same way from its crate root; no
    /// other crate can name it. A re-export of another crate, of an enum
    /// variant or of a path the index cannot follow is a
    /// [`Reexport`](crate::Reexport) and not an item, also where a `pub` glob
    /// carries it from a module it reaches.
    ///
    /// # Errors
    ///
    /// Returns [`ExportError::NotLibraryOrBinary`] for a target id that names
    /// no library or binary of the workspace, [`ExportError::Resolve`] when a
    /// public name is ambiguous, goes through a cycle of imports or reads a
    /// glob whose path names nothing in the workspace, and
    /// [`ExportError::Budget`] when what the surface holds passes the
    /// item-bytes budget left after the load, and
    /// [`ExportError::CarryBudget`], naming the re-export, when the work of
    /// deciding whether the public globs carry a re-export passes it.
    pub fn exported_items_with(
        &self,
        target: TargetId,
        options: &ExportOptions,
    ) -> Result<Exports, ExportError> {
        self.exports_after(
            target,
            options,
            Usage {
                item_bytes: self.usage.item_bytes,
                ..Usage::default()
            },
        )
        .map(|(exports, _)| exports)
    }

    pub(crate) fn exports_after(
        &self,
        target: TargetId,
        options: &ExportOptions,
        retained: Usage,
    ) -> Result<(Exports, Usage), ExportError> {
        let Some(found) = self
            .targets
            .get(target.index())
            .filter(|found| matches!(found.kind, TargetKind::Lib | TargetKind::Bin))
        else {
            return Err(ExportError::NotLibraryOrBinary(target));
        };
        let meter = Meter::resume_query(&self.options, retained);
        // The modules of the target whose own file has `#![doc(hidden)]`.
        let hidden_files: BTreeSet<&str> = self
            .files
            .values()
            .filter(|file| file.facts.doc_hidden)
            .flat_map(|file| &file.reached)
            .filter(|reach| reach.target == target)
            .map(|reach| reach.module_path.as_str())
            .collect();
        let exports = Surface::new(
            &self.index,
            target,
            &found.crate_path,
            options,
            &meter,
            &hidden_files,
        )
        .list()?;
        Ok((exports, meter.usage()))
    }

    /// The test functions: the data a caller needs to run one with
    /// `cargo test -p <package> --test <target> <name>`, `--bin <target>` or
    /// `--lib`.
    ///
    /// # Errors
    ///
    /// Returns a [`LoadError`] of kind `Internal` if a test function's path
    /// does not start with the crate path of its target, which the index
    /// guarantees it does.
    pub fn test_fns(&self) -> Result<Vec<TestFn>, LoadError> {
        self.items()
            .filter(|item| item.test == TestRole::TestFn)
            // The test harness collects no test inside a block, and the path
            // of one names no filter that cargo accepts.
            .filter(|item| !item.path.contains("::{"))
            .map(|item| test_fn_of(item, &self.targets))
            .collect()
    }
}

/// What is computed once per workspace manifest during a load.
#[derive(Default)]
struct Caches {
    workspaces: BTreeMap<RelPath, WorkspaceOf>,
    members: BTreeMap<RelPath, BTreeSet<RelPath>>,
}

/// Separate selected dependency bindings from structural reference observations.
fn binding_sets(
    binding: Option<&locked::BindingLoad<'_>>,
    bindings: Vec<LockedBinding>,
) -> (Vec<LockedBinding>, Vec<LockedBinding>) {
    if binding.is_some_and(locked::BindingLoad::structural) {
        (Vec::new(), bindings)
    } else {
        (bindings, Vec::new())
    }
}

/// Build the name selector without retaining another copy of package names.
fn package_name_index(packages: &[Package], meter: &Meter) -> Result<Vec<PackageId>, LoadError> {
    package_index_by(packages.len(), meter, |left, right| {
        packages[left.index()]
            .name
            .cmp(&packages[right.index()].name)
    })
}

fn package_directory_index(found: &[Found], meter: &Meter) -> Result<Vec<PackageId>, LoadError> {
    package_index_by(found.len(), meter, |left, right| {
        found[left.index()]
            .package
            .dir
            .cmp(&found[right.index()].package.dir)
    })
}

/// Sort borrowed package keys through native admitted identity storage.
fn package_index_by(
    len: usize,
    meter: &Meter,
    compare: impl Fn(PackageId, PackageId) -> Ordering,
) -> Result<Vec<PackageId>, LoadError> {
    let file = RelPath::root();
    meter.items(size_of::<Vec<PackageId>>(), &file, None)?;
    let mut names = Vec::new();
    let mut admission = ItemAdmission::new(meter, &file);
    Memory::new(&mut admission)
        .reserve(&mut names, len)
        .map_err(|error| admission.error(error))?;
    for index in 0..len {
        names.push(PackageId(index));
    }
    try_sort_unstable_by(&mut names, |left, right| {
        Ok::<_, Infallible>(compare(*left, *right).then_with(|| left.cmp(right)))
    })
    .unwrap_or_else(|never| match never {});
    Ok(names)
}

/// What reading a package's manifest needs: the tree, the meter of the load
/// and the directory of every package discovery found.
struct Reader<'a> {
    tree: &'a dyn Tree,
    meter: &'a Meter,
    dirs: &'a [PackageId],
    found: &'a [Found],
}

impl Reader<'_> {
    fn install_edges(
        &self,
        binding: Option<&locked::BindingLoad<'_>>,
        dependencies: &[Vec<DependencyDeclaration>],
        locked: &[LockedBinding],
        targets: &[Target],
        infos: &mut [PackageInfo],
    ) -> Result<(), LoadError> {
        if let Some(binding) = binding {
            locked::install_edges(binding, self, dependencies, locked, targets, infos)?;
        }
        Ok(())
    }
}

/// The version one package declares, as its load read it.
#[derive(Debug, Clone, PartialEq, Eq)]
enum DeclaredVersion {
    Value(String),
    Unset,
    Unresolved,
}

/// The declared version of every discovered package, in discovery order.
fn declared_versions(
    reader: &Reader<'_>,
    found: &[Found],
    caches: &mut Caches,
) -> Result<Vec<DeclaredVersion>, LoadError> {
    let mut versions = Vec::new();
    let root = RelPath::root();
    let mut admission = ItemAdmission::new(reader.meter, &root);
    Memory::new(&mut admission)
        .reserve(&mut versions, found.len())
        .map_err(|error| admission.error(error))?;
    for entry in found {
        versions.push(declared_version(
            reader,
            &entry.package,
            &entry.declared,
            caches,
        )?);
    }
    Ok(versions)
}

/// Read a package's declared version under the load's item allowance.
fn declared_version(
    reader: &Reader<'_>,
    package: &Package,
    declared: &PackageDecl,
    caches: &mut Caches,
) -> Result<DeclaredVersion, LoadError> {
    let version = match &declared.version {
        VersionDecl::Explicit(version) => version.clone(),
        VersionDecl::Unset => return Ok(DeclaredVersion::Unset),
        VersionDecl::Inherited => match workspace_of(reader, &package.dir, caches)? {
            WorkspaceOf::Member {
                version: Some(version),
                ..
            } => version.as_str().to_owned(),
            _ => return Ok(DeclaredVersion::Unresolved),
        },
    };
    reader.meter.items(
        version.len().saturating_add(size_of::<DeclaredVersion>()),
        &package.manifest,
        None,
    )?;
    Ok(DeclaredVersion::Value(version))
}

/// The nearest workspace manifest above a package, as far as the package can
/// inherit from it.
#[derive(Debug, Clone, PartialEq, Eq)]
enum WorkspaceOf {
    /// The package is a member of the workspace in `dir`.
    Member {
        dir: RelPath,
        /// `[workspace.package] edition`, if it is set.
        edition: Option<u16>,
        version: Option<Rc<String>>,
        /// `[workspace.dependencies]`.
        dependencies: Rc<BTreeMap<String, WorkspaceDependency>>,
    },
    /// The nearest workspace manifest does not have the package as a member.
    NotMember(RelPath),
    /// There is no workspace manifest above the package.
    Absent,
}

fn manifest_error(path: &RelPath, key: &str, message: String) -> LoadError {
    LoadError::new(
        path,
        None,
        LoadErrorKind::Manifest {
            message,
            source: None,
        },
    )
    .reached_by(&Origin::ManifestKey {
        key: key.to_owned(),
    })
}

/// The workspace that a package directory belongs to, found the way cargo finds it: the
/// one that `package.workspace` names, or else the nearest manifest at or above the package
/// that has a `[workspace]` table, by walking up through the ancestors within the tree. A missing ancestor
/// manifest is skipped; one that cannot be read or parsed is an error. The
/// manifest is not added to the packages that discovery found.
fn workspace_of(
    reader: &Reader<'_>,
    dir: &RelPath,
    caches: &mut Caches,
) -> Result<WorkspaceOf, LoadError> {
    let (tree, meter) = (reader.tree, reader.meter);
    if let Some(known) = caches.workspaces.get(dir) {
        return Ok(known.clone());
    }
    let origin = Origin::Discovery;
    let mut at = Some(dir.clone());
    let mut found = WorkspaceOf::Absent;
    // The manifest whose `package.workspace` names the directory to read next.
    let mut declaring = None;
    while let Some(current) = at {
        let path = current
            .join("Cargo.toml")
            .map_err(|error| LoadError::tree(&current, None, &origin, error.into()))?;
        let present = tree
            .entry(&path)
            .map_err(|error| LoadError::tree(&path, None, &origin, error))?;
        if present.is_some() {
            let text = tree
                .read(&path, meter.options().max_file_bytes)
                .map_err(|error| LoadError::tree(&path, None, &origin, error))?;
            meter
                .read(&path, &text)
                .map_err(|error| error.reached_by(&origin))?;
            let parsed = manifest::parse(&text).map_err(|problem| {
                let origin = problem
                    .key
                    .map_or(Origin::Discovery, |key| Origin::ManifestKey { key });
                LoadError::new(
                    &path,
                    None,
                    LoadErrorKind::Manifest {
                        message: problem.message,
                        source: problem.source,
                    },
                )
                .reached_by(&origin)
            })?;
            if parsed.has_workspace {
                let set = match caches.members.entry(current.clone()) {
                    std::collections::btree_map::Entry::Occupied(known) => known.into_mut(),
                    std::collections::btree_map::Entry::Vacant(slot) => {
                        slot.insert(members(tree, meter, &current, &path, &parsed)?)
                    }
                };
                found = if set.contains(dir) {
                    let version = parsed
                        .workspace_version
                        .map(|version| {
                            meter.items(
                                version
                                    .len()
                                    .saturating_add(size_of::<String>())
                                    .saturating_add(2 * size_of::<usize>()),
                                &path,
                                None,
                            )?;
                            Ok::<_, LoadError>(Rc::new(version))
                        })
                        .transpose()?;
                    WorkspaceOf::Member {
                        dir: current,
                        edition: parsed.workspace_edition,
                        version,
                        dependencies: Rc::new(parsed.workspace_dependencies),
                    }
                } else {
                    WorkspaceOf::NotMember(path)
                };
                break;
            }
            if declaring.is_none()
                && current == *dir
                && let Some(workspace) = &parsed.package_workspace
            {
                let root = dir.join(workspace).map_err(|error| {
                    manifest_error(&path, "package.workspace", error.to_string())
                })?;
                let root = tidy(tree, &root)
                    .map_err(|error| LoadError::tree(&path, None, &origin, error))?;
                (at, declaring) = (Some(root), Some(path));
                continue;
            }
        }
        if let Some(declaring) = declaring {
            return Err(manifest_error(
                &declaring,
                "package.workspace",
                format!(
                    "must name a directory whose Cargo.toml has a [workspace] table; it names {current}"
                ),
            ));
        }
        at = current.parent();
    }
    caches.workspaces.insert(dir.clone(), found.clone());
    Ok(found)
}

/// What the index needs to know about a package's manifest.
///
/// # Errors
///
/// Returns a manifest error naming `package.edition` when the package inherits
/// its edition and the nearest workspace manifest above it does not have the
/// package as a member or does not set an edition, which cargo rejects as well,
/// and one naming a dependency whose `path` cannot be a path here.
fn package_info(
    reader: &Reader<'_>,
    package: &Package,
    declared: &PackageDecl,
    manifest: &Manifest,
    caches: &mut Caches,
) -> Result<PackageInfo, LoadError> {
    let edition = match &declared.edition {
        EditionDecl::Explicit(edition) => *edition,
        EditionDecl::Unset => 2015,
        EditionDecl::Inherited => match workspace_of(reader, &package.dir, caches)? {
            WorkspaceOf::Member {
                edition: Some(edition),
                ..
            } => edition,
            WorkspaceOf::Member { edition: None, .. } | WorkspaceOf::Absent => {
                return Err(manifest_error(
                        &package.manifest,
                        "package.edition",
                        "`edition.workspace = true` but no `[workspace.package] edition` is set by the nearest workspace manifest above the package"
                            .to_owned(),
                    ));
            }
            WorkspaceOf::NotMember(workspace) => {
                return Err(manifest_error(
                    &package.manifest,
                    "package.edition",
                    format!(
                        "`edition.workspace = true` but the package is not a member of the workspace {workspace} (it is not listed in `workspace.members`, or is excluded)"
                    ),
                ));
            }
        },
    };
    let mut dependencies = Vec::new();
    for dependency in &manifest.dependencies {
        dependencies.push(dependency_info(reader, package, dependency, caches)?);
    }
    Ok(PackageInfo {
        configured: false,
        edition,
        dependencies,
    })
}

/// Retain package and inherited declarations under the original item allowance.
/// Membership and inherited keys have already been checked by `package_info`.
fn dependency_declarations(
    reader: &Reader<'_>,
    package: &Package,
    manifest: &Manifest,
    caches: &mut Caches,
) -> Result<Vec<DependencyDeclaration>, LoadError> {
    let mut declarations = Vec::new();
    let mut admission = ItemAdmission::new(reader.meter, &package.manifest);
    Memory::new(&mut admission)
        .reserve(&mut declarations, manifest.dependencies.len())
        .map_err(|error| admission.error(error))?;
    for dependency in &manifest.dependencies {
        let inherited = if dependency.declaration.specification.workspace {
            // package_info has already validated membership and the inherited key.
            let WorkspaceOf::Member {
                dir, dependencies, ..
            } = workspace_of(reader, &package.dir, caches)?
            else {
                return Err(internal(
                    &package.manifest,
                    None,
                    "validated workspace dependency lost its workspace".to_owned(),
                ));
            };
            let entry = dependencies.get(&dependency.name).ok_or_else(|| {
                internal(
                    &package.manifest,
                    None,
                    "validated workspace dependency lost its declaration".to_owned(),
                )
            })?;
            let manifest = dir
                .join("Cargo.toml")
                .map_err(|error| internal(&package.manifest, None, error.to_string()))?;
            reader.meter.items(
                manifest
                    .as_str()
                    .len()
                    .saturating_add(entry.specification.heap_bytes()),
                &package.manifest,
                None,
            )?;
            Some(InheritedDependency {
                manifest,
                specification: entry.specification.clone(),
            })
        } else {
            None
        };
        let original = &dependency.declaration;
        let bytes = original
            .key
            .len()
            .saturating_add(original.name.len())
            .saturating_add(original.condition.as_ref().map_or(0, String::len))
            .saturating_add(original.specification.heap_bytes());
        reader.meter.items(bytes, &package.manifest, None)?;
        let mut declaration = original.clone();
        declaration.inherited = inherited;
        declarations.push(declaration);
    }
    Ok(declarations)
}

/// What the extern prelude needs, including an inherited path's workspace base.
/// Refuses invalid inheritance and malformed paths; external sources remain
/// unbound until a verified lock/source join supplies their package identity.
fn dependency_info(
    reader: &Reader<'_>,
    package: &Package,
    dependency: &Dependency,
    caches: &mut Caches,
) -> Result<DependencyInfo, LoadError> {
    let mut renamed = dependency.package.is_some();
    let mut requested = dependency
        .package
        .as_ref()
        .unwrap_or(&dependency.name)
        .clone();
    let place = match &dependency.path {
        None => None,
        Some(PathSource::Own(path)) => Some((package.dir.clone(), path.clone())),
        Some(PathSource::Workspace(name)) => match workspace_of(reader, &package.dir, caches)? {
            WorkspaceOf::Member {
                dir, dependencies, ..
            } => {
                let Some(entry) = dependencies.get(name) else {
                    return Err(manifest_error(
                        &package.manifest,
                        &dependency.key,
                        format!(
                            "`workspace = true` but the workspace in {dir} has no `[workspace.dependencies]` entry `{name}`"
                        ),
                    ));
                };
                renamed |= entry.package.is_some();
                requested.clone_from(entry.package.as_ref().unwrap_or(name));
                entry.path.clone().map(|path| (dir, path))
            }
            WorkspaceOf::NotMember(workspace) => {
                return Err(manifest_error(
                    &package.manifest,
                    &dependency.key,
                    format!(
                        "`workspace = true` but the package is not a member of the workspace {workspace} (it is not listed in `workspace.members`, or is excluded)"
                    ),
                ));
            }
            WorkspaceOf::Absent => {
                return Err(manifest_error(
                    &package.manifest,
                    &dependency.key,
                    "`workspace = true` but there is no workspace manifest above the package"
                        .to_owned(),
                ));
            }
        },
    };
    let named = match place {
        None => None,
        Some((base, relative)) => match base.join(&relative) {
            Ok(joined) => {
                let target = tidy(reader.tree, &joined).map_err(|error| {
                    LoadError::tree(&package.manifest, None, &Origin::Discovery, error)
                })?;
                let matching = try_equal_range_by(reader.dirs, |id| {
                    Ok::<_, Infallible>(reader.found[id.index()].package.dir.cmp(&target))
                })
                .unwrap_or_else(|never| match never {});
                reader
                    .dirs
                    .get(matching.start)
                    .copied()
                    .filter(|_| !matching.is_empty())
                    // Cargo takes the package with the requested name. Another package in
                    // the directory shows that a patch supplies the dependency.
                    .filter(|id| reader.found[id.index()].package.name == requested)
            }
            // A path that leaves the tree, or is absolute, names no package
            // of the workspace.
            Err(PathError::AboveRoot { .. } | PathError::Absolute { .. }) => None,
            Err(other) => {
                return Err(manifest_error(
                    &package.manifest,
                    &dependency.key,
                    other.to_string(),
                ));
            }
        },
    };
    Ok(DependencyInfo {
        kind: dependency.kind,
        name: dependency.name.replace('-', "_"),
        renamed,
        package: named,
        active_targets: None,
    })
}

fn source_files(
    visited: BTreeMap<RelPath, Visited>,
    targets: &[Target],
) -> Result<BTreeMap<RelPath, SourceFile>, LoadError> {
    visited
        .into_iter()
        .map(|(path, visited)| source_file(&path, visited, targets).map(|file| (path, file)))
        .collect()
}

fn selected_targets(
    derived: Vec<(&RelPath, crate::target::Derived)>,
) -> Result<(Vec<Target>, Vec<Origin>), LoadError> {
    check_crate_paths(&derived)?;
    Ok(derived
        .into_iter()
        .map(|(_, item)| (item.target, item.origin))
        .unzip())
}

fn configure_targets(
    reader: &Reader<'_>,
    dependencies: &[Vec<DependencyDeclaration>],
    binding: Option<&locked::BindingLoad<'_>>,
    locked: &mut [LockedBinding],
    infos: &mut [PackageInfo],
    derived: &mut Vec<(&RelPath, crate::target::Derived)>,
    syntax: SyntaxLoad<'_>,
) -> Result<Option<crate::ActiveConfiguration>, LoadError> {
    if matches!(syntax, SyntaxLoad::ShippingMembers) {
        derived.retain(|(_, entry)| entry.target.shipping);
    }
    if let Some(binding) = binding
        && locked::configure(binding, reader.found, dependencies, locked, reader.meter)?
    {
        locked::select_targets(locked, derived, reader.meter)?;
    }
    syntax
        .declared()
        .map(|configuration| {
            selected::configure(reader, dependencies, infos, derived, configuration)
        })
        .transpose()
}

fn walk_source_syntax(
    tree: &dyn Tree,
    targets: &[Target],
    origins: &[Origin],
    bindings: &[LockedBinding],
    selected: Option<&crate::ActiveConfiguration>,
    meter: &Meter,
    syntax: SyntaxLoad<'_>,
) -> Result<SourceWalk, LoadError> {
    #[cfg(target_os = "linux")]
    if let Some((parallel, configurations)) = match syntax {
        SyntaxLoad::ConfiguredParallel(_, parallel) => {
            let active = selected.ok_or_else(|| {
                internal(
                    &RelPath::root(),
                    None,
                    "parallel target configuration was not admitted".to_owned(),
                )
            })?;
            Some((
                parallel,
                crate::parse::parallel::ExtractionConfigurations::Selected(active),
            ))
        }
        SyntaxLoad::LockedParallel(parallel) => Some((
            parallel,
            crate::parse::parallel::ExtractionConfigurations::Locked(bindings),
        )),
        _ => None,
    } {
        let resources = crate::parse::parallel::Resources::new(parallel)?;
        return std::thread::scope(|scope| {
            let parser = crate::parse::parallel::Executor::new(
                scope,
                &resources,
                parallel,
                Some((meter.options(), configurations)),
            )?;
            let walked = walk_sources(
                tree,
                targets,
                origins,
                bindings,
                selected,
                meter,
                Some(&parser),
            );
            let parallel_usage = Some(parser.finish());
            walked.map(|walked| SourceWalk {
                walked,
                parallel_usage,
            })
        });
    }
    let parser = match syntax {
        SyntaxLoad::Ordinary(parser) => parser,
        _ => None,
    };
    let walked = walk_sources(tree, targets, origins, bindings, selected, meter, parser)?;
    Ok(SourceWalk {
        walked,
        #[cfg(target_os = "linux")]
        parallel_usage: None,
    })
}

/// The target roots that are read ahead of the walk.
#[cfg(target_os = "linux")]
#[derive(Default)]
struct RootsAhead {
    /// The first target whose root is not yet inspected.
    next: usize,
    /// The last inspected target whose root declares modules in files.
    with_modules: Option<usize>,
}

#[cfg(target_os = "linux")]
impl RootsAhead {
    /// Read roots ahead before the walk of target `index`.
    ///
    /// A root keeps its slot until the walk reaches it, so roots of later targets
    /// would hold every slot while the modules of a large target are read. No root
    /// is read past one that declares modules until the walk of that target ends.
    fn advance(
        &mut self,
        walker: &Walker<'_>,
        parser: &dyn crate::parse::Parser,
        targets: &[Target],
        index: usize,
    ) {
        if self.next <= index {
            self.next = index;
            // The walk reads this root now, so reading it ahead gains nothing
            // when no other file can be read beside it.
            if parser.has_capacity() {
                self.inspect(walker, Candidate::NextRoot(&targets[index].root));
            } else {
                self.next += 1;
            }
        }
        while self.with_modules.is_none_or(|target| target < index)
            && parser.has_capacity()
            && let Some(target) = targets.get(self.next)
        {
            self.inspect(walker, Candidate::LaterRoot(&target.root));
        }
    }

    fn inspect(&mut self, walker: &Walker<'_>, root: Candidate<'_>) {
        if walker.speculate(root) == Inspected::DeclaresModules {
            self.with_modules = Some(self.next);
        }
        self.next += 1;
    }
}

fn walk_sources(
    tree: &dyn Tree,
    targets: &[Target],
    origins: &[Origin],
    bindings: &[LockedBinding],
    selected: Option<&crate::ActiveConfiguration>,
    meter: &Meter,
    parser: Option<&dyn crate::parse::Parser>,
) -> Result<Walked, LoadError> {
    let mut walker = Walker::with_parser(tree, meter, parser);
    #[cfg(target_os = "linux")]
    let mut roots = RootsAhead::default();
    for (index, (target, origin)) in targets.iter().zip(origins).enumerate() {
        #[cfg(target_os = "linux")]
        if let Some(parser) = parser {
            roots.advance(&walker, parser, targets, index);
        }
        let locked = bindings
            .get(target.package_id.index())
            .map(|proof| {
                proof.admitted_configuration_for_under(
                    target.kind,
                    &target.name,
                    meter,
                    &target.root,
                )
            })
            .transpose()?
            .flatten();
        let configuration = selected
            .map(|active| WalkConfiguration {
                package: target.package_id,
                active,
                #[cfg(target_os = "linux")]
                key: ConfigurationKey::Selected,
            })
            .or_else(|| {
                locked.map(|configuration| WalkConfiguration {
                    package: target.package_id,
                    active: configuration.active,
                    #[cfg(target_os = "linux")]
                    key: ConfigurationKey::Locked(target.package_id, configuration.ordinal),
                })
            });
        walker.configure(configuration);
        walker.root(TargetId(index), &target.root, &target.crate_path, origin)?;
    }
    walker.finish()
}

fn internal(file: &RelPath, line: Option<usize>, what: String) -> LoadError {
    LoadError::new(file, line, LoadErrorKind::Internal { what })
}

/// The cargo selection data of one test function.
fn test_fn_of(item: &Item, targets: &[Target]) -> Result<TestFn, LoadError> {
    let target = targets.get(item.target.index()).ok_or_else(|| {
        internal(
            &item.file,
            Some(item.name_line),
            format!(
                "the target {} of `{}` does not exist",
                item.target.index(),
                item.path
            ),
        )
    })?;
    let name = item
        .path
        .strip_prefix(&target.crate_path)
        .and_then(|rest| rest.strip_prefix("::"))
        .ok_or_else(|| {
            internal(
                &item.file,
                Some(item.name_line),
                format!(
                    "the path `{}` does not start with the crate path `{}`",
                    item.path, target.crate_path
                ),
            )
        })?;
    Ok(TestFn {
        id: item.id,
        package: target.package.clone(),
        kind: target.kind,
        target: target.name.clone(),
        name: name.to_owned(),
    })
}

/// A parsed file and the ways it was reached, as a source file.
fn source_file(
    path: &RelPath,
    visited: Visited,
    targets: &[Target],
) -> Result<SourceFile, LoadError> {
    let target_of = |reach: &Reach| {
        targets.get(reach.target.index()).ok_or_else(|| {
            internal(
                path,
                None,
                format!(
                    "the target {} of a module path does not exist",
                    reach.target.index()
                ),
            )
        })
    };
    let Some(first) = visited.reached.first() else {
        return Err(internal(
            path,
            None,
            "a loaded file has no module path".to_owned(),
        ));
    };
    let package = target_of(first)?.package.clone();
    let mut shipping = false;
    let mut test = true;
    for reach in &visited.reached {
        let target = target_of(reach)?;
        if !reach.test {
            test = false;
            shipping |= target.shipping;
        }
    }
    let parsed = Rc::unwrap_or_clone(visited.parsed);
    Ok(SourceFile {
        path: path.clone(),
        package,
        shipping,
        test,
        text: parsed.text,
        facts: parsed.facts,
        reached: visited.reached,
    })
}

/// A function marked `#[test]`, with what cargo needs to select it.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct TestFn {
    /// The item.
    pub id: ItemId,
    /// The package name (`-p`).
    pub package: String,
    /// The kind of the target that holds it: `Test` for `--test`, `Bin` for
    /// `--bin`, `Lib` for `--lib`.
    pub kind: TargetKind,
    /// The Cargo name of the target.
    pub target: String,
    /// The path of the function inside its crate, such as `inner::case`.
    pub name: String,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::budget::Budget;
    use crate::tree::MemoryTree;

    #[test]
    #[cfg_attr(
        test,
        expect(
            clippy::expect_used,
            reason = "fixture prerequisites and required observations carry their assertion messages"
        )
    )]
    fn native_package_name_index_keeps_identity_and_enforces_its_exact_grant() {
        let packages: Vec<_> = (0..24)
            .map(|index| Package {
                name: format!("package-{:02}", 23 - index),
                manifest: RelPath::new(&format!("p{index}/Cargo.toml")).expect("manifest"),
                dir: RelPath::new(&format!("p{index}")).expect("directory"),
            })
            .collect();
        let meter = Meter::new(&LoadOptions::default());
        let names = package_name_index(&packages, &meter).expect("native index");
        assert_eq!(names, (0..24).rev().map(PackageId).collect::<Vec<_>>());
        let charged = meter.usage().item_bytes;
        let exact = Meter::new(&LoadOptions {
            max_item_bytes: charged,
            ..LoadOptions::default()
        });
        assert_eq!(
            package_name_index(&packages, &exact).expect("exact grant"),
            names
        );
        let insufficient = Meter::new(&LoadOptions {
            max_item_bytes: charged - 1,
            ..LoadOptions::default()
        });
        let error = package_name_index(&packages, &insufficient).expect_err("one byte short");
        assert!(matches!(error.kind, LoadErrorKind::Budget {
            budget: Budget::ItemBytes,
            limit,
        } if limit == charged - 1));
        assert_eq!(error.file, RelPath::root());
    }

    #[test]
    #[cfg_attr(
        test,
        expect(
            clippy::expect_used,
            reason = "fixture prerequisites and required observations carry their assertion messages"
        )
    )]
    fn a_test_function_whose_path_leaves_its_crate_path_is_a_typed_error() {
        let tree = MemoryTree::from([
            ("Cargo.toml", "[package]\nname = \"demo\"\n"),
            ("src/lib.rs", "#[test]\nfn case() {}\n"),
        ]);
        let ws = Workspace::load(&tree, &["."]).expect("loads");
        let fns = ws.test_fns().expect("the invariant holds");
        assert_eq!(fns.len(), 1);
        let mut item = ws.item(fns[0].id).expect("item").clone();
        assert!(test_fn_of(&item, &ws.targets).is_ok());
        item.path = "other::case".into();
        let error = test_fn_of(&item, &ws.targets).expect_err("the path leaves the crate");
        assert!(
            matches!(error.kind, LoadErrorKind::Internal { .. }),
            "{error}"
        );
        assert_eq!(error.line, Some(2));
        item.path = "demo::case".into();
        item.target = TargetId(9);
        assert!(test_fn_of(&item, &ws.targets).is_err());
    }
}
