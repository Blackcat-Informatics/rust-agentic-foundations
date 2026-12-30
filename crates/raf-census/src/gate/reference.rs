// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! Reference-only package collection and cross-boundary evidence.

pub(super) mod acquire;
pub(super) mod external;
mod witness;
pub use acquire::ReferenceRoot;
pub use external::ExternalReference;

use crate::{
    Census, Error, Fingerprint, IndexUnit, JobReport, Ledger, MatchClass, ReferenceSource, Unit,
};
use purrdf_jsonschema::ecma::MatchLimits;
use purrdf_lex::allocation::{Memory, OrderedTable, Resident};
use raf_source::{
    LockedCatalog, LockedGitReference, LockedPackage, LockedSourceKind, PackageId,
    ReferenceObservation, Workspace,
};
use std::collections::{BTreeMap, BTreeSet};

pub(super) struct ReferencePackage<'a> {
    workspace: &'a Workspace,
    package: PackageId,
    source: ReferenceSource,
    pub(super) units: Vec<Unit>,
}

impl<'a> ReferencePackage<'a> {
    fn locked(
        workspace: &'a Workspace,
        package: PackageId,
        row: &LockedPackage,
        ledger: &Ledger,
    ) -> Result<Self, Error> {
        let manifest = &workspace
            .package(package)
            .ok_or_else(|| refusal("reference package is absent from its observation"))?
            .manifest;
        Self::collect(workspace, package, receipt(row, manifest.as_str()), ledger)
    }

    fn collect(
        workspace: &'a Workspace,
        package: PackageId,
        source: ReferenceSource,
        ledger: &Ledger,
    ) -> Result<Self, Error> {
        let identity = source.identity()?;
        let mut units = crate::units::collect_packages(
            workspace,
            ledger.options(),
            &BTreeSet::from([package]),
        )?;
        for unit in &mut units {
            unit.file = format!(
                "reference:{}/{}",
                crate::report::mint::part(&identity),
                unit.file
            );
        }
        Ok(Self {
            workspace,
            package,
            source,
            units,
        })
    }
}

pub(super) struct References<'a> {
    packages: Vec<ReferencePackage<'a>>,
    pub(super) consumers: BTreeSet<PackageId>,
    /// The concrete package names that the ledger's selectors resolved to.
    pub(super) names: Vec<String>,
}

pub(super) fn refusal(message: impl Into<String>) -> Error {
    Error::Options(format!("reference scan: {}", message.into()))
}

/// Keeps the load failure of a reference as the cause of the refusal.
pub(super) fn unloaded(reference: impl std::fmt::Display, source: raf_source::LoadError) -> Error {
    Error::Reference {
        reference: format!("reference scan: {reference}"),
        source: Box::new(source),
    }
}

pub(super) fn receipt(row: &LockedPackage, manifest: &str) -> ReferenceSource {
    let source = row.source();
    let source_kind = source.map_or("local", |source| match source.kind() {
        LockedSourceKind::Git => "git",
        LockedSourceKind::Registry => "registry",
        LockedSourceKind::SparseRegistry => "sparse",
        LockedSourceKind::Path => "path",
        LockedSourceKind::LocalRegistry => "local-registry",
        LockedSourceKind::Directory => "directory",
    });
    let selector = match source.and_then(|source| source.reference()) {
        Some(LockedGitReference::Branch(text)) => format!("branch:{text}"),
        Some(LockedGitReference::Tag(text)) => format!("tag:{text}"),
        Some(LockedGitReference::Revision(text)) => format!("rev:{text}"),
        Some(LockedGitReference::DefaultBranch) | None => String::new(),
    };
    ReferenceSource {
        package: row.name().into(),
        version: row.version().into(),
        source_kind: source_kind.into(),
        repository: source.map_or("", |source| source.repository()).into(),
        selector,
        revision: source
            .and_then(|source| source.revision())
            .unwrap_or("")
            .into(),
        manifest: manifest.into(),
        checksum: row
            .checksum()
            .map_or_else(String::new, |bytes| thin_rust_hex::encode(bytes)),
        observation: if source_kind == "git" {
            "committed-git"
        } else {
            "contained-tree"
        }
        .into(),
    }
}

// Reference navigation accepts both source roles. Provider validation continues
// to require locked_binding alone; a structural row cannot supply that proof.
fn reference_row(workspace: &Workspace, package: PackageId) -> Option<raf_source::LockedPackageId> {
    workspace
        .reference_binding(package)
        .map(|binding| binding.row())
        .or_else(|| {
            workspace
                .locked_binding(package)
                .map(raf_source::LockedBinding::row)
        })
}

/// The lock rows of the first-party packages, which a family never selects.
fn member_rows(
    workspace: &Workspace,
    owners: &[(PackageId, ReferenceObservation)],
) -> BTreeSet<raf_source::LockedPackageId> {
    workspace
        .package_ids()
        .filter(|package| {
            workspace.package(*package).is_some_and(|package| {
                package.manifest.authority() == raf_source::SourceAuthorityId::FIRST_PARTY
            })
        })
        .filter_map(|package| reference_row(workspace, package))
        .chain(owners.iter().map(|(_, input)| input.row()))
        .collect()
}

/// One reference selection: a package name, and for a family match the lock
/// row that the family chose.
pub(super) struct Selected {
    pub(super) name: String,
    /// `Some` for a family match; `None` for an exact name, which selects by
    /// name and keeps its own absent and ambiguous refusals.
    pub(super) row: Option<raf_source::LockedPackageId>,
}

/// Resolves the ledger's reference selectors over the reachable lock rows.
///
/// An exact name passes through unchanged and may name a workspace member. A
/// family selector chooses every reachable locked row it names except the
/// `members` rows, so a member and an external package of the same name stay
/// distinct, and refuses when it chooses none. A name with two reachable
/// non-member rows is ambiguous and refuses. The result is sorted by name and
/// holds each name once, however many selectors name it. `charge` meters each
/// comparison.
fn select(
    selectors: &[String],
    catalog: &LockedCatalog,
    reachable: &OrderedTable<raf_source::LockedPackageId, ()>,
    members: &BTreeSet<raf_source::LockedPackageId>,
    memory: &mut Memory<'_, Resident>,
    mut charge: impl FnMut(usize) -> Result<(), Error>,
) -> Result<Vec<Selected>, Error> {
    let mut chosen = BTreeMap::<&str, Option<raf_source::LockedPackageId>>::new();
    for selector in selectors {
        let Some(prefix) = crate::report::reference_family(selector) else {
            chosen.insert(selector.as_str(), None);
            continue;
        };
        let mut matched = false;
        for row in catalog.packages() {
            charge(
                row.name()
                    .len()
                    .saturating_add(selector.len())
                    .saturating_add(2_usize.saturating_mul(reachable.len().bit_width() as usize))
                    .saturating_add(2),
            )?;
            if row.name().strip_prefix(prefix).is_none_or(str::is_empty)
                || reachable.get(&row.id()).is_none()
                || members.contains(&row.id())
            {
                continue;
            }
            matched = true;
            match chosen.entry(row.name()).or_insert(Some(row.id())) {
                Some(previous) if *previous != row.id() => {
                    return Err(refusal(format!(
                        "reference {:?} is ambiguous in the lock graph",
                        row.name()
                    )));
                }
                _ => {}
            }
        }
        if !matched {
            return Err(refusal(format!(
                "reference family {selector:?} matches no locked dependency package outside the workspace members"
            )));
        }
    }
    memory
        .collect(chosen.into_iter().map(|(name, row)| Selected {
            name: name.to_owned(),
            row,
        }))
        .map_err(|source| Error::SourceIndexStorage { source })
}

fn consumer_graph(
    ledger: &Ledger,
    workspace: &Workspace,
    catalog: &LockedCatalog,
    owners: &[(PackageId, ReferenceObservation)],
    consumers: &BTreeSet<PackageId>,
    memory: &mut Memory<'_, Resident>,
) -> Result<OrderedTable<raf_source::LockedPackageId, ()>, Error> {
    let storage = |source| Error::SourceIndexStorage { source };
    let mut reachable = OrderedTable::default();
    let mut pending = Vec::new();
    // Only an exact selector can name a member and remove it from the roots;
    // a family never selects a member, and `*` never occurs in a package name.
    for row in consumers
        .iter()
        .copied()
        .filter_map(|package| {
            let package_info = workspace.package(package)?;
            if package_info.manifest.authority() != raf_source::SourceAuthorityId::FIRST_PARTY
                || ledger.reference().contains(&package_info.name)
            {
                return None;
            }
            reference_row(workspace, package)
        })
        .chain(
            owners
                .iter()
                .filter(|(_, input)| !ledger.reference().iter().any(|name| name == input.name()))
                .map(|(_, input)| input.row()),
        )
    {
        reachable.insert(row, (), memory).map_err(storage)?;
        memory.push(&mut pending, row).map_err(storage)?;
    }
    while let Some(owner) = pending.pop() {
        let row = catalog
            .package(owner)
            .ok_or_else(|| refusal("owning locked row is missing"))?;
        for target in row.dependencies() {
            if reachable
                .insert(*target, (), memory)
                .map_err(storage)?
                .is_none()
            {
                memory.push(&mut pending, *target).map_err(storage)?;
            }
        }
    }
    Ok(reachable)
}

fn prints(unit: &Unit) -> impl Iterator<Item = &Fingerprint> {
    unit.print
        .as_ref()
        .and_then(|print| print.body.as_ref())
        .into_iter()
        .chain(unit.shim_key.as_ref())
}

impl<'a> References<'a> {
    pub(super) fn empty(workspace: &Workspace) -> Self {
        Self {
            packages: Vec::new(),
            consumers: workspace.package_ids().collect(),
            names: Vec::new(),
        }
    }

    pub(super) fn prepare(
        ledger: &Ledger,
        workspace: &'a Workspace,
        catalog: &LockedCatalog,
        observed: &'a [ReferenceObservation],
        owners: &'a [(PackageId, ReferenceObservation)],
    ) -> Result<Self, Error> {
        let mut resident = Resident;
        let borrowed = Memory::new(&mut resident)
            .collect(observed.iter())
            .map_err(|source| Error::SourceIndexStorage { source })?;
        Self::prepare_borrowed(ledger, workspace, catalog, &borrowed, owners, None)
    }

    pub(super) fn prepare_borrowed(
        ledger: &Ledger,
        workspace: &'a Workspace,
        catalog: &LockedCatalog,
        observed: &[&'a ReferenceObservation],
        owners: &'a [(PackageId, ReferenceObservation)],
        consumers: Option<&BTreeSet<PackageId>>,
    ) -> Result<Self, Error> {
        let mut resident = Resident;
        let mut memory = Memory::new(&mut resident);
        let storage = |source| Error::SourceIndexStorage { source };
        let mut result = Self::empty(workspace);
        result.consumers.retain(|package| {
            consumers.is_none_or(|subset| subset.contains(package))
                && workspace.package(*package).is_some_and(|package| {
                    package.manifest.authority() == raf_source::SourceAuthorityId::FIRST_PARTY
                })
        });
        let reachable = consumer_graph(
            ledger,
            workspace,
            catalog,
            owners,
            &result.consumers,
            &mut memory,
        )?;
        let selected = select(
            ledger.reference(),
            catalog,
            &reachable,
            &member_rows(workspace, owners),
            &mut memory,
            |_| Ok(()),
        )?;
        result.names = selected
            .iter()
            .map(|selected| selected.name.clone())
            .collect();
        for Selected { name, row } in &selected {
            let row = if let Some(id) = row {
                catalog
                    .package(*id)
                    .ok_or_else(|| refusal("selected locked row is missing"))?
            } else {
                let mut rows = catalog
                    .packages()
                    .filter(|row| row.name() == name && reachable.get(&row.id()).is_some());
                let row = rows.next().ok_or_else(|| {
                    refusal(format!(
                        "package {name:?} is not reachable from the admitted workspace lock roots"
                    ))
                })?;
                if rows.next().is_some() {
                    return Err(refusal(format!(
                        "package {name:?} is ambiguous in the locked dependency graph"
                    )));
                }
                row
            };
            let internal = memory
                .collect(
                    workspace
                        .package_ids()
                        .filter(|package| reference_row(workspace, *package) == Some(row.id())),
                )
                .map_err(storage)?;
            let (reference_workspace, package) = if let [package] = internal.as_slice() {
                result.consumers.remove(package);
                (workspace, *package)
            } else if internal.is_empty()
                && let Some((package, input)) = owners.iter().find(|(_, input)| {
                    input.row() == row.id()
                        && input.name() == row.name()
                        && input.version() == row.version()
                        && input.source() == row.source()
                })
            {
                result.consumers.remove(package);
                (input.workspace(), input.package())
            } else if internal.is_empty() {
                let mut supplied = observed.iter().copied().filter(|input| {
                    input.name() == row.name()
                        && input.version() == row.version()
                        && input.source() == row.source()
                });
                let selected = supplied.next().ok_or_else(|| refusal(format!("package {name:?} has no admitted local reference source; supply its contained root or exact committed repository")))?;
                if supplied.next().is_some() {
                    return Err(refusal(format!(
                        "package {name:?} has multiple reference observations"
                    )));
                }
                (selected.workspace(), selected.package())
            } else {
                return Err(refusal(format!(
                    "package {name:?} has multiple loaded manifests"
                )));
            };
            memory
                .push(
                    &mut result.packages,
                    ReferencePackage::locked(reference_workspace, package, row, ledger)?,
                )
                .map_err(storage)?;
        }
        Ok(result)
    }

    /// Add every package of the caller-declared trees, beside any packages the
    /// ledger selected through the lock graph. Two packages with the same
    /// receipt, such as one tree declared twice, refuse.
    pub(super) fn extend_external(
        &mut self,
        trees: &'a [external::ExternalTree],
        ledger: &Ledger,
    ) -> Result<(), Error> {
        let mut resident = Resident;
        let mut memory = Memory::new(&mut resident);
        let storage = |source| Error::SourceIndexStorage { source };
        let mut identities = BTreeSet::new();
        for package in &self.packages {
            identities.insert(package.source.identity()?);
        }
        for tree in trees {
            for (package, source) in &tree.packages {
                if !identities.insert(source.identity()?) {
                    return Err(refusal(format!(
                        "reference package {:?} from {:?} is declared twice",
                        source.package, source.repository
                    )));
                }
                memory
                    .push(
                        &mut self.packages,
                        ReferencePackage::collect(
                            &tree.workspace,
                            *package,
                            source.clone(),
                            ledger,
                        )?,
                    )
                    .map_err(storage)?;
            }
        }
        Ok(())
    }

    pub(super) fn attach(
        &self,
        census: &mut Census,
        limits: &mut MatchLimits,
    ) -> Result<(), Error> {
        let mut resident = Resident;
        let mut memory = Memory::new(&mut resident);
        let storage = |source| Error::SourceIndexStorage { source };
        let mut by_print = OrderedTable::<&Fingerprint, Vec<&Unit>>::default();
        for package in &self.packages {
            let comparable = package
                .units
                .iter()
                .filter(|unit| prints(unit).next().is_some())
                .count();
            memory
                .push(
                    &mut census.reference_providers,
                    (package.source.clone(), comparable),
                )
                .map_err(storage)?;
            if package.units.is_empty() {
                continue;
            }
            memory
                .push(&mut census.reference_sources, package.source.clone())
                .map_err(storage)?;
            let identity = package.source.identity()?;
            for unit in &package.units {
                memory
                    .push(&mut census.reference_raw_units, unit.clone())
                    .map_err(storage)?;
                memory
                    .push(
                        &mut census.reference_units,
                        IndexUnit {
                            reference_source: Some(identity.clone()),
                            symbol: unit.symbol.clone(),
                            package: unit.package.clone(),
                            file: unit.file.clone(),
                            line: unit.line,
                            start_byte: unit.start_byte,
                            shipping: unit.shipping,
                            tokens: unit.print.as_ref().map_or(0, |print| print.tokens),
                            body: unit.print.as_ref().and_then(|print| print.body.clone()),
                            shim: unit.shim_key.clone(),
                        },
                    )
                    .map_err(storage)?;
                for fingerprint in prints(unit) {
                    if by_print.get(&fingerprint).is_none() {
                        by_print
                            .insert(fingerprint, Vec::new(), &mut memory)
                            .map_err(storage)?;
                    }
                    memory
                        .push(
                            by_print.get_mut(&fingerprint).ok_or_else(|| {
                                Error::Options(
                                    "reference index lost an admitted fingerprint".into(),
                                )
                            })?,
                            unit,
                        )
                        .map_err(storage)?;
                }
            }
        }
        census.reference_witnesses = witness::collect(census.units(), &by_print, limits)?;
        census.reference_constants =
            crate::group::cross_boundary_constants(census.units(), &census.reference_raw_units);
        Ok(())
    }

    pub(super) fn home(&self, symbol: &str) -> Result<Option<super::owners::Home<'_>>, Error> {
        let mut homes = OrderedTable::default();
        let mut resident = Resident;
        let mut memory = Memory::new(&mut resident);
        for package in &self.packages {
            let Some((head, tail)) = symbol.split_once("::") else {
                continue;
            };
            if !package
                .workspace
                .targets()
                .any(|target| target.package_id == package.package && target.crate_path == head)
            {
                continue;
            }
            match package.workspace.resolve_from_package_id(
                package.package,
                head,
                &format!("crate::{tail}"),
            ) {
                Ok(resolved) => {
                    for site in resolved.sites {
                        let item = package
                            .workspace
                            .item(site)
                            .ok_or_else(|| refusal("reference home definition is absent"))?;
                        for unit in &package.units {
                            let direct = unit.source_file == item.file
                                && unit.start_byte == item.span.start_byte;
                            let mut inside = false;
                            if item.kind == raf_source::SymbolKind::Mod {
                                let code = package.workspace.code_resolver()?;
                                for child in package.workspace.items().filter(|child| {
                                    child.file == unit.source_file
                                        && child.span.start_byte == unit.start_byte
                                }) {
                                    if code
                                        .is_defined_in(child.id, site)
                                        .map_err(|error| refusal(error.to_string()))?
                                    {
                                        inside = true;
                                        break;
                                    }
                                }
                            }
                            if direct || inside {
                                homes
                                    .insert(
                                        (unit.file.as_str(), unit.start_byte),
                                        unit,
                                        &mut memory,
                                    )
                                    .map_err(|source| Error::SourceIndexStorage { source })?;
                            }
                        }
                    }
                }
                Err(raf_source::ResolveError::NotFound(_)) => {}
                Err(error) => return Err(refusal(format!("reference home {symbol:?}: {error}"))),
            }
        }
        if homes.is_empty() {
            return Ok(None);
        }
        Ok(Some(super::owners::Home {
            source_items: BTreeSet::new(),
            path: symbol.into(),
            packages: BTreeSet::new(),
            units: memory
                .collect(homes.ordered().map(|(_, unit)| *unit))
                .map_err(|source| Error::SourceIndexStorage { source })?,
        }))
    }

    pub(super) fn unclassified(
        census: &Census,
        reports: &[JobReport],
    ) -> Result<Vec<String>, Error> {
        let mut resident = Resident;
        Memory::new(&mut resident)
            .collect(
                census
                    .reference_witnesses
                    .iter()
                    .filter(|witness| {
                        !reports.iter().any(|job| {
                            job.matches.iter().any(|row| {
                                row.class == MatchClass::Home
                                    && row.symbol == witness.reference.symbol
                                    && row.file == witness.reference.file
                                    && row.start_byte == witness.reference.start_byte
                            })
                        })
                    })
                    .map(|witness| {
                        format!(
                            "REFERENCE-COPY {}:{} {} matches {} {}",
                            witness.consumer.file,
                            witness.consumer.line,
                            witness.consumer.symbol,
                            witness.reference.symbol,
                            witness.fingerprint
                        )
                    }),
            )
            .map_err(|source| Error::SourceIndexStorage { source })
    }
}
