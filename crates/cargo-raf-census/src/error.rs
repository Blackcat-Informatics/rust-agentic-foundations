// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! Preserve library and bounded host execution failures at the CLI boundary.

use std::{error::Error as StdError, fmt};

#[derive(Debug)]
pub(crate) enum Error {
    CapnpHistory(raf_census::capnp_history::Error),
    CapnpPersistence(Box<raf_census::capnp_history::persistence::Error>),
    CapnpReaderAdmission(Box<raf_census::capnp_history::persistence::admission::Error>),
    CapnpMigrationAdmission(Box<raf_census::capnp_history::persistence::migration::Error>),
    CapnpReaderEvidence(raf_census::capnp_history::reader_evidence::Error),
    Census(raf_census::Error),
    /// A load passed the limit of index records that the caller can set.
    ItemLimit(raf_census::Error),
    Embedded(raf_census::embedded::Error),
    Source(raf_source::LoadError),
    /// A command whose implementation is available only on Linux in this version.
    /// Constructed only where the platform condition of the lint module is false.
    #[cfg(not(target_os = "linux"))]
    UnsupportedPlatform {
        command: &'static str,
        platform: &'static str,
    },
}

impl From<raf_census::capnp_history::Error> for Error {
    fn from(error: raf_census::capnp_history::Error) -> Self {
        Self::CapnpHistory(error)
    }
}

impl From<raf_census::capnp_history::persistence::Error> for Error {
    fn from(error: raf_census::capnp_history::persistence::Error) -> Self {
        Self::CapnpPersistence(Box::new(error))
    }
}

impl From<raf_census::capnp_history::persistence::admission::Error> for Error {
    fn from(error: raf_census::capnp_history::persistence::admission::Error) -> Self {
        Self::CapnpReaderAdmission(Box::new(error))
    }
}

impl From<raf_census::capnp_history::reader_evidence::Error> for Error {
    fn from(error: raf_census::capnp_history::reader_evidence::Error) -> Self {
        Self::CapnpReaderEvidence(error)
    }
}

impl From<raf_census::capnp_history::persistence::migration::Error> for Error {
    fn from(error: raf_census::capnp_history::persistence::migration::Error) -> Self {
        Self::CapnpMigrationAdmission(Box::new(error))
    }
}

impl Error {
    pub(crate) const fn exit_code(&self) -> u8 {
        if matches!(
            self,
            Self::Census(raf_census::Error::RegistrationRequired { .. })
        ) {
            2
        } else {
            1
        }
    }
}

impl From<raf_census::Error> for Error {
    fn from(error: raf_census::Error) -> Self {
        Self::Census(error)
    }
}

impl From<raf_census::embedded::Error> for Error {
    fn from(error: raf_census::embedded::Error) -> Self {
        Self::Embedded(error)
    }
}

impl From<raf_source::LoadError> for Error {
    fn from(error: raf_source::LoadError) -> Self {
        Self::Source(error)
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::CapnpHistory(error) => error.fmt(f),
            Self::CapnpPersistence(error) => error.fmt(f),
            Self::CapnpReaderAdmission(error) => error.fmt(f),
            Self::CapnpMigrationAdmission(error) => error.fmt(f),
            Self::CapnpReaderEvidence(error) => error.fmt(f),
            Self::Census(error) => error.fmt(f),
            Self::ItemLimit(error) => write!(
                f,
                "{error}; the command gives no result: select fewer packages or raise --max-item-bytes"
            ),
            Self::Embedded(error) => error.fmt(f),
            Self::Source(error) => error.fmt(f),
            #[cfg(not(target_os = "linux"))]
            Self::UnsupportedPlatform { command, platform } => write!(
                f,
                "{command} is available only on Linux in this version, and this build targets {platform}; run it on a Linux host"
            ),
        }
    }
}

impl StdError for Error {
    fn source(&self) -> Option<&(dyn StdError + 'static)> {
        match self {
            Self::CapnpHistory(error) => Some(error),
            Self::CapnpPersistence(error) => Some(error.as_ref()),
            Self::CapnpReaderAdmission(error) => Some(error.as_ref()),
            Self::CapnpMigrationAdmission(error) => Some(error.as_ref()),
            Self::CapnpReaderEvidence(error) => Some(error),
            Self::Census(error) | Self::ItemLimit(error) => Some(error),
            Self::Embedded(error) => Some(error),
            Self::Source(error) => Some(error),
            #[cfg(not(target_os = "linux"))]
            Self::UnsupportedPlatform { .. } => None,
        }
    }
}
