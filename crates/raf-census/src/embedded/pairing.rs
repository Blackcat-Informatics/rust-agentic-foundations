// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! Bounded candidate evidence and independently verified syntax-region pairs.

use super::analysis::{Analysis, Function};
use super::collect::{Facts, Span};
use super::discovery::{self, GRAM};
use super::policy::{self, Limits};
use super::proof::{self, Region};
use super::regions::{self, search};
use super::resource::{Meter, Refusal, Scratch};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Anchor {
    pub(super) function: usize,
    pub(super) atom: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Posting {
    digest: [u8; 32],
    anchor: Anchor,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Alignment {
    pub(super) left: Anchor,
    pub(super) right: Anchor,
    pub(super) len: usize,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Candidate {
    pub(super) left: Anchor,
    pub(super) right: Anchor,
    pub(super) seed_digest: [u8; 32],
    /// None means the matching hashes failed exact coarse comparison.
    pub(super) alignment: Option<Alignment>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Site {
    pub(super) function: usize,
    pub(super) bytes: Span,
    pub(super) first_line: usize,
    pub(super) last_line: usize,
    pub(super) atom_start: usize,
    pub(super) atom_end: usize,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Witness {
    pub(super) left: Site,
    pub(super) right: Site,
    pub(super) candidate: usize,
    pub(super) digest: [u8; 32],
}

#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Counts {
    pub(super) atoms: usize,
    pub(super) postings: usize,
    pub(super) seed_pairs: usize,
    pub(super) regions: usize,
    pub(super) verified: usize,
}

/// Output buffers and input facts all precede their one original account.
pub(super) struct Matches<'source> {
    pub(super) candidates: Vec<Candidate>,
    pub(super) witnesses: Vec<Witness>,
    pub(super) counts: Counts,
    pub(super) analysis: Analysis<'source>,
}

pub(super) fn find(analysis: Analysis<'_>, limits: Limits) -> Result<Matches<'_>, Refusal> {
    let mut output = Matches {
        candidates: Vec::new(),
        witnesses: Vec::new(),
        counts: Counts::default(),
        analysis,
    };
    {
        let meter = &output.analysis.meter;
        let mut postings = Scratch::new(meter);
        let mut atoms = 0;
        for (function, input) in output.analysis.functions.iter().enumerate() {
            meter.work(1)?;
            atoms = policy::add(
                atoms,
                input.tokens.atoms.len(),
                limits.atoms,
                "indexed atoms",
            )?;
            // Eligibility is monotone under taking subregions: a function
            // failing the complete floor cannot contain an eligible fragment.
            if !policy::eligible(&input.tokens.atoms, &input.facts.declarations, meter)? {
                continue;
            }
            let seeds = discovery::discover(&input.tokens.atoms, meter)?;
            for seed in seeds.iter() {
                meter.work(1)?;
                policy::add(postings.len(), 1, limits.postings, "seed postings")?;
                postings.push(Posting {
                    digest: seed.digest,
                    anchor: Anchor {
                        function,
                        atom: seed.at,
                    },
                })?;
            }
        }
        output.counts.atoms = atoms;
        output.counts.postings = postings.len();
        run(
            &output.analysis,
            &postings,
            limits,
            &mut output.candidates,
            &mut output.witnesses,
            &mut output.counts,
        )?;
    }
    Ok(output)
}

/// Join each posting to the earlier postings of the same digest.
///
/// Postings arrive in the order of their anchors. A diagonal is one difference between
/// the atom positions of two functions, and its matching runs are met in source order, so
/// the end of the last run decides whether a seed is new.
fn run(
    analysis: &Analysis<'_>,
    postings: &[Posting],
    limits: Limits,
    candidates: &mut Vec<Candidate>,
    witnesses: &mut Vec<Witness>,
    counts: &mut Counts,
) -> Result<(), Refusal> {
    let meter = &analysis.meter;
    let mut engine = Engine {
        functions: &analysis.functions,
        meter,
        limits,
        candidates,
        witnesses,
        counts,
    };
    let mut groups = Groups::new(postings.len(), meter)?;
    let mut diagonals = Diagonals::new(meter)?;
    // For each posting, the previous one with its digest.
    let mut links = Scratch::<Option<usize>>::new(meter);
    for (at, right) in postings.iter().enumerate() {
        meter.work(1)?;
        if at > 0 && postings[at - 1].anchor >= right.anchor {
            return Err(Refusal::Invariant(
                "a seed posting was indexed more than once or out of order",
            ));
        }
        let group = groups.find(postings, right.digest, meter)?;
        engine.counts.seed_pairs = policy::add(
            engine.counts.seed_pairs,
            group.members,
            limits.seed_pairs,
            "matching-hash seed pairs",
        )?;
        links.push(group.last)?;
        let mut earlier = group.last;
        *group = Group {
            last: Some(at),
            members: group.members + 1,
        };
        while let Some(left) = earlier {
            meter.work(1)?;
            engine.seed(postings[left], *right, &mut diagonals)?;
            earlier = links[left];
        }
    }
    sort(engine.witnesses, meter, |a, b| {
        (a.left, a.right).cmp(&(b.left, b.right))
    })
}

/// The postings of one digest: the last one read, and how many there are.
#[derive(Clone, Copy)]
struct Group {
    last: Option<usize>,
    members: usize,
}

/// An open-addressing table over digests, at most half full.
struct Groups<'m> {
    slots: Scratch<'m, Group>,
}

impl<'m> Groups<'m> {
    fn new(postings: usize, meter: &'m Meter) -> Result<Self, Refusal> {
        let slots = postings
            .checked_mul(2)
            .and_then(usize::checked_next_power_of_two)
            .ok_or(Refusal::Invariant("the digest table exceeds usize"))?;
        let vacant = Group {
            last: None,
            members: 0,
        };
        Ok(Self {
            slots: Scratch::filled(meter, slots.max(2), vacant)?,
        })
    }

    /// The group of a digest, or the vacant slot in which it starts.
    fn find(
        &mut self,
        postings: &[Posting],
        digest: [u8; 32],
        meter: &Meter,
    ) -> Result<&mut Group, Refusal> {
        let mask = self.slots.len() - 1;
        // A seed is the least digest of its window, so the leading bytes are not uniform.
        let mut at = 0_usize;
        for byte in &digest[32 - size_of::<usize>()..] {
            at = at << 8 | usize::from(*byte);
        }
        at &= mask;
        loop {
            meter.work(32)?;
            match self.slots[at].last {
                Some(member) if postings[member].digest != digest => at = (at + 1) & mask,
                _ => return Ok(&mut self.slots.as_mut_slice()[at]),
            }
        }
    }
}

/// The end of the last run on one diagonal between two functions.
#[derive(Clone, Copy)]
struct Diagonal {
    /// The right function, or none in a slot that was never used.
    right: Option<usize>,
    left: usize,
    /// The left atom position less the right one, modulo the size of `usize`.
    offset: usize,
    /// The right atom position at which the last run ends.
    until: usize,
}

/// The diagonals of one right function at a time, at most half full. A slot of an earlier
/// right function is vacant, so that a new function clears nothing.
struct Diagonals<'m> {
    slots: Scratch<'m, Diagonal>,
    right: Option<usize>,
    used: usize,
    meter: &'m Meter,
}

impl<'m> Diagonals<'m> {
    const VACANT: Diagonal = Diagonal {
        right: None,
        left: 0,
        offset: 0,
        until: 0,
    };

    fn new(meter: &'m Meter) -> Result<Self, Refusal> {
        Ok(Self {
            slots: Scratch::filled(meter, 64, Self::VACANT)?,
            right: None,
            used: 0,
            meter,
        })
    }

    fn find(&mut self, left: Anchor, right: Anchor) -> Result<&mut Diagonal, Refusal> {
        if self.right != Some(right.function) {
            self.right = Some(right.function);
            self.used = 0;
        }
        if self.used * 2 >= self.slots.len() {
            let mut wider = Scratch::filled(self.meter, self.slots.len() * 2, Self::VACANT)?;
            for slot in self.slots.iter() {
                self.meter.work(1)?;
                if slot.right == self.right {
                    let at = place(&wider, slot, self.meter)?;
                    wider.as_mut_slice()[at] = *slot;
                }
            }
            self.slots = wider;
        }
        let wanted = Diagonal {
            right: self.right,
            left: left.function,
            offset: left.atom.wrapping_sub(right.atom),
            until: 0,
        };
        let at = place(&self.slots, &wanted, self.meter)?;
        let slot = &mut self.slots.as_mut_slice()[at];
        if slot.right != self.right {
            *slot = wanted;
            self.used += 1;
        }
        Ok(slot)
    }
}

/// The slot that holds a diagonal, or the vacant one in which it belongs.
fn place(slots: &[Diagonal], wanted: &Diagonal, meter: &Meter) -> Result<usize, Refusal> {
    let mask = slots.len() - 1;
    let mixed = wanted.left.wrapping_mul(0x9E37_79B1) ^ wanted.offset.wrapping_mul(0x85EB_CA77);
    let mut at = (mixed ^ (mixed >> 15)) & mask;
    loop {
        meter.work(1)?;
        let slot = &slots[at];
        if slot.right != wanted.right || (slot.left, slot.offset) == (wanted.left, wanted.offset) {
            return Ok(at);
        }
        at = (at + 1) & mask;
    }
}

/// The starts of the syntax regions within the bounds of one alignment, in source order.
struct Syntax<'a, 'source> {
    facts: &'a Facts<'source>,
    bounds: Span,
    body: Option<Span>,
    expression: usize,
    statement: usize,
    meter: &'a Meter,
}

impl<'a, 'source> Syntax<'a, 'source> {
    fn new(facts: &'a Facts<'source>, bounds: Span, meter: &'a Meter) -> Result<Self, Refusal> {
        meter.work(search(facts.expressions.len()) + search(facts.statements.len()))?;
        Ok(Self {
            facts,
            bounds,
            body: (facts.body.start >= bounds.start).then_some(facts.body),
            expression: facts
                .expressions
                .partition_point(|span| span.start < bounds.start),
            statement: facts
                .statements
                .partition_point(|statement| statement.span.start < bounds.start),
            meter,
        })
    }

    /// The next start, and the ends past `reach` of the regions that begin there: the
    /// body, an expression, or a sequence of statements in one block.
    fn next(
        &mut self,
        reach: usize,
        ends: &mut Scratch<'_, usize>,
    ) -> Result<Option<usize>, Refusal> {
        let Self {
            facts,
            bounds,
            meter,
            ..
        } = *self;
        meter.work(3)?;
        let start = [
            self.body.map(|body| body.start),
            facts
                .expressions
                .get(self.expression)
                .map(|span| span.start),
            facts
                .statements
                .get(self.statement)
                .map(|first| first.span.start),
        ]
        .into_iter()
        .flatten()
        .min();
        let Some(start) = start.filter(|start| *start < bounds.end) else {
            return Ok(None);
        };
        ends.truncate(0)?;
        let mut end = |end: usize| {
            if reach < end && end <= bounds.end {
                ends.push(end)
            } else {
                Ok(())
            }
        };
        if let Some(body) = self.body.take_if(|body| body.start == start) {
            end(body.end)?;
        }
        while let Some(span) = facts.expressions.get(self.expression)
            && span.start == start
        {
            meter.work(1)?;
            end(span.end)?;
            self.expression += 1;
        }
        // Statements of nested blocks lie between those of one block.
        while let Some(first) = facts.statements.get(self.statement)
            && first.span.start == start
        {
            for last in &facts.statements[self.statement..] {
                meter.work(1)?;
                if last.span.start >= bounds.end {
                    break;
                }
                if last.block == first.block {
                    end(last.span.end)?;
                }
            }
            self.statement += 1;
        }
        Ok(Some(start))
    }
}

struct Engine<'source, 'borrow> {
    functions: &'borrow [Function<'source>],
    meter: &'borrow Meter,
    limits: Limits,
    candidates: &'borrow mut Vec<Candidate>,
    witnesses: &'borrow mut Vec<Witness>,
    counts: &'borrow mut Counts,
}

impl Engine<'_, '_> {
    fn seed(
        &mut self,
        left: Posting,
        right: Posting,
        diagonals: &mut Diagonals<'_>,
    ) -> Result<(), Refusal> {
        let diagonal = diagonals.find(left.anchor, right.anchor)?;
        if right.anchor.atom + GRAM <= diagonal.until {
            return Ok(());
        }
        let alignment = expand(self.functions, left.anchor, right.anchor, self.meter)?;
        if let Some(alignment) = alignment {
            diagonal.until = alignment.right.atom + alignment.len;
            let owner = &self.functions[alignment.left.function];
            let atoms = &owner.tokens.atoms[alignment.left.atom..][..alignment.len];
            // The floor holds for a run when it holds for any region inside it.
            if !policy::eligible(atoms, &owner.facts.declarations, self.meter)? {
                return Ok(());
            }
        }
        policy::add(
            self.candidates.len(),
            1,
            self.limits.candidates,
            "discovery candidates",
        )?;
        let candidate = self.candidates.len();
        self.meter.push_retained(
            self.candidates,
            Candidate {
                left: left.anchor,
                right: right.anchor,
                seed_digest: left.digest,
                alignment,
            },
        )?;
        match alignment {
            Some(alignment) => self.regions(alignment, candidate),
            None => Ok(()),
        }
    }

    /// Verify the syntax regions of one alignment that no other verified one contains.
    ///
    /// Starts ascend and the ends of one start descend. A region is inside a verified one
    /// exactly when it does not end past every verified region before it.
    fn regions(&mut self, alignment: Alignment, candidate: usize) -> Result<(), Refusal> {
        let functions = self.functions;
        let meter = self.meter;
        let a = &functions[alignment.left.function];
        let b = &functions[alignment.right.function];
        let one_function = alignment.left.function == alignment.right.function;
        let until = alignment.left.atom + alignment.len;
        let shift = alignment.right.atom.wrapping_sub(alignment.left.atom);
        let atoms = &a.tokens.atoms[..until];
        let bounds = lexical_span(a, alignment.left.atom, until, meter)?;
        let mut syntax = Syntax::new(&a.facts, bounds, meter)?;
        let mut reach = bounds.start;
        // The first atom at which the bindings from an earlier start stop to agree.
        let mut agreed = alignment.left.atom;
        let mut ends = Scratch::new(meter);
        while reach < bounds.end {
            let Some(start) = syntax.next(reach, &mut ends)? else {
                break;
            };
            if ends.is_empty() {
                continue;
            }
            meter.work(search(until))?;
            let mut from = a.tokens.spans[..until].partition_point(|span| span.start < start);
            while atoms.get(from).is_some_and(|atom| atom.spelling.is_empty()) {
                meter.work(1)?;
                from += 1;
            }
            // What is left of the alignment holds every region that starts here or later.
            if !policy::eligible(&atoms[from..], &a.facts.declarations, meter)? {
                break;
            }
            let right = from.wrapping_add(shift);
            if agreed < until {
                agreed = from
                    + proof::agreement(
                        &atoms[from..],
                        &b.tokens.atoms[right..right + (until - from)],
                        meter,
                    )?;
            }
            let mut limit = bounds.end;
            if agreed < until {
                limit = a.tokens.spans[agreed].start;
            }
            if one_function {
                limit = limit.min(b.tokens.spans[right].start);
            }
            sort(ends.as_mut_slice(), meter, |a, b| b.cmp(a))?;
            ends.dedup_by(|a, b| a == b)?;
            for end in ends.iter().copied() {
                meter.work(1)?;
                if end > limit {
                    continue;
                }
                match self.propose(alignment, candidate, Span { start, end })? {
                    Proposal::Verified => {
                        reach = end;
                        break;
                    }
                    Proposal::Slight => break,
                    Proposal::Rejected => {}
                }
            }
        }
        Ok(())
    }

    fn propose(
        &mut self,
        alignment: Alignment,
        candidate: usize,
        span: Span,
    ) -> Result<Proposal, Refusal> {
        self.counts.regions = policy::add(
            self.counts.regions,
            1,
            self.limits.regions,
            "syntax-region proposals",
        )?;
        let functions = self.functions;
        let a = &functions[alignment.left.function];
        let b = &functions[alignment.right.function];
        let Some(left) = regions::admit(a.source, &a.facts, &a.tokens, span, self.meter)? else {
            return Ok(Proposal::Rejected);
        };
        if left.atoms.start < alignment.left.atom
            || left.atoms.end > alignment.left.atom + alignment.len
        {
            return Ok(Proposal::Rejected);
        }
        let left_region = Region {
            bytes: left.bytes.start..left.bytes.end,
            atoms: &a.tokens.atoms[left.atoms.clone()],
            declarations: &a.facts.declarations,
        };
        if !policy::eligible(left_region.atoms, left_region.declarations, self.meter)? {
            return Ok(Proposal::Slight);
        }
        let start = alignment.right.atom + (left.atoms.start - alignment.left.atom);
        let end = start + left.atoms.len();
        let right_span = lexical_span(b, start, end, self.meter)?;
        let Some(right) = regions::admit(b.source, &b.facts, &b.tokens, right_span, self.meter)?
        else {
            return Ok(Proposal::Rejected);
        };
        if right.atoms != (start..end) {
            return Ok(Proposal::Rejected);
        }
        if same_file(a, b)? && overlap(left.bytes, right.bytes) {
            return Ok(Proposal::Rejected);
        }
        let right_region = Region {
            bytes: right.bytes.start..right.bytes.end,
            atoms: &b.tokens.atoms[right.atoms.clone()],
            declarations: &b.facts.declarations,
        };
        if !policy::eligible(right_region.atoms, right_region.declarations, self.meter)?
            || !proof::same(&left_region, &right_region, self.meter)?
        {
            return Ok(Proposal::Rejected);
        }
        self.counts.verified = policy::add(
            self.counts.verified,
            1,
            self.limits.verified,
            "verified region pairs",
        )?;
        let digest = proof::digest(&left_region, self.meter)?;
        let left = site(a, alignment.left.function, &left, self.meter)?;
        let right = site(b, alignment.right.function, &right, self.meter)?;
        self.meter.push_retained(
            self.witnesses,
            Witness {
                left,
                right,
                candidate,
                digest,
            },
        )?;
        Ok(Proposal::Verified)
    }
}

/// What became of one region of an alignment.
enum Proposal {
    Verified,
    /// Below the diversity floor, as is every region inside it.
    Slight,
    Rejected,
}

fn expand(
    functions: &[Function<'_>],
    left: Anchor,
    right: Anchor,
    meter: &Meter,
) -> Result<Option<Alignment>, Refusal> {
    let a = &functions
        .get(left.function)
        .ok_or(Refusal::Invariant("left seed has no actual function"))?
        .tokens
        .atoms;
    let b = &functions
        .get(right.function)
        .ok_or(Refusal::Invariant("right seed has no actual function"))?
        .tokens
        .atoms;
    let left_end = left
        .atom
        .checked_add(GRAM)
        .ok_or(Refusal::Invariant("left seed range overflows"))?;
    let right_end = right
        .atom
        .checked_add(GRAM)
        .ok_or(Refusal::Invariant("right seed range overflows"))?;
    let a_seed = a
        .get(left.atom..left_end)
        .ok_or(Refusal::Invariant("left seed is outside original atoms"))?;
    let b_seed = b
        .get(right.atom..right_end)
        .ok_or(Refusal::Invariant("right seed is outside original atoms"))?;
    for (a, b) in a_seed.iter().zip(b_seed) {
        if !discovery::same_atom(*a, *b, meter)? {
            return Ok(None);
        }
    }
    let mut left_start = left.atom;
    let mut right_start = right.atom;
    while left_start > 0 && right_start > 0 {
        if !discovery::same_atom(a[left_start - 1], b[right_start - 1], meter)? {
            break;
        }
        left_start -= 1;
        right_start -= 1;
    }
    let mut len = left_end - left_start;
    while left_start + len < a.len() && right_start + len < b.len() {
        if !discovery::same_atom(a[left_start + len], b[right_start + len], meter)? {
            break;
        }
        len += 1;
    }
    Ok(Some(Alignment {
        left: Anchor {
            atom: left_start,
            ..left
        },
        right: Anchor {
            atom: right_start,
            ..right
        },
        len,
    }))
}

fn lexical_span(
    function: &Function<'_>,
    start: usize,
    end: usize,
    meter: &Meter,
) -> Result<Span, Refusal> {
    let atoms = function
        .tokens
        .atoms
        .get(start..end)
        .ok_or(Refusal::Invariant(
            "aligned region is outside original atoms",
        ))?;
    let spans = function
        .tokens
        .spans
        .get(start..end)
        .ok_or(Refusal::Invariant("aligned region lost its source spans"))?;
    let mut words = 0..atoms.len();
    while words.end > words.start && atoms[words.end - 1].spelling.is_empty() {
        meter.work(1)?;
        words.end -= 1;
    }
    while words.start < words.end && atoms[words.start].spelling.is_empty() {
        meter.work(1)?;
        words.start += 1;
    }
    meter.work(1)?;
    match &spans[words] {
        [only] => Ok(*only),
        [first, .., last] => Ok(Span {
            start: first.start,
            end: last.end,
        }),
        [] => Err(Refusal::Invariant(
            "aligned syntax has no original lexical token",
        )),
    }
}

fn same_file(a: &Function<'_>, b: &Function<'_>) -> Result<bool, Refusal> {
    let (a, _) = a.origin.source().ok_or(Refusal::Invariant(
        "matching requires actual Source provenance",
    ))?;
    let (b, _) = b.origin.source().ok_or(Refusal::Invariant(
        "matching requires actual Source provenance",
    ))?;
    Ok(std::ptr::eq(a, b))
}

fn site(
    owner: &Function<'_>,
    function: usize,
    region: &regions::Admitted,
    meter: &Meter,
) -> Result<Site, Refusal> {
    let (first_line, last_line) = regions::lines(
        owner.source,
        (owner.facts.body, owner.line),
        region.bytes,
        meter,
    )?;
    Ok(Site {
        function,
        bytes: region.bytes,
        first_line,
        last_line,
        atom_start: region.atoms.start,
        atom_end: region.atoms.end,
    })
}

fn overlap(a: Span, b: Span) -> bool {
    a.start < b.end && b.start < a.end
}

fn sort<T>(
    values: &mut [T],
    meter: &Meter,
    mut compare: impl FnMut(&T, &T) -> std::cmp::Ordering,
) -> Result<(), Refusal> {
    meter.sort(values, |a, b| Ok(compare(a, b)))
}

#[cfg(test)]
#[path = "pairing_tests.rs"]
mod tests;
