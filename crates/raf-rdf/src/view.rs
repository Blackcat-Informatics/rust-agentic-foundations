// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! One borrowed semantic view for resident and originally admitted storage.

use crate::{Error, term};
use purrdf_core::{GraphMatch, QuadIds, RdfDataset, TermId, TermRef};
use purrdf_lex::allocation::{Admission, Memory, OrderedTable};

#[derive(Clone, Copy)]
pub(crate) struct GraphView<'a> {
    pub(crate) dataset: &'a RdfDataset,
    pub(crate) owner: &'a str,
}

impl std::fmt::Debug for GraphView<'_> {
    fn fmt(&self, output: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        output
            .debug_struct("GraphView")
            .field("owner", &self.owner)
            .finish_non_exhaustive()
    }
}

impl<'a> GraphView<'a> {
    pub(crate) fn rows(self) -> impl Iterator<Item = QuadIds> + 'a {
        self.dataset
            .quads()
            .chain(self.dataset.reifier_quads())
            .chain(self.dataset.annotation_quads())
    }
    pub(crate) fn local(self, text: &'a str) -> &'a str {
        term::owned_local(text, self.owner)
    }
    pub(crate) fn iri(self, id: TermId) -> Result<&'a str, Error> {
        match self.dataset.resolve(id) {
            TermRef::Iri(text) => Ok(text),
            _ => Err(Error::Invariant(
                "asserted subject or predicate is not an IRI",
            )),
        }
    }
    /// The asserted subject with this spelling.
    pub(crate) fn find<S: Admission + ?Sized>(
        self,
        subject: &str,
        memory: &mut Memory<'_, S>,
    ) -> Result<Option<TermId>, Error> {
        memory.admission_mut().checkpoint(1)?;
        let id = if term::local(subject) {
            let mut absolute = memory.string_with_progress(self.owner)?;
            memory.push_str_with_progress(&mut absolute, subject)?;
            let id = self.term(&absolute, memory)?;
            memory.release_string(absolute)?;
            id
        } else {
            self.term(subject, memory)?
        };
        let Some(id) = id else {
            return Ok(None);
        };
        // An interned object or predicate is not a subject.
        Ok(self
            .subject_rows(id, None, memory)?
            .next()
            .is_some()
            .then_some(id))
    }

    /// The native key of an absolute IRI, from the term table of the frozen storage.
    pub(crate) fn term<S: Admission + ?Sized>(
        self,
        iri: &str,
        memory: &mut Memory<'_, S>,
    ) -> Result<Option<TermId>, Error> {
        // The hash and the comparison each read the spelling once.
        memory
            .admission_mut()
            .checkpoint((iri.len() as u64).saturating_mul(2).saturating_add(8))?;
        Ok(self.dataset.term_id_by_iri(iri))
    }

    /// The rows of one subject, or of one subject and property, in physical order.
    ///
    /// The three tables are frozen in the order of their subjects, so binary searches find
    /// the rows. Any graph matches: a graph-bound probe would select an order that native
    /// storage builds on first use, outside every account.
    pub(crate) fn subject_rows<S: Admission + ?Sized>(
        self,
        s: TermId,
        p: Option<TermId>,
        memory: &mut Memory<'_, S>,
    ) -> Result<impl Iterator<Item = QuadIds> + use<'a, S>, Error> {
        // Two searches of the ordinary rows, the last of them galloping, and one of each
        // statement table.
        let halvings = u64::from(self.dataset.rdf_row_count().bit_width()) + 1;
        memory.admission_mut().checkpoint(5 * halvings)?;
        let plan = RdfDataset::probe_plan(true, p.is_some(), false, GraphMatch::Any);
        Ok(self
            .dataset
            .quads_for_pattern_with_plan(&plan, Some(s), p, None, GraphMatch::Any)
            .chain(self.dataset.reifier_quads_of(s))
            .chain(
                self.dataset
                    .annotations_of_with_graph(s)
                    .map(move |(p, o, g)| QuadIds { s, p, o, g }),
            ))
    }
}

impl GraphView<'_> {
    pub(crate) fn validate<S: Admission + ?Sized>(
        self,
        memory: &mut Memory<'_, S>,
    ) -> Result<(), Error> {
        use purrdf_core::DatasetView as _;
        memory.admission_mut().checkpoint(1)?;
        if self.dataset.named_graphs().next().is_some() {
            return Err(Error::Value(memory.string_with_progress(
                "named graphs are outside the report profile",
            )?));
        }
        if self.find("", memory)?.is_none() {
            return Err(Error::Value(
                memory.string_with_progress("the report root is absent")?,
            ));
        }
        let mut subjects = Vec::new();
        for row in self.rows() {
            memory.admission_mut().checkpoint(1)?;
            memory.push_copy_with_progress(&mut subjects, row.s)?;
        }
        purrdf_lex::walk::try_sort_unstable_by(&mut subjects, |a, b| {
            memory.admission_mut().checkpoint(1)?;
            Ok::<_, Error>(a.cmp(b))
        })?;
        let mut assertions = OrderedTable::default();
        for row in self.rows() {
            memory.admission_mut().checkpoint(1)?;
            let entry = assertions.prepare_insert_with_memory(
                (row.s, row.p, row.o, row.g),
                memory,
                |left, right, memory| {
                    memory.admission_mut().checkpoint(4)?;
                    Ok::<_, Error>(left.cmp(right))
                },
            )?;
            if entry.is_occupied() {
                return Err(Error::Repeated);
            }
            entry.publish(());
            let TermRef::Iri(subject) = self.dataset.resolve(row.s) else {
                return Err(Error::Value(
                    memory.string_with_progress("subject must be an IRI")?,
                ));
            };
            memory
                .admission_mut()
                .checkpoint(subject.len().min(self.owner.len()).saturating_add(1) as u64)?;
            let subject = self.local(subject);
            let TermRef::Iri(predicate) = self.dataset.resolve(row.p) else {
                return Err(Error::Value(
                    memory.string_with_progress("predicate must be an IRI")?,
                ));
            };
            let mut value =
                self.dataset
                    .term_value_with_memory(row.o, memory, Error::Lookup, |error, _| {
                        Error::Storage(error)
                    })?;
            term::normalize_with_memory(&mut value, self.owner, memory)?;
            term::validate_with_memory(subject, predicate, &value, memory)?;
            if let Err((remaining, error)) = value.release_with_memory(memory) {
                drop(remaining);
                return Err(error.into());
            }
            match self.dataset.resolve(row.o) {
                TermRef::Triple { s, o, .. } => {
                    self.check_reference(s, &subjects, memory)?;
                    self.check_reference(o, &subjects, memory)?;
                }
                _ => self.check_reference(row.o, &subjects, memory)?,
            }
        }
        memory.release_vec(subjects)?;
        assertions.release(memory)?;
        Ok(())
    }

    fn check_reference<S: Admission + ?Sized>(
        self,
        id: TermId,
        subjects: &[TermId],
        memory: &mut Memory<'_, S>,
    ) -> Result<(), Error> {
        let TermRef::Iri(text) = self.dataset.resolve(id) else {
            return Ok(());
        };
        memory
            .admission_mut()
            .checkpoint(text.len().min(self.owner.len()).saturating_add(1) as u64)?;
        let local = self.local(text);
        if !term::local(local) {
            return Ok(());
        }
        let (mut first, mut last) = (0, subjects.len());
        while first < last {
            memory.admission_mut().checkpoint(1)?;
            let at = first + (last - first) / 2;
            match id.cmp(&subjects[at]) {
                std::cmp::Ordering::Less => last = at,
                std::cmp::Ordering::Greater => first = at + 1,
                std::cmp::Ordering::Equal => return Ok(()),
            }
        }
        Err(Error::Value(memory.format_with_progress(&format_args!(
            "dangling owned node {local}"
        ))?))
    }
}
