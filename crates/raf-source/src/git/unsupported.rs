// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! A repository cannot exist on this target. Keep the same interface for
//! callers that can work with other sources without opening a repository.

use super::{Commit, Entry, Error, Repository};
use purrdf_lex::allocation::{Admission, Memory};
use std::path::{Path, PathBuf};

pub(crate) fn host_error() -> std::io::Error {
    std::io::Error::new(
        std::io::ErrorKind::Unsupported,
        "reading an on-disk Git repository requires a Unix or Windows host",
    )
}

// The private uninhabited field proves that no method can receive a handle.
macro_rules! reads {
    ($($name:ident($($argument:ty),*) -> $result:ty;)*) => {
        $(
            #[doc = concat!("The `", stringify!($name), "` operation requires a native repository.")]
            pub fn $name(&self, $(_: $argument),*) -> $result {
                match self.inner {}
            }
        )*
    };
}

impl Repository {
    pub(super) fn discover_bounded(_: impl AsRef<Path>, _: usize) -> Result<Option<Self>, Error> {
        Err(Error::native("discover", host_error()))
    }

    reads! {
        git_dir() -> &Path;
        common_dir() -> &Path;
        work_dir() -> Option<&Path>;
        main_work_dir() -> Result<Option<PathBuf>, Error>;
        resolve_commit(&str) -> Result<String, Error>;
        default_branch_ref() -> Result<String, Error>;
        merge_base(&str, &str) -> Result<Option<String>, Error>;
        tracked_paths(usize) -> Result<Option<Vec<String>>, Error>;
        commit(&str) -> Result<Commit, Error>;
        is_shallow() -> Result<bool, Error>;
        relative_history_paths() -> Result<bool, Error>;
        entry_at(&str, &str) -> Result<Option<Entry>, Error>;
    }

    pub(crate) fn tree_admitted<S: Admission + ?Sized>(
        &self,
        _: &str,
        _: usize,
        _: &mut Memory<'_, S>,
    ) -> Result<Vec<Entry>, Error> {
        match self.inner {}
    }

    pub(crate) fn blob_admitted<S: Admission + ?Sized>(
        &self,
        _: &str,
        _: usize,
        _: &mut Memory<'_, S>,
    ) -> Result<Vec<u8>, Error> {
        match self.inner {}
    }
}
