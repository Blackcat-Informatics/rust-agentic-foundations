// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! Derive and attribute macros that add implementations only.

use std::{fmt, str::FromStr};

use super::resource::{Meter, Refusal};

/// The built-in derives, by the path of the trait that each one implements. The first
/// segment is `std` or `core`.
const BUILT_IN: [&str; 9] = [
    "clone::Clone",
    "marker::Copy",
    "fmt::Debug",
    "default::Default",
    "cmp::Eq",
    "hash::Hash",
    "cmp::Ord",
    "cmp::PartialEq",
    "cmp::PartialOrd",
];

/// A caller's statement that one derive or attribute macro keeps the item that it marks as
/// written, and adds implementations and no other item.
///
/// The text is the path of the macro as source writes it in an import or at its use, such as `serde::Serialize`. After `=` it lists the helper attributes of the macro, separated by
/// commas: `serde::Serialize=serde`. The macro is never run, so the statement is the
/// caller's; the report and the debt record state it.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ImplementationsOnlyMacro {
    path: String,
    helpers: Vec<String>,
}

/// The text does not name a macro by its path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InvalidMacro(String);

impl fmt::Display for InvalidMacro {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "{:?} does not declare a macro: write its path of two or more names, then its helper attributes, as in serde::Serialize=serde",
            self.0
        )
    }
}

impl std::error::Error for InvalidMacro {}

impl FromStr for ImplementationsOnlyMacro {
    type Err = InvalidMacro;

    fn from_str(text: &str) -> Result<Self, InvalidMacro> {
        let invalid = || InvalidMacro(text.to_owned());
        let named =
            |name: &str| syn::parse_str::<syn::Ident>(name).is_ok_and(|ident| ident == name);
        let (path, helpers) = text
            .split_once('=')
            .map_or((text, None), |(path, helpers)| (path, Some(helpers)));
        if !path.contains("::") || !path.split("::").all(named) {
            return Err(invalid());
        }
        let mut helpers = helpers.map_or_else(Vec::new, |list| {
            list.split(',').map(str::to_owned).collect::<Vec<_>>()
        });
        if !helpers.iter().all(|name| named(name)) {
            return Err(invalid());
        }
        helpers.sort_unstable();
        helpers.dedup();
        Ok(Self {
            path: path.to_owned(),
            helpers,
        })
    }
}

impl fmt::Display for ImplementationsOnlyMacro {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.path)?;
        for (index, helper) in self.helpers.iter().enumerate() {
            formatter.write_str(if index == 0 { "=" } else { "," })?;
            formatter.write_str(helper)?;
        }
        Ok(())
    }
}

/// The declarations of one run, in one order whatever order the caller gave.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Derives(Vec<ImplementationsOnlyMacro>);

pub(super) static NONE: Derives = Derives(Vec::new());

impl Derives {
    pub(super) fn new(declared: &[ImplementationsOnlyMacro]) -> Self {
        let mut declared = declared.to_vec();
        declared.sort_unstable();
        declared.dedup();
        Self(declared)
    }

    pub(super) const fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Whether a written path, its last segment first, is one that the caller declared.
    pub(super) fn declares<'a>(
        &self,
        path: &(impl Iterator<Item = &'a str> + Clone),
        meter: &Meter,
    ) -> Result<bool, Refusal> {
        for declared in &self.0 {
            meter.work(declared.path.len())?;
            if path.clone().eq(declared.path.rsplit("::")) {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Whether a declared macro reads an attribute of this name.
    pub(super) fn helper(&self, attribute: &syn::Path, meter: &Meter) -> Result<bool, Refusal> {
        for helper in self.0.iter().flat_map(|declared| &declared.helpers) {
            meter.work(helper.len())?;
            if attribute.is_ident(helper) {
                return Ok(true);
            }
        }
        Ok(false)
    }
}

/// The crate that a written path of a built-in derive starts at, its last segment first.
pub(super) fn built_in_path<'a>(
    path: &(impl Iterator<Item = &'a str> + Clone),
    meter: &Meter,
) -> Result<Option<&'a str>, Refusal> {
    for known in BUILT_IN {
        meter.work(known.len())?;
        let mut written = path.clone();
        if known
            .rsplit("::")
            .all(|segment| written.next() == Some(segment))
            && let Some(root @ ("std" | "core")) = written.next()
            && written.next().is_none()
        {
            return Ok(Some(root));
        }
    }
    Ok(None)
}

pub(super) fn built_in(name: &str) -> bool {
    BUILT_IN
        .iter()
        .any(|path| path.rsplit("::").next() == Some(name))
}

impl fmt::Display for Derives {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (index, declared) in self.0.iter().enumerate() {
            formatter.write_str(if index == 0 { "" } else { "; " })?;
            write!(formatter, "{declared}")?;
        }
        Ok(())
    }
}

/// The configuration that a run reads source under, with the macros that its caller declared.
pub(super) struct Configuration<'a>(pub(super) &'a Derives);

impl fmt::Display for Configuration<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "{}",
            crate::configuration::Stated(crate::configuration::TESTING)
        )?;
        if !self.0.is_empty() {
            write!(
                formatter,
                "; macros that add implementations only: {}",
                self.0
            )?;
        }
        Ok(())
    }
}
