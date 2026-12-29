// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! Proofs of the names a statement or item macro can introduce. No expansion.

use proc_macro2::{Delimiter, TokenStream, TokenTree};

use super::{Kind, ScopeKind, Scopes};
use crate::embedded::resource::{Meter, Refusal, Scratch};

// These produce expressions, including blocks and divergence. None emits an
// item or a binding in the caller. Keep the reasons in census-embedded-clones.
const CORE: &[&str] = &[
    "assert",
    "assert_eq",
    "assert_ne",
    "debug_assert",
    "debug_assert_eq",
    "debug_assert_ne",
    "matches",
    "panic",
    "todo",
    "unimplemented",
    "unreachable",
    "write",
    "writeln",
    "format_args",
    "concat",
    "stringify",
    "cfg",
    "column",
    "file",
    "line",
    "module_path",
    "env",
    "option_env",
    "include_bytes",
    "include_str",
];
const STD: &[&str] = &[
    "dbg", "print", "println", "eprint", "eprintln", "format", "vec",
];

fn standard_mask(name: &str, meter: &Meter) -> Result<u64, Refusal> {
    const {
        assert!(CORE.len() + STD.len() <= u64::BITS as usize);
    }
    meter.work(CORE.len() + STD.len() + name.len())?;
    Ok(CORE
        .iter()
        .chain(STD)
        .position(|&known| known == name)
        .map_or(0, |at| 1 << at))
}

/// A definition exported from a block or through `cfg_attr` need not
/// have an indexed item. Before any file is collected, overestimate the
/// names each file can export. Comments and generated names can only
/// remove proofs. This scan never grants one from a textual match.
pub(in crate::embedded) fn possible_exports(text: &str, meter: &Meter) -> Result<u64, Refusal> {
    meter.work(text.len())?;
    if !text.contains("macro_export") {
        return Ok(0);
    }
    meter.work(text.len().saturating_mul(2))?;
    let mut hidden = 0;
    for tail in text.split("macro_rules").skip(1) {
        let Some(name) = tail.trim_start().strip_prefix('!') else {
            return Ok(u64::MAX);
        };
        let name = name.trim_start();
        let name = name.strip_prefix("r#").unwrap_or(name);
        let word = name
            .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
            .next();
        let Some(word) = word.filter(|s| !s.is_empty()) else {
            return Ok(u64::MAX);
        };
        hidden |= standard_mask(word, meter)?;
    }
    Ok(hidden)
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Effect<'source> {
    Unknown,
    Empty,
    Expression,
    Implementations,
    Function(&'source str),
    Constant(&'source str),
    FirstFunction,
}

impl<'source, 'meter> Scopes<'source, 'meter> {
    /// Only textual definitions cross a module boundary. A glob in a parent
    /// affects its own path lookup, never that of a child.
    pub(super) fn inherited_macros(&self) -> Result<u64, Refusal> {
        let mut hidden = 0;
        for entry in self.entries.iter() {
            self.meter.work(1)?;
            match entry.kind {
                Kind::Macro { .. } => hidden |= standard_mask(entry.name, self.meter)?,
                Kind::MacroUse => return Ok(u64::MAX),
                Kind::Open { reason, .. } if reason != super::OPEN_GLOB => return Ok(u64::MAX),
                _ => {}
            }
        }
        Ok(hidden)
    }

    /// Look up calls after all the frame's imports, including later ones.
    pub(super) fn check_calls(
        &mut self,
        calls: &[&syn::Macro],
        block: bool,
    ) -> Result<(), Refusal> {
        if !calls.is_empty() && self.depth() == 1 && self.root_calls_only_implement()? {
            return Ok(());
        }
        for &call in calls {
            self.meter.work(1)?;
            match self.resolve_call(call)? {
                Effect::Empty | Effect::Implementations => {}
                Effect::Expression if block => {}
                Effect::Function(name) => self.entry(name, Kind::Other)?,
                Effect::Constant(name) => self.entry(name, Kind::Fixed)?,
                Effect::FirstFunction
                    if let Some(TokenTree::Ident(name)) =
                        call.tokens.clone().into_iter().next() =>
                {
                    self.named(&name, Kind::Other)?;
                }
                _ => {
                    return self.open(if block {
                        "an unexpanded block macro may introduce lexical values"
                    } else {
                        "an unexpanded item macro may introduce value declarations"
                    });
                }
            }
        }
        Ok(())
    }

    fn root_calls_only_implement(&self) -> Result<bool, Refusal> {
        let Some((workspace, file)) = self.origin else {
            return Ok(false);
        };
        for reach in &file.reached {
            self.meter.work(reach.module_path.len() + 1)?;
            if workspace
                .target(reach.target)
                .is_none_or(|target| target.crate_path != reach.module_path.as_str())
            {
                return Ok(false);
            }
            let (proved, usage) = workspace
                .root_calls_only_implement(reach.target)
                .map_err(|error| super::import_error(&error))?;
            self.meter.work(usage.work)?;
            if !proved {
                return Ok(false);
            }
        }
        Ok(!file.reached.is_empty())
    }

    fn resolve_call(&self, call: &syn::Macro) -> Result<Effect<'source>, Refusal> {
        let Some(ident) = call.path.get_ident() else {
            return Ok(Effect::Unknown);
        };
        let name = self.ident(ident)?;
        let byte = self.range(ident.span())?.start;
        let standard = standard_mask(name, self.meter)?;
        let mut local = None;
        let mut end = self.entries.len();
        let mut path_scope = true;
        for frame in self.frames.iter().rev() {
            self.meter.work(1)?;
            for entry in &self.entries.as_slice()[frame.start..end] {
                self.meter.work(1)?;
                match entry.kind {
                    Kind::MacroUse => return Ok(Effect::Unknown),
                    Kind::Open { reason, .. } if path_scope || reason != super::OPEN_GLOB => {
                        return Ok(Effect::Unknown);
                    }
                    Kind::Import { .. } if path_scope && self.same_name(entry.name, name)? => {
                        return Ok(Effect::Unknown);
                    }
                    Kind::Macro {
                        byte: start,
                        effect,
                    } if self.same_name(entry.name, name)? => {
                        // Textual definitions start at the declaration. Never
                        // treat a definition of a standard name as the original.
                        if standard != 0 || start >= byte || local.replace(effect).is_some() {
                            return Ok(Effect::Unknown);
                        }
                    }
                    _ => {}
                }
            }
            path_scope &= !matches!(frame.kind, ScopeKind::Module);
            end = frame.start;
        }
        if let Some(effect) = local {
            return Ok(effect);
        }
        let (disabled, no_std) = self.inherited_prelude()?;
        Ok(
            if standard != 0
                && !disabled
                && (!no_std || CORE.contains(&name))
                && self
                    .standard
                    .is_some_and(|profile| profile.hidden & standard == 0)
            {
                Effect::Expression
            } else {
                Effect::Unknown
            },
        )
    }

    /// Each arm must give the same proof. Groups remain indivisible even
    /// after substitution, so their contents cannot escape to the caller.
    pub(super) fn effect(&self, definition: &syn::Macro) -> Result<Effect<'source>, Refusal> {
        let mut tokens = definition.tokens.clone().into_iter();
        let mut previous = None;
        while let Some(matcher) = tokens.next() {
            self.meter.work(5)?;
            let (
                TokenTree::Group(matcher),
                Some(TokenTree::Punct(eq)),
                Some(TokenTree::Punct(arrow)),
                Some(TokenTree::Group(body)),
            ) = (matcher, tokens.next(), tokens.next(), tokens.next())
            else {
                return Ok(Effect::Unknown);
            };
            if eq.as_char() != '='
                || arrow.as_char() != '>'
                || tokens.next().is_some_and(
                    |token| !matches!(token, TokenTree::Punct(p) if p.as_char() == ';'),
                )
            {
                return Ok(Effect::Unknown);
            }
            let effect = self.transcriber(matcher.stream(), body.stream())?;
            if effect == Effect::Unknown
                || previous
                    .replace(effect)
                    .is_some_and(|other| other != effect)
            {
                return Ok(Effect::Unknown);
            }
        }
        Ok(previous.unwrap_or(Effect::Unknown))
    }

    fn transcriber(
        &self,
        matcher: TokenStream,
        body: TokenStream,
    ) -> Result<Effect<'source>, Refusal> {
        use Delimiter::{Brace, Parenthesis};
        use Part::{Group, Name, Punct};
        let parts = self.parts(body)?;
        let tokens = parts.as_slice();
        let expr = tokens.strip_suffix(&[Punct(';')]).unwrap_or(tokens);
        let function = [Group(Parenthesis), Group(Brace)];
        let tokens = tokens.strip_prefix(&[Name("pub")]).unwrap_or(tokens);
        Ok(match tokens {
            [] => Effect::Empty,
            [Name("fn"), Name(name), rest @ ..] if rest == function => Effect::Function(name),
            [Name("fn"), Punct('$'), Name(name), rest @ ..] if rest == function => {
                let pattern = self.parts(matcher)?;
                if pattern.as_slice().starts_with(&[
                    Punct('$'),
                    Name(name),
                    Punct(':'),
                    Name("ident"),
                ]) {
                    Effect::FirstFunction
                } else {
                    Effect::Unknown
                }
            }
            [
                Name("const"),
                Name(name),
                Punct(':'),
                Name(_),
                Punct('='),
                Part::Literal | Group(_),
                Punct(';'),
            ] => Effect::Constant(name),
            [Name("impl"), ..] if self.implementations(tokens, matcher)? => Effect::Implementations,
            // The statement `let (x);` has the shape of a function call.
            _ if matches!(expr, [Group(_) | Part::Literal])
                || matches!(expr, [Name(name), Group(Parenthesis)] if *name != "let") =>
            {
                Effect::Expression
            }
            _ => Effect::Unknown,
        })
    }

    /// Only a fixed impl header or a substitution of a single type or
    /// identifier is admitted. Token-tree captures could end the header.
    fn implementations(
        &self,
        mut tokens: &[Part<'_>],
        matcher: TokenStream,
    ) -> Result<bool, Refusal> {
        use Part::{Group, Name, Punct};
        let pattern = self.parts(matcher)?;
        while let [Name("impl"), rest @ ..] = tokens {
            tokens = rest;
            loop {
                self.meter.work(1)?;
                match tokens {
                    [Group(Delimiter::Brace), rest @ ..] => {
                        tokens = rest;
                        break;
                    }
                    [Name(_) | Punct(':'), rest @ ..] | [Punct('$'), Name("crate"), rest @ ..] => {
                        tokens = rest;
                    }
                    [Punct('$'), Name(var), rest @ ..] => {
                        let mut captured = false;
                        for part in pattern.as_slice().windows(4) {
                            self.meter.work(1)?;
                            if let [
                                Punct('$'),
                                Name(name),
                                Punct(':'),
                                Name("ident" | "ty" | "path"),
                            ] = part
                                && self.same_name(name, var)?
                            {
                                captured = true;
                                break;
                            }
                        }
                        if !captured {
                            return Ok(false);
                        }
                        tokens = rest;
                    }
                    _ => return Ok(false),
                }
            }
        }
        Ok(tokens.is_empty())
    }

    fn parts(&self, stream: TokenStream) -> Result<Scratch<'meter, Part<'source>>, Refusal> {
        let mut parts = Scratch::new(self.meter);
        for token in stream {
            self.meter.work(1)?;
            parts.push(match token {
                TokenTree::Ident(id) => Part::Name(self.ident(&id)?),
                TokenTree::Punct(p) => Part::Punct(p.as_char()),
                TokenTree::Literal(_) => Part::Literal,
                TokenTree::Group(g) => Part::Group(g.delimiter()),
            })?;
        }
        Ok(parts)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Part<'source> {
    Name(&'source str),
    Punct(char),
    Literal,
    Group(Delimiter),
}
