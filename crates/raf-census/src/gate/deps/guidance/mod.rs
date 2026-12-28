// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! Guidance comes only from direct dependencies. Discovery grants no installation authority.

mod documents;
mod install;

use super::{Result, invalid, path, tree_error};
use crate::ArchiveCache;
use crate::gate::registry::{effective, selected_edges};
use raf_source::{
    CommittedGitTree, DiskTree, LoadOptions, LockedCatalog, LockedPackage, LockedPackageId,
    LockedSourceKind, MemberDependencies, RegistryArchiveTree, RelPath, Tree, Workspace,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::PathBuf,
};

/// Host grants for locating already available packages. No network access is needed.
#[derive(Default, Debug)]
pub struct GuidanceSources {
    /// Cargo registry archive cache. When omitted, use Cargo home.
    pub cache: Option<ArchiveCache>,
    /// Local Git repositories by exact locked repository URL.
    pub git: BTreeMap<String, PathBuf>,
    /// Explicit package directories for local dependencies outside the workspace.
    pub local: BTreeMap<String, PathBuf>,
}

#[derive(Default, Debug)]
struct Usage {
    owners: BTreeSet<String>,
    aliases: BTreeMap<RelPath, BTreeSet<String>>,
}

#[derive(Debug)]
struct Guide {
    package: String,
    version: String,
    location: String,
    name: Option<String>,
    summary: String,
    body: String,
    references: BTreeMap<String, String>,
    usage: LockedPackageId,
}

/// The available Markdown guides and skills for a single locked workspace.
#[derive(Default, Debug)]
pub struct CrateGuidance {
    guides: BTreeMap<String, Guide>,
    uses: BTreeMap<LockedPackageId, Usage>,
    bytes: usize,
    members: BTreeSet<RelPath>,
}

impl CrateGuidance {
    /// Read the direct lock edges of each member, optionally selecting one dependency.
    /// Only manifests, lock records and documents are inspected.
    ///
    /// ```
    /// use raf_census::{CrateGuidance, GuidanceSources};
    /// use raf_source::MemoryTree;
    /// let tree = MemoryTree::from([
    ///     ("Cargo.toml", "[package]\nname='app'\nversion='1.0.0'\n[workspace]"),
    ///     ("Cargo.lock", "version=4\n[[package]]\nname='app'\nversion='1.0.0'"),
    /// ]);
    /// let guides = CrateGuidance::discover(&tree, &GuidanceSources::default(), None)?;
    /// assert!(guides.open("absent", None).is_err());
    /// # Ok::<(), raf_census::Error>(())
    /// ```
    ///
    /// # Errors
    /// Refuses unreadable or ambiguous sources, absent lock data, malformed guidance
    /// and resource limits. Supply local grants for external paths and Git repositories.
    pub fn discover(
        tree: &dyn Tree,
        sources: &GuidanceSources,
        dependency: Option<&str>,
    ) -> Result<Self> {
        let result = Self::load(tree, sources, |name| dependency.is_none_or(|n| n == name))?;
        if let Some(name) = dependency
            && result.uses.is_empty()
        {
            return Err(invalid(format!("no direct locked dependency named {name}")));
        }
        Ok(result)
    }

    fn load(
        tree: &dyn Tree,
        sources: &GuidanceSources,
        selected: impl Fn(&str) -> bool,
    ) -> Result<Self> {
        let options = LoadOptions::default();
        let catalog = LockedCatalog::load(tree, &path("Cargo.lock")?, &options)?;
        let members = Workspace::member_dependencies(tree, &RelPath::root(), &options)?;
        let mut result = Self::default();
        let patches = super::freshness::patches(tree, &RelPath::root())?;
        for member in &members {
            result.direct(&catalog, member, &selected, &patches, &options)?;
        }
        for id in result.uses.keys().copied().collect::<Vec<_>>() {
            let row = catalog
                .package(id)
                .ok_or_else(|| invalid("unknown dependency row"))?;
            let Some(source) = row.source() else {
                if let Some(dir) = sources.local.get(row.name()) {
                    let local = DiskTree::new(dir).map_err(|e| tree_error(&RelPath::root(), e))?;
                    let root = package_dir(
                        row,
                        &Workspace::member_dependencies(&local, &RelPath::root(), &options)?,
                    )?;
                    result.inspect(&local, &root, row, "local")?;
                } else {
                    let root = package_dir(row, &members)?;
                    result.inspect(tree, &root, row, &format!("workspace/{root}"))?;
                }
                continue;
            };
            match source.kind() {
                LockedSourceKind::Registry | LockedSourceKind::SparseRegistry => {
                    let fallback;
                    let cache = if let Some(cache) = &sources.cache {
                        cache
                    } else {
                        fallback = ArchiveCache::cargo_home()?;
                        &fallback
                    };
                    let checksum = row
                        .checksum()
                        .ok_or_else(|| invalid("missing archive checksum"))?;
                    let bytes =
                        cache.read(row.name(), row.version(), options.max_total_bytes, checksum)?;
                    let archive = RegistryArchiveTree::from_bytes(&catalog, id, &bytes, &options)?;
                    let identity =
                        format!("{}@{}", source.repository(), thin_rust_hex::Lower(checksum));
                    result.inspect(&archive, &RelPath::root(), row, &identity)?;
                }
                LockedSourceKind::Git => {
                    let repo = source.repository();
                    let dir = sources.git.get(repo).ok_or_else(|| {
                        invalid(format!("grant --git {repo}=PATH for {}", row.name()))
                    })?;
                    let git = CommittedGitTree::open(&catalog, id, dir, &options)?;
                    let root = package_dir(
                        row,
                        &Workspace::member_dependencies(&git, &RelPath::root(), &options)?,
                    )?;
                    let commit = source
                        .revision()
                        .ok_or_else(|| invalid("missing Git revision"))?;
                    result.inspect(&git, &root, row, &format!("{repo}@{commit}/{root}"))?;
                }
                _ => {
                    return Err(invalid(format!(
                        "unsupported guidance source for {}",
                        row.name()
                    )));
                }
            }
        }
        Ok(result)
    }

    fn direct(
        &mut self,
        catalog: &LockedCatalog,
        member: &MemberDependencies,
        selected: &impl Fn(&str) -> bool,
        patches: &[raf_source::DependencySpec],
        options: &LoadOptions,
    ) -> Result<()> {
        let owner = member.package.name.as_str();
        let row = catalog
            .packages()
            .find(|r| r.source().is_none() && r.name() == owner && r.version() == member.version)
            .ok_or_else(|| invalid(format!("refresh Cargo.lock for {owner}")))?;
        self.members.insert(member.package.dir.clone());
        let declarations = member
            .dependencies
            .iter()
            .filter(|d| selected(effective(d).package.as_deref().unwrap_or(&d.name)));
        for (dep, id) in selected_edges(catalog, row.id(), declarations, options, patches)? {
            let usage = self.uses.entry(id).or_default();
            usage.owners.insert(owner.into());
            usage
                .aliases
                .entry(member.package.dir.clone())
                .or_default()
                .insert(dep.name.replace('-', "_"));
        }
        Ok(())
    }
}

fn package_dir(row: &LockedPackage, members: &[MemberDependencies]) -> Result<RelPath> {
    let mut found = members
        .iter()
        .filter(|m| m.package.name == row.name() && m.version == row.version());
    found
        .next()
        .filter(|_| found.next().is_none())
        .map(|m| m.package.dir.clone())
        .ok_or_else(|| {
            invalid(format!(
                "locate exactly one {} {} package, grant external paths with --local {}=PATH",
                row.name(),
                row.version(),
                row.name()
            ))
        })
}
