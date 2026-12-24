// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! One admitted normalized body and native RDF term emitter supply both formats.

use crate::view::GraphView;
use crate::{Error, Format, Graph, TermValue, term, vocab};
use purrdf_core::{DatasetView as _, OwnedTermFoldError, QuadIds, TermId, TermRef};
use purrdf_lex::{
    allocation::{Admission, Memory, Resident, StorageError},
    control::{ControlledError, compare_bytes},
    text_out::TextOut,
};
use std::{cmp::Ordering, fmt, io, ops::Range};

const VERSION: &str = "VERSION \"1.2\"\n";

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Spelling {
    Current,
    PurRdf4,
}

/// The rows of a graph in canonical order: by the local spelling of the subject, then the
/// property, then the object. It holds native keys and no spelling.
struct Selection<'a> {
    graph: GraphView<'a>,
    rows: Vec<QuadIds>,
    /// The rows of each subject, in the order of the subjects.
    subjects: Vec<Range<usize>>,
}

impl<'a> Selection<'a> {
    fn new<S: Admission + ?Sized, O: Admission + ?Sized>(
        graph: GraphView<'a>,
        scratch: &mut Memory<'_, S>,
        output: &mut Memory<'_, O>,
    ) -> Result<Self, Error> {
        let mut rows = Vec::new();
        for row in graph.rows() {
            scratch.admission_mut().checkpoint(1)?;
            scratch.push_copy_with_progress(&mut rows, row)?;
        }
        // Grouping by native key first compares each subject's spelling once in a sort of
        // the subjects, not once for each of its rows.
        purrdf_lex::walk::try_sort_unstable_by(&mut rows, |a, b| {
            scratch.admission_mut().checkpoint(1)?;
            Ok::<_, StorageError>(a.s.cmp(&b.s))
        })?;
        let mut subjects = Vec::<Range<usize>>::new();
        for (at, row) in rows.iter().enumerate() {
            scratch.admission_mut().checkpoint(1)?;
            match subjects.last_mut() {
                Some(group) if rows[group.start].s == row.s => group.end = at + 1,
                _ => {
                    if subjects.len() == subjects.capacity() {
                        scratch.admission_mut().checkpoint(subjects.len() as u64)?;
                    }
                    scratch.push(&mut subjects, at..at + 1)?;
                }
            }
        }
        for group in &subjects {
            purrdf_lex::walk::try_sort_unstable_by(&mut rows[group.clone()], |a, b| {
                compare_values(graph, a, b, scratch, output)
            })?;
        }
        purrdf_lex::walk::try_sort_unstable_by(&mut subjects, |a, b| {
            scratch.admission_mut().checkpoint(1)?;
            compare_iris(graph, rows[a.start].s, rows[b.start].s, scratch, output)
        })?;
        Ok(Self {
            graph,
            rows,
            subjects,
        })
    }

    fn release<S: Admission + ?Sized>(self, memory: &mut Memory<'_, S>) -> Result<(), Error> {
        memory.release_vec(self.subjects)?;
        memory.release_vec(self.rows)?;
        Ok(())
    }
}

fn iri(graph: GraphView<'_>, id: TermId) -> Result<&str, Error> {
    graph.iri(id)
}

fn local<'a, S: Admission + ?Sized>(
    graph: GraphView<'_>,
    text: &'a str,
    memory: &mut Memory<'_, S>,
) -> Result<&'a str, Error> {
    memory
        .admission_mut()
        .checkpoint(text.len().min(graph.owner.len()).saturating_add(1) as u64)?;
    Ok(term::owned_local(text, graph.owner))
}

fn compare_iris<S: Admission + ?Sized, O: Admission + ?Sized>(
    graph: GraphView<'_>,
    left: TermId,
    right: TermId,
    scratch: &mut Memory<'_, S>,
    output: &mut Memory<'_, O>,
) -> Result<Ordering, Error> {
    let a = local(graph, iri(graph, left)?, scratch)?;
    let b = local(graph, iri(graph, right)?, scratch)?;
    Ok(compare_bytes(a.as_bytes(), b.as_bytes(), &mut |units| {
        output.admission_mut().checkpoint(units)
    })?)
}

/// The order of two rows of one subject.
fn compare_values<S: Admission + ?Sized, O: Admission + ?Sized>(
    graph: GraphView<'_>,
    left: &QuadIds,
    right: &QuadIds,
    scratch: &mut Memory<'_, S>,
    output: &mut Memory<'_, O>,
) -> Result<Ordering, Error> {
    scratch.admission_mut().checkpoint(1)?;
    if left.p != right.p {
        let order = compare_bytes(
            iri(graph, left.p)?.as_bytes(),
            iri(graph, right.p)?.as_bytes(),
            &mut |units| output.admission_mut().checkpoint(units),
        )?;
        return Ok(order);
    }
    if left.o == right.o {
        return Ok(Ordering::Equal);
    }
    if let (TermRef::Iri(_), TermRef::Iri(_)) = (
        graph.dataset.resolve(left.o),
        graph.dataset.resolve(right.o),
    ) {
        return compare_iris(graph, left.o, right.o, scratch, output);
    }
    let a = value(graph, left.o, scratch)?;
    let b = value(graph, right.o, scratch)?;
    let order = a
        .try_cmp_with_control(&b, scratch, &mut |units| {
            output.admission_mut().checkpoint(units)
        })
        .map_err(|error| match error {
            ControlledError::Native(cause) | ControlledError::Control(cause) => {
                Error::Storage(cause)
            }
        })?;
    release(a, scratch)?;
    release(b, scratch)?;
    Ok(order)
}

/// One normalized object. Its storage is live while its row is compared or written.
fn value<S: Admission + ?Sized>(
    graph: GraphView<'_>,
    id: TermId,
    memory: &mut Memory<'_, S>,
) -> Result<TermValue, Error> {
    let mut value =
        graph
            .dataset
            .term_value_with_memory(id, memory, Error::Lookup, |error, _| Error::Storage(error))?;
    term::normalize_with_memory(&mut value, graph.owner, memory)?;
    Ok(value)
}

fn release<S: Admission + ?Sized>(
    value: TermValue,
    memory: &mut Memory<'_, S>,
) -> Result<(), Error> {
    value
        .release_with_memory(memory)
        .map_err(|(remaining, error)| {
            drop(remaining);
            error.into()
        })
}

/// Native emitters retain their exact spelling; this adapter owns only growth
/// and the first refusal of their original destination account.
struct Output<'o, 'a, O: Admission + ?Sized> {
    text: String,
    memory: &'o mut Memory<'a, O>,
    failure: Option<Error>,
    limit: Option<usize>,
}

impl<'o, 'a, O: Admission + ?Sized> Output<'o, 'a, O> {
    fn new(memory: &'o mut Memory<'a, O>, limit: Option<usize>) -> Self {
        Self {
            text: String::new(),
            memory,
            failure: None,
            limit,
        }
    }
    fn finish(self) -> Result<String, Error> {
        self.status()?;
        Ok(self.text)
    }
}

trait Destination: TextOut {
    fn status(&self) -> Result<(), Error>;
}

impl<O: Admission + ?Sized> Destination for Output<'_, '_, O> {
    fn status(&self) -> Result<(), Error> {
        self.failure.clone().map_or(Ok(()), Err)
    }
}

impl<O: Admission + ?Sized> fmt::Write for Output<'_, '_, O> {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        self.push_str(text);
        if self.failed() {
            Err(fmt::Error)
        } else {
            Ok(())
        }
    }
}

impl<O: Admission + ?Sized> TextOut for Output<'_, '_, O> {
    fn scan_limit(&self) -> usize {
        if self.memory.admission().progress_enabled() {
            256
        } else {
            usize::MAX
        }
    }
    fn checkpoint(&mut self, bytes: usize) -> bool {
        if self.failed() {
            return false;
        }
        if let Err(error) = self.memory.admission_mut().checkpoint(bytes as u64) {
            self.failure = Some(error.into());
        }
        !self.failed()
    }
    fn push_str(&mut self, text: &str) {
        if self.failed() {
            return;
        }
        if let Some(max_bytes) = self.limit
            && text.len() > max_bytes.saturating_sub(self.text.len())
        {
            self.failure = Some(Error::OutputLimit { max_bytes });
            return;
        }
        if let Err(error) = self.memory.push_str_with_progress(&mut self.text, text) {
            self.failure = Some(error.into());
        }
    }
    fn push(&mut self, character: char) {
        self.push_str(character.encode_utf8(&mut [0; 4]));
    }
    fn failed(&self) -> bool {
        self.failure.is_some()
    }
}

/// Text that is handed on in pieces and not kept: to the digest, or to a caller's writer.
struct Stream<'o, 'a, O: Admission + ?Sized, F> {
    next: F,
    memory: &'o mut Memory<'a, O>,
    failure: Option<Error>,
    refused: Option<io::Error>,
}

impl<'o, 'a, O: Admission + ?Sized, F: FnMut(&[u8]) -> io::Result<()>> Stream<'o, 'a, O, F> {
    const fn new(memory: &'o mut Memory<'a, O>, next: F) -> Self {
        Self {
            next,
            memory,
            failure: None,
            refused: None,
        }
    }
}

impl<O: Admission + ?Sized, F: FnMut(&[u8]) -> io::Result<()>> Destination
    for Stream<'_, '_, O, F>
{
    fn status(&self) -> Result<(), Error> {
        self.failure.clone().map_or(Ok(()), Err)
    }
}

impl<O: Admission + ?Sized, F: FnMut(&[u8]) -> io::Result<()>> fmt::Write for Stream<'_, '_, O, F> {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        self.push_str(text);
        if self.failed() {
            Err(fmt::Error)
        } else {
            Ok(())
        }
    }
}

impl<O: Admission + ?Sized, F: FnMut(&[u8]) -> io::Result<()>> TextOut for Stream<'_, '_, O, F> {
    fn scan_limit(&self) -> usize {
        if self.memory.admission().progress_enabled() {
            256
        } else {
            usize::MAX
        }
    }
    fn checkpoint(&mut self, bytes: usize) -> bool {
        if self.failed() {
            return false;
        }
        if let Err(error) = self.memory.admission_mut().checkpoint(bytes as u64) {
            self.failure = Some(error.into());
        }
        !self.failed()
    }
    fn push_str(&mut self, text: &str) {
        for extent in text.as_bytes().chunks(self.scan_limit()) {
            if !self.checkpoint(extent.len()) {
                return;
            }
            if let Err(cause) = (self.next)(extent) {
                self.refused = Some(cause);
                self.failure = Some(Error::Invariant("the destination refused the text"));
            }
        }
    }
    fn push(&mut self, character: char) {
        self.push_str(character.encode_utf8(&mut [0; 4]));
    }
    fn failed(&self) -> bool {
        self.failure.is_some()
    }
}

fn owned_iri(base: &str, text: &str, output: &mut impl Destination) {
    output.push('<');
    purrdf_lex::iri_escape::push_escaped(base, output);
    purrdf_lex::iri_escape::push_escaped(text, output);
    output.push('>');
}

fn object<S: Admission + ?Sized>(
    value: &TermValue,
    base: Option<&str>,
    spelling: Spelling,
    output: &mut impl Destination,
    scratch: &mut Memory<'_, S>,
) -> Result<(), Error> {
    let result = if base.is_some() || spelling == Spelling::PurRdf4 {
        value
            .try_write_nested_with_memory(
                output,
                ["<<( ", " ", " )>>"],
                |output, leaf, memory| match (leaf, base, spelling) {
                    (TermValue::Iri(iri), Some(base), _) if term::local(iri) => {
                        owned_iri(base, iri, output);
                        output.status()
                    }
                    (
                        TermValue::Literal {
                            lexical_form,
                            datatype,
                            language,
                            direction,
                        },
                        _,
                        Spelling::PurRdf4,
                    ) => {
                        purrdf_lex::term_syntax::write_literal_rdfc12_v3(
                            lexical_form,
                            datatype,
                            language.as_deref(),
                            direction.map(purrdf_core::RdfTextDirection::as_str),
                            output,
                        );
                        output.status()
                    }
                    _ => purrdf_core::write_term_value_with_memory(leaf, output, memory)
                        .map_err(Error::from),
                },
                |output, text, _| {
                    output.push_str(text);
                    output.status()
                },
                scratch,
            )
            .map_err(|error| match error {
                OwnedTermFoldError::Visitor(cause) => cause,
                OwnedTermFoldError::Storage(cause) => cause.into(),
            })
    } else {
        purrdf_core::write_term_value_with_memory(value, output, scratch).map_err(Error::from)
    };
    // The destination may have failed before native scratch cleanup did.
    output.status()?;
    result?;
    Ok(())
}

fn body<S: Admission + ?Sized>(
    selection: &Selection<'_>,
    base: Option<&str>,
    spelling: Spelling,
    output: &mut impl Destination,
    scratch: &mut Memory<'_, S>,
) -> Result<(), Error> {
    for row in selection
        .subjects
        .iter()
        .flat_map(|group| &selection.rows[group.clone()])
    {
        scratch.admission_mut().checkpoint(1)?;
        let subject = local(selection.graph, iri(selection.graph, row.s)?, scratch)?;
        if let Some(base) = base {
            owned_iri(base, subject, output);
        } else {
            purrdf_lex::term_syntax::write_iri(subject, output);
        }
        output.push(' ');
        purrdf_lex::term_syntax::write_iri(iri(selection.graph, row.p)?, output);
        output.push(' ');
        output.status()?;
        let object_value = value(selection.graph, row.o, scratch)?;
        object(&object_value, base, spelling, output, scratch)?;
        release(object_value, scratch)?;
        output.push_str(" .\n");
        output.status()?;
    }
    Ok(())
}

/// The snapshot IRI: the digest of the normalized text, hashed as it is produced.
fn identity<S: Admission + ?Sized, O: Admission + ?Sized>(
    selection: &Selection<'_>,
    spelling: Spelling,
    scratch: &mut Memory<'_, S>,
    output: &mut Memory<'_, O>,
) -> Result<String, Error> {
    let mut hasher = purrdf_hash::blake3::Hasher::new();
    let mut digest = Stream::new(output, |extent: &[u8]| {
        hasher.update(extent);
        Ok(())
    });
    digest.push_str(VERSION);
    body(selection, None, spelling, &mut digest, scratch)?;
    scratch.admission_mut().checkpoint(1)?;
    Ok(scratch.format_with_progress(&format_args!(
        "{}{}",
        vocab::BASE,
        purrdf_hash::hex::Lower(hasher.finalize().as_bytes())
    ))?)
}

/// The canonical text under its snapshot IRI, row by row.
fn emit<S: Admission + ?Sized>(
    selection: &Selection<'_>,
    format: Format,
    spelling: Spelling,
    base: &str,
    output: &mut impl Destination,
    scratch: &mut Memory<'_, S>,
) -> Result<(), Error> {
    match format {
        Format::Turtle => {
            output.push_str(VERSION);
            output.push_str("BASE <");
            output.push_str(base);
            output.push_str(">\n");
            output.status()?;
            body(selection, None, spelling, output, scratch)
        }
        Format::NTriples => body(selection, Some(base), spelling, output, scratch),
    }
}

/// Why a graph was not written.
#[derive(Debug)]
pub enum WriteError {
    /// The graph or an account refused.
    Graph(Error),
    /// The destination refused.
    Destination(io::Error),
}

impl fmt::Display for WriteError {
    fn fmt(&self, output: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Graph(cause) => cause.fmt(output),
            Self::Destination(cause) => cause.fmt(output),
        }
    }
}

impl std::error::Error for WriteError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(match self {
            Self::Graph(cause) => cause,
            Self::Destination(cause) => cause,
        })
    }
}

/// Write the canonical text to a caller's destination, and keep no part of it.
pub(crate) fn stream_with_memory<S: Admission + ?Sized, O: Admission + ?Sized>(
    graph: GraphView<'_>,
    format: Format,
    scratch: &mut Memory<'_, S>,
    output: &mut Memory<'_, O>,
    destination: &mut dyn io::Write,
) -> Result<(), WriteError> {
    let mut refused = None;
    let result = scratch.try_scope(|scratch| {
        let selection = Selection::new(graph, scratch, output)?;
        let base = identity(&selection, Spelling::Current, scratch, output)?;
        let mut stream = Stream::new(output, |extent: &[u8]| destination.write_all(extent));
        let result = emit(
            &selection,
            format,
            Spelling::Current,
            &base,
            &mut stream,
            scratch,
        );
        refused = stream.refused.take();
        result?;
        scratch.release_string(base)?;
        selection.release(scratch)
    });
    match (refused, result) {
        (Some(cause), _) => Err(WriteError::Destination(cause)),
        (None, Err(cause)) => Err(WriteError::Graph(cause)),
        (None, Ok(())) => destination.flush().map_err(WriteError::Destination),
    }
}

pub(crate) fn render_with_memory<S: Admission + ?Sized, O: Admission + ?Sized>(
    graph: GraphView<'_>,
    format: Format,
    scratch: &mut Memory<'_, S>,
    output: &mut Memory<'_, O>,
) -> Result<(String, String), Error> {
    render_admitted(graph, format, Spelling::Current, scratch, output, None)
}

fn render_admitted<S: Admission + ?Sized, O: Admission + ?Sized>(
    graph: GraphView<'_>,
    format: Format,
    spelling: Spelling,
    scratch: &mut Memory<'_, S>,
    output: &mut Memory<'_, O>,
    limit: Option<usize>,
) -> Result<(String, String), Error> {
    scratch.try_scope(|scratch| {
        output.try_scope(|output| {
            let selection = Selection::new(graph, scratch, output)?;
            let result = identity(&selection, spelling, scratch, output).and_then(|base| {
                let mut destination = Output::new(output, limit);
                emit(
                    &selection,
                    format,
                    spelling,
                    &base,
                    &mut destination,
                    scratch,
                )?;
                Ok((base, destination.finish()?))
            });
            match result {
                Err(error) => {
                    // Destroy failed owners without polling more work or
                    // replacing their first cause. The enclosing original
                    // scratch scope refunds their delta after destruction.
                    drop(selection);
                    Err(error)
                }
                Ok(value) => {
                    selection.release(scratch)?;
                    Ok(value)
                }
            }
        })
    })
}

pub(crate) fn text_with_memory<S: Admission + ?Sized, O: Admission + ?Sized>(
    graph: &Graph,
    format: Format,
    scratch: &mut Memory<'_, S>,
    output: &mut Memory<'_, O>,
) -> Result<String, Error> {
    text_with_view(graph.view(), format, scratch, output)
}

pub(crate) fn text_with_view<S: Admission + ?Sized, O: Admission + ?Sized>(
    graph: GraphView<'_>,
    format: Format,
    scratch: &mut Memory<'_, S>,
    output: &mut Memory<'_, O>,
) -> Result<String, Error> {
    scratch.try_scope(|scratch| {
        output.try_scope(|output| {
            let (base, text) = render_with_memory(graph, format, scratch, output)?;
            scratch.release_string(base)?;
            Ok(text)
        })
    })
}

pub(crate) fn render(graph: &Graph, format: Format) -> Result<(String, String), Error> {
    render_spelling(graph, format, Spelling::Current)
}

pub(crate) fn render_spelling(
    graph: &Graph,
    format: Format,
    spelling: Spelling,
) -> Result<(String, String), Error> {
    let (mut working, mut destination) = (Resident, Resident);
    render_admitted(
        graph.view(),
        format,
        spelling,
        &mut Memory::new(&mut working),
        &mut Memory::new(&mut destination),
        None,
    )
}

pub(crate) fn render_bounded(
    graph: &Graph,
    format: Format,
    max_bytes: usize,
) -> Result<String, Error> {
    let (mut scratch, mut output) = (Resident, Resident);
    render_admitted(
        graph.view(),
        format,
        Spelling::Current,
        &mut Memory::new(&mut scratch),
        &mut Memory::new(&mut output),
        Some(max_bytes),
    )
    .map(|(_, text)| text)
}

pub(crate) fn base(graph: &Graph) -> Result<String, Error> {
    render(graph, Format::Turtle).map(|(base, _)| base)
}
