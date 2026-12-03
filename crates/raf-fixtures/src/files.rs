// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! Fixture files written to disk.

use std::path::Path;

/// Writes `files` below `dir`, creating each file and its directories in
/// the order given.
#[expect(
    clippy::expect_used,
    reason = "fixture prerequisites and required observations carry their assertion messages"
)]
pub fn write<'a>(dir: &Path, files: impl IntoIterator<Item = &'a (&'a str, &'a str)>) {
    for (path, text) in files {
        let path = dir.join(path);
        std::fs::create_dir_all(path.parent().expect("a fixture file has a parent"))
            .expect("the fixture directory is created");
        std::fs::write(&path, text).expect("the fixture file is written");
    }
}

/// Writes the edits of a computed `docs sync` below `root` as plain files.
///
/// Descriptor-relative publication is a Linux-only contract with tests of its
/// own. The fixtures that sync read the synced state on every host, so they
/// write the computed text directly.
///
/// # Panics
/// When the report carries diagram assets, which only publication writes, or
/// a file cannot be written.
#[expect(
    clippy::expect_used,
    reason = "fixture prerequisites and required observations carry their assertion messages"
)]
pub fn write_sync(root: &Path, report: &raf_workplan::SyncReport) {
    assert!(
        report.diagram_assets.is_none(),
        "the fixture sync writes no diagram assets"
    );
    for (path, text) in &report.edits {
        let target = root.join(path.as_str());
        if let Some(parent) = target.parent() {
            std::fs::create_dir_all(parent).expect("a fixture directory");
        }
        std::fs::write(&target, text).expect("the synced fixture file");
    }
}
