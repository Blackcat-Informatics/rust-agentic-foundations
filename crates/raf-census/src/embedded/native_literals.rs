// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! Native Rust literal measurements for admission before syntax parsing.

use std::fmt::{self, Write};

use proc_macro2::{Delimiter, TokenTree};

use super::{
    parser_work::{Anchors, Previous, count, weighted},
    resource::Refusal,
};

#[derive(Default)]
pub(super) struct Literals {
    anchors: Anchors,
    groups: usize,
    count: usize,
    bytes: usize,
    numbers: usize,
    /// Literals of any kind directly after `-`, and the numeric ones among them.
    negated: usize,
    negated_numbers: usize,
    numeric_bytes: usize,
    conversion: usize,
}

/// The native nodes and groups that the prepared source admitted. The measurement charge
/// covers no more than these, so the walk refuses a stream that holds more.
#[derive(Clone, Copy)]
pub(super) struct Bounds {
    pub(super) nodes: usize,
    pub(super) groups: usize,
}

impl Bounds {
    pub(super) const fn of(source: &raf_source::PreparedSource<'_>) -> Self {
        Self {
            nodes: source.native_token_bound(),
            groups: source.native_group_bound(),
        }
    }

    #[cfg(test)]
    pub(super) const NONE: Self = Self {
        nodes: usize::MAX,
        groups: usize::MAX,
    };
}

pub(super) fn overflow() -> Refusal {
    Refusal::Storage(purrdf_lex::allocation::StorageError::SizeOverflow)
}

/// The parts of an attribute that a literal can follow.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Attribute {
    #[default]
    Outside,
    /// After `#` or `#!`, where a bracket group holds an attribute.
    Marker,
    /// In the path of an attribute.
    Path,
    /// Directly after the `=` that follows the path.
    Value,
}

impl Attribute {
    fn after(self, token: &TokenTree) -> Self {
        match (self, token) {
            (Self::Path, TokenTree::Ident(_)) => Self::Path,
            (Self::Path, TokenTree::Punct(punct)) => match punct.as_char() {
                ':' => Self::Path,
                '=' => Self::Value,
                _ => Self::Outside,
            },
            (_, TokenTree::Punct(punct)) if punct.as_char() == '#' => Self::Marker,
            (Self::Marker, TokenTree::Punct(punct)) if punct.as_char() == '!' => Self::Marker,
            _ => Self::Outside,
        }
    }

    fn inside(self, delimiter: Delimiter) -> Self {
        if self == Self::Marker && delimiter == Delimiter::Bracket {
            Self::Path
        } else {
            Self::Outside
        }
    }
}

/// The most times that the parser converts a literal in its position.
const fn visits(previous: Previous, sole_attribute_value: bool) -> usize {
    match previous {
        // An ABI name is a predicate and a parse in the speculative signature, in the
        // `extern` classifier and in the selected ABI parser.
        Previous::Extern => 6,
        // An attribute value that ends its group is one predicate and one parse.
        _ if sole_attribute_value => 2,
        _ => 4,
    }
}

/// Work units for every conversion of one literal, as the capability derives them.
fn conversion(spelling: &Spelling, negated: bool, visits: usize) -> Result<usize, Refusal> {
    let bytes = spelling.bytes;
    let input = bytes
        .checked_add(usize::from(negated))
        .ok_or_else(overflow)?;
    // Decoder events, decoder spans and spelling copies of each visit.
    let quoted = weighted(&[(input, 28), (1, 24)])?;
    // The integer and float trials read a numeric spelling, and any spelling after `-`.
    let scanned = if spelling.numeric() || negated {
        weighted(&[(input, 17), (1, 17)])?
    } else {
        0
    };
    let direct = weighted(&[(quoted, visits), (scanned, visits)])?;
    if !spelling.numeric() {
        return Ok(direct);
    }
    // The parts of a tuple index split one spelling, so they add at most one visit of its
    // length and two calls. The operation also clones and displays the whole spelling.
    let trials = visits.checked_add(1).ok_or_else(overflow)?;
    let calls = visits.checked_add(2).ok_or_else(overflow)?;
    let square = bytes.checked_mul(bytes).ok_or_else(overflow)?;
    let digits = weighted(&[(square, 2), (bytes, 40)])?;
    let reconstruction = weighted(&[(input, 16)])?;
    weighted(&[
        (direct, 1),
        (input, 35),
        (1, 38),
        (digits, trials),
        (reconstruction, trials),
        (calls, 64),
    ])
}

impl Literals {
    /// Fund native iterator copies, spelling copies and measurement visits.
    /// The original parser-input copy envelope also covers their live storage;
    /// all measurement iterators die before that envelope is used by parsing.
    /// Copied spellings total at most two bytes per input byte, and nine more for each
    /// byte that escaping a documentation comment can expand. Each is read and written;
    /// the byte allowance retains four additional events. Native spare capacity is not
    /// copied by `String::clone`.
    /// Stream setup/cleanup uses at most 64 events per stream, token operations at
    /// most 32 per node, and measurement updates with the keyword tests of the parser
    /// anchors at most 96. There is one stream per group and the root, and 64
    /// root/result events.
    pub(super) fn measurement_work(
        bytes: usize,
        escapes: usize,
        nodes: usize,
        groups: usize,
    ) -> Result<usize, Refusal> {
        weighted(&[
            (nodes, 4 * size_of::<TokenTree>() + 128),
            (groups, 64),
            (bytes, 8),
            (escapes, 18),
            (1, 128),
        ])
    }

    /// Work units for the whole native parse of the measured stream.
    ///
    /// # Errors
    /// Returns a size-overflow storage refusal when the total does not fit `usize`.
    pub(super) fn parser_work(&self) -> Result<usize, Refusal> {
        self.anchors.work()
    }

    pub(super) fn measure(
        tokens: &proc_macro2::TokenStream,
        most: Bounds,
    ) -> Result<Self, Refusal> {
        let mut measured = Self::default();
        measured.walk(
            tokens.clone(),
            most,
            0,
            (Previous::default(), Attribute::default()),
        )?;
        Ok(measured)
    }

    fn walk(
        &mut self,
        tokens: proc_macro2::TokenStream,
        most: Bounds,
        depth: usize,
        (mut previous, mut attribute): (Previous, Attribute),
    ) -> Result<(), Refusal> {
        let limit = raf_source::Budget::Delimiters
            .limit()
            .checked_add(1)
            .ok_or_else(overflow)?;
        if depth > limit {
            return Err(Refusal::Invariant(
                "native token groups exceeded the guarded delimiter bound",
            ));
        }
        let mut tokens = tokens.into_iter().peekable();
        while let Some(token) = tokens.next() {
            let spelling = match &token {
                TokenTree::Ident(ident) => Spelling::of(ident)?,
                TokenTree::Literal(literal) => Spelling::of(literal)?,
                _ => Spelling::default(),
            };
            let before = previous;
            previous = self.anchors.observe(&token, spelling.bytes, before)?;
            if self.anchors.nodes() > most.nodes {
                return Err(Refusal::Invariant(
                    "native token nodes exceeded the prepared source bound",
                ));
            }
            let place = attribute;
            attribute = place.after(&token);
            match token {
                TokenTree::Group(group) => {
                    count(&mut self.groups, 1)?;
                    if self.groups > most.groups {
                        return Err(Refusal::Invariant(
                            "native token groups exceeded the prepared source bound",
                        ));
                    }
                    let depth = depth.checked_add(1).ok_or_else(overflow)?;
                    let inside = (
                        Previous::inside(group.delimiter()),
                        place.inside(group.delimiter()),
                    );
                    self.walk(group.stream(), most, depth, inside)?;
                }
                TokenTree::Literal(_) => {
                    let sole = place == Attribute::Value && tokens.peek().is_none();
                    self.literal(&spelling, before, sole)?;
                }
                _ => {}
            }
        }
        Ok(())
    }

    fn literal(
        &mut self,
        spelling: &Spelling,
        previous: Previous,
        sole_attribute_value: bool,
    ) -> Result<(), Refusal> {
        let negated = matches!(previous, Previous::Punct { char: '-', .. });
        count(&mut self.count, 1)?;
        count(&mut self.bytes, spelling.bytes)?;
        count(&mut self.negated, usize::from(negated))?;
        if spelling.numeric() {
            count(&mut self.numbers, 1)?;
            count(&mut self.numeric_bytes, spelling.bytes)?;
            count(&mut self.negated_numbers, usize::from(negated))?;
        }
        let visits = visits(previous, sole_attribute_value);
        count(&mut self.conversion, conversion(spelling, negated, visits)?)
    }

    /// The exact native token-tree node count of the measured stream.
    pub(super) const fn nodes(&self) -> usize {
        self.anchors.nodes()
    }

    /// The native source-map registrations that numeric reparses add, and their text bytes.
    ///
    /// Each visit of a negated number registers its spelling once. Each of the two parts of
    /// a tuple index can register its stream and one negative literal.
    pub(super) fn registrations(&self) -> Result<(usize, usize), Refusal> {
        Ok((
            weighted(&[(self.negated_numbers, 6), (self.numbers, 4)])?,
            weighted(&[(self.numeric_bytes, 8), (self.negated_numbers, 8)])?,
        ))
    }

    pub(super) fn storage(&self) -> Result<usize, Refusal> {
        if self.count == 0 {
            return Ok(0);
        }
        let visits = weighted(&[(self.count, 6), (self.numbers, 2)])?;
        let representation = Self::representation_bytes()?;
        weighted(&[
            (self.bytes, 140),
            (self.negated, 140),
            (visits, 60),
            (visits, representation),
            // The outer tuple-index clone and displayed spelling.
            (self.bytes, 2),
            (self.negated_numbers, 2),
            (self.numbers, 8),
        ])
    }

    /// Work units for the conversions of the literals: radix arithmetic, decoder
    /// inspections, loops, UTF-8 and output events, numeric scans, spelling copies and
    /// reconstruction. Each literal is charged for the most visits of its position.
    /// Span operations, construction metadata and kernel execution stay separate.
    pub(super) const fn conversion_work(&self) -> usize {
        self.conversion
    }

    fn representation_bytes() -> Result<usize, Refusal> {
        let alignment = align_of::<proc_macro2::Literal>().max(align_of::<Box<str>>());
        let padding = alignment
            .checked_sub(1)
            .and_then(|n| n.checked_mul(4))
            .ok_or_else(overflow)?;
        size_of::<Box<str>>()
            .checked_mul(2)
            .and_then(|n| n.checked_add(size_of::<proc_macro2::Literal>()))
            .and_then(|n| n.checked_add(padding))
            .ok_or_else(overflow)
    }
}

/// Classifies and measures the existing native Rust spelling without copying it.
#[derive(Default)]
struct Spelling {
    first: Option<u8>,
    bytes: usize,
    failure: Option<Refusal>,
}

impl Spelling {
    /// A lexed numeric literal starts with an ASCII digit; its sign is a separate token.
    fn numeric(&self) -> bool {
        self.first.is_some_and(|byte| byte.is_ascii_digit())
    }

    /// Measure the native spelling of an identifier or a literal.
    fn of(token: &impl fmt::Display) -> Result<Self, Refusal> {
        let mut spelling = Self::default();
        if write!(&mut spelling, "{token}").is_err() {
            return Err(spelling.failure.unwrap_or(Refusal::Invariant(
                "native token formatting failed without a measurement refusal",
            )));
        }
        Ok(spelling)
    }
}

impl Write for Spelling {
    fn write_str(&mut self, text: &str) -> fmt::Result {
        let Some(bytes) = self.bytes.checked_add(text.len()) else {
            self.failure = Some(overflow());
            return Err(fmt::Error);
        };
        if self.first.is_none() {
            self.first = text.as_bytes().first().copied();
        }
        self.bytes = bytes;
        Ok(())
    }
}
