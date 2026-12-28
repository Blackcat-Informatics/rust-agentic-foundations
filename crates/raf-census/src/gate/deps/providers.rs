// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! Only the caller can grant access to an external repository or archive.

use super::{
    DependencyGate, Result,
    document::{self, Row},
    invalid, path, read, tree_error,
};
use crate::{LedgerPattern, PatternScope, RuleId, detectors, report};
use raf_source::{
    DiskTree, EntryKind, LoadOptions, LockedCatalog, PinnedGitTree, RegistryArchiveTree, RelPath,
    TargetKind, Tree, Workspace,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::PathBuf,
};

#[derive(Debug)]
pub(super) struct Offer {
    pub fields: Row,
    pub matcher: Option<LedgerPattern>,
}

const MATCHERS: &[&str] = &[
    "call",
    "path",
    "typePath",
    "methodOn",
    "macro",
    "tokens",
    "literalRegex",
];

fn validate_offer(id: &str, row: &Row) -> Result<()> {
    let mut keys = vec![
        "provider",
        "summary",
        "guide",
        "caveat",
        "entryPoint",
        "package",
        "kind",
        "action",
        "internal",
        "detector",
        "fingerprint",
        "version",
        "feature",
        "source",
        "target",
        "library",
    ];
    keys.extend(MATCHERS);
    row.closed(&keys)?;
    RuleId::new(id).map_err(|e| invalid(e.to_string()))?;
    for key in ["provider", "summary", "guide", "caveat"] {
        row.one(key)?;
    }
    for key in ["version", "source", "target", "library"] {
        row.optional(key)?;
    }
    if row.many("package").next().is_none()
        && ["version", "kind", "target", "feature", "source"]
            .iter()
            .any(|k| row.many(k).next().is_some())
    {
        return Err(invalid(format!(
            "declaration filter without a package in {id}"
        )));
    }
    super::validate_kind(row)?;
    if !matches!(row.optional("action")?, None | Some("adopt" | "replace"))
        || !matches!(row.optional("internal")?, None | Some("true"))
        || !matches!(
            row.optional("source")?,
            None | Some("registry" | "path" | "git")
        )
    {
        return Err(invalid(format!(
            "invalid action, audience or source for {id}"
        )));
    }
    for detector in row.many("detector") {
        RuleId::new(detector).map_err(invalid)?;
        if !detectors::implements(detector) || detectors::job_scoped(detector) {
            return Err(invalid(format!(
                "{detector} needs an implemented standalone Census detector"
            )));
        }
    }
    for print in row.many("fingerprint") {
        if !matches!(
            print.parse(),
            Ok(crate::Fingerprint::Body(_) | crate::Fingerprint::Shim(_))
        ) {
            return Err(invalid(format!("invalid body or shim fingerprint {print}")));
        }
    }
    Ok(())
}

impl DependencyGate {
    /// Read an authored RDF provider list. No consumer rule can be set by a provider.
    ///
    /// # Errors
    /// Refuses unknown fields, invalid matchers and conflicting rule identities.
    pub fn catalog(&mut self, input: &str) -> Result<()> {
        self.import(input, None)
    }

    fn import(&mut self, input: &str, package: Option<(&str, &BTreeSet<String>)>) -> Result<()> {
        let (header, rows, graph) = document::read(input, "raf-providers-1", true)?;
        header.closed(&["schema"])?;
        if rows.is_empty() {
            return Err(invalid("empty provider catalog"));
        }
        let mut additions = BTreeMap::new();
        for (fragment, fields) in rows {
            let id = fragment
                .strip_prefix('#')
                .ok_or_else(|| invalid("provider requires a local fragment"))?;
            validate_offer(id, &fields)?;
            if let Some((name, exports)) = package {
                if fields.one("provider")? != name {
                    return Err(invalid(format!("{id} does not describe {name}")));
                }
                for api in fields.many("entryPoint") {
                    if !exports.contains(api) {
                        return Err(invalid(format!("{name} does not export {api}")));
                    }
                }
            }
            let matcher = if MATCHERS.iter().any(|key| fields.many(key).next().is_some()) {
                let node = graph
                    .get(&fragment)
                    .ok_or_else(|| invalid("missing matcher node"))?;
                Some(LedgerPattern {
                    id: id.into(),
                    summary: fields.one("summary")?.into(),
                    matcher: report::matcher(&node)?,
                    scope: PatternScope::default(),
                    ratcheted: false,
                })
            } else {
                None
            };
            if self.offers.contains_key(id) {
                return Err(invalid(format!("duplicate provider rule {id}")));
            }
            additions.insert(id.into(), Offer { fields, matcher });
        }
        self.offers.extend(additions);
        Ok(())
    }

    /// Validate packaged definitions and their declared public entry points.
    ///
    /// # Errors
    /// Fails on missing definitions, invalid packages, ambiguous sources or inaccessible exports.
    pub fn providers(&mut self, tree: &dyn Tree, root: &RelPath) -> Result<()> {
        let ws = Workspace::load_members(tree, root, &LoadOptions::default())?;
        let before = self.offers.len();
        for (id, package) in ws.package_ids().zip(ws.packages()) {
            let file = package
                .dir
                .join("raf.ttl")
                .map_err(|e| invalid(e.to_string()))?;
            match tree.entry(&file).map_err(|e| tree_error(&file, e))? {
                None => continue,
                Some(EntryKind::File) => {}
                _ => {
                    return Err(invalid(format!(
                        "{file} must be a regular provider definition"
                    )));
                }
            }
            let mut exports = BTreeSet::new();
            for target in ws.target_ids().filter(|&tid| {
                ws.target(tid)
                    .is_some_and(|t| t.package_id == id && t.kind == TargetKind::Lib)
            }) {
                let surface = ws
                    .exported_items(target)
                    .map_err(|e| invalid(format!("{file}: {e}")))?;
                exports.extend(surface.items.into_iter().map(|item| item.path));
            }
            self.import(&read(tree, &file)?, Some((&package.name, &exports)))?;
        }
        if self.offers.len() == before {
            return Err(invalid(format!("no raf.ttl definitions under {root}")));
        }
        Ok(())
    }

    pub(super) fn source(
        &mut self,
        consumer: &dyn Tree,
        fields: &Row,
        locations: &BTreeMap<String, PathBuf>,
    ) -> Result<()> {
        let key = fields.one("location")?;
        let location = locations
            .get(key)
            .ok_or_else(|| invalid(format!("supply --source {key}=PATH")))?;
        let options = LoadOptions::default();
        if let Some(commit) = fields.optional("commit")? {
            fields.closed(&["location", "commit", "root"])?;
            let tree = PinnedGitTree::open(location, commit, &options)?;
            return self.providers(&tree, &path(fields.optional("root")?.unwrap_or("."))?);
        }
        fields.closed(&["location", "providerLock", "package", "version"])?;
        let name = fields.one("package")?;
        let version = fields.one("version")?;
        let file = path(fields.one("providerLock")?)?;
        let input = read(consumer, &file)?;
        let data = raf_source::MemoryTree::from([(file.as_str(), input.as_str())]);
        let lock = LockedCatalog::load(&data, &file, &options)?;
        self.inputs.insert(file, input);
        let mut rows = lock
            .packages()
            .filter(|row| row.name() == name && row.version() == version);
        let row = rows
            .next()
            .filter(|_| rows.next().is_none())
            .ok_or_else(|| invalid(format!("select one archive for {name} {version}")))?;
        let dir = DiskTree::new(location).map_err(|e| tree_error(&RelPath::root(), e))?;
        let file = path(&format!("{name}-{version}.crate"))?;
        let bytes = dir
            .read_bytes(&file, options.max_total_bytes as u64)
            .map_err(|e| tree_error(&file, e))?;
        let tree = RegistryArchiveTree::from_bytes(&lock, row.id(), &bytes, &options)?;
        let ws = Workspace::load_members(&tree, &RelPath::root(), &options)?;
        let mut ids = ws.package_ids();
        let id = ids
            .next()
            .filter(|_| ids.next().is_none())
            .ok_or_else(|| invalid("archive must contain one package"))?;
        if ws.package(id).is_none_or(|pkg| pkg.name != name)
            || ws.package_version(id)? != Some(version)
        {
            return Err(invalid(format!("archive manifest disagrees with {file}")));
        }
        self.providers(&tree, &RelPath::root())
    }
}
