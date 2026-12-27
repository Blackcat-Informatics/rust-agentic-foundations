// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! Lexical candidates only. Standard-macro provenance is decided in the unit's
//! index context, never by a spelling or a failed ordinary path lookup.

use std::collections::BTreeMap;
use std::mem::size_of;

use proc_macro2::{Delimiter, TokenStream, TokenTree};

use crate::cost::{btree_entry, btree_map};
use crate::error::{LoadError, LoadErrorKind};
use crate::{Budget, RelPath};

mod arguments;
mod identity;
pub(super) use identity::Resolver;

#[derive(Debug)]
pub(super) struct Arguments {
    pub(super) captures: Vec<Box<str>>,
    pub(super) bindings: Vec<usize>,
}

#[derive(Debug)]
pub(super) enum Refused {
    Budget {
        budget: Budget,
        limit: usize,
        line: usize,
    },
    Syntax {
        message: String,
        line: usize,
        column: usize,
    },
}

impl Refused {
    pub(super) fn error(&self, file: &RelPath) -> LoadError {
        let (line, kind) = match self {
            Self::Budget {
                budget,
                limit,
                line,
            } => (
                *line,
                LoadErrorKind::Budget {
                    budget: *budget,
                    limit: *limit,
                },
            ),
            Self::Syntax {
                message,
                line,
                column,
            } => (
                *line,
                LoadErrorKind::Syntax {
                    message: message.clone(),
                    column: *column,
                },
            ),
        };
        LoadError::new(file, Some(line), kind)
    }
}

#[derive(Debug)]
pub(super) struct Call {
    pub(super) start: usize,
    scope: usize,
    path: Vec<String>,
    leading: bool,
    pub(super) arguments: Option<Result<Arguments, Refused>>,
}

#[derive(Debug)]
struct Import {
    path: Vec<String>,
    leading: bool,
    uncertain: bool,
}

#[derive(Debug, Default)]
enum ScopeKind {
    Module,
    #[default]
    Block,
}

#[derive(Debug, Default)]
struct Scope {
    kind: ScopeKind,
    parent: Option<usize>,
    enclosing: Option<usize>,
    macros: BTreeMap<String, Vec<usize>>,
    imports: BTreeMap<String, Vec<Import>>,
    globs: Vec<Import>,
    unknown: bool,
    disabled: bool,
    std_bound: bool,
}

#[derive(Debug, Default)]
pub(super) struct Formats {
    scopes: Vec<Scope>,
    pub(super) calls: Vec<Call>,
}

impl Formats {
    /// Keep what a provenance query can read: each call with literal arguments, the
    /// scopes around it and the calls whose arguments those scopes are. The kept
    /// records stay in source order. Nothing is kept without such a call.
    fn consulted(mut self) -> Option<Box<Self>> {
        let mut scopes = vec![false; self.scopes.len()];
        let mut calls = vec![false; self.calls.len()];
        for (at, call) in self.calls.iter().enumerate() {
            if call.arguments.is_none() {
                continue;
            }
            calls[at] = true;
            let mut scope = Some(call.scope);
            // The scopes above a kept one are kept already.
            while let Some(here) = scope.filter(|&here| !scopes[here]) {
                scopes[here] = true;
                if let Some(enclosing) = self.scopes[here].enclosing {
                    calls[enclosing] = true;
                }
                scope = self.scopes[here].parent;
            }
        }
        if !calls.contains(&true) {
            return None;
        }
        let (scope_at, call_at) = (places(&scopes), places(&calls));
        retain_marked(&mut self.scopes, &scopes);
        retain_marked(&mut self.calls, &calls);
        for scope in &mut self.scopes {
            scope.parent = scope.parent.map(|at| scope_at[at]);
            scope.enclosing = scope.enclosing.map(|at| call_at[at]);
        }
        for call in &mut self.calls {
            call.scope = scope_at[call.scope];
        }
        Some(Box::new(self))
    }

    /// Charge the actual owned containers and text, including declined candidates.
    pub(super) fn retained_bytes(&self) -> usize {
        let mut held = size_of::<Self>()
            + self.scopes.capacity() * size_of::<Scope>()
            + self.calls.capacity() * size_of::<Call>();
        for scope in &self.scopes {
            held += scope.globs.capacity() * size_of::<Import>()
                + scope
                    .globs
                    .iter()
                    .map(|import| strings_bytes(&import.path))
                    .sum::<usize>();
            if !scope.macros.is_empty() {
                held += btree_map::<String, Vec<usize>>();
            }
            for (name, declarations) in &scope.macros {
                held += btree_entry::<String, Vec<usize>>()
                    + name.capacity()
                    + declarations.capacity() * size_of::<usize>();
            }
            if !scope.imports.is_empty() {
                held += btree_map::<String, Vec<Import>>();
            }
            for (name, imports) in &scope.imports {
                held += btree_entry::<String, Vec<Import>>()
                    + name.capacity()
                    + imports.capacity() * size_of::<Import>();
                held += imports
                    .iter()
                    .map(|import| strings_bytes(&import.path))
                    .sum::<usize>();
            }
        }
        for call in &self.calls {
            held += strings_bytes(&call.path);
            match &call.arguments {
                Some(Ok(args)) => {
                    held += args.captures.capacity() * size_of::<Box<str>>()
                        + args.captures.iter().map(|name| name.len()).sum::<usize>()
                        + args.bindings.capacity() * size_of::<usize>();
                }
                Some(Err(Refused::Syntax { message, .. })) => held += message.capacity(),
                Some(Err(Refused::Budget { .. })) | None => {}
            }
        }
        held
    }
}

/// Where each marked record stands once the others are gone.
fn places(marked: &[bool]) -> Vec<usize> {
    marked
        .iter()
        .scan(0, |next, &kept| {
            let at = *next;
            *next += usize::from(kept);
            Some(at)
        })
        .collect()
}

fn retain_marked<T>(records: &mut Vec<T>, marked: &[bool]) {
    let mut marks = marked.iter();
    records.retain(|_| marks.next().is_some_and(|&kept| kept));
    records.shrink_to_fit();
}

fn strings_bytes(strings: &Vec<String>) -> usize {
    strings.capacity() * size_of::<String>() + strings.iter().map(String::capacity).sum::<usize>()
}

struct Frame {
    tokens: Vec<TokenTree>,
    at: usize,
    scope: usize,
    disabled: bool,
    conditional: bool,
    module_pending: bool,
    macro_group: Option<(usize, usize)>,
}

fn punct(token: Option<&TokenTree>, ch: char) -> bool {
    matches!(token, Some(TokenTree::Punct(p)) if p.as_char() == ch)
}

fn word(token: Option<&TokenTree>, name: &str) -> bool {
    matches!(token, Some(TokenTree::Ident(i)) if i == name)
}

/// A second bounded token walk records scopes and literal-leading invocations.
/// It returns all work to the caller; worker-local tallies would be lost.
pub(super) fn scan(
    stream: TokenStream,
    text: &str,
    base: usize,
) -> (Option<Box<Formats>>, usize, usize) {
    let mut formats = Formats {
        scopes: vec![Scope {
            kind: ScopeKind::Module,
            ..Scope::default()
        }],
        calls: Vec::new(),
    };
    let mut frames = vec![Frame {
        tokens: stream.into_iter().collect(),
        at: 0,
        scope: 0,
        disabled: false,
        conditional: false,
        module_pending: false,
        macro_group: None,
    }];
    let (mut tokens, mut bytes) = (0, 0);
    while let Some(frame) = frames.last_mut() {
        if frame.at == frame.tokens.len() {
            frames.pop();
            continue;
        }
        let at = frame.at;
        frame.at += 1;
        tokens += 1;
        if frame.declaration(
            at,
            &mut formats.scopes[frame.scope],
            base,
            &mut tokens,
            &mut bytes,
        ) {
            continue;
        }
        if matches!(frame.tokens.get(at), Some(TokenTree::Ident(_)))
            && let Some((path, leading, bang)) = macro_path(&frame.tokens, at)
            && let Some(TokenTree::Group(group)) = frame.tokens.get(bang + 1)
        {
            let start = base + frame.tokens[at].span().byte_range().start;
            let arguments = arguments::read(group, text, base, &mut bytes);
            frame.macro_group = Some((bang + 1, formats.calls.len()));
            formats.calls.push(Call {
                start,
                scope: frame.scope,
                path,
                leading,
                arguments,
            });
        }
        if let TokenTree::Group(group) = &frame.tokens[at] {
            let scope = formats.scopes.len();
            formats.scopes.push(Scope {
                parent: Some(frame.scope),
                enclosing: frame
                    .macro_group
                    .filter(|(group, _)| *group == at)
                    .map(|(_, call)| call),
                kind: if frame.module_pending && group.delimiter() == Delimiter::Brace {
                    ScopeKind::Module
                } else {
                    ScopeKind::Block
                },
                disabled: frame.disabled,
                ..Scope::default()
            });
            frame.disabled = false;
            frame.conditional = false;
            frame.module_pending = false;
            let next = Frame {
                tokens: group.stream().into_iter().collect(),
                at: 0,
                scope,
                disabled: false,
                conditional: false,
                module_pending: false,
                macro_group: None,
            };
            frames.push(next);
        }
    }
    // The explicit depth-first walk records invocations in source order. Scope
    // links retain these indices, so they must not be reordered independently.
    (formats.consulted(), tokens, bytes)
}

impl Frame {
    fn declaration(
        &mut self,
        at: usize,
        scope: &mut Scope,
        base: usize,
        tokens: &mut usize,
        bytes: &mut usize,
    ) -> bool {
        match &self.tokens[at] {
            TokenTree::Ident(ident) => match ident.to_string().as_bytes() {
                b"macro_rules" => self.macro_rules(at, scope, base, tokens),
                b"use" => self.import(at, scope, tokens, bytes),
                b"mod" => {
                    self.module_pending = true;
                    scope.std_bound |= word(self.tokens.get(at + 1), "std");
                    false
                }
                b"type" | b"struct" => {
                    scope.std_bound |= word(self.tokens.get(at + 1), "std");
                    false
                }
                b"extern" => {
                    scope.std_bound |= word(self.tokens.get(at + 1), "std")
                        || (word(self.tokens.get(at + 1), "crate")
                            && word(self.tokens.get(at + 2), "std"));
                    false
                }
                _ => false,
            },
            TokenTree::Punct(punct) => match punct.as_char() {
                '#' => self.attribute(at, scope, tokens, bytes),
                ';' => {
                    self.module_pending = false;
                    false
                }
                _ => false,
            },
            TokenTree::Group(_) | TokenTree::Literal(_) => false,
        }
    }

    fn macro_rules(
        &mut self,
        at: usize,
        scope: &mut Scope,
        base: usize,
        tokens: &mut usize,
    ) -> bool {
        if punct(self.tokens.get(at + 1), '!')
            && let (Some(TokenTree::Ident(name)), Some(TokenTree::Group(body))) =
                (self.tokens.get(at + 2), self.tokens.get(at + 3))
        {
            scope
                .macros
                .entry(name.to_string().trim_start_matches("r#").to_owned())
                .or_default()
                .push(
                    base + if punct(self.tokens.get(at + 4), ';') {
                        self.tokens[at + 4].span().byte_range().end
                    } else {
                        body.span().byte_range().end
                    },
                );
            self.at = at + 4;
            *tokens += 3;
            return true;
        }
        false
    }

    fn import(
        &mut self,
        at: usize,
        scope: &mut Scope,
        tokens: &mut usize,
        bytes: &mut usize,
    ) -> bool {
        let end = self.tokens[at..]
            .iter()
            .position(|token| punct(Some(token), ';'))
            .map(|n| at + n + 1);
        let Some(end) = end else {
            return false;
        };
        read_use(&self.tokens[at..end], scope, self.conditional, bytes);
        self.at = end;
        *tokens += end - at - 1;
        self.conditional = false;
        self.disabled = false;
        true
    }

    fn attribute(
        &mut self,
        at: usize,
        scope: &mut Scope,
        tokens: &mut usize,
        bytes: &mut usize,
    ) -> bool {
        let inner = punct(self.tokens.get(at + 1), '!');
        let Some(TokenTree::Group(attribute)) = self.tokens.get(at + if inner { 2 } else { 1 })
        else {
            return false;
        };
        // The first word decides for every attribute but `cfg_attr`, so the text
        // of a doc comment is never written.
        let head = match attribute.stream().into_iter().next() {
            Some(TokenTree::Ident(head)) => head.to_string(),
            _ => String::new(),
        };
        let uncertain = ["no_implicit_prelude", "no_std", "no_core", "macro_use"]
            .iter()
            .any(|name| head.starts_with(name))
            || (head.starts_with("cfg_attr") && {
                let written = attribute.stream().to_string();
                *bytes += written.len();
                written
                    .split(|ch: char| !ch.is_alphanumeric() && ch != '_')
                    .any(|s| {
                        matches!(
                            s,
                            "no_implicit_prelude" | "no_std" | "no_core" | "macro_use"
                        )
                    })
            });
        if inner {
            scope.disabled |= uncertain;
        } else {
            self.disabled |= uncertain;
            self.conditional |= head.starts_with("cfg");
        }
        self.at = at + if inner { 3 } else { 2 };
        *tokens += if inner { 2 } else { 1 };
        true
    }
}

fn macro_path(tokens: &[TokenTree], at: usize) -> Option<(Vec<String>, bool, usize)> {
    if punct(at.checked_sub(1).and_then(|n| tokens.get(n)), '.') {
        return None;
    }
    let leading = at >= 2 && punct(tokens.get(at - 1), ':') && punct(tokens.get(at - 2), ':');
    if leading && at >= 3 && matches!(tokens.get(at - 3), Some(TokenTree::Ident(_))) {
        return None;
    }
    let mut next = at;
    loop {
        let TokenTree::Ident(_) = tokens.get(next)? else {
            return None;
        };
        next += 1;
        if punct(tokens.get(next), '!') {
            let path = (at..next)
                .step_by(3)
                .map(|at| {
                    let TokenTree::Ident(name) = &tokens[at] else {
                        unreachable!("validated path")
                    };
                    name.to_string().trim_start_matches("r#").to_owned()
                })
                .collect();
            return Some((path, leading, next));
        }
        if !punct(tokens.get(next), ':') || !punct(tokens.get(next + 1), ':') {
            return None;
        }
        next += 2;
    }
}

fn read_use(tokens: &[TokenTree], scope: &mut Scope, uncertain: bool, bytes: &mut usize) {
    let stream: TokenStream = tokens.iter().cloned().collect();
    let text = stream.to_string();
    *bytes += text.len();
    let file = RelPath::root();
    if crate::prescan::prescan(&file, &text, Budget::FileTokens.limit()).is_err() {
        scope.unknown = true;
        return;
    }
    let Ok(import) = syn::parse2::<syn::ItemUse>(stream) else {
        scope.unknown = true;
        return;
    };
    let leading = import.leading_colon.is_some();
    let mut stack = vec![(Vec::<String>::new(), &import.tree)];
    while let Some((mut path, tree)) = stack.pop() {
        match tree {
            syn::UseTree::Path(part) => {
                path.push(part.ident.to_string().trim_start_matches("r#").to_owned());
                stack.push((path, &part.tree));
            }
            syn::UseTree::Group(group) => {
                for tree in &group.items {
                    stack.push((path.clone(), tree));
                }
            }
            syn::UseTree::Glob(_) => scope.globs.push(Import {
                path,
                leading,
                uncertain,
            }),
            syn::UseTree::Name(name) => {
                let name = name.ident.to_string().trim_start_matches("r#").to_owned();
                path.push(name.clone());
                scope.imports.entry(name).or_default().push(Import {
                    path,
                    leading,
                    uncertain,
                });
            }
            syn::UseTree::Rename(rename) => {
                path.push(rename.ident.to_string().trim_start_matches("r#").to_owned());
                scope
                    .imports
                    .entry(
                        rename
                            .rename
                            .to_string()
                            .trim_start_matches("r#")
                            .to_owned(),
                    )
                    .or_default()
                    .push(Import {
                        path,
                        leading,
                        uncertain,
                    });
            }
        }
    }
}
