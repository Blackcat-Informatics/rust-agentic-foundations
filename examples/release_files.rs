// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! Compare the packaged files of a release with the workspace and with the registry.
//!
//! The publish workflow supplies every input as a file and does each download and upload itself.

#[path = "support/release.rs"]
mod release;

use std::error::Error;
use std::ffi::OsString;
use std::fs;
use std::io::{self, Write as _};
use std::path::Path;

use release::Release;

const USAGE: &str = "supply collect METADATA SUMS, pending METADATA SUMS INDEX or \
                     verify METADATA SUMS INDEX, where INDEX holds one index file for each package";

fn main() -> Result<(), Box<dyn Error>> {
    let arguments: Vec<OsString> = std::env::args_os().skip(1).collect();
    let [command, metadata, sums, index @ ..] = arguments.as_slice() else {
        return Err(USAGE.into());
    };
    let release = Release::collect(&read(metadata.as_ref())?, &read(sums.as_ref())?)?;
    let command = command.to_str().ok_or(USAGE)?;
    let mut out = io::stdout().lock();
    match (command, index) {
        ("collect", []) => {
            for name in release.names() {
                writeln!(out, "{name}")?;
            }
        }
        ("pending", [index]) => {
            for name in release.pending(|name| read(&Path::new(index).join(name)))? {
                writeln!(out, "{name}")?;
            }
        }
        ("verify", [index]) => {
            release.verify(|name| read(&Path::new(index).join(name)))?;
            writeln!(out, "the registry holds release {}", release.version())?;
        }
        _ => return Err(USAGE.into()),
    }
    Ok(())
}

fn read(path: &Path) -> Result<String, Box<dyn Error>> {
    fs::read_to_string(path).map_err(|error| format!("{}: {error}", path.display()).into())
}
