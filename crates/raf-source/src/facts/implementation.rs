// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! A closed syntax for exported macros that only emit implementations.

use proc_macro2::{Delimiter, TokenStream, TokenTree as Tree, token_stream::IntoIter};

pub(super) fn input(stream: &TokenStream) -> bool {
    restricted(stream.clone().into_iter(), Position::Input, 0)
}

#[derive(Clone, Copy)]
enum Position {
    Input,
    Template,
    Body,
}

/// Captures can move tokens out of groups. Inspect every group, including
/// forwarding arguments. Even if a capture terminates an impl header, no
/// token can start a named item, an attribute or another macro invocation.
/// An unknown or deeper shape supplies no proof.
fn restricted(mut tokens: impl Iterator<Item = Tree>, position: Position, depth: usize) -> bool {
    if depth > 12 {
        return false;
    }
    while let Some(token) = tokens.next() {
        match token {
            Tree::Group(group) if !restricted(group.stream().into_iter(), position, depth + 1) => {
                return false;
            }
            Tree::Ident(id)
                if !matches!(position, Position::Body)
                    && [
                        "const",
                        "enum",
                        "extern",
                        "fn",
                        "mod",
                        "static",
                        "struct",
                        "trait",
                        "type",
                        "union",
                        "use",
                        "macro",
                        "macro_rules",
                    ]
                    .iter()
                    .any(|&word| id == word) =>
            {
                return false;
            }
            Tree::Punct(p) if matches!(p.as_char(), '!' | '#') => return false,
            Tree::Punct(p) if p.as_char() == '$' => {
                if matches!(position, Position::Input) {
                    return false;
                }
                match tokens.next() {
                    Some(Tree::Ident(_)) => {}
                    Some(Tree::Group(group))
                        if group.delimiter() == Delimiter::Parenthesis
                            && restricted(group.stream().into_iter(), position, depth + 1) => {}
                    _ => return false,
                }
            }
            _ => {}
        }
    }
    true
}

pub(super) fn definition(name: &syn::Ident, stream: &TokenStream) -> bool {
    let mut arms = stream.clone().into_iter();
    let mut emits = false;
    while let Some(matcher) = arms.next() {
        if !matches!(matcher, Tree::Group(_)) || !punct(&mut arms, '=') || !punct(&mut arms, '>') {
            return false;
        }
        let Some(Tree::Group(body)) = arms.next() else {
            return false;
        };
        let mut output = body.stream().into_iter();
        match output.next() {
            Some(Tree::Ident(id)) if id == "impl" => {
                let mut output = output.peekable();
                let header = std::iter::from_fn(|| {
                    output.next_if(|token|
                    !matches!(token, Tree::Group(group) if group.delimiter() == Delimiter::Brace))
                });
                // A method body can still export a macro from an inner block.
                if !restricted(header, Position::Template, 0)
                    || !matches!(output.next(), Some(Tree::Group(body)) if restricted(body.stream().into_iter(), Position::Body, 0))
                    || output.next().is_some()
                {
                    return false;
                }
                emits = true;
            }
            Some(Tree::Punct(p)) if p.as_char() == '$' && forwards(name, output) => {}
            _ => return false,
        }
        if arms
            .next()
            .is_some_and(|token| !matches!(token, Tree::Punct(p) if p.as_char() == ';'))
        {
            return false;
        }
    }
    emits
}

/// The callee is exactly the exported definition, even in another crate.
/// Repetition changes only how many complete calls are emitted.
fn forwards(name: &syn::Ident, mut tokens: IntoIter) -> bool {
    let first = tokens.next();
    if let Some(Tree::Group(group)) = first {
        if group.delimiter() != Delimiter::Parenthesis
            || !matches!(tokens.next(), Some(Tree::Punct(p)) if matches!(p.as_char(), '*' | '+'))
            || tokens.next().is_some()
        {
            return false;
        }
        tokens = group.stream().into_iter();
        if !punct(&mut tokens, '$') {
            return false;
        }
    } else if !matches!(first, Some(Tree::Ident(id)) if id == "crate") {
        return false;
    } else {
        return tail(name, tokens);
    }
    matches!(tokens.next(), Some(Tree::Ident(id)) if id == "crate") && tail(name, tokens)
}

fn tail(name: &syn::Ident, mut tokens: IntoIter) -> bool {
    punct(&mut tokens, ':')
        && punct(&mut tokens, ':')
        && matches!(tokens.next(), Some(Tree::Ident(id)) if id == *name)
        && punct(&mut tokens, '!')
        && matches!(tokens.next(), Some(Tree::Group(group)) if restricted(group.stream().into_iter(), Position::Template, 0))
        && punct(&mut tokens, ';')
        && tokens.next().is_none()
}

fn punct(tokens: &mut IntoIter, expected: char) -> bool {
    matches!(tokens.next(), Some(Tree::Punct(p)) if p.as_char() == expected)
}
