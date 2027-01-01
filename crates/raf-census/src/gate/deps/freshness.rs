// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! The host captures Cargo's dry runs and exact Git heads. Evaluation never runs a command.

use super::{
    DependencyGate, DependencyReport, Level, Result, Row, SNAPSHOT, document, invalid, join,
    optional, path, read,
};
use crate::gate::lints::frame;
use raf_source::{
    LoadOptions, LockedCatalog, LockedGitReference, LockedPackage, LockedSourceKind, RelPath, Tree,
    Workspace,
};
use std::collections::{BTreeMap, BTreeSet};
use thin_rust_sha2::Sha256;

pub(super) fn revision(value: &str) -> Result<()> {
    if value.len() != 40
        || !value
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
    {
        return Err(invalid("expected a full lowercase Git commit hash"));
    }
    Ok(())
}

/// Name a Cargo line the snapshot does not recognise. A line that holds a URL is refused
/// without echoing it, because the error text reaches logs and a URL can carry a credential
/// or a token in its query.
fn refused(line: &str, reason: &str) -> crate::Error {
    if line.contains("://") {
        invalid(format!(
            "{reason}: the line holds a URL, which is not echoed"
        ))
    } else {
        invalid(format!("{reason}: {line}"))
    }
}

/// A Cargo line or a repository with each URL cut to its scheme, host and path. The user
/// information, the query and the fragment can hold a secret, and the snapshot is a tracked
/// file. ASCII white space ends a word, so no other character can cut a secret off. A query or a fragment ends the text of its word, and the
/// marks that close the word are kept.
fn masked(text: &str) -> String {
    text.split_inclusive(|mark: char| mark.is_ascii_whitespace())
        .map(|piece| {
            let word = piece.trim_ascii_end();
            let (_, space) = piece.split_at(word.len());
            let Some((scheme, rest)) = word.split_once("://") else {
                return piece.to_owned();
            };
            let (kept, cut) = rest.split_at(rest.find(['?', '#']).unwrap_or(rest.len()));
            let (_, close) = cut.split_at(cut.trim_end_matches([')', '`']).len());
            let mut shown = scheme.to_owned();
            // One word can hold a second URL, which has its own user information.
            for url in kept.split("://") {
                let (authority, path) = url.split_at(url.find('/').unwrap_or(url.len()));
                let host = authority.rsplit('@').next().unwrap_or(authority);
                shown.extend(["://", host, path]);
            }
            shown.extend([close, space]);
            shown
        })
        .collect()
}

/// Refuse a stored value that an older capture or an edit left unmasked.
fn masked_already(stored: &str) -> Result<()> {
    if masked(stored) == stored {
        return Ok(());
    }
    Err(invalid(
        "a snapshot row holds the credentials, query or fragment of a URL, refresh the dependency snapshot",
    ))
}

fn actions(output: &str) -> Result<Vec<&str>> {
    let mut locked = None;
    let mut complete = false;
    let mut rows = Vec::new();
    for line in output.lines().map(str::trim) {
        if line == "warning: not updating lockfile due to dry run" {
            complete = true;
            continue;
        }
        if let Some(rest) = line.strip_prefix("Locking ") {
            if locked.is_some() {
                return Err(invalid("multiple Cargo resolutions in one capture"));
            }
            locked = rest
                .split_whitespace()
                .next()
                .and_then(|n| n.parse::<usize>().ok());
        }
        if line.is_empty()
            || line.starts_with("note: ")
            || line.starts_with("Running as unit: ")
            || line.starts_with("cargo wrapper: ")
            || line.starts_with("cargo seed: ")
            || line.starts_with("Blocking waiting for file lock ")
            || line.starts_with("Locking ")
        {
            continue;
        }
        let mut words = line.split_whitespace();
        let Some(action @ ("Adding" | "Removing" | "Updating" | "Downgrading" | "Unchanged")) =
            words.next()
        else {
            return Err(refused(
                line,
                "unexpected Cargo output, inspect the verbose dry run",
            ));
        };
        if action == "Updating"
            && (line.ends_with(" index") || line.starts_with("Updating git repository "))
        {
            continue;
        }
        if words.next().is_none()
            || !words
                .next()
                .is_some_and(|v| v.starts_with('v') && v.len() > 1)
        {
            return Err(refused(
                line,
                "unrecognized Cargo action, check the verbose dry run",
            ));
        }
        if line.contains("://") && line.contains('@') {
            return Err(invalid("remove credentialed URLs from Cargo sources"));
        }
        rows.push(line);
    }
    if !complete
        || locked.is_none()
        || locked.is_some_and(|n| {
            n > rows
                .iter()
                .filter(|line| !line.starts_with("Unchanged ") && !line.starts_with("Removing "))
                .count()
        })
    {
        return Err(invalid(
            "incomplete Cargo update evidence, repeat the verbose dry run",
        ));
    }
    Ok(rows)
}

pub(super) fn check_edges(tree: &dyn Tree, ws: &Workspace, root: &RelPath) -> Result<()> {
    let options = LoadOptions::default();
    let lock = LockedCatalog::load(tree, &join(root, "Cargo.lock")?, &options)?;
    super::super::registry::check_edges(&lock, ws, &options, &patches(tree, root)?)
}

pub(super) fn patches(tree: &dyn Tree, root: &RelPath) -> Result<Vec<raf_source::DependencySpec>> {
    let file = join(root, "Cargo.toml")?;
    super::super::lints::manifest(&file, &read(tree, &file)?)?
        .crates_io_patches()
        .map_err(|source| crate::Error::LintManifest {
            file: file.to_string(),
            source,
        })
}

impl DependencyGate {
    pub(super) fn freshness_level(&self, key: &str) -> Result<Level> {
        match Level::parse(self.settings.optional(key)?.unwrap_or("required"))? {
            Level::Ratchet => Err(invalid("freshness supports required or suggested")),
            level => Ok(level),
        }
    }

    /// Digest the resolution inputs for comparison before and after external capture.
    ///
    /// # Errors
    /// Fails when any workspace, manifest, configuration or lock cannot be read.
    pub fn input_id(&self, tree: &dyn Tree) -> Result<String> {
        let mut digest = Sha256::new();
        for file in self.input_files(tree)? {
            frame(&mut digest, file.as_str().as_bytes());
            frame(&mut digest, read(tree, &file)?.as_bytes());
        }
        Ok(thin_rust_hex::Lower(&digest.finalize()).to_string())
    }

    /// List the local files which bind a capture to the consumer.
    ///
    /// # Errors
    /// Returns a source error if workspace discovery fails.
    pub fn input_files(&self, tree: &dyn Tree) -> Result<BTreeSet<RelPath>> {
        let mut files = BTreeSet::from([path("raf-deps.ttl")?]);
        for root in &self.roots {
            for file in ["Cargo.toml", "Cargo.lock"] {
                files.insert(join(root, file)?);
            }
            for package in Workspace::member_packages(tree, root, &LoadOptions::default())? {
                files.insert(package.manifest);
            }
            for file in [
                ".cargo/config",
                ".cargo/config.toml",
                "rust-toolchain.toml",
                "rust-toolchain",
            ] {
                let config = file.starts_with(".cargo/");
                let file = join(root, file)?;
                if let Some(text) = optional(tree, &file)? {
                    if config && super::super::lints::manifest(&file, &text)?.has_include() {
                        return Err(invalid(format!(
                            "inline included Cargo settings in {file} before capture"
                        )));
                    }
                    files.insert(file);
                }
            }
        }
        Ok(files)
    }

    /// List the remote observations needed for a capture, excluding reviewed exact revisions.
    ///
    /// # Errors
    /// Returns a load error if a workspace lock is missing or malformed.
    pub fn git_refs(&self, tree: &dyn Tree) -> Result<BTreeMap<String, String>> {
        let mut refs = BTreeMap::new();
        for root in &self.roots {
            let lock =
                LockedCatalog::load(tree, &join(root, "Cargo.lock")?, &LoadOptions::default())?;
            for source in lock
                .packages()
                .filter_map(LockedPackage::source)
                .filter(|s| s.kind() == LockedSourceKind::Git)
            {
                let repo = source.repository();
                let policy = self.git.get(repo);
                if policy.is_some_and(|p| p.many("revision").next().is_some()) {
                    continue;
                }
                let branch = policy
                    .and_then(|p| p.many("branch").next())
                    .unwrap_or("HEAD");
                refs.insert(repo.to_owned(), branch.to_owned());
            }
        }
        Ok(refs)
    }

    /// Seal a complete set of successful host dry runs and Git ref observations.
    /// The capture timestamp is UTC seconds supplied by the host.
    ///
    /// # Errors
    /// Refuses changed inputs, incomplete evidence and unexpected workspaces or Git heads.
    pub fn snapshot(
        &self,
        tree: &dyn Tree,
        before: &str,
        captured: u64,
        cargo: &BTreeMap<String, String>,
        git: &BTreeMap<String, String>,
    ) -> Result<String> {
        if self.input_id(tree)? != before || captured == 0 || cargo.len() != self.roots.len() {
            return Err(invalid(
                "resolution inputs changed or missing, repeat capture",
            ));
        }
        let mut header = document::root("raf-freshness-1");
        header.put("inputs", before);
        header.put("captured", captured.to_string());
        let mut rows = BTreeMap::new();
        for root in &self.roots {
            let mut row = Row::default();
            row.put("workspace", root.to_string());
            let output = cargo
                .get(&root.to_string())
                .ok_or_else(|| invalid(format!("missing dry run for {root}")))?;
            for change in actions(output)? {
                row.put("change", masked(change));
            }
            rows.insert(format!("#workspace-{}", rows.len()), row);
        }
        // The stored key is masked, so the supplied one is matched against the sources first.
        let wanted = self.git_refs(tree)?;
        for (repo, observation) in git {
            // The key is unchecked command-line text, so no part of it is printed.
            if !wanted.contains_key(repo) {
                return Err(invalid(
                    "no locked source asks for a supplied observation, copy each URL as deps inputs lists it",
                ));
            }
            let (branch, hash) = observation
                .rsplit_once('@')
                .ok_or_else(|| invalid("supply branch@hash"))?;
            revision(hash)?;
            let mut row = Row::default();
            row.put("repository", masked(repo));
            row.put("branch", branch);
            row.put("revision", hash);
            rows.insert(format!("#git-{}", rows.len()), row);
        }
        let output = document::render(&header, &rows)?;
        self.compare(tree, &output, &mut DependencyReport::default())?;
        Ok(output)
    }

    /// Read the validated capture time for an external age policy.
    ///
    /// # Errors
    /// Returns a refusal for missing, malformed or stale input evidence.
    pub fn captured(&self, tree: &dyn Tree) -> Result<u64> {
        self.compare(
            tree,
            &read(tree, &path(SNAPSHOT)?)?,
            &mut DependencyReport::default(),
        )
    }

    pub(super) fn verify_snapshot(
        &self,
        tree: &dyn Tree,
        report: &mut DependencyReport,
    ) -> Result<()> {
        self.compare(tree, &read(tree, &path(SNAPSHOT)?)?, report)?;
        Ok(())
    }

    fn compare(&self, tree: &dyn Tree, input: &str, report: &mut DependencyReport) -> Result<u64> {
        let (header, rows, _) = document::read(input, "raf-freshness-1", false)?;
        header.closed(&["schema", "inputs", "captured"])?;
        if header.one("inputs")? != self.input_id(tree)? {
            return Err(invalid(
                "snapshot inputs changed, refresh the dependency snapshot",
            ));
        }
        let mut workspaces = BTreeMap::new();
        let mut git = BTreeMap::new();
        for row in rows.values() {
            if let Some(root) = row.optional("workspace")? {
                row.closed(&["workspace", "change"])?;
                if workspaces.insert(root, row).is_some() {
                    return Err(invalid("duplicate workspace evidence"));
                }
            } else {
                row.closed(&["repository", "branch", "revision"])?;
                masked_already(row.one("repository")?)?;
                revision(row.one("revision")?)?;
                if git.insert(row.one("repository")?, row).is_some() {
                    return Err(invalid("duplicate Git observation"));
                }
            }
        }
        let mut seen: BTreeMap<String, String> = BTreeMap::new();
        let options = LoadOptions::default();
        for root in &self.roots {
            let evidence = workspaces
                .remove(root.to_string().as_str())
                .ok_or_else(|| invalid(format!("missing snapshot for {root}")))?;
            let lock = LockedCatalog::load(tree, &join(root, "Cargo.lock")?, &options)?;
            let members = Workspace::member_packages(tree, root, &options)?;
            let names: BTreeSet<_> = members.iter().map(|p| p.name.as_str()).collect();
            for change in evidence.many("change") {
                masked_already(change)?;
                self.update(change, root, &lock, &names, report)?;
            }
            for pkg in lock.packages() {
                if let Some(source) = pkg.source().filter(|s| s.kind() == LockedSourceKind::Git) {
                    let repo = source.repository();
                    let shown = masked(repo);
                    let actual = source
                        .revision()
                        .ok_or_else(|| invalid("missing Git pin"))?;
                    if let Some(LockedGitReference::Revision(request)) = source.reference()
                        && request.len() == 40
                        && request.bytes().all(|b| b.is_ascii_hexdigit())
                        && !request.eq_ignore_ascii_case(actual)
                    {
                        return Err(invalid(format!(
                            "Git revision and lock disagree for {shown}"
                        )));
                    }
                    let policy = self.git.get(repo);
                    let expected = if let Some(approved) =
                        policy.and_then(|rule| rule.many("revision").next())
                    {
                        approved
                    } else {
                        let branch = policy
                            .and_then(|rule| rule.many("branch").next())
                            .unwrap_or("HEAD");
                        let observed = git.get(shown.as_str()).ok_or_else(|| {
                            invalid(format!("missing {shown} {branch} observation"))
                        })?;
                        if observed.one("branch")? != branch {
                            return Err(invalid(format!("wrong branch for {shown}")));
                        }
                        // One observation cannot serve two sources.
                        if seen
                            .insert(shown.clone(), repo.to_owned())
                            .is_some_and(|earlier| earlier != repo)
                        {
                            return Err(invalid(format!(
                                "two Git sources differ only in the user information of {shown}; use one URL for both, or approve a revision for one"
                            )));
                        }
                        observed.one("revision")?
                    };
                    if actual != expected {
                        let mut row = package_row(root, &lock, pkg, &names);
                        row.put("summary", format!("Git pin differs for {shown}"));
                        row.put("lockedRevision", actual);
                        row.put("resolvedRevision", expected);
                        report.push(row, self.freshness_level("pins")?)?;
                    }
                }
            }
        }
        if !workspaces.is_empty() || seen.len() != git.len() {
            return Err(invalid("unexpected snapshot observations"));
        }
        header
            .one("captured")?
            .parse()
            .ok()
            .filter(|v| *v > 0 && i64::try_from(*v).is_ok())
            .ok_or_else(|| invalid("invalid snapshot time"))
    }

    fn update(
        &self,
        change: &str,
        root: &RelPath,
        lock: &LockedCatalog,
        names: &BTreeSet<&str>,
        report: &mut DependencyReport,
    ) -> Result<()> {
        let mut parts = change.split_whitespace();
        let action = parts
            .next()
            .ok_or_else(|| refused(change, "unexpected Cargo change"))?;
        let name = parts
            .next()
            .ok_or_else(|| refused(change, "unexpected Cargo change"))?;
        let version = parts
            .next()
            .and_then(|v| v.strip_prefix('v'))
            .ok_or_else(|| refused(change, "unexpected Cargo change"))?;
        let mut candidates = lock
            .packages()
            .filter(|p| p.name() == name && p.version() == version);
        let mut row = if let Some(pkg) = candidates.next().filter(|_| candidates.next().is_none()) {
            package_row(root, lock, pkg, names)
        } else {
            let mut row = Row::default();
            row.put("workspace", root.to_string());
            row.put("package", name);
            row.put("scope", "unknown");
            row
        };
        row.put("summary", change);
        let held = change
            .split_once("(available: v")
            .and_then(|(_, rest)| rest.split([')', ' ']).next());
        if let Some(value) = held {
            row.put("available", value);
        }
        if let Some((_, next)) = change.split_once(" -> v") {
            row.put(
                "resolved",
                next.split_whitespace()
                    .next()
                    .ok_or_else(|| refused(change, "unexpected Cargo change"))?,
            );
        }
        // Cargo follows its own selectors. Only the full observation can decide
        // whether a hash change agrees with the consumer's selected reference.
        let mut level = if change.contains(" -> #") {
            if !lock.packages().any(|p| {
                p.name() == name
                    && p.version() == version
                    && p.source()
                        .is_some_and(|s| s.kind() == LockedSourceKind::Git)
            }) {
                return Err(invalid("Git update without a matching locked package"));
            }
            Level::Suggested
        } else {
            self.freshness_level("updates")?
        };
        if action == "Unchanged" {
            if held.is_none() {
                if !change.contains("(requires Rust ") {
                    return Err(refused(change, "unexpected Cargo change"));
                }
                level = Level::Suggested;
            } else {
                level = self.freshness_level("held")?;
            }
        } else if !matches!(action, "Updating" | "Adding" | "Removing" | "Downgrading") {
            return Err(refused(change, "unexpected Cargo change"));
        }
        if held.is_some() && self.freshness_level("held")? == Level::Required {
            level = Level::Required;
        }
        report.push(row, level)
    }
}

fn package_row(
    root: &RelPath,
    lock: &LockedCatalog,
    pkg: &LockedPackage,
    names: &BTreeSet<&str>,
) -> Row {
    let mut row = Row::default();
    row.put("workspace", root.to_string());
    row.put("package", pkg.name());
    row.put("locked", pkg.version());
    let mut scope = "transitive";
    for owner in lock.packages().filter(|p| {
        p.source().is_none() && names.contains(p.name()) && p.dependencies().contains(&pkg.id())
    }) {
        scope = "direct";
        row.put("owner", owner.name());
    }
    row.put("scope", scope);
    row
}

#[cfg(test)]
mod tests {
    use super::{DependencyGate, DependencyReport, Row, document};
    use raf_source::{MemoryTree, RelPath};
    use std::collections::BTreeMap;

    type Test = Result<(), Box<dyn std::error::Error>>;

    // A snapshot that an older release sealed can hold a whole URL. It is refused without the
    // secret, so a refresh removes it from the tracked file. The masked row beside it passes.
    #[test]
    fn a_sealed_snapshot_with_an_unmasked_url_is_refused_beside_a_masked_one() -> Test {
        let tree = MemoryTree::from([
            (
                "raf-deps.ttl",
                "VERSION \"1.2\"\nPREFIX raf: <https://blackcatinformatics.ca/raf/report/1#>\n<> raf:schema \"raf-deps-1\" ; raf:root \".\" ; raf:catalog \"local.ttl\" .\n",
            ),
            (
                "local.ttl",
                "VERSION \"1.2\"\nPREFIX raf: <https://blackcatinformatics.ca/raf/report/1#>\n<> raf:schema \"raf-providers-1\" .\n<#codec> raf:provider \"small\" ; raf:summary \"Use a codec\" ; raf:guide \"guide\" ; raf:caveat \"Check case\" ; raf:package \"hex\" .\n",
            ),
            (
                "Cargo.toml",
                "[workspace]\n[package]\nname='app'\nversion='1.0.0'\n",
            ),
            (
                "Cargo.lock",
                "version=4\n[[package]]\nname='app'\nversion='1.0.0'\n",
            ),
            ("src/lib.rs", ""),
        ]);
        let gate = DependencyGate::load(&tree, &BTreeMap::new(), false)?;
        for (url, refused_for) in [
            ("https://host.test/x", None),
            (
                "https://host.test/x?token=hunter2",
                Some("refresh the dependency snapshot"),
            ),
            (
                "https://host.test/x#hunter2",
                Some("refresh the dependency snapshot"),
            ),
            (
                "https://user:hunter2@host.test/x",
                Some("refresh the dependency snapshot"),
            ),
            (
                "https://public.test/x,https://user:hunter2@host.test/x",
                Some("refresh the dependency snapshot"),
            ),
            // A non-breaking space is not a word boundary.
            (
                "https://host.test/x?token=prefix\u{a0}hunter2",
                Some("refresh the dependency snapshot"),
            ),
            // The reader refuses a control character before any URL is read.
            (
                "https://public.test/x)\t(https://user:hunter2@host.test/x",
                Some("change text"),
            ),
        ] {
            let mut header = document::root("raf-freshness-1");
            header.put("inputs", gate.input_id(&tree)?);
            header.put("captured", "42");
            let mut row = Row::default();
            row.put("workspace", RelPath::root().to_string());
            row.put("change", format!("Updating app v1.0.0 ({url}) -> v1.1.0"));
            let sealed = document::render(&header, &BTreeMap::from([("#w".into(), row)]))?;
            let result = gate.compare(&tree, &sealed, &mut DependencyReport::default());
            let refusal = result.err().map(|error| error.to_string());
            assert_eq!(refusal.is_none(), refused_for.is_none(), "{refusal:?}");
            if let (Some(text), Some(reason)) = (refusal, refused_for) {
                assert!(text.contains(reason), "{text}");
                assert!(!text.contains("hunter2"), "{text}");
            }
        }
        Ok(())
    }
}
