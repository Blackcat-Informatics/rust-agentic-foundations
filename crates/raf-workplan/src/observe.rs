// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! The parts of a gate check, reported as each one ends. The library reads no
//! clock: a caller that wants times reads its own clock when a part ends.

use std::fmt;

/// A part of [`Gate::try_check_observed`](crate::Gate::try_check_observed).
///
/// A check runs every part once and in this order, whatever it finds. The time
/// between the end of one part and the end of the next belongs to the next.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
pub enum CheckPart {
    /// The source workspace is read, parsed and indexed.
    Source,
    /// The tracked paths of the checkout are listed.
    Tracked,
    /// The documents and the records are read.
    Documents,
    /// The documents are related to each other and their bindings resolved.
    Graph,
    /// The rules of the document model are judged.
    Rules,
    /// Two-way coverage of the packages in the scope of the coverage record.
    Coverage,
    /// The rationale rules are judged.
    Rationale,
    /// The recorded diagram assets are read.
    Assets,
    /// The generated blocks are compared with what the graph gives.
    Generated,
    /// The content rules of the delivered capabilities.
    Content,
    /// The claims of the delivered capabilities.
    Claims,
    /// Two-way coverage of the packages that only a binding reaches.
    Explained,
    /// The orphan lines of each package against their ceilings.
    Lines,
    /// The required reviews and the measured evidence.
    Evidence,
}

impl CheckPart {
    /// The word that names the part in output.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Source => "source",
            Self::Tracked => "tracked",
            Self::Documents => "documents",
            Self::Graph => "graph",
            Self::Rules => "rules",
            Self::Coverage => "coverage",
            Self::Rationale => "rationale",
            Self::Assets => "assets",
            Self::Generated => "generated",
            Self::Content => "content",
            Self::Claims => "claims",
            Self::Explained => "explained",
            Self::Lines => "lines",
            Self::Evidence => "evidence",
        }
    }
}

impl fmt::Display for CheckPart {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

/// What is told of each part as it ends.
pub(crate) type Observer<'o> = dyn FnMut(CheckPart) + 'o;

/// The observer of a caller that asked for none.
pub(crate) const fn unobserved(_: CheckPart) {}
