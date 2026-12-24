// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! Static embedded analysis, independent of the whole-body Census gate.

use crate::{
    cli::{EmbeddedArgs, EmbeddedCommand, EmbeddedDebtAction},
    error::Error,
};
use raf_census::embedded::{Comparison, DEBT_FILE, Options, Run};
use raf_source::{DiskTree, LoadOptions, RelPath, Tree as _, Workspace};
use std::{io::Write, path::Path};

pub(crate) fn run(
    root: &Path,
    args: &EmbeddedArgs,
    output: &mut dyn Write,
    diagnostics: &mut dyn Write,
) -> Result<u8, Error> {
    let mut options = Options::default();
    if let Some(units) = args.max_work {
        options.max_work = units;
    }
    let command = &args.command;
    if let EmbeddedCommand::Debt { action } = command {
        return publish(root, action, &options, output, diagnostics);
    }
    let tree = DiskTree::new(root).map_err(|source| raf_census::Error::Tree {
        file: root.display().to_string(),
        source,
    })?;
    let previous = if matches!(command, EmbeddedCommand::Check) {
        let path = RelPath::new(DEBT_FILE).map_err(|source| raf_census::Error::Io {
            file: DEBT_FILE.into(),
            source: std::io::Error::new(std::io::ErrorKind::InvalidInput, source),
        })?;
        Some(
            tree.read(&path, raf_census::MAX_DEBT_BYTES as u64)
                .map_err(|source| raf_census::Error::Tree {
                    file: DEBT_FILE.into(),
                    source,
                })?,
        )
    } else {
        None
    };
    let source = Workspace::load_with(&tree, &["."], &LoadOptions::default())?;
    let analysis = Run::analyze(&source, &options)?;
    // A tree over its prepaid bound is evidence of a wrong constant. It is
    // named on the diagnostics stream; the report bytes are unchanged.
    for excess in analysis.syntax_excesses() {
        writeln!(diagnostics, "cargo-raf-census: {excess}").map_err(|source| {
            raf_census::Error::Io {
                file: "stderr".into(),
                source,
            }
        })?;
    }
    // An equal copy in such code is not found, so a clean result states both amounts.
    let left_out = analysis.left_out();
    if left_out > 0 {
        writeln!(
            diagnostics,
            "cargo-raf-census: places left out by the configuration: {left_out}; none was compared ({})",
            analysis.configuration()
        )
        .map_err(|source| raf_census::Error::Io {
            file: "stderr".into(),
            source,
        })?;
    }
    let unproved = analysis.unproved_places();
    if unproved > 0 {
        writeln!(
            diagnostics,
            "cargo-raf-census: places without a proved meaning: {unproved}; no region that holds one was compared"
        )
        .map_err(|source| raf_census::Error::Io {
            file: "stderr".into(),
            source,
        })?;
    }
    match command {
        EmbeddedCommand::Report { format, out } => analysis.report(|result| match result {
            Err(cause) => refused(&cause, diagnostics),
            Ok(evidence) => {
                crate::command::stream_report(root, out.as_deref(), output, |destination| {
                    evidence.write(format.native(), destination, |result| match result {
                        Err(cause) => refused(&cause, diagnostics),
                        Ok(()) => Ok(0),
                    })
                })
            }
        }),
        EmbeddedCommand::Check => {
            let previous = previous.as_deref().ok_or_else(|| {
                raf_census::Error::Options(format!(
                    "embedded check requires the debt record {DEBT_FILE}"
                ))
            })?;
            analysis.import_debt(
                previous,
                raf_rdf::Format::Turtle,
                |outcome| match outcome {
                    Err(cause) => refused(&cause, diagnostics),
                    Ok(debt) => analysis.compare_debt(&debt, |outcome| match outcome {
                        Err(cause) => refused(&cause, diagnostics),
                        Ok(Comparison::Unchanged) => Ok(0),
                        Ok(Comparison::Shrunk { removed }) => {
                            writeln!(diagnostics, "cargo-raf-census: {DEBT_FILE}: {removed} excess pair allowances; run cargo raf-census embedded debt shrink")
                                .map_err(|source| raf_census::Error::Io { file: "stderr".into(), source })?;
                            Ok(1)
                        }
                    }),
                },
            )
        }
        EmbeddedCommand::Debt { .. } => unreachable!("publication dispatched before analysis"),
    }
}

fn refused(
    cause: &raf_census::embedded::OutputFailure<'_>,
    diagnostics: &mut dyn Write,
) -> Result<u8, Error> {
    writeln!(diagnostics, "cargo-raf-census: {cause}").map_err(|source| raf_census::Error::Io {
        file: "stderr".into(),
        source,
    })?;
    Ok(1)
}

#[cfg(target_os = "linux")]
fn publish(
    root: &Path,
    action: &EmbeddedDebtAction,
    options: &Options,
    output: &mut dyn Write,
    diagnostics: &mut dyn Write,
) -> Result<u8, Error> {
    use raf_census::embedded::{DebtAction, DebtWrite, write_debt};
    let action = match action {
        EmbeddedDebtAction::Create => DebtAction::Create,
        EmbeddedDebtAction::Shrink => DebtAction::Shrink,
    };
    write_debt(root, &LoadOptions::default(), options, action, |outcome| {
        let receipt = match outcome {
            Ok(receipt) => receipt,
            Err(cause) => return refused(&cause, diagnostics),
        };
        match receipt {
            DebtWrite::Created => writeln!(output, "{DEBT_FILE}: created"),
            DebtWrite::Unchanged => writeln!(output, "{DEBT_FILE}: unchanged"),
            DebtWrite::Shrunk { removed } => {
                writeln!(output, "{DEBT_FILE}: removed {removed} pair allowances")
            }
        }
        .map_err(|source| raf_census::Error::Io {
            file: "stdout".into(),
            source,
        })?;
        Ok(0)
    })?
}

#[cfg(not(target_os = "linux"))]
fn publish(
    _root: &Path,
    _action: &EmbeddedDebtAction,
    _options: &Options,
    _output: &mut dyn Write,
    _diagnostics: &mut dyn Write,
) -> Result<u8, Error> {
    Err(raf_census::Error::Options(
        "embedded debt publication requires the native Linux directory capability".into(),
    )
    .into())
}
