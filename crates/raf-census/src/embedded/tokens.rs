// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! Join original native lexical spans with source-owned binding annotations.
//!
//! Native input streams belong to the parsing stage. The flat lexical inventory
//! uses the original analysis account, and the analysis admits native parser and
//! lexer storage to that account before parsing.

use proc_macro2::{Delimiter, Spacing, TokenStream, TokenTree};

use super::collect::{Annotation, Facts, Span};
use super::coordinates::Coordinates;
use super::proof::Atom;
use super::resource::{Meter, Refusal, Scratch};

/// Parallel buffers permit a borrowed proof view without copying its atoms.
pub(super) struct Tokens<'source> {
    pub(super) atoms: Vec<Atom<'source>>,
    pub(super) spans: Vec<Span>,
}

#[derive(Clone, Copy)]
enum LexicalKind {
    Group {
        end: usize,
        invisible: bool,
    },
    Token {
        identifier: bool,
        punctuation: Option<char>,
        joint: bool,
    },
}

/// Flat original lexical data; no parser-owned span or token escapes.
#[derive(Clone, Copy)]
pub(super) struct Lexeme {
    span: Span,
    kind: LexicalKind,
}

impl Lexeme {
    /// The index after this lexeme, which is at `at`, and after the lexemes that it holds.
    const fn after(&self, at: usize) -> usize {
        match self.kind {
            LexicalKind::Group { end, .. } => end,
            LexicalKind::Token { .. } => at + 1,
        }
    }
}

/// Consume a source's original stream once. The inventory shares the original
/// analysis account, and all functions borrow it during this parser callback.
/// The inverse coordinate table shares this account. Native lexer, span
/// construction and TLS storage still need their separate envelope.
pub(super) fn inventory<'meter>(
    original: TokenStream,
    meter: &'meter Meter,
    coordinates: &Coordinates<'_, '_>,
) -> Result<Scratch<'meter, Lexeme>, Refusal> {
    let mut out = Scratch::new(meter);
    inventory_stream(original, 0, &mut out, meter, coordinates)?;
    Ok(out)
}

fn lexical_span(
    native: proc_macro2::Span,
    coordinates: &Coordinates<'_, '_>,
) -> Result<Span, Refusal> {
    let range = coordinates.range(native)?;
    Ok(Span {
        start: range.start,
        end: range.end,
    })
}

fn inventory_token(
    span: Span,
    identifier: bool,
    punctuation: Option<char>,
    joint: bool,
    out: &mut Scratch<'_, Lexeme>,
) -> Result<(), Refusal> {
    out.push(Lexeme {
        span,
        kind: LexicalKind::Token {
            identifier,
            punctuation,
            joint,
        },
    })
}

fn inventory_stream(
    original: TokenStream,
    depth: usize,
    out: &mut Scratch<'_, Lexeme>,
    meter: &Meter,
    coordinates: &Coordinates<'_, '_>,
) -> Result<(), Refusal> {
    // Source admits at most MAX_NESTING written delimiters. Native lowering
    // adds one bracket group for a doc comment, whose children are terminals.
    if depth > crate::MAX_NESTING + 1 {
        return Err(Refusal::Unsupported(
            "native token nesting exceeds the source profile",
        ));
    }
    for token in original {
        meter.work(1)?;
        match token {
            TokenTree::Group(group) => {
                let at = out.len();
                let delimiter = group.delimiter();
                let punctuation = match delimiter {
                    Delimiter::Parenthesis => Some(('(', ')')),
                    Delimiter::Brace => Some(('{', '}')),
                    Delimiter::Bracket => Some(('[', ']')),
                    Delimiter::None => None,
                };
                let written = match punctuation {
                    Some(pair) => coordinates.delimiters(&group, pair)?,
                    None => None,
                };
                let (span, open, close) = if let Some(range) = written {
                    let (start, end) = (range.start, range.end);
                    let inside = |start, end| Span { start, end };
                    (
                        inside(start, end),
                        inside(start, start + 1),
                        inside(end - 1, end),
                    )
                } else {
                    (
                        lexical_span(group.span(), coordinates)?,
                        lexical_span(group.span_open(), coordinates)?,
                        lexical_span(group.span_close(), coordinates)?,
                    )
                };
                out.push(Lexeme {
                    span,
                    kind: LexicalKind::Group {
                        end: 0,
                        invisible: delimiter == Delimiter::None,
                    },
                })?;
                let children = group.stream();
                // The child stream may now be uniquely owned when consumed;
                // retaining the Group would force a native vector clone.
                drop(group);
                if let Some((open_token, _)) = punctuation {
                    inventory_token(open, false, Some(open_token), false, out)?;
                }
                inventory_stream(children, depth + 1, out, meter, coordinates)?;
                if let Some((_, close_token)) = punctuation {
                    inventory_token(close, false, Some(close_token), false, out)?;
                }
                let end = out.len();
                out.as_mut_slice()[at].kind = LexicalKind::Group {
                    end,
                    invisible: delimiter == Delimiter::None,
                };
            }
            TokenTree::Ident(token) => {
                inventory_token(
                    lexical_span(token.span(), coordinates)?,
                    true,
                    None,
                    false,
                    out,
                )?;
            }
            TokenTree::Literal(token) => {
                inventory_token(
                    lexical_span(token.span(), coordinates)?,
                    false,
                    None,
                    false,
                    out,
                )?;
            }
            TokenTree::Punct(token) => {
                let span = if let Some(start) = coordinates.mark(&token)? {
                    Span {
                        start,
                        end: start + 1,
                    }
                } else {
                    lexical_span(token.span(), coordinates)?
                };
                inventory_token(
                    span,
                    false,
                    Some(token.as_char()),
                    token.spacing() == Spacing::Joint,
                    out,
                )?;
            }
        }
    }
    Ok(())
}

/// Read macro inputs before configuration removes any items. Nested
/// invocations already lie within the outer input. Comments and the contents
/// of literals cannot introduce punctuation tokens.
pub(super) fn macro_path(
    original: &[Lexeme],
    source: &str,
    meter: &Meter,
) -> Result<bool, Refusal> {
    meter.work(original.len())?;
    let mut input_end = 0;
    for (at, token) in original.iter().enumerate() {
        if at >= input_end {
            if token.punctuation('!') && at > 0 && original[at - 1].identifier() {
                // A named definition has an identifier between ! and its group.
                let group = at
                    + 1
                    + usize::from(original.get(at + 1).is_some_and(|next| next.identifier()));
                if let Some(Lexeme {
                    kind: LexicalKind::Group { end, .. },
                    ..
                }) = original.get(group)
                {
                    input_end = *end;
                }
            }
            continue;
        }
        if token.punctuation('#')
            && let Some(end) = group_end(original, at + 1, '[')
            && path_meta(original, source, at + 3, end - 1, meter)?
        {
            return Ok(true);
        }
    }
    Ok(false)
}

impl Lexeme {
    fn identifier(self) -> bool {
        matches!(
            self.kind,
            LexicalKind::Token {
                identifier: true,
                ..
            }
        )
    }

    fn punctuation(self, expected: char) -> bool {
        matches!(self.kind, LexicalKind::Token { punctuation: Some(ch), .. } if ch == expected)
    }
}

/// A written group stores its opening token immediately after its group entry.
fn group_end(tokens: &[Lexeme], at: usize, open: char) -> Option<usize> {
    let LexicalKind::Group {
        end,
        invisible: false,
    } = tokens.get(at)?.kind
    else {
        return None;
    };
    tokens.get(at + 1)?.punctuation(open).then_some(end)
}

/// Only arguments after the predicate can apply a conditional attribute.
/// Each descent enters a smaller group bounded by the inventory nesting limit.
fn path_meta(
    tokens: &[Lexeme],
    source: &str,
    at: usize,
    limit: usize,
    meter: &Meter,
) -> Result<bool, Refusal> {
    meter.work(1)?;
    if at + 1 >= limit {
        return Ok(false);
    }
    let span = tokens[at].span;
    meter.work(span.end - span.start)?;
    let name = source
        .get(span.start..span.end)
        .ok_or(Refusal::Invariant("attribute token lost its source range"))?;
    match name {
        "path" | "r#path" => Ok(tokens[at + 1].punctuation('=')
            && !matches!(tokens[at + 1].kind, LexicalKind::Token { joint: true, .. }
                if at + 2 < limit && (tokens[at + 2].punctuation('=') || tokens[at + 2].punctuation('>')))),
        "cfg_attr" | "r#cfg_attr" => {
            let Some(end) = group_end(tokens, at + 1, '(') else {
                return Ok(false);
            };
            let mut cursor = at + 3;
            while cursor < end - 1 {
                meter.work(1)?;
                let token = tokens[cursor];
                if token.punctuation(',') && path_meta(tokens, source, cursor + 1, end - 1, meter)?
                {
                    return Ok(true);
                }
                cursor = token.after(cursor);
            }
            Ok(false)
        }
        _ => Ok(false),
    }
}

/// Input comes from the native lexer of this complete original source, never
/// an AST-printed stream. All byte ranges are absolute within `source`.
/// The second result holds each documentation comment that no opaque span holds. It has no
/// atom, so the caller must make it opaque before a region is admitted.
pub(super) fn join<'source, 'meter>(
    source: &'source str,
    facts: &Facts<'source>,
    original: &[Lexeme],
    meter: &'meter Meter,
) -> Result<(Tokens<'source>, Scratch<'meter, Span>), Refusal> {
    let body = source
        .get(facts.body.start..facts.body.end)
        .ok_or(Refusal::Invariant(
            "token owner is outside the original UTF-8 source",
        ))?;
    if body.len() < 2 || !body.starts_with('{') || !body.ends_with('}') {
        return Err(Refusal::Invariant(
            "token owner is not an original braced function body",
        ));
    }
    let ordered = ordered_annotations(source, facts, meter)?;
    let mut previous = facts.body.start;
    for span in &facts.opaque {
        meter.work(1)?;
        if span.start >= span.end
            || span.start < previous
            || span.end > facts.body.end
            || source.get(span.start..span.end).is_none()
        {
            return Err(Refusal::Invariant(
                "opaque region has no original body span in source order",
            ));
        }
        previous = span.end;
    }
    let mut writer = Join {
        source,
        body: facts.body,
        ordered: ordered.as_slice(),
        opaque: &facts.opaque,
        reached: 0,
        next: 0,
        previous: 0,
        meter,
        comments: Scratch::new(meter),
        out: Tokens {
            atoms: Vec::new(),
            spans: Vec::new(),
        },
    };
    writer.lexemes(original, body_start(original, facts.body, meter)?)?;
    writer.markers(facts.body.end)?;
    if writer.next != writer.ordered.len() {
        return Err(Refusal::Invariant(
            "a binding annotation has no original lexical token",
        ));
    }
    if writer.out.spans.first()
        != Some(&Span {
            start: facts.body.start,
            end: facts.body.start + 1,
        })
        || writer.out.spans.last()
            != Some(&Span {
                start: facts.body.end - 1,
                end: facts.body.end,
            })
    {
        return Err(Refusal::Invariant(
            "native token stream omits the original body delimiters",
        ));
    }
    // A region finds its atoms by a binary search over these starts.
    if !in_order(&writer.out.spans, |span| span.start, meter)? {
        return Err(Refusal::Invariant(
            "lexical anchors are not in source order",
        ));
    }
    Ok((writer.out, writer.comments))
}

/// Whether the keys never fall, at one unit for each value.
fn in_order<T>(values: &[T], key: impl Fn(&T) -> usize, meter: &Meter) -> Result<bool, Refusal> {
    meter.work(values.len())?;
    Ok(values.is_sorted_by_key(key))
}

/// The index of the body's own group. The inventory is in source order: a group, its delimiters and its children never start before the lexeme
/// ahead of them.
fn body_start(original: &[Lexeme], body: Span, meter: &Meter) -> Result<usize, Refusal> {
    meter.work(original.len().checked_ilog2().unwrap_or(0) as usize + 2)?;
    Ok(original.partition_point(|lexeme| lexeme.span.start < body.start))
}

fn ordered_annotations<'source, 'meter>(
    source: &str,
    facts: &Facts<'source>,
    meter: &'meter Meter,
) -> Result<Scratch<'meter, Annotation<'source>>, Refusal> {
    let mut ordered = Scratch::new(meter);
    for annotation in &facts.annotations {
        meter.work(1)?;
        let span = annotation.span;
        let anchor = annotation.anchor;
        if span.start > span.end
            || span.start < facts.body.start
            || span.end > facts.body.end
            || source.get(span.start..span.end).is_none()
            || annotation.marker != (span.start == span.end)
            || anchor.start >= anchor.end
            || anchor.start < facts.body.start
            || anchor.end > facts.body.end
            || source.get(anchor.start..anchor.end).is_none()
            || span.start < anchor.start
            || span.end > anchor.end
            || (!annotation.marker && span != anchor)
        {
            return Err(Refusal::Invariant(
                "annotation has no valid original body span",
            ));
        }
        ordered.push(*annotation)?;
        // Stable insertion: original traversal order breaks equal-byte marker
        // ties. Every comparison and physical move consumes original work.
        let values = ordered.as_mut_slice();
        let mut at = values.len() - 1;
        while at > 0 {
            meter.work(1)?;
            let key = |a: &Annotation<'_>| (a.span.start, a.span.end);
            if key(&values[at - 1]) <= key(&values[at]) {
                break;
            }
            meter.work(1)?;
            values.swap(at - 1, at);
            at -= 1;
        }
    }
    let mut end = facts.body.start;
    for annotation in ordered.iter() {
        meter.work(1)?;
        if annotation.marker {
            continue;
        }
        if annotation.span.start < end {
            return Err(Refusal::Invariant("binding annotation spans overlap"));
        }
        end = annotation.span.end;
    }
    Ok(ordered)
}

struct Join<'source, 'borrow, 'meter> {
    source: &'source str,
    body: Span,
    ordered: &'borrow [Annotation<'source>],
    /// Disjoint and in source order.
    opaque: &'borrow [Span],
    /// The largest end of the opaque spans that start at or before the present lexeme.
    reached: usize,
    next: usize,
    previous: usize,
    meter: &'meter Meter,
    comments: Scratch<'meter, Span>,
    out: Tokens<'source>,
}

impl Join<'_, '_, '_> {
    /// Join from the index `at` to the end of the body.
    fn lexemes(&mut self, original: &[Lexeme], mut at: usize) -> Result<(), Refusal> {
        while let Some(lexeme) = original.get(at) {
            self.meter.work(1)?;
            let range = lexeme.span;
            if range.start >= self.body.end {
                break;
            }
            while let Some((barrier, rest)) = self.opaque.split_first() {
                self.meter.work(1)?;
                if barrier.start > range.start {
                    break;
                }
                self.reached = self.reached.max(barrier.end);
                self.opaque = rest;
            }
            // Doc attributes inside local items may be native desugarings.
            // Omit that entire owned opaque subtree; source-region admission
            // still refuses every candidate intersecting its original span.
            if range.start < range.end && range.end <= self.reached {
                // A marker of the code around the opaque span can share its first byte.
                self.markers(range.start)?;
                at = lexeme.after(at);
                continue;
            }
            if self.is_comment(lexeme) {
                self.markers(range.start)?;
                self.comments.push(range)?;
                // The lexer lowers the comment to an attribute, and each of its tokens has the
                // span of the comment.
                while let Some(part) = original.get(at).filter(|part| part.span == range) {
                    self.meter.work(1)?;
                    at = part.after(at);
                }
                continue;
            }
            match lexeme.kind {
                LexicalKind::Group {
                    invisible: true, ..
                } => {
                    return Err(Refusal::Invariant("synthetic invisible lexical group"));
                }
                LexicalKind::Group { .. } => {}
                LexicalKind::Token {
                    identifier,
                    punctuation,
                    joint,
                } => {
                    self.token(range, identifier, punctuation, joint)?;
                }
            }
            at += 1;
        }
        Ok(())
    }

    /// Whether a lexeme is the start of a lowered documentation comment.
    fn is_comment(&self, lexeme: &Lexeme) -> bool {
        matches!(
            lexeme.kind,
            LexicalKind::Token {
                punctuation: Some('#'),
                ..
            }
        ) && self.body.start < lexeme.span.start
            && self
                .source
                .get(lexeme.span.start..lexeme.span.end)
                .is_some_and(|text| text.starts_with("//") || text.starts_with("/*"))
    }

    fn token(
        &mut self,
        range: Span,
        identifier: bool,
        punctuation: Option<char>,
        joint: bool,
    ) -> Result<(), Refusal> {
        self.meter.work(1)?;
        // The complete source stream also contains other functions and doc
        // attributes. Their synthetic spans cannot attest this body's tokens.
        if range.end <= self.body.start || range.start >= self.body.end {
            return Ok(());
        }
        let spelling = self
            .source
            .get(range.start..range.end)
            .ok_or(Refusal::Invariant("native token has no UTF-8 source span"))?;
        if range.start >= range.end || range.start < self.previous {
            return Err(Refusal::Invariant(
                "native token spans are empty, synthetic or overlapping",
            ));
        }
        self.previous = range.end;
        if let Some(expected) = punctuation
            && (spelling.len() != expected.len_utf8() || !spelling.starts_with(expected))
        {
            return Err(Refusal::Unsupported(
                "desugared or synthetic tokens have no original spelling",
            ));
        }
        if range.start < self.body.start || range.end > self.body.end {
            return Err(Refusal::Invariant(
                "native token crosses its function body boundary",
            ));
        }
        self.markers(range.start)?;
        let span = Span {
            start: range.start,
            end: range.end,
        };
        let occurrence = if let Some(annotation) = self.ordered.get(self.next) {
            self.meter.work(1)?;
            if !annotation.marker && annotation.span.start == range.start {
                if annotation.span != span || !identifier {
                    return Err(Refusal::Invariant(
                        "binding annotation does not cover exactly one original identifier",
                    ));
                }
                self.next += 1;
                Some(annotation.occurrence)
            } else {
                if annotation.span.start < range.end {
                    return Err(Refusal::Invariant(
                        "binding annotation falls inside a lexical token",
                    ));
                }
                None
            }
        } else {
            None
        };
        self.meter.push_retained(
            &mut self.out.atoms,
            Atom {
                spelling,
                occurrence,
                joint,
            },
        )?;
        self.meter.push_retained(&mut self.out.spans, span)?;
        self.markers(range.end)
    }

    fn markers(&mut self, through: usize) -> Result<(), Refusal> {
        while let Some(annotation) = self.ordered.get(self.next) {
            self.meter.work(1)?;
            if !annotation.marker || annotation.span.start > through {
                break;
            }
            // A marker cannot hide inside an already consumed token.
            if annotation.span.start < self.previous && annotation.span.start != through {
                return Err(Refusal::Invariant(
                    "control marker falls inside a lexical token",
                ));
            }
            self.meter.push_retained(
                &mut self.out.atoms,
                Atom {
                    spelling: "",
                    occurrence: Some(annotation.occurrence),
                    joint: false,
                },
            )?;
            self.meter
                .push_retained(&mut self.out.spans, annotation.anchor)?;
            self.next += 1;
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "tokens_tests.rs"]
mod tests;
