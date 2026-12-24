// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! The one declared configuration that the census reads source under.
//!
//! A predicate that a set does not list is false. Nothing is taken from this host.

use raf_source::{CfgAtom, DeclaredCfg};

/// The primary Linux target.
const TARGET: &str = "x86_64-unknown-linux-gnu";

/// The set of a target built without the test harness.
pub(crate) const ORDINARY: DeclaredCfg<'static> = DeclaredCfg::complete(
    TARGET,
    &[
        CfgAtom::Name("unix"),
        CfgAtom::Value("target_os", "linux"),
        CfgAtom::Value("target_family", "unix"),
        CfgAtom::Value("target_arch", "x86_64"),
        CfgAtom::Value("target_endian", "little"),
        CfgAtom::Value("target_pointer_width", "64"),
    ],
);

/// The set of a target built by `cargo test`, whose `#[test]` functions and `cfg(test)`
/// items it keeps.
pub(crate) const TESTING: DeclaredCfg<'static> = DeclaredCfg::complete(
    TARGET,
    &[
        CfgAtom::Name("test"),
        CfgAtom::Name("unix"),
        CfgAtom::Value("target_os", "linux"),
        CfgAtom::Value("target_family", "unix"),
        CfgAtom::Value("target_arch", "x86_64"),
        CfgAtom::Value("target_endian", "little"),
        CfgAtom::Value("target_pointer_width", "64"),
    ],
);

/// The canonical text of a declared set: the target, then each predicate that holds.
pub(crate) struct Stated(pub(crate) DeclaredCfg<'static>);

impl std::fmt::Display for Stated {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.0.triple())?;
        for (index, atom) in self.0.atoms().iter().enumerate() {
            formatter.write_str(if index == 0 { ": " } else { ", " })?;
            match atom {
                CfgAtom::Name(name) => formatter.write_str(name)?,
                CfgAtom::Value(key, value) => write!(formatter, "{key} = {value:?}")?,
            }
        }
        Ok(())
    }
}
