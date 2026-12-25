// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! Admit complete source syntax, never arbitrary windows, for lexical proof.

use std::ops::Range;

use super::collect::{Facts, Span};
use super::resource::{Meter, Refusal};
use super::tokens::Tokens;

pub(super) struct Admitted {
    pub(super) bytes: Span,
    pub(super) atoms: Range<usize>,
}

pub(super) fn admit(
    source: &str,
    facts: &Facts<'_>,
    tokens: &Tokens<'_>,
    candidate: Span,
    meter: &Meter,
) -> Result<Option<Admitted>, Refusal> {
    meter.work(1)?;
    if candidate.start >= candidate.end
        || candidate.start < facts.body.start
        || candidate.end > facts.body.end
        || source.get(candidate.start..candidate.end).is_none()
    {
        return Err(Refusal::Invariant(
            "candidate is not a nonempty UTF-8 region of its owner",
        ));
    }
    if !syntax(facts, candidate, meter)? {
        return Ok(None);
    }
    meter.work(search(facts.opaque.len()))?;
    let after = facts
        .opaque
        .partition_point(|opaque| opaque.start < candidate.end);
    if after > 0 && facts.opaque[after - 1].end > candidate.start {
        return Ok(None);
    }
    if tokens.atoms.len() != tokens.spans.len() {
        return Err(Refusal::Invariant(
            "lexical atoms lost their original source spans",
        ));
    }
    let mut first = None;
    let mut end = 0;
    let mut gap = false;
    // Every atom that can meet the candidate starts before its end, and at most one
    // token starts before the candidate and ends inside it.
    meter.work(2 * search(tokens.spans.len()))?;
    let from = tokens
        .spans
        .partition_point(|anchor| anchor.start < candidate.start);
    let to = tokens
        .spans
        .partition_point(|anchor| anchor.start < candidate.end);
    let from = tokens.atoms[..from]
        .iter()
        .rposition(|atom| !atom.spelling.is_empty())
        .unwrap_or(from);
    for (at, (atom, anchor)) in tokens.atoms[..to]
        .iter()
        .zip(&tokens.spans)
        .enumerate()
        .skip(from)
    {
        meter.work(1)?;
        let inside = candidate.start <= anchor.start && anchor.end <= candidate.end;
        if inside {
            if gap {
                return Err(Refusal::Invariant(
                    "admitted syntax has a discontinuous lexical view",
                ));
            }
            first.get_or_insert(at);
            end = at + 1;
        } else {
            if !atom.spelling.is_empty()
                && candidate.start < anchor.end
                && anchor.start < candidate.end
            {
                return Err(Refusal::Invariant(
                    "syntax region cuts an original lexical token",
                ));
            }
            gap |= first.is_some();
        }
    }
    let Some(first) = first else {
        return Ok(None);
    };
    Ok(Some(Admitted {
        bytes: candidate,
        atoms: first..end,
    }))
}

fn syntax(facts: &Facts<'_>, candidate: Span, meter: &Meter) -> Result<bool, Refusal> {
    if candidate == facts.body {
        return Ok(true);
    }
    let key = |span: Span| (span.start, std::cmp::Reverse(span.end));
    meter.work(search(facts.expressions.len()))?;
    if facts
        .expressions
        .binary_search_by_key(&key(candidate), |span| key(*span))
        .is_ok()
    {
        return Ok(true);
    }
    meter.work(search(facts.statements.len()))?;
    let at = facts
        .statements
        .partition_point(|statement| statement.span.start < candidate.start);
    for (at, first) in facts.statements.iter().enumerate().skip(at) {
        meter.work(1)?;
        if first.span.start != candidate.start {
            break;
        }
        for statement in &facts.statements[at..] {
            meter.work(1)?;
            if statement.span.start >= candidate.end {
                break;
            }
            if statement.block == first.block && statement.span.end == candidate.end {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

/// The most comparisons of a binary search over `len` values.
pub(super) const fn search(len: usize) -> usize {
    match len.checked_ilog2() {
        Some(halvings) => halvings as usize + 2,
        None => 0,
    }
}

/// The first and last line of a region, counted from the line on which its body starts.
pub(super) fn lines(
    source: &str,
    (body, line): (Span, usize),
    region: Span,
    meter: &Meter,
) -> Result<(usize, usize), Refusal> {
    let outside = Refusal::Invariant("a region is outside its body");
    let before = source.get(body.start..region.start).ok_or(outside)?;
    let text = source.get(region.start..region.end).ok_or(outside)?;
    meter.work(before.len() + text.len())?;
    let first = line + before.matches('\n').count();
    // The last byte belongs to the region's last line, a line feed included.
    let last = first
        + text
            .strip_suffix('\n')
            .unwrap_or(text)
            .matches('\n')
            .count();
    Ok((first, last))
}
