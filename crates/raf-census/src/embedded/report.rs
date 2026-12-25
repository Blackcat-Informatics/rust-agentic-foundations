// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! Independent admitted RDF evidence. Reading claims never constructs source proof.

mod read;
mod write;

use super::{
    derives::Derives,
    output::OutputFailure,
    resource::{Meter, stream_admitted},
    schema::Graph,
};
use crate::report::mint;

pub(super) const VOCAB: &str = "https://blackcatinformatics.ca/raf/census/embedded/1#";
const FORM: usize = 2;
pub(super) const PRELUDE_PROFILE: &str = "rust-declared-prelude-values-v1";
/// What the report supposes and the loaded source cannot show: a manifest names a package, and
/// not the library of a package that is not loaded. A loaded library with such a name is seen.
pub(super) const ASSUMPTION: &str =
    "no dependency outside the loaded source has a library named core, std or rustfmt";

/// Imported shape-checked claims, not an Analysis, Matches or binding proof.
pub(super) struct Claims<'m> {
    graph: Graph<'m>,
}
impl<'m> Claims<'m> {
    pub(super) fn produce<R>(
        matches: &'m super::pairing::Matches<'_>,
        observe: impl for<'f> FnOnce(Result<Self, OutputFailure<'f>>) -> R,
    ) -> R {
        write::graph(matches, |outcome| match outcome {
            Ok(graph) => {
                let analysis = &matches.analysis;
                Self::from_graph(graph, analysis.meter(), &analysis.derives, observe)
            }
            Err(cause) => observe(Err(cause)),
        })
    }
    pub(super) fn from_graph<R>(
        graph: Graph<'m>,
        meter: &'m Meter,
        derives: &Derives,
        observe: impl for<'f> FnOnce(Result<Self, OutputFailure<'f>>) -> R,
    ) -> R {
        match read::validate(&graph, meter, derives) {
            Ok(()) => observe(Ok(Self { graph })),
            Err(cause) => observe(Err(OutputFailure::failure(&cause))),
        }
    }
    pub(super) fn from_text<R>(
        text: &str,
        format: raf_rdf::Format,
        meter: &'m Meter,
        derives: &Derives,
        observe: impl for<'f> FnOnce(Result<Self, OutputFailure<'f>>) -> R,
    ) -> R {
        raf_rdf::AdmittedGraph::import_captured(
            text,
            format,
            || meter.native(),
            meter.progress(),
            meter.capture(),
            |outcome| match outcome {
                Ok(graph) => Self::from_graph(graph, meter, derives, observe),
                Err(cause) => observe(Err(OutputFailure::import(&cause))),
            },
        )
    }
    pub(super) fn write<R>(
        &self,
        format: raf_rdf::Format,
        meter: &'m Meter,
        destination: &mut dyn std::io::Write,
        observe: impl for<'f> FnOnce(Result<(), OutputFailure<'f>>) -> R,
    ) -> std::io::Result<R> {
        stream_admitted(meter, &self.graph, format, destination, observe)
    }
}

pub(super) fn key_with_memory<'a, S: purrdf_lex::allocation::Admission + ?Sized>(
    kind: &str,
    parts: impl IntoIterator<Item = &'a str>,
    memory: &mut purrdf_lex::allocation::Memory<'_, S>,
) -> Result<String, purrdf_lex::allocation::StorageError> {
    let mut name = memory.string_with_progress("#")?;
    memory.push_str_with_progress(&mut name, kind)?;
    for part in parts {
        memory.push_str_with_progress(&mut name, "/")?;
        let encoded = mint::part_with_memory(part, memory)?;
        let result = memory.push_str_with_progress(&mut name, &encoded);
        if let std::borrow::Cow::Owned(encoded) = encoded {
            memory.release_string(encoded)?;
        }
        result?;
    }
    Ok(name)
}

const OWNER_TEXT: &[&str] = &[
    "manifest",
    "package",
    "targetRoot",
    "targetKind",
    "targetName",
    "cratePath",
    "symbol",
];
const OWNER_NUMBERS: &[&str] = &[
    "manifestAuthority",
    "targetRootAuthority",
    "itemStartByte",
    "itemEndByte",
];

#[cfg(test)]
pub(in crate::embedded) mod tests;
