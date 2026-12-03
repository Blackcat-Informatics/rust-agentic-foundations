// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! The one helper every fixture that reconciles or completes a change uses to
//! give the authored sections the change affects a current assessment.
//!
//! The record is built by the real [`Workplan::assessment_record`], and on a
//! disk created or renewed by the real [`Workplan::record_assessment_in`],
//! from the documents as they are when the helper runs, so the assessment is
//! current for exactly that state: an edit made afterwards makes it stale, as
//! it does for an author. A section whose record cannot be built (a bound
//! symbol that does not resolve, a claim on a record that does not load, a
//! capability that does not load) gets none, and what it owes stays visible.
//! A record that was built and cannot be written fails the test.
//!
//! The file needs nothing else of the support module, so the tests of the
//! command-line crate include it as it is. The fixtures over an in-memory tree
//! reach it through `synced::assessed`.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use raf_okf::{Actor, AssessmentVerdict};
use raf_source::{DiskTree, EntryKind, RelPath, Tree};
use raf_workplan::assessment::AssessmentRequest;
use raf_workplan::record::{RecordError, RecordOptions, RecordStore};
use raf_workplan::{Gate, Workplan};

/// The path and text of an assessment by `by` with `verdict` of each authored
/// section in the `affects` of `change`, for the documents of `plan`.
pub fn records_of(
    plan: &Workplan<'_>,
    change: &str,
    verdict: AssessmentVerdict,
    by: Actor,
) -> Vec<(String, String)> {
    let Ok(impact) = plan.impact(change) else {
        return Vec::new();
    };
    impact
        .sections
        .iter()
        .filter_map(|section| {
            let request = AssessmentRequest::new(section.to_string(), verdict, by);
            let record = plan.assessment_record(&request).ok()?;
            let path = record.path().ok()?.to_string();
            let text = record.text(&RecordOptions::new()).ok()?;
            Some((path, text))
        })
        .collect()
}

/// Record a current accepted assessment by an agent of each authored section
/// `change` affects in the repository at `root`, and return the paths written.
pub fn assess_on_disk(root: &Path, change: &str) -> Vec<String> {
    assess_on_disk_as(root, change, AssessmentVerdict::Accepted, Actor::Agent)
}

/// As [`assess_on_disk`], with the verdict `verdict` by `by`.
///
/// # Panics
/// When the fixture does not open, or a record that was built cannot be
/// written: the write failure is the test's failure, never a missing record.
#[expect(
    clippy::panic,
    reason = "the assertion reports the unexpected outcome and terminates the test"
)]
pub fn assess_on_disk_as(
    root: &Path,
    change: &str,
    verdict: AssessmentVerdict,
    by: Actor,
) -> Vec<String> {
    let opened = Gate::workspace(root)
        .tracked_paths(Vec::new())
        .open()
        .unwrap_or_else(|error| panic!("the fixture opens: {error}"));
    let plan = opened.workplan();
    let Ok(impact) = plan.impact(change) else {
        return Vec::new();
    };
    impact
        .sections
        .iter()
        .filter_map(|section| {
            let request = AssessmentRequest::new(section.to_string(), verdict, by);
            // A section whose record cannot be built gets none.
            plan.assessment_record(&request).ok()?;
            let mut store = PlainStore::new(root);
            let assessed = plan
                .record_assessment_in(&mut store, &request)
                .unwrap_or_else(|error| panic!("the assessment of {section} is written: {error}"));
            Some(assessed.path.to_string())
        })
        .collect()
}

/// A record store that reads the fixture through [`DiskTree`] and writes each
/// record with a plain file write. Descriptor-relative publication is a
/// Linux-only contract with tests of its own; this store gives the fixtures
/// the library's create-or-renew text on every host.
struct PlainStore {
    root: PathBuf,
    tree: Option<DiskTree>,
}

impl PlainStore {
    fn new(root: &Path) -> Self {
        Self {
            root: root.to_path_buf(),
            tree: None,
        }
    }

    fn write(&mut self, path: &RelPath, text: &str) -> Result<(), RecordError> {
        let target = self.root.join(path.as_str());
        let written = target
            .parent()
            .map_or(Ok(()), fs::create_dir_all)
            .and_then(|()| fs::write(&target, text));
        // The next read sees the written file.
        self.tree = None;
        written.map_err(|source| RecordError::Write {
            path: path.to_string(),
            source,
        })
    }
}

impl RecordStore for PlainStore {
    fn tree(&mut self) -> Result<&dyn Tree, RecordError> {
        let tree = match self.tree.take() {
            Some(tree) => tree,
            None => DiskTree::new(&self.root).map_err(|source| RecordError::Write {
                path: self.root.display().to_string(),
                source: io::Error::other(source),
            })?,
        };
        Ok(self.tree.insert(tree))
    }

    fn create_new(&mut self, path: &RelPath, text: &str) -> Result<(), RecordError> {
        if self.inspect(path)?.is_some() {
            return Err(RecordError::Exists { path: path.clone() });
        }
        self.write(path, text)
    }

    fn replace(&mut self, path: &RelPath, text: &str) -> Result<(), RecordError> {
        if self.inspect(path)? != Some(EntryKind::File) {
            return Err(RecordError::Missing { path: path.clone() });
        }
        self.write(path, text)
    }
}
