// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! Where a recorded function can still be, although the run did not compare it in full.
//!
//! A missing pair is gone only when nothing here can hide one of its functions. Each doubt
//! keeps the allowance, because a wrong removal later refuses a copy that never left.

use super::{
    Failure,
    identity::{self, Location},
};
use crate::embedded::{
    analysis::Analysis,
    resource::{Meter, Refusal, Text},
    schema::Named,
    workspace::LeftOut,
};

pub(super) struct Uncompared<'m, 'source> {
    analysis: &'m Analysis<'source>,
    /// The functions in the files that the missing pairs name, by their descriptor.
    listed: Named<'m, ()>,
    /// Those of them that hold a place which is not compared, by their descriptor.
    open: Named<'m, ()>,
    /// The same functions by file and name.
    open_names: Named<'m, ()>,
    /// Whether code outside every listed function can declare a function, by its place and
    /// by whether the run lists it.
    hidden: Named<'m, bool>,
    /// Whether code can declare the module of a file that the workspace does not have.
    absent: Named<'m, bool>,
}

impl<'m, 'source> Uncompared<'m, 'source> {
    pub(super) fn new<'a>(
        analysis: &'m Analysis<'source>,
        missing: impl Iterator<Item = &'a str>,
    ) -> Result<Self, Failure<'m>> {
        let meter = analysis.meter();
        let mut files = Named::new(meter);
        for endpoint in missing {
            files.remember(&identity::location(endpoint, meter)?.file, ())?;
        }
        let mut found = Self {
            analysis,
            listed: Named::new(meter),
            open: Named::new(meter),
            open_names: Named::new(meter),
            hidden: Named::new(meter),
            absent: Named::new(meter),
        };
        for function in analysis.functions() {
            meter.work(1)?;
            let (file, _) = function.origin.source().ok_or(Refusal::Invariant(
                "workspace function lost its actual source provenance",
            ))?;
            if files.get(file.path.as_str())?.is_none() {
                continue;
            }
            let endpoint = identity::endpoint(function, meter)?;
            found.listed.remember(&endpoint, ())?;
            if !function.facts.unproved.is_empty() || !function.facts.left_out.is_empty() {
                found.open.remember(&endpoint, ())?;
                let at = identity::location(&endpoint, meter)?;
                found.open_names.remember(&place(meter, &at)?, ())?;
            }
        }
        Ok(found)
    }

    /// Whether code that the run did not compare can hold the function of `endpoint`.
    pub(super) fn can_hide(&mut self, endpoint: &str) -> Result<bool, Failure<'m>> {
        if self.open.get(endpoint)?.is_some() {
            return Ok(true);
        }
        let meter = self.analysis.meter();
        let at = identity::location(endpoint, meter)?;
        let place = place(meter, &at)?;
        let listed = self.listed.get(endpoint)?.is_some();
        // Its descriptor can have changed, so an open function of the same name can be it.
        if !listed && self.open_names.get(&place)?.is_some() {
            return Ok(true);
        }
        let key = Text::display(meter, &format_args!("{listed}/{}", &*place))?;
        if let Some(hidden) = self.hidden.get(&key)? {
            return Ok(*hidden);
        }
        let hidden = if self.has_file(&at.file)? {
            self.can_declare(&at, listed)?
        } else {
            self.can_load(&at)?
        };
        self.hidden.remember(&key, hidden)?;
        Ok(hidden)
    }

    fn has_file(&self, file: &str) -> Result<bool, Failure<'m>> {
        let meter = self.analysis.meter();
        let workspace = self.analysis.workspace.ok_or(Refusal::Invariant(
            "embedded debt lost its actual workspace",
        ))?;
        for source in workspace.files() {
            if meter.compare(source.path.as_str(), file)?.is_eq() {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Whether code of the file, outside the listed functions, can declare the function.
    /// Only a macro can declare one from the bare name. That matters only for a function
    /// that the run does not list, because a macro can as well just call a listed one.
    fn can_declare(&self, at: &Location<'m>, listed: bool) -> Result<bool, Failure<'m>> {
        let analysis = self.analysis;
        let meter = analysis.meter();
        for (codes, expands) in [
            (&analysis.left_out, false),
            (&analysis.values, false),
            (&analysis.unexpanded, true),
        ] {
            for code in codes {
                if !meter.compare(code.file.path.as_str(), &at.file)?.is_eq() {
                    continue;
                }
                let keyword = (listed || !expands).then_some("fn");
                if names(meter, text(code)?, keyword, &at.name)? {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    /// Whether code can hold a module declaration on the way to a file that the workspace
    /// does not have. The names are those of its route: the directories below a target root and
    /// the file itself. The workspace follows each `path` attribute that is not in a macro.
    fn can_load(&mut self, at: &Location<'m>) -> Result<bool, Failure<'m>> {
        if let Some(found) = self.absent.get(&at.file)? {
            return Ok(*found);
        }
        let analysis = self.analysis;
        let meter = analysis.meter();
        let below = at.route.strip_suffix(".rs").unwrap_or(&at.route);
        let below = below.strip_suffix("/mod").unwrap_or(below);
        let mut found = false;
        for (codes, keyword) in [
            (&analysis.left_out, Some("mod")),
            (&analysis.values, Some("mod")),
            (&analysis.unexpanded, None),
        ] {
            for code in codes {
                for module in below.split('/').filter(|module| !module.is_empty()) {
                    found = found || names(meter, text(code)?, keyword, module)?;
                }
            }
        }
        self.absent.remember(&at.file, found)?;
        Ok(found)
    }
}

fn text<'source>(code: &LeftOut<'source>) -> Result<&'source str, Refusal> {
    let source: &'source raf_source::SourceFile = code.file;
    source
        .text
        .get(code.span.start..code.span.end)
        .ok_or(Refusal::Invariant(
            "code that is not compared lost its source range",
        ))
}

/// A file and a function in it. A name holds no slash, so the last one separates them.
fn place<'m>(meter: &'m Meter, at: &Location<'_>) -> Result<Text<'m>, Refusal> {
    Text::display(meter, &format_args!("{}/{}", &*at.file, &*at.name))
}

/// `text` without the space and the comments at its end.
fn before_comments(mut text: &str) -> &str {
    let mut newline = false;
    loop {
        let code = text.trim_end();
        newline |= text
            .strip_prefix(code)
            .is_some_and(|space| space.contains('\n'));
        if let Some(rest) = before_block_comment(code) {
            text = rest;
            continue;
        }
        // Only a line that has ended can close a line comment.
        let rest = newline
            .then(|| code.rsplit('\n').next())
            .flatten()
            .and_then(|line| {
                let (_, comment) = line.split_once("//")?;
                code.strip_suffix(comment)?.strip_suffix("//")
            });
        let Some(rest) = rest else {
            return code;
        };
        text = rest;
    }
}

/// `text` without the block comment at its end, which can hold others.
fn before_block_comment(text: &str) -> Option<&str> {
    if !text.ends_with("*/") {
        return None;
    }
    let mut depth = 0usize;
    let mut end = text.len();
    while let Some(start) = end.checked_sub(2) {
        match text.as_bytes().get(start..end)? {
            b"*/" => depth += 1,
            b"/*" => depth -= 1,
            _ => {
                end -= 1;
                continue;
            }
        }
        if depth == 0 {
            return text.get(..start);
        }
        end = start;
    }
    None
}

/// Whether `text` holds `word` as a whole word, after `keyword` when one is given. Comments
/// can stand between the two.
fn names(meter: &Meter, text: &str, keyword: Option<&str>, word: &str) -> Result<bool, Refusal> {
    meter.work(text.len())?;
    let part = |character: char| character == '_' || character.is_alphanumeric();
    Ok(text.match_indices(word).any(|(at, _)| {
        let Some((before, rest)) = text.split_at_checked(at) else {
            return false;
        };
        let before = before.strip_suffix("r#").unwrap_or(before);
        let ends = rest
            .strip_prefix(word)
            .is_some_and(|after| !after.starts_with(part));
        let declared = keyword.is_none_or(|keyword| {
            let rest = before_comments(before).strip_suffix(keyword);
            rest.is_some_and(|rest| !rest.ends_with(part))
        });
        ends && declared && !before.ends_with(part)
    }))
}
