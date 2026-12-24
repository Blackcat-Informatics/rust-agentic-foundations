// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! One explicit Workspace and the original account for its embedded analysis.

use std::fmt;

use super::{
    Candidate, Error, Options, OutputFailure, SyntaxExcess, Witness, debt,
    derives::{Configuration, Derives},
    pairing, report, resource, workspace,
};

/// A successful static source-region analysis, independent of whole-body Census.
///
/// Report/debt RDF construction, parsing, validation and rendering charge the
/// original run account, as do Source lexing, parser input, span storage and the
/// parsed syntax tree; selected analysis limits do not establish a total native
/// heap or work guarantee.
pub struct Run<'source> {
    matches: pairing::Matches<'source>,
}

impl fmt::Debug for Run<'_> {
    fn fmt(&self, output: &mut fmt::Formatter<'_>) -> fmt::Result {
        output
            .debug_struct("Run")
            .field("counts", &self.matches.counts)
            .field("usage", &self.usage())
            .finish_non_exhaustive()
    }
}

impl<'source> Run<'source> {
    /// Analyze the caller's explicitly loaded Workspace through the production
    /// collector, discovery and ordered verifier. Never runs consumer programs.
    ///
    /// # Errors
    /// Returns native Source errors, located profile refusals and exhausted
    /// analysis/count grants. No partially successful run is returned.
    pub fn analyze(
        source: &'source raf_source::Workspace,
        options: &Options,
    ) -> Result<Self, Error> {
        let analysis = workspace::collect_with(
            source,
            options.max_work,
            options.max_memory_bytes,
            Derives::new(&options.implementations_only_derives),
        )?;
        Ok(Self {
            matches: pairing::find(analysis, options.limits())?,
        })
    }

    /// Candidate evidence from actual source functions; hashes alone prove nothing.
    pub fn candidates(&self) -> impl ExactSizeIterator<Item = Candidate<'_>> {
        self.matches
            .candidates
            .iter()
            .map(|value| Candidate::new(&self.matches, value))
    }
    /// Fresh verified physical region pairs after containment suppression.
    pub fn witnesses(&self) -> impl ExactSizeIterator<Item = Witness<'_>> {
        self.matches
            .witnesses
            .iter()
            .map(|value| Witness::new(&self.matches, value))
    }
    /// Syntax trees that held more than their prepaid bound, by file. Each excess
    /// was charged to the run account; an entry means the bound's measured terms
    /// were too low for that input. Empty for every tree within its bound.
    #[must_use]
    pub fn syntax_excesses(&self) -> &[SyntaxExcess<'source>] {
        &self.matches.analysis.excesses
    }
    /// The declared configuration that decides `cfg`, `cfg_attr` and `test`: its target,
    /// then each predicate that holds. Every other predicate is false. The derives that the
    /// caller declared follow.
    #[must_use]
    pub fn configuration(&self) -> impl fmt::Display {
        Configuration(&self.matches.analysis.derives)
    }
    /// Files, items and parts of functions that the configuration leaves out. Nothing in
    /// them is compared.
    #[must_use]
    pub fn left_out(&self) -> usize {
        let analysis = &self.matches.analysis;
        let inside = |function: &super::analysis::Function<'_>| function.facts.left_out.len();
        analysis.left_out.len() + analysis.functions().iter().map(inside).sum::<usize>()
    }
    /// Names and code whose meaning the source does not prove, over all functions. No
    /// region that holds one is compared, so an equal copy there is not reported.
    #[must_use]
    pub fn unproved_places(&self) -> usize {
        self.matches
            .analysis
            .functions()
            .iter()
            .map(|function| function.facts.unproved.len())
            .sum()
    }
    /// Cumulative metered work and peak admitted run bytes.
    /// Includes admitted report, debt and imported-evidence operations. Source
    /// native lexing, parser input, parser work, span storage and syntax trees are
    /// charged to it.
    #[must_use]
    pub fn usage(&self) -> (usize, usize) {
        self.matches.analysis.meter().usage()
    }

    /// Produce the separate canonical embedded RDF evidence graph.
    /// The observer sees an unchanged diagnostic while its original grants live.
    pub fn report<'run, R>(
        &'run self,
        observe: impl for<'f> FnOnce(Result<Evidence<'run>, OutputFailure<'f>>) -> R,
    ) -> R {
        report::Claims::produce(&self.matches, |result| {
            observe(result.map(|claims| Evidence {
                claims,
                meter: self.matches.analysis.meter(),
            }))
        })
    }
    /// Import inert evidence claims; never constructs source witnesses or debt.
    /// The observer sees input-size, native RDF and domain refusals while their
    /// original owners live. Successful evidence does not borrow the input.
    pub fn import_evidence<'run, R>(
        &'run self,
        text: &str,
        format: raf_rdf::Format,
        observe: impl for<'f> FnOnce(Result<Evidence<'run>, OutputFailure<'f>>) -> R,
    ) -> R {
        let analysis = &self.matches.analysis;
        report::Claims::from_text(
            text,
            format,
            analysis.meter(),
            &analysis.derives,
            |result| {
                observe(result.map(|claims| Evidence {
                    claims,
                    meter: self.matches.analysis.meter(),
                }))
            },
        )
    }
    /// Explicit initial allowance adoption. A publisher must require a new owned
    /// destination; existing debt is compared and shrunk instead of reset.
    /// Original source-identity, resource and exact-count refusals remain alive
    /// until the scoped observer has consumed their diagnostics.
    pub fn adopt_debt<'run, R>(
        &'run self,
        observe: impl for<'f> FnOnce(Result<Debt<'run>, OutputFailure<'f>>) -> R,
    ) -> R {
        match debt::Record::adopt(&self.matches) {
            Ok(record) => observe(Ok(Debt { record })),
            Err(cause) => observe(Err(OutputFailure::failure(&cause))),
        }
    }
    /// Import normative allowances into this run's original account, not proof.
    /// Native RDF, descriptor, count, input-size and resource refusals remain
    /// under their original owners during the scoped observation.
    pub fn import_debt<'run, R>(
        &'run self,
        text: &str,
        format: raf_rdf::Format,
        observe: impl for<'f> FnOnce(Result<Debt<'run>, OutputFailure<'f>>) -> R,
    ) -> R {
        let analysis = &self.matches.analysis;
        debt::Record::from_text(
            text,
            format,
            analysis.meter(),
            &analysis.derives,
            |result| observe(result.map(|record| Debt { record })),
        )
    }
    /// Compare fresh verified pair counts with selected allowances.
    /// Observes another-run, growth and original-grant failures in their scope.
    pub fn compare_debt<'run, R>(
        &'run self,
        debt: &Debt<'run>,
        observe: impl for<'f> FnOnce(Result<Comparison, OutputFailure<'f>>) -> R,
    ) -> R {
        match debt.record.compare(&self.matches) {
            Ok(comparison) => observe(Ok(match comparison {
                debt::Comparison::Unchanged => Comparison::Unchanged,
                debt::Comparison::Shrunk { removed } => Comparison::Shrunk { removed },
            })),
            Err(cause) => observe(Err(OutputFailure::failure(&cause))),
        }
    }
    /// Produce exactly the fresh allowances only after the entire comparison
    /// establishes shrink-only behavior. This method writes no files.
    /// Observes another-run, growth and original-grant failures in their scope.
    pub fn shrink_debt<'run, R>(
        &'run self,
        debt: &Debt<'run>,
        observe: impl for<'f> FnOnce(Result<Debt<'run>, OutputFailure<'f>>) -> R,
    ) -> R {
        match debt.record.rewrite_existing(&self.matches) {
            Ok(record) => observe(Ok(Debt { record })),
            Err(cause) => observe(Err(OutputFailure::failure(&cause))),
        }
    }
}

/// Closed RDF evidence claims tied to their selected run; never source proof.
pub struct Evidence<'run> {
    claims: report::Claims<'run>,
    meter: &'run resource::Meter,
}
impl fmt::Debug for Evidence<'_> {
    fn fmt(&self, output: &mut fmt::Formatter<'_>) -> fmt::Result {
        output
            .debug_struct("Evidence")
            .field("run_usage", &self.meter.usage())
            .finish_non_exhaustive()
    }
}

impl Evidence<'_> {
    /// Write the canonical RDF text to a destination, and keep no part of it. Its size is
    /// bounded by the run's work alone. A refusal can follow text that was already written,
    /// so a caller that keeps a refused text keeps a part of a report. The base IRI of the
    /// text holds the digest of the complete rows, so `Run::import_evidence` refuses a part.
    ///
    /// # Errors
    /// Returns the refusal of the destination. The observer sees every other refusal while
    /// its original account lives.
    pub fn write<R>(
        &self,
        format: raf_rdf::Format,
        destination: &mut dyn std::io::Write,
        observe: impl for<'f> FnOnce(Result<(), OutputFailure<'f>>) -> R,
    ) -> std::io::Result<R> {
        self.claims.write(format, self.meter, destination, observe)
    }
}

/// Exact normative allowances owned by the selected run's original account.
#[derive(Debug)]
pub struct Debt<'run> {
    record: debt::Record<'run>,
}
impl<'run> Debt<'run> {
    /// Serialize the independent embedded debt schema without writing files.
    /// Native RDF, descriptor, size and resource diagnostics stay under their
    /// original grants until observed.
    pub fn to_text<R>(
        &self,
        format: raf_rdf::Format,
        observe: impl for<'f> FnOnce(Result<Serialized<'run>, OutputFailure<'f>>) -> R,
    ) -> R {
        self.record.to_text(format, |result| {
            observe(result.map(|text| Serialized { text }))
        })
    }
}

/// Result of exact count comparison; shrinking must be published explicitly.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Comparison {
    /// Every recorded count equals the fresh observed count.
    Unchanged,
    /// Existing allowances exceed fresh verified counts.
    Shrunk {
        /// Number of physical pair allowances removed.
        removed: usize,
    },
}

/// Serialized bytes retaining the original run account until destruction.
/// Borrow the text for publication; there is no payload-detaching operation.
pub struct Serialized<'run> {
    text: resource::Text<'run>,
}
impl fmt::Debug for Serialized<'_> {
    fn fmt(&self, output: &mut fmt::Formatter<'_>) -> fmt::Result {
        output
            .debug_struct("Serialized")
            .field("bytes", &self.text.len())
            .finish_non_exhaustive()
    }
}

impl Serialized<'_> {
    /// Canonical native RDF text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.text
    }
}

#[cfg(test)]
impl<'source> Run<'source> {
    /// A run over an analysis that a test produced under explicit bound terms.
    pub(super) const fn from_matches(matches: pairing::Matches<'source>) -> Self {
        Self { matches }
    }
}
