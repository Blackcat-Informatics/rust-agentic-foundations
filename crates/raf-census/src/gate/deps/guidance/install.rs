// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! The consumer alone selects exact skills and destinations.

use super::{CrateGuidance, GuidanceSources, Result};
use raf_source::DiskTree;

#[cfg(target_os = "linux")]
use super::{
    super::{document, optional},
    documents::{MARKER, ROOTS, directory, valid},
    invalid, path, tree_error,
};
#[cfg(target_os = "linux")]
use crate::publication::{Publication, PublicationMode, RETIRING_SKILL};
#[cfg(target_os = "linux")]
use raf_source::{EntryKind, Tree};
#[cfg(target_os = "linux")]
use std::collections::{BTreeMap, BTreeSet};

#[cfg(target_os = "linux")]
fn sealed(body: &str) -> String {
    let text = format!("{}\n", body.trim_end());
    let mut hash = thin_rust_sha2::Sha256::new();
    hash.update(text.as_bytes());
    format!(
        "{text}{MARKER}{} -->\n",
        thin_rust_hex::Lower(&hash.finalize())
    )
}

#[cfg(target_os = "linux")]
fn managed(text: &str) -> bool {
    text.rsplit_once(MARKER)
        .is_some_and(|(body, _)| sealed(body) == text)
}

#[cfg(target_os = "linux")]
impl CrateGuidance {
    fn approved(tree: &DiskTree, sources: &GuidanceSources) -> Result<BTreeMap<String, String>> {
        let policy = optional(tree, &path("raf-skills.ttl")?)?;
        let mut selected = BTreeMap::from([(
            "raf-discovery".to_owned(),
            sealed(include_str!("discovery.md")),
        )]);
        let mut targets = BTreeSet::new();
        if let Some(text) = policy {
            let (root, rows, _) = document::read(&text, "raf-skills-1", true)?;
            root.closed(&["schema", "target"])?;
            for target in root.many("target") {
                if !ROOTS.contains(&target) {
                    return Err(invalid(format!("unknown skill destination {target}")));
                }
                targets.insert(target.to_owned());
            }
            let packages = rows
                .values()
                .map(|row| row.one("package"))
                .collect::<Result<BTreeSet<_>>>()?;
            let guides = Self::load(tree, sources, |name| packages.contains(name))?;
            for (id, row) in rows {
                row.closed(&["package", "digest"])?;
                let name = id
                    .strip_prefix('#')
                    .filter(|n| valid(n))
                    .ok_or_else(|| invalid("use the skill name as the fragment"))?;
                let digest = row.one("digest")?;
                let package = row.one("package")?;
                let guide=guides.guides.get(digest).filter(|g| g.name.as_deref()==Some(name) && g.package==package)
                    .ok_or_else(||invalid(format!("stale approval for {package} {name}, review discovery-skills and update raf-skills.ttl")))?;
                let mut text = guide.body.clone();
                if !guide.references.is_empty() {
                    use std::fmt::Write as _;
                    write!(text,"\n\nRead bundled Markdown references with `cargo raf-census discovery-skills --dependency {package} --open {digest} --reference references/NAME.md`.\n").map_err(invalid)?;
                }
                if selected.insert(name.into(), sealed(&text)).is_some() {
                    return Err(invalid(format!("duplicate skill name {name}")));
                }
            }
        }
        if targets.is_empty() {
            targets.insert(ROOTS[0].to_owned());
        }
        let mut desired = BTreeMap::new();
        for target in targets {
            for (name, text) in &selected {
                desired.insert(format!("{target}/{name}"), text.clone());
            }
        }
        Ok(desired)
    }

    /// Sync the discovery skill and approved Markdown entry points on Linux.
    /// Remove only unchanged managed documents whose approval or destination was removed.
    /// An absent policy installs discovery alone in the standard project directory.
    ///
    /// # Errors
    /// Refuses stale approvals, collisions, modified managed documents and unsafe paths.
    /// Writes are atomic per document. Repeat after repairing an interrupted sync.
    pub fn sync(tree: &DiskTree, sources: &GuidanceSources) -> Result<Vec<String>> {
        let mut desired = Self::approved(tree, sources)?;
        let mut changes = Vec::new();
        for root in ROOTS {
            let base = path(root)?;
            if let Some(parent) = base.parent()
                && tree.entry(&parent).map_err(|e| tree_error(&parent, e))?
                    == Some(EntryKind::Symlink)
            {
                return Err(invalid(format!("skill destination {parent} is a symlink")));
            }
            for entry in directory(tree, &base)? {
                if entry.kind != EntryKind::Dir || !valid(&entry.name) {
                    continue;
                }
                let dir = format!("{root}/{}", entry.name);
                let detached = path(&format!("{dir}/{RETIRING_SKILL}"))?;
                if tree
                    .entry(&detached)
                    .map_err(|e| tree_error(&detached, e))?
                    .is_some()
                {
                    return Err(invalid(format!(
                        "inspect {detached} and recover any local edits before retrying sync"
                    )));
                }
                let file = path(&format!("{dir}/SKILL.md"))?;
                if tree.entry(&file).map_err(|e| tree_error(&file, e))? != Some(EntryKind::File) {
                    continue;
                }
                let Some(text) = optional(tree, &file)? else {
                    return Err(invalid(format!("{file} disappeared")));
                };
                if !managed(&text) {
                    if desired.contains_key(&dir) || text.contains(MARKER) {
                        return Err(invalid(format!(
                            "preserve edited or unmanaged {file}, resolve the conflict before sync"
                        )));
                    }
                    continue;
                }
                let next = desired.remove(&dir);
                if next.as_ref() != Some(&text) {
                    changes.push((dir, Some(text), next));
                }
            }
        }
        changes.extend(
            desired
                .into_iter()
                .map(|(dir, text)| (dir, None, Some(text))),
        );
        let mut writes = Vec::new();
        for (dir, previous, _) in &changes {
            let publication = Publication::skill(tree, &path(dir)?)?;
            if publication.read_existing()?.as_ref() != previous.as_ref() {
                return Err(invalid(format!(
                    "skill destination {dir} changed, resolve before sync"
                )));
            }
            writes.push(publication);
        }
        let mut updated = Vec::new();
        for (publication, (dir, previous, next)) in writes.iter().zip(changes) {
            if let Some(text) = next {
                publication.publish(
                    &text,
                    if previous.is_some() {
                        PublicationMode::Replace
                    } else {
                        PublicationMode::Create
                    },
                )?;
                updated.push(format!("installed {dir}/SKILL.md"));
            } else if let Some(old) = previous {
                publication.retire_skill(&old)?;
                updated.push(format!("retired {dir}/SKILL.md"));
            }
        }
        Ok(updated)
    }
}

#[cfg(not(target_os = "linux"))]
impl CrateGuidance {
    /// Refuse installation on hosts without handle-relative skill publication.
    ///
    /// # Errors
    /// Always returns an unsupported host error.
    pub fn sync(_tree: &DiskTree, _sources: &GuidanceSources) -> Result<Vec<String>> {
        Err(super::invalid("sync repository skills on Linux"))
    }
}
