// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! Proofs of the names a statement or item macro can introduce. No expansion.

use proc_macro2::TokenTree;
use raf_source::{MacroEffect, MacroScope, StandardMacros, macro_effect};

use super::{Kind, Module, ScopeKind, Scopes};
use crate::embedded::attributes;
use crate::embedded::resource::{Meter, Refusal, Text};

/// The names are borrowed from the source that declares the macro.
pub(super) type Effect<'source> = MacroEffect<&'source str>;

fn standard_macro(name: &str, meter: &Meter) -> Result<StandardMacros, Refusal> {
    meter.work(StandardMacros::COUNT + name.len())?;
    Ok(StandardMacros::named(name))
}

/// A definition exported from a block or through `cfg_attr` need not
/// have an indexed item. Before any file is collected, overestimate the
/// names each file can export. Comments and generated names can only
/// remove proofs. This scan never grants one from a textual match.
pub(in crate::embedded) fn possible_exports(
    text: &str,
    meter: &Meter,
) -> Result<StandardMacros, Refusal> {
    meter.work(text.len())?;
    if !text.contains("macro_export") {
        return Ok(StandardMacros::NONE);
    }
    meter.work(text.len().saturating_mul(2))?;
    let mut hidden = StandardMacros::NONE;
    for tail in text.split("macro_rules").skip(1) {
        let Some(name) = tail.trim_start().strip_prefix('!') else {
            return Ok(StandardMacros::ALL);
        };
        let name = name.trim_start();
        let name = name.strip_prefix("r#").unwrap_or(name);
        let word = name
            .split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
            .next();
        let Some(word) = word.filter(|s| !s.is_empty()) else {
            return Ok(StandardMacros::ALL);
        };
        hidden = hidden.union(standard_macro(word, meter)?);
    }
    Ok(hidden)
}

impl<'source> Scopes<'source, '_> {
    /// Only textual definitions cross a module boundary. A glob in a parent
    /// affects its own path lookup, never that of a child.
    pub(super) fn inherited_macros(&self) -> Result<StandardMacros, Refusal> {
        let mut hidden = StandardMacros::NONE;
        for entry in self.entries.iter() {
            self.meter.work(1)?;
            match entry.kind {
                Kind::Macro { .. } => {
                    hidden = hidden.union(standard_macro(entry.name, self.meter)?);
                }
                Kind::MacroUse => return Ok(StandardMacros::ALL),
                Kind::Open { reason, .. } if reason != super::OPEN_GLOB => {
                    return Ok(StandardMacros::ALL);
                }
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
                Effect::Expression(_) if block => {}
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
        let Some(last) = call.path.segments.last() else {
            return Ok(Effect::Unknown);
        };
        let name = self.ident(&last.ident)?;
        let byte = self.range(last.ident.span())?.start;
        let effect = if call.path.get_ident().is_some() {
            self.named_macro(name, byte)?
        } else if call.path.leading_colon.is_none()
            && call.path.segments.len() == 2
            && call.path.segments[0].ident == "crate"
        {
            self.workspace_macro(name, |_| MacroScope::Crate)?
        } else {
            Effect::Unknown
        };
        // The output of the macro looks up the macros that it calls in the scope of the call.
        if let Effect::Expression(calls) = effect {
            for name in calls.iter() {
                if !matches!(self.named_macro(name, byte)?, Effect::Expression(_)) {
                    return Ok(Effect::Unknown);
                }
            }
        }
        Ok(effect)
    }

    /// The macro that `name` alone calls at `byte`.
    fn named_macro(&self, name: &str, byte: usize) -> Result<Effect<'source>, Refusal> {
        let standard = standard_macro(name, self.meter)?;
        let mut local = None;
        let mut imported = false;
        let mut provided = false;
        let mut end = self.entries.len();
        let mut path_scope = true;
        for frame in self.frames.iter().rev() {
            self.meter.work(1)?;
            // The index holds the imports and the module declarations of a module alone.
            let indexed = matches!(frame.kind, ScopeKind::Module);
            // It has no path for a module inside a block.
            if imported && !indexed {
                return Ok(Effect::Unknown);
            }
            for entry in &self.entries.as_slice()[frame.start..end] {
                self.meter.work(1)?;
                match entry.kind {
                    Kind::MacroUse if standard.is_empty() && indexed => provided = true,
                    Kind::MacroUse => return Ok(Effect::Unknown),
                    Kind::Open { reason, .. } if path_scope || reason != super::OPEN_GLOB => {
                        return Ok(Effect::Unknown);
                    }
                    Kind::Import { .. } if path_scope && self.same_name(entry.name, name)? => {
                        if !standard.is_empty() || !indexed {
                            return Ok(Effect::Unknown);
                        }
                        imported = true;
                    }
                    Kind::Macro {
                        byte: start,
                        effect,
                    } if self.same_name(entry.name, name)? => {
                        // Textual definitions start at the declaration. Never
                        // treat a definition of a standard name as the original.
                        if !standard.is_empty()
                            || start >= byte
                            || local.replace((effect, indexed)).is_some()
                        {
                            return Ok(Effect::Unknown);
                        }
                    }
                    _ => {}
                }
            }
            path_scope &= !indexed;
            end = frame.start;
        }
        if !standard.is_empty() {
            let (disabled, no_std) = self.inherited_prelude()?;
            let proved = !disabled
                && (!no_std || standard.in_core())
                && self
                    .standard
                    .is_some_and(|profile| !profile.hidden.intersects(standard));
            return Ok(if proved {
                Effect::Expression(StandardMacros::NONE)
            } else {
                Effect::Unknown
            });
        }
        match local {
            Some((effect, false)) if !imported => Ok(effect),
            Some((_, false)) => Ok(Effect::Unknown),
            _ if imported => {
                self.workspace_macro(name, |module| MacroScope::Import { module, byte })
            }
            _ if provided => self.workspace_macro(name, |_| MacroScope::Before(byte)),
            Some((effect, true)) => Ok(effect),
            None => self.workspace_macro(name, |_| MacroScope::AboveFile),
        }
    }

    /// The macro that the loaded source gives the name in this file. Every path that leads to
    /// the file must give it the same effect.
    fn workspace_macro(
        &self,
        name: &str,
        scope: impl Fn(&str) -> MacroScope<'_>,
    ) -> Result<Effect<'source>, Refusal> {
        let Some((workspace, file)) = self.origin else {
            return Ok(Effect::Unknown);
        };
        let mut agreed = None;
        for reach in &file.reached {
            self.meter.work(1)?;
            let module = Text::display(self.meter, &Module(&reach.module_path, &self.frames))?;
            let (effect, usage) = workspace
                .called_macro(file, reach, name, scope(&module))
                .map_err(|error| super::import_error(&error))?;
            self.meter.work(usage.work)?;
            let effect = effect.map_or(Effect::Unknown, MacroEffect::borrowed);
            if agreed.replace(effect).is_some_and(|other| other != effect) {
                return Ok(Effect::Unknown);
            }
        }
        Ok(agreed.unwrap_or_default())
    }

    /// The names in the output of a definition of this file. A `local_inner_macros` export
    /// resolves the macro calls of its output at the defining crate, so its effect is not known here.
    pub(super) fn effect(&self, item: &syn::ItemMacro) -> Result<Effect<'source>, Refusal> {
        let mut at_definer = false;
        attributes::applied(&item.attrs, self.coordinates, &mut |meta, _| {
            if let syn::Meta::List(list) = meta
                && meta.path().is_ident("macro_export")
            {
                for token in list.tokens.clone() {
                    self.meter.work(1)?;
                    // A raw identifier names the same argument, as `r#local_inner_macros`.
                    at_definer |= matches!(
                        token,
                        TokenTree::Ident(word)
                            if word.to_string().trim_start_matches("r#") == "local_inner_macros"
                    );
                }
            }
            Ok(())
        })?;
        if at_definer {
            return Ok(Effect::Unknown);
        }
        macro_effect(&item.mac.tokens, &mut |units| self.meter.work(units))?
            .try_map(|name| self.ident(&name))
    }
}
