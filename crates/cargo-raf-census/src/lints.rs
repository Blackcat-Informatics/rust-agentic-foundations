// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! Static receipt creation and admission at the caller's build boundary.

use crate::cli::LintArgs;
use raf_census::{Error, Gate, MAX_LEDGER_BYTES, ProductionInputs, ProductionLintRun};
use raf_source::{DiskTree, LoadOptions};
use std::path::Path;

// The platform condition is stated here once. Lint capture is implemented for
// Linux only in this version, and its process observer and directory handle
// exist only in the capture module. Elsewhere the command remains and refuses
// at the point of use with the command and the platform named.
#[cfg(target_os = "linux")]
mod capture;

/// Runs lint capture on Linux. Its process observer and directory handle are
/// reached only through this platform condition.
#[cfg(target_os = "linux")]
pub(crate) fn lint_capture(
    workspace: &Path,
    out: &Path,
    options: &LoadOptions,
    diagnostics: &mut dyn std::io::Write,
) -> Result<u8, crate::error::Error> {
    capture::capture(workspace, out, options, diagnostics).map_err(crate::error::Error::from)
}

/// Refuses lint capture outside Linux before reading any input.
#[cfg(not(target_os = "linux"))]
pub(crate) fn lint_capture(
    workspace: &Path,
    out: &Path,
    options: &LoadOptions,
    diagnostics: &mut dyn std::io::Write,
) -> Result<u8, crate::error::Error> {
    let _ = (workspace, out, options, diagnostics);
    Err(crate::error::Error::UnsupportedPlatform {
        command: "lint-capture",
        platform: std::env::consts::OS,
    })
}

#[cfg(all(test, not(target_os = "linux")))]
mod tests {
    use crate::error::Error;
    use std::path::Path;

    #[test]
    fn lint_capture_refuses_outside_linux_and_names_the_command_and_platform() {
        let mut diagnostics = Vec::new();
        let error = super::lint_capture(
            Path::new("."),
            Path::new("receipt.toml"),
            &raf_source::LoadOptions::default(),
            &mut diagnostics,
        )
        .expect_err("lint capture must refuse outside Linux");
        assert!(matches!(
            error,
            Error::UnsupportedPlatform { command: "lint-capture", platform } if platform == std::env::consts::OS
        ));
        assert!(error.to_string().contains("lint-capture"));
        assert!(error.to_string().contains(std::env::consts::OS));
    }
}

pub(crate) fn inputs(gate: &Gate) -> Result<ProductionInputs, Error> {
    inputs_at(&gate.root()?, &gate.load_options())
}

fn inputs_at(root: &Path, options: &LoadOptions) -> Result<ProductionInputs, Error> {
    let tree = DiskTree::new(root).map_err(|source| Error::Tree {
        file: root.display().to_string(),
        source,
    })?;
    ProductionInputs::read_with(&tree, options)
}

pub(crate) fn receipt(
    gate: &Gate,
    before: &str,
    compiler: &str,
    status: u8,
    diagnostics: &Path,
    arguments: &[String],
) -> Result<String, Error> {
    let arguments: Vec<_> = arguments.iter().map(String::as_str).collect();
    let diagnostics = crate::command::read(diagnostics, MAX_LEDGER_BYTES)?;
    ProductionLintRun::capture(
        before,
        &inputs(gate)?,
        &arguments,
        compiler.to_owned(),
        status,
        diagnostics,
    )?
    .to_turtle()
}

pub(crate) fn configure(gate: Gate, args: &LintArgs) -> Result<Gate, Error> {
    if args.no_production_lints {
        return Ok(gate.without_production_lints());
    }
    let build_receipt = std::env::var_os("RAF_CENSUS_LINT_EVIDENCE");
    let Some(path) = args
        .lint_evidence
        .as_deref()
        .or_else(|| build_receipt.as_deref().map(Path::new))
    else {
        return Ok(gate);
    };
    let run = ProductionLintRun::read_external(&gate.root()?, path)?;
    Ok(gate.with_production_lint_run(run))
}
