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
    collect::Span,
    resource::{Meter, Refusal, Text},
    schema::Named,
};
use raf_source::SourceFile;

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
                let code = text(code.file, code.span)?;
                let found = if listed || !expands {
                    declares(meter, code, "fn", &at.name)?
                } else {
                    names(meter, code, &at.name)?
                };
                if found {
                    return Ok(true);
                }
            }
        }
        // The body of any function can hold a macro or another place that declares it.
        for function in analysis.functions() {
            meter.work(1)?;
            let (file, _) = function.origin.source().ok_or(Refusal::Invariant(
                "workspace function lost its actual source provenance",
            ))?;
            if !meter.compare(file.path.as_str(), &at.file)?.is_eq() {
                continue;
            }
            for span in &function.facts.opaque {
                if declares(meter, text(file, *span)?, "fn", &at.name)? {
                    return Ok(true);
                }
            }
        }
        Ok(false)
    }

    /// Whether code can hold a module declaration on the way to a file that the workspace
    /// does not have. The names are those of its route: the directories below a target root and
    /// the file itself. The workspace follows each `path` attribute that is not in a macro. One
    /// in a macro can load a file under any name, and that file can declare others.
    fn can_load(&mut self, at: &Location<'m>) -> Result<bool, Failure<'m>> {
        if let Some(found) = self.absent.get(&at.file)? {
            return Ok(*found);
        }
        let analysis = self.analysis;
        let meter = analysis.meter();
        let below = at.route.strip_suffix(".rs").unwrap_or(&at.route);
        let below = below.strip_suffix("/mod").unwrap_or(below);
        let mut found = false;
        for (codes, expands) in [
            (&analysis.left_out, false),
            (&analysis.values, false),
            (&analysis.unexpanded, true),
        ] {
            for code in codes {
                let code = text(code.file, code.span)?;
                found = found || (expands && has_path_attribute(meter, code)?);
                for module in below.split('/').filter(|module| !module.is_empty()) {
                    found = found
                        || if expands {
                            names(meter, code, module)?
                        } else {
                            declares(meter, code, "mod", module)?
                        };
                }
            }
        }
        self.absent.remember(&at.file, found)?;
        Ok(found)
    }
}

fn text(file: &SourceFile, span: Span) -> Result<&str, Refusal> {
    file.text
        .get(span.start..span.end)
        .ok_or(Refusal::Invariant(
            "code that is not compared lost its source range",
        ))
}

/// A file and a function in it. A name holds no slash, so the last one separates them.
fn place<'m>(meter: &'m Meter, at: &Location<'_>) -> Result<Text<'m>, Refusal> {
    Text::display(meter, &format_args!("{}/{}", &*at.file, &*at.name))
}

/// The code after the space and the comments at the start of `text`.
fn after_comments(mut text: &str) -> &str {
    loop {
        let code = text.trim_start();
        text = if let Some(line) = code.strip_prefix("//") {
            line.split_once('\n').map_or("", |(_, rest)| rest)
        } else if let Some(block) = code.strip_prefix("/*") {
            after_block_comment(block)
        } else {
            return code;
        };
    }
}

/// The text after a block comment, which can hold others. `text` starts after its opening.
fn after_block_comment(text: &str) -> &str {
    let mut depth = 1usize;
    let mut at = 0;
    while let Some(pair) = text.as_bytes().get(at..at + 2) {
        match pair {
            b"/*" => depth += 1,
            b"*/" => depth -= 1,
            _ => {
                at += 1;
                continue;
            }
        }
        at += 2;
        if depth == 0 {
            return text.get(at..).unwrap_or_default();
        }
    }
    ""
}

fn part(character: char) -> bool {
    character == '_' || character.is_alphanumeric()
}

/// The text after each place where `text` holds `word` as a whole word.
fn after_words<'t>(text: &'t str, word: &str) -> impl Iterator<Item = &'t str> {
    text.match_indices(word).filter_map(|(at, found)| {
        let (before, rest) = text.split_at_checked(at)?;
        let after = rest.strip_prefix(found)?;
        (!before.ends_with(part) && !after.starts_with(part)).then_some(after)
    })
}

/// Whether `text` holds `word` as a whole word.
fn names(meter: &Meter, text: &str, word: &str) -> Result<bool, Refusal> {
    meter.work(text.len())?;
    Ok(after_words(text, word).next().is_some())
}

/// Whether `text` holds `keyword` and then `name`. Comments can stand between the two. A
/// keyword at the end of a comment counts too: that can only keep an allowance.
fn declares(meter: &Meter, text: &str, keyword: &str, name: &str) -> Result<bool, Refusal> {
    meter.work(text.len())?;
    for after in after_words(text, keyword) {
        let code = code(meter, after)?;
        let declared = code.strip_prefix("r#").unwrap_or(code).strip_prefix(name);
        if declared.is_some_and(|after| !after.starts_with(part)) {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Whether `text` holds a `path` attribute, also one in a `cfg_attr`. A variable with the
/// name `path` is none.
fn has_path_attribute(meter: &Meter, text: &str) -> Result<bool, Refusal> {
    meter.work(text.len())?;
    for (at, bracket) in text.match_indices('[') {
        let after = text.get(at + bracket.len()..).unwrap_or_default();
        if let Some(after) = code(meter, after)?.strip_prefix("path")
            && is_set(code(meter, after)?)
        {
            return Ok(true);
        }
    }
    if names(meter, text, "cfg_attr")? {
        for after in after_words(text, "path") {
            if is_set(code(meter, after)?) {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

/// Whether `code` starts with the sign that gives a value, not with a comparison or an arm.
fn is_set(code: &str) -> bool {
    code.strip_prefix('=')
        .is_some_and(|value| !value.starts_with(['=', '>']))
}

/// The code after the comments at the start of `text`. One comment can hold many keywords,
/// and each reads the rest of it again, so the bytes are charged each time.
fn code<'t>(meter: &Meter, text: &'t str) -> Result<&'t str, Refusal> {
    let code = after_comments(text);
    meter.work(text.len() - code.len())?;
    Ok(code)
}
