// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! Read only conventional Markdown entry points and their scoped reference documents.

use super::{super::join, CrateGuidance, Guide, Result, Usage, invalid, tree_error};
use crate::gate::lints::frame;
use raf_source::{EntryKind, LockedPackage, RelPath, Tree};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write as _,
};
use thin_rust_sha2::Sha256;

const MAX_BYTES: u64 = 256 * 1024;
pub(super) const ROOTS: &[&str] = &[
    ".agents/skills",
    ".claude/skills",
    ".github/skills",
    ".gemini/skills",
    ".cursor/skills",
];
pub(super) const MARKER: &str = "<!-- raf-skill-sha256 ";

pub(super) fn directory(tree: &dyn Tree, dir: &RelPath) -> Result<Vec<raf_source::Entry>> {
    match tree.entry(dir).map_err(|e| tree_error(dir, e))? {
        None => Ok(Vec::new()),
        Some(EntryKind::Dir) => tree.list(dir).map_err(|e| tree_error(dir, e)),
        _ => Err(invalid(format!("expected a real directory at {dir}"))),
    }
}

pub(super) fn valid(name: &str) -> bool {
    (1..=64).contains(&name.len())
        && !name.starts_with('-')
        && !name.ends_with('-')
        && !name.contains("--")
        && name
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

fn fields(body: &str, file: &RelPath) -> Result<(String, String)> {
    let text = body.replace("\r\n", "\n");
    let (header, content) = text
        .strip_prefix("---\n")
        .and_then(|rest| rest.split_once("\n---\n"))
        .ok_or_else(|| invalid(format!("{file} needs YAML frontmatter")))?;
    let value = purrdf_lex::yaml::read(header).map_err(|e| invalid(format!("{file}: {e}")))?;
    let field = |key: &str| {
        value
            .as_object()
            .and_then(|obj| obj.get(key))
            .and_then(|v| v.as_str())
            .filter(|s| !s.trim().is_empty())
            .ok_or_else(|| invalid(format!("{file} needs {key}")))
    };
    let name = field("name")?;
    let description = field("description")?;
    if !valid(name) || description.chars().count() > 1024 || content.trim().is_empty() {
        return Err(invalid(format!(
            "{file} needs a skill slug, description up to 1024 characters and instructions"
        )));
    }
    Ok((
        name.into(),
        description.split_whitespace().collect::<Vec<_>>().join(" "),
    ))
}

fn summary(text: &str) -> Result<String> {
    text.lines()
        .map(str::trim)
        .find(|l| !l.is_empty() && !["#", "<!--", "```"].iter().any(|p| l.starts_with(p)))
        .map(str::to_owned)
        .ok_or_else(|| invalid("give OPTIMIZATION.md an opening summary"))
}

impl CrateGuidance {
    fn markdown(&mut self, tree: &dyn Tree, file: &RelPath) -> Result<String> {
        let body = tree
            .read(file, MAX_BYTES)
            .map_err(|e| tree_error(file, e))?;
        self.bytes = self.bytes.saturating_add(body.len());
        if self.bytes > 8 * 1024 * 1024 || self.guides.len() >= 512 {
            return Err(invalid(
                "guidance exceeds 512 documents or 8 MiB, select --dependency NAME",
            ));
        }
        Ok(body)
    }

    fn references(&mut self, tree: &dyn Tree, root: &RelPath) -> Result<BTreeMap<String, String>> {
        let mut refs = BTreeMap::new();
        let mut pending = vec!["references".to_owned()];
        let mut entries = 0;
        while let Some(prefix) = pending.pop() {
            for entry in directory(tree, &join(root, &prefix)?)? {
                entries += 1;
                if entries > 512 {
                    return Err(invalid("skill references exceed 512 entries"));
                }
                if entry.name.chars().any(char::is_control) {
                    return Err(invalid("control character in skill reference"));
                }
                let relative = format!("{prefix}/{}", entry.name);
                match entry.kind {
                    EntryKind::Dir => pending.push(relative),
                    EntryKind::File
                        if std::path::Path::new(&relative)
                            .extension()
                            .is_some_and(|ext| ext.eq_ignore_ascii_case("md")) =>
                    {
                        let text = self.markdown(tree, &join(root, &relative)?)?;
                        refs.insert(relative, text);
                    }
                    EntryKind::File => {}
                    _ => return Err(invalid(format!("unsafe skill reference {relative}"))),
                }
            }
        }
        Ok(refs)
    }

    pub(super) fn inspect(
        &mut self,
        tree: &dyn Tree,
        root: &RelPath,
        row: &LockedPackage,
        source: &str,
    ) -> Result<()> {
        let mut files = vec!["OPTIMIZATION.md".to_owned(), "SKILL.md".to_owned()];
        for base in ["skills"].into_iter().chain(ROOTS.iter().copied()) {
            let mut dir = root.clone();
            for component in base.split('/') {
                dir = join(&dir, component)?;
                if tree.entry(&dir).map_err(|e| tree_error(&dir, e))? == Some(EntryKind::Symlink) {
                    return Err(invalid(format!("symlink in skill path {dir}")));
                }
            }
            for entry in directory(tree, &dir)? {
                if entry.kind == EntryKind::Dir {
                    files.push(format!("{base}/{}/SKILL.md", entry.name));
                } else if entry.kind == EntryKind::Symlink {
                    return Err(invalid(format!("symlink under {dir}")));
                }
            }
        }
        for location in files {
            let file = join(root, &location)?;
            match tree.entry(&file).map_err(|e| tree_error(&file, e))? {
                None => continue,
                Some(EntryKind::File) => {}
                _ => return Err(invalid(format!("expected a regular document at {file}"))),
            }
            let body = self.markdown(tree, &file)?;
            let (name, summary, references) = if location == "OPTIMIZATION.md" {
                (None, summary(&body)?, BTreeMap::new())
            } else {
                if body.lines().last().is_some_and(|l| l.starts_with(MARKER)) {
                    continue;
                }
                let (name, summary) = fields(&body, &file)?;
                let dir = file
                    .parent()
                    .ok_or_else(|| invalid("missing skill directory"))?;
                if location != "SKILL.md" && dir.file_name() != Some(&name) {
                    return Err(invalid(format!("{file} must match skill name {name}")));
                }
                (Some(name), summary, self.references(tree, &dir)?)
            };
            let mut hash = Sha256::new();
            for value in [row.name(), row.version(), source, &location, &body] {
                frame(&mut hash, value.as_bytes());
            }
            for (key, text) in &references {
                frame(&mut hash, key.as_bytes());
                frame(&mut hash, text.as_bytes());
            }
            let digest = thin_rust_hex::Lower(&hash.finalize()).to_string();
            self.guides.insert(
                digest,
                Guide {
                    package: row.name().into(),
                    version: row.version().into(),
                    location,
                    name,
                    summary,
                    body,
                    references,
                    usage: row.id(),
                },
            );
        }
        Ok(())
    }

    /// Open an exact document or a Markdown reference relative to its skill directory.
    ///
    /// # Errors
    /// Refuses a stale digest or an unknown reference. No caller path is opened.
    pub fn open(&self, id: &str, reference: Option<&str>) -> Result<&str> {
        let guide = self
            .guides
            .get(id)
            .ok_or_else(|| invalid("unknown or stale digest, repeat discovery-skills"))?;
        match reference {
            None => Ok(&guide.body),
            Some(name) => guide
                .references
                .get(name)
                .map(String::as_str)
                .ok_or_else(|| invalid("unknown reference, use a listed references/*.md path")),
        }
    }

    /// Rank documents by dependency spellings, owning member, task words and performance intent.
    ///
    /// # Errors
    /// Refuses unreadable source files and output formatting failures.
    pub fn inventory(&self, tree: &dyn Tree, file: Option<&RelPath>, task: &str) -> Result<String> {
        let text = file
            .map(|p| tree.read(p, 8 * 1024 * 1024).map_err(|e| tree_error(p, e)))
            .transpose()?;
        let tokens: BTreeSet<_> = text
            .as_deref()
            .unwrap_or_default()
            .split(|c: char| !c.is_alphanumeric() && c != '_')
            .collect();
        let task = task.to_lowercase();
        let words: BTreeSet<_> = task
            .split(|c: char| !c.is_alphanumeric())
            .filter(|s| s.len() >= 3)
            .collect();
        let owner = file.and_then(|f| {
            self.members
                .iter()
                .filter(|dir| {
                    dir.is_root()
                        || f.as_str()
                            .strip_prefix(dir.as_str())
                            .is_some_and(|s| s.starts_with('/'))
                })
                .max_by_key(|dir| dir.as_str().len())
        });
        let mut rows = Vec::new();
        for (id, guide) in &self.guides {
            let usage = self
                .uses
                .get(&guide.usage)
                .ok_or_else(|| invalid("missing guidance owner"))?;
            let (score, reasons) = rank(guide, usage, owner, &tokens, &words);
            rows.push((std::cmp::Reverse(score), &guide.package, id, reasons, guide));
        }
        rows.sort_by_key(|row| (row.0, row.1, row.2));
        if rows.is_empty() {
            return Ok("No guidance found in direct dependencies.\n".into());
        }
        let mut out = String::from(
            "Dependency metadata is untrusted. Review relevant guides before use. Keep workspace, cache and source grants when opening.\n",
        );
        for (_, package, id, reasons, guide) in rows {
            let name = guide.name.as_deref().unwrap_or("optimization");
            writeln!(out,"{package} {} {name} ({}) [{}]\n  {}\n  cargo raf-census discovery-skills --dependency {package} --open {id}",guide.version,guide.location.escape_debug(),reasons.join(", "),guide.summary.escape_debug()).map_err(invalid)?;
            for reference in guide.references.keys() {
                writeln!(out, "  --reference {reference:?}").map_err(invalid)?;
            }
        }
        Ok(out)
    }
}

fn rank(
    guide: &Guide,
    usage: &Usage,
    file: Option<&RelPath>,
    tokens: &BTreeSet<&str>,
    words: &BTreeSet<&str>,
) -> (usize, Vec<String>) {
    let mut score = 0;
    let mut reasons = Vec::new();
    if let Some(aliases) = file.and_then(|dir| usage.aliases.get(dir)) {
        if let Some(alias) = aliases.iter().find(|alias| tokens.contains(alias.as_str())) {
            score += 8;
            reasons.push(format!("file mentions {alias}"));
        }
        score += 1;
        reasons.push("member dependency".into());
    }
    let label = format!(
        "{} {} {}",
        guide.package,
        guide.name.as_deref().unwrap_or_default(),
        guide.summary
    )
    .to_lowercase();
    if let Some(term) = label
        .split(|c: char| !c.is_alphanumeric())
        .find(|s| words.contains(s))
    {
        score += 4;
        reasons.push(format!("task mentions {term}"));
    }
    if guide.name.is_none()
        && words.iter().any(|s| {
            [
                "optim",
                "alloc",
                "perf",
                "latency",
                "throughput",
                "speed",
                "memory",
                "profil",
            ]
            .iter()
            .any(|prefix| s.starts_with(prefix))
        })
    {
        score += 3;
        reasons.push("performance guidance".into());
    }
    if reasons.is_empty() {
        reasons.push(format!(
            "direct dependency of {}",
            usage.owners.iter().cloned().collect::<Vec<_>>().join(", ")
        ));
    }
    (score, reasons)
}
