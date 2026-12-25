// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! The work of one native `syn` file parse, bounded by counts of its tokens.
//!
//! Each parser production runs at most once per token of one kind, its anchor. One
//! walk of the token tree counts the anchors before the parser runs. The Explanation
//! section of the embedded-clones capability states why each anchor bounds its
//! productions.

use proc_macro2::{Delimiter, Ident, Spacing, TokenTree};

use super::{native_literals::overflow, resource::Refusal};

/// Work units for one record that the parser constructs: a buffer entry, a recovered
/// error, or the syntax that one token contributes. A declared cost constant.
const RECORD_UNITS: usize = 16;

/// Work units for one buffer entry beyond its construction: one cursor pass that peeks
/// at it and advances past it. A declared cost constant.
const CURSOR_UNITS: usize = 4;

/// Work units for dropping one buffer entry. A declared cost constant.
const DROP_UNITS: usize = 4;

/// The most parser tests that read the spelling of one identifier.
const SPELLING_READS: usize = 32;

/// The anchors of one token stream, nested groups included.
#[derive(Default)]
pub(super) struct Anchors {
    nodes: usize,
    groups: usize,
    braces: usize,
    literals: usize,
    idents: usize,
    ident_bytes: usize,
    literal_bytes: usize,
    /// Tokens that can start an expression operand, a type or a pattern.
    entries: usize,
    /// Joint runs of operator characters, `as`, `?`, and `.` or the start of `..`.
    operators: usize,
    semicolons: usize,
    colons: usize,
    pounds: usize,
    /// Forms whose tokens the parser copies again for each enclosing form.
    copied_forms: usize,
}

/// The token before the current one in the same group.
#[derive(Clone, Copy, Default)]
pub(super) enum Previous {
    /// The current token is the first of a brace group or of the file.
    #[default]
    Start,
    /// The current token is the first of a parenthesis or bracket group.
    ListStart,
    Punct {
        char: char,
        joint: bool,
        /// Length of the joint run of this same character that ends here.
        run: usize,
    },
    /// `impl` or `dyn`, which a trait bound can follow.
    Bounds {
        dynamic: bool,
    },
    Unsafe,
    /// `extern`, which an ABI name can follow.
    Extern,
    Other,
}

impl Previous {
    /// The state before the first token of a group.
    pub(super) const fn inside(delimiter: Delimiter) -> Self {
        match delimiter {
            Delimiter::Parenthesis | Delimiter::Bracket => Self::ListStart,
            Delimiter::Brace | Delimiter::None => Self::Start,
        }
    }
}

const fn is_operator(char: char) -> bool {
    matches!(
        char,
        '+' | '-' | '*' | '/' | '%' | '^' | '&' | '|' | '<' | '>' | '=' | '!'
    )
}

pub(super) fn count(counter: &mut usize, amount: usize) -> Result<(), Refusal> {
    *counter = counter.checked_add(amount).ok_or_else(overflow)?;
    Ok(())
}

/// The sum of each count times its units.
pub(super) fn weighted(terms: &[(usize, usize)]) -> Result<usize, Refusal> {
    terms
        .iter()
        .try_fold(0_usize, |sum, (count, units)| {
            count
                .checked_mul(*units)
                .and_then(|term| sum.checked_add(term))
        })
        .ok_or_else(overflow)
}

impl Anchors {
    /// The token-tree nodes seen so far, groups included.
    pub(super) const fn nodes(&self) -> usize {
        self.nodes
    }

    /// Count `token`, which follows `previous`, and return the state for the next token
    /// of the same group. `spelling` is the byte length of an identifier or a literal.
    pub(super) fn observe(
        &mut self,
        token: &TokenTree,
        spelling: usize,
        previous: Previous,
    ) -> Result<Previous, Refusal> {
        count(&mut self.nodes, 1)?;
        match token {
            TokenTree::Group(group) => {
                count(&mut self.groups, 1)?;
                count(&mut self.entries, 1)?;
                if group.delimiter() == Delimiter::Brace {
                    count(&mut self.braces, 1)?;
                }
                Ok(Previous::Other)
            }
            TokenTree::Literal(_) => {
                count(&mut self.literals, 1)?;
                count(&mut self.literal_bytes, spelling)?;
                count(&mut self.entries, 1)?;
                Ok(Previous::Other)
            }
            TokenTree::Ident(ident) => {
                count(&mut self.ident_bytes, spelling)?;
                self.ident(ident, previous)
            }
            TokenTree::Punct(punct) => {
                self.punct(punct.as_char(), punct.spacing() == Spacing::Joint, previous)
            }
        }
    }

    fn ident(&mut self, ident: &Ident, previous: Previous) -> Result<Previous, Refusal> {
        count(&mut self.idents, 1)?;
        // A name after `.` is a member and a name after `::` continues a path. Neither
        // starts an operand, a type or a pattern.
        if !matches!(
            previous,
            Previous::Punct {
                char: '.',
                run: 1,
                ..
            } | Previous::Punct {
                char: ':',
                run: 2,
                ..
            }
        ) {
            count(&mut self.entries, 1)?;
        }
        if ident == "as" {
            count(&mut self.operators, 1)?;
        } else if ident == "box" || ident == "become" || ident == "const" && previous.starts_bound()
        {
            count(&mut self.copied_forms, 1)?;
        } else if ident == "impl" {
            return Ok(Previous::Bounds { dynamic: false });
        } else if ident == "dyn" {
            return Ok(Previous::Bounds { dynamic: true });
        } else if ident == "unsafe" {
            return Ok(Previous::Unsafe);
        } else if ident == "extern" {
            return Ok(Previous::Extern);
        }
        Ok(Previous::Other)
    }

    fn punct(&mut self, char: char, joint: bool, previous: Previous) -> Result<Previous, Refusal> {
        let run = match previous {
            Previous::Punct {
                char: before,
                joint: true,
                run,
            } if before == char => run.checked_add(1).ok_or_else(overflow)?,
            _ => 1,
        };
        let continues = matches!(
            previous,
            Previous::Punct { char: before, joint: true, .. } if is_operator(before)
        );
        // A path can start at the first `:` of `::`, and a range at the first `.` of `..`.
        if matches!(char, '&' | '*' | '!' | '-' | '<' | '|' | '#' | '\'' | '?')
            || matches!(char, ':' | '.') && run == 1
        {
            count(&mut self.entries, 1)?;
        }
        if is_operator(char) && !continues || char == '?' || char == '.' && run == 1 {
            count(&mut self.operators, 1)?;
        }
        match char {
            ';' => count(&mut self.semicolons, 1)?,
            ':' if run == 1 => count(&mut self.colons, 1)?,
            '#' => count(&mut self.pounds, 1)?,
            '*' if matches!(previous, Previous::Bounds { dynamic: true }) => {
                count(&mut self.copied_forms, 1)?;
            }
            '<' if matches!(previous, Previous::Unsafe) => count(&mut self.copied_forms, 1)?,
            _ => {}
        }
        Ok(Previous::Punct { char, joint, run })
    }

    /// Buffer entries that `syn` 3.0.10 builds for this stream.
    ///
    /// `TokenBuffer::new2` pushes one entry per leaf token (ident, punct,
    /// literal), two entries per group (its `Group` entry and the `End` entry
    /// after its contents), and one root `End`. With `N` token-tree nodes
    /// including groups and `G` groups, that is `(N - G) + 2G + 1 = N + G + 1`
    /// entries; an empty stream has one.
    fn buffer_entries(&self) -> Result<usize, Refusal> {
        weighted(&[(self.nodes, 1), (self.groups, 1), (1, 1)])
    }

    /// Work units for the whole native parse of this stream: its token buffer, every
    /// token test and re-scan, the recovered errors, the syntax and the drops.
    ///
    /// # Errors
    /// Returns a size-overflow storage refusal when a count or a product does not fit
    /// `usize`.
    pub(super) fn work(&self) -> Result<usize, Refusal> {
        // A statement starts at the start of a block, after `;` or after a brace group.
        let statements = weighted(&[(self.braces, 2), (self.semicolons, 1), (1, 1)])?;
        let errors = weighted(&[(self.entries, 4), (self.operators, 3), (statements, 1)])?;
        let tests = weighted(&[
            (self.nodes, 8),
            (self.entries, 144),
            (self.idents, 128),
            (self.operators, 202),
            (self.groups, 32),
            (self.braces, 416),
            (self.semicolons, 288),
            (self.colons, 32),
            (self.pounds, 24),
            (self.literals, 16),
            (1, 1024),
        ])?;
        // Each copied form can copy every token of the file with its spelling, and its
        // caller once more. A spelling copy reads and writes each byte.
        let copied = weighted(&[
            (self.nodes, 2),
            (self.ident_bytes, 4),
            (self.literal_bytes, 4),
        ])?;
        weighted(&[
            (
                self.buffer_entries()?,
                RECORD_UNITS + CURSOR_UNITS + DROP_UNITS,
            ),
            (tests, 1),
            (errors, RECORD_UNITS),
            (self.ident_bytes, SPELLING_READS),
            (self.nodes, RECORD_UNITS),
            (self.copied_forms, copied),
        ])
    }
}

impl Previous {
    /// Whether a trait bound that can nest in another starts at the next token.
    ///
    /// A bound can also follow the `=` of a trait alias. Aliases do not nest within one
    /// token range, so their copies fit the per-token units and `=` is not listed: it
    /// would count every `let` with a `const` block.
    const fn starts_bound(self) -> bool {
        matches!(
            self,
            Self::ListStart
                | Self::Bounds { .. }
                | Self::Punct {
                    char: ':' | '+' | '>',
                    ..
                }
        )
    }
}
