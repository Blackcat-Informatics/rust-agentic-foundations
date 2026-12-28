// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! The token pre-scan: one lexer feeding independent counters.
//!
//! `syn` recurses on more than delimiters, so before a file is parsed this
//! scan walks its tokens once and refuses the file when a counter passes its
//! [`Budget`]. The lexer skips comments (block comments nest) and every kind
//! of string and character literal, so text inside them counts for nothing.
//! The counters are independent of each other and each is defined below.
//!
//! * **Delimiters.** `(`, `[` and `{` open a level and the matching closer
//!   ends it. The count is the number of levels open at once.
//! * **Angles.** Each delimiter level has its own count. `<` adds one unless
//!   it is part of `<=`, and `>` subtracts one down to zero. `->` and `=>` are
//!   single tokens and subtract nothing; `>=` subtracts. The count of a level
//!   returns to zero at `;`, `&&` and `||`, and the count of the enclosing
//!   level returns to zero when a `{ ... }` block closes, so comparisons in
//!   separate statements do not add up.
//! * **Prefix operators.** The length of a run of consecutive tokens that are
//!   `!`, `-`, `*`, `&` or `&&` (a `&&` is one token), with only whitespace and
//!   comments between them. `!=`, `-=`, `*=`, `&=` and `->` are not prefix
//!   operators. A lifetime between two operators does not end the run.
//! * **Closure bars.** A closure head is `||`, or `|` up to the next `|` at the
//!   same level. The count is the length of a chain of heads in which each head
//!   follows the previous one directly, or with `move` between them.
//! * **`else if`.** In one delimiter level, the number of links: an `else`
//!   directly after a `}`, followed by `if`. The count returns to zero at `;`,
//!   at an `else` that is not followed by `if`, and at an identifier other than
//!   `else` directly after a `}`. A block in a condition (`else if {x} {}`)
//!   does not end the chain.
//!
//! * **Recursion.** One additive count of the nesting that the parser, the
//!   syntax tree and its drop build by recursion, summed over every open
//!   delimiter level; it is defined in [`recursion`].
//!
//! * **Tokens.** Guard units count an identifier, a keyword, a literal, a
//!   lifetime (two: the quote and
//!   the name), each delimiter, and each character of punctuation (`::` and
//!   `->` are two). A doc comment counts as the attribute it stands for: six
//!   tokens for `///` and `/**`, seven for `//!` and `/*!`. Other comments
//!   count for nothing. A numeric run can fuse up to three native leaves;
//!   the guard count is not an exact native token-tree count. The count feeds
//!   no other counter.
//!
//! The scan does not parse. An unbalanced closer is ignored here and left to
//! the parser to refuse.

use crate::budget::Budget;
use crate::error::{LoadError, LoadErrorKind};
use crate::path::RelPath;
use purrdf_lex::allocation::{Admission, Memory, Resident, StorageError, growth_capacity};

mod recursion;

use recursion::Recursion;

/// The delimiter a group opens with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Delimiter {
    Paren,
    Bracket,
    Brace,
}

/// One token the counters care about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Token<'a> {
    Open(Delimiter),
    CloseBrace,
    CloseOther,
    Ident(&'a str),
    Bang,
    Minus,
    Star,
    Amp,
    AmpAmp,
    Pipe,
    PipePipe,
    Lt,
    Gt,
    Semi,
    Comma,
    /// `=>`.
    FatArrow,
    Colon,
    /// `::`.
    PathSep,
    Hash,
    /// Any other operator: `+`, `/`, `%`, `^`, `=`, `?`, `@`, `.`, a range
    /// (`..`, `..=`, `...`), `->`, and the compound forms that end in `=`.
    Operator,
    /// A lifetime or a label such as `'a`.
    Lifetime,
    /// A literal: a string, a character, a byte or a number without a `.`.
    Literal,
    /// A number with a `.`. After a `.` it is two tuple indices (`x.0.1`).
    Float,
    /// Any other punctuation.
    Other,
}

/// Counter state of one delimiter level.
#[derive(Debug, Default, Clone, Copy)]
struct Level {
    angles: usize,
    else_ifs: usize,
    after_brace: bool,
    pending_else: bool,
}

/// All counters.
struct Counters {
    levels: Vec<Level>,
    prefix_run: usize,
    closure_chain: usize,
    closure_pending_end: bool,
    /// The level depth at which an open closure head began, if one is open.
    closure_head_depth: Option<usize>,
}

/// A counter went over its budget at a line.
#[derive(Debug, Clone, Copy)]
struct Exceeded {
    budget: Budget,
    line: usize,
}

impl Counters {
    fn new(memory: &mut Memory<'_, impl Admission + ?Sized>) -> Result<Self, StorageError> {
        Ok(Self {
            levels: memory.collect([Level::default()])?,
            prefix_run: 0,
            closure_chain: 0,
            closure_pending_end: false,
            closure_head_depth: None,
        })
    }

    /// The level currently open; the stack is never empty.
    fn top(&mut self) -> &mut Level {
        let last = self.levels.len() - 1;
        &mut self.levels[last]
    }

    fn depth(&self) -> usize {
        self.levels.len() - 1
    }

    fn feed(&mut self, token: Token<'_>, line: usize) -> Result<(), Exceeded> {
        self.else_if(token, line)?;
        self.prefix(token, line)?;
        self.closure(token, line)?;
        self.angle_and_delimiter(token, line)
    }

    fn else_if(&mut self, token: Token<'_>, line: usize) -> Result<(), Exceeded> {
        if token == Token::CloseBrace {
            // The closing level is about to be dropped; the enclosing level
            // learns that a block just ended.
            return Ok(());
        }
        let continues = token == Token::Ident("else") && self.top().after_brace;
        let level = self.top();
        let starts_statement = matches!(token, Token::Ident(word) if word != "else");
        if (level.after_brace && starts_statement) || token == Token::Semi {
            level.else_ifs = 0;
        }
        level.after_brace = false;
        if level.pending_else {
            level.pending_else = false;
            if token == Token::Ident("if") {
                level.else_ifs += 1;
                if level.else_ifs > Budget::ElseIf.limit() {
                    return Err(Exceeded {
                        budget: Budget::ElseIf,
                        line,
                    });
                }
            } else {
                level.else_ifs = 0;
            }
        }
        if continues {
            level.pending_else = true;
        }
        Ok(())
    }

    fn prefix(&mut self, token: Token<'_>, line: usize) -> Result<(), Exceeded> {
        if matches!(
            token,
            Token::Bang | Token::Minus | Token::Star | Token::Amp | Token::AmpAmp
        ) {
            self.prefix_run += 1;
            if self.prefix_run > Budget::PrefixOperators.limit() {
                return Err(Exceeded {
                    budget: Budget::PrefixOperators,
                    line,
                });
            }
        } else if token != Token::Lifetime {
            self.prefix_run = 0;
        }
        Ok(())
    }

    fn closure(&mut self, token: Token<'_>, line: usize) -> Result<(), Exceeded> {
        let depth = self.depth();
        if let Some(head_depth) = self.closure_head_depth {
            if depth < head_depth {
                // The level that held the head closed before its second bar.
                self.closure_head_depth = None;
                self.closure_pending_end = false;
                self.closure_chain = 0;
            } else if token == Token::Pipe && depth == head_depth {
                self.closure_head_depth = None;
                self.closure_pending_end = true;
                return Ok(());
            } else {
                return Ok(());
            }
        }
        match token {
            Token::PipePipe | Token::Pipe => {
                self.closure_chain = if self.closure_pending_end {
                    self.closure_chain + 1
                } else {
                    1
                };
                if self.closure_chain > Budget::ClosureBars.limit() {
                    return Err(Exceeded {
                        budget: Budget::ClosureBars,
                        line,
                    });
                }
                if token == Token::Pipe {
                    self.closure_head_depth = Some(depth);
                    self.closure_pending_end = false;
                } else {
                    self.closure_pending_end = true;
                }
            }
            Token::Ident("move") if self.closure_pending_end => {}
            _ => {
                self.closure_pending_end = false;
                self.closure_chain = 0;
            }
        }
        Ok(())
    }

    fn angle_and_delimiter(&mut self, token: Token<'_>, line: usize) -> Result<(), Exceeded> {
        match token {
            Token::Open(_) => self.levels.push(Level::default()),
            Token::CloseBrace | Token::CloseOther => {
                if self.levels.len() > 1 {
                    self.levels.pop();
                    if token == Token::CloseBrace {
                        let parent = self.top();
                        parent.after_brace = true;
                        parent.angles = 0;
                    }
                }
            }
            Token::Lt => {
                let level = self.top();
                level.angles += 1;
                if level.angles > Budget::Angles.limit() {
                    return Err(Exceeded {
                        budget: Budget::Angles,
                        line,
                    });
                }
            }
            Token::Gt => {
                let level = self.top();
                level.angles = level.angles.saturating_sub(1);
            }
            Token::Semi | Token::AmpAmp | Token::PipePipe => self.top().angles = 0,
            _ => {}
        }
        Ok(())
    }
}

fn reserve_level<T>(
    levels: &mut Vec<T>,
    memory: &mut Memory<'_, impl Admission + ?Sized>,
) -> Result<(), StorageError> {
    if levels.len() == levels.capacity() {
        let capacity = growth_capacity::<T>(levels.capacity(), levels.len() + 1)?;
        // The delimiter guard admits the next level before this call. Keep
        // geometric slack within the delimiter limit plus the root slot.
        memory.reserve(levels, capacity.min(Budget::Delimiters.limit() + 1))?;
    }
    Ok(())
}

fn reserve_open(
    file: &RelPath,
    line: usize,
    counters: &mut Counters,
    recursion: &mut Recursion,
    memory: &mut Memory<'_, impl Admission + ?Sized>,
) -> Result<(), LoadError> {
    let budget = Budget::Delimiters;
    let limit = budget.limit();
    if counters.depth() >= limit {
        return Err(LoadError::new(
            file,
            Some(line),
            LoadErrorKind::Budget { budget, limit },
        ));
    }
    reserve_level(&mut counters.levels, memory)
        .and_then(|()| recursion.reserve_open(memory))
        .map_err(|cause| LoadError::new(file, Some(line), LoadErrorKind::Storage(cause)))
}

fn is_ident_start(byte: u8) -> bool {
    byte == b'_' || byte.is_ascii_alphabetic() || byte >= 0x80
}

fn is_whitespace(ch: char) -> bool {
    ch.is_whitespace() || matches!(ch, '\u{200e}' | '\u{200f}')
}

fn is_ident_continue(ch: char) -> bool {
    ch == '_' || ch.is_ascii_alphanumeric() || (!ch.is_ascii() && !is_whitespace(ch))
}

/// A cursor over the text that counts lines as it moves.
struct Cursor<'a> {
    text: &'a str,
    bytes: &'a [u8],
    at: usize,
    line: usize,
}

impl<'a> Cursor<'a> {
    fn new(text: &'a str) -> Self {
        Self {
            text,
            bytes: text.as_bytes(),
            at: 0,
            line: 1,
        }
    }

    fn peek(&self, ahead: usize) -> Option<u8> {
        self.bytes.get(self.at + ahead).copied()
    }

    fn bump(&mut self) {
        if self.peek(0) == Some(b'\n') {
            self.line += 1;
        }
        self.at += 1;
    }

    fn bump_by(&mut self, count: usize) {
        for _ in 0..count {
            self.bump();
        }
    }

    #[expect(
        clippy::string_slice,
        reason = "token boundaries are ASCII delimiters or advances by a complete UTF-8 code point"
    )]
    fn remaining(&self) -> &'a str {
        &self.text[self.at..]
    }

    fn whitespace_width(&self) -> Option<usize> {
        self.remaining()
            .chars()
            .next()
            .filter(|ch| is_whitespace(*ch))
            .map(char::len_utf8)
    }

    /// Header lookahead uses Rust whitespace and ordinary comments. A doc
    /// comment is an attribute token, so it must end this lookahead.
    fn skip_header_trivia(&mut self) {
        while let Some(byte) = self.peek(0) {
            if byte == b'/' && self.peek(1) == Some(b'/') && self.doc_comment_tokens() == 0 {
                self.skip_line_comment();
            } else if byte == b'/' && self.peek(1) == Some(b'*') && self.doc_comment_tokens() == 0 {
                self.skip_block_comment();
            } else {
                let Some(width) = self.whitespace_width() else {
                    break;
                };
                self.bump_by(width);
            }
        }
    }

    /// The tokens the comment at the cursor stands for: a doc comment is an
    /// attribute, `#[doc = ".."]` (six tokens) or `#![doc = ".."]` (seven).
    fn doc_comment_tokens(&self) -> usize {
        match (self.peek(1), self.peek(2), self.peek(3)) {
            // `///` but not `////`; `/**` but not `/***` or `/**/`.
            (Some(b'/'), Some(b'/'), next) if next != Some(b'/') => 6,
            (Some(b'*'), Some(b'*'), next) if next != Some(b'*') && next != Some(b'/') => 6,
            (Some(b'/' | b'*'), Some(b'!'), _) => 7,
            _ => 0,
        }
    }

    fn skip_line_comment(&mut self) {
        while self.peek(0).is_some_and(|byte| byte != b'\n') {
            self.bump();
        }
    }

    /// Skip a block comment; the cursor is on the opening `/*`.
    fn skip_block_comment(&mut self) {
        self.bump_by(2);
        let mut depth = 1_usize;
        while depth > 0 && self.peek(0).is_some() {
            if self.peek(0) == Some(b'/') && self.peek(1) == Some(b'*') {
                depth += 1;
                self.bump_by(2);
            } else if self.peek(0) == Some(b'*') && self.peek(1) == Some(b'/') {
                depth -= 1;
                self.bump_by(2);
            } else {
                self.bump();
            }
        }
    }

    /// Skip a quoted literal body and its suffix; the cursor is just after the opening quote.
    fn skip_quoted(&mut self, quote: u8) {
        while let Some(byte) = self.peek(0) {
            self.bump();
            if byte == b'\\' {
                if self.peek(0).is_some() {
                    self.bump();
                }
            } else if byte == quote {
                self.skip_suffix();
                return;
            }
        }
    }

    /// Skip the identifier that a quoted literal takes as its suffix. `r#"` after a
    /// literal is then a suffix, a `#` and an ordinary string, and hides no token.
    fn skip_suffix(&mut self) {
        if self.peek(0).is_some_and(is_ident_start) {
            self.ident();
        }
    }

    /// Skip a raw string and its suffix; the cursor is on the first `#` or the quote, with
    /// `hashes` already counted and an opening quote known to follow them.
    fn skip_raw_string(&mut self, hashes: usize) {
        self.bump_by(hashes + 1);
        while let Some(byte) = self.peek(0) {
            self.bump();
            if byte == b'"' {
                let closing = (0..hashes).all(|offset| self.peek(offset) == Some(b'#'));
                if closing {
                    self.bump_by(hashes);
                    self.skip_suffix();
                    return;
                }
            }
        }
    }

    /// The number of `#` bytes starting `ahead` bytes from the cursor.
    fn hashes_at(&self, ahead: usize) -> usize {
        let mut count = 0;
        while self.peek(ahead + count) == Some(b'#') {
            count += 1;
        }
        count
    }

    /// Handle a `'`: a character literal is skipped with its suffix and a lifetime is
    /// consumed. Returns true for a lifetime. The native lexer emits the quote of a
    /// lifetime and lexes its name again as a new token, so `'r"a"` ends in a raw string.
    fn skip_quote_or_lifetime(&mut self) -> bool {
        self.bump();
        match self.peek(0) {
            Some(b'\\') => {
                self.skip_quoted(b'\'');
                false
            }
            Some(first) => {
                let width = match first {
                    0xF0.. => 4,
                    0xE0.. => 3,
                    0xC0.. => 2,
                    _ => 1,
                };
                if self.peek(width) == Some(b'\'') {
                    self.bump_by(width + 1);
                    self.skip_suffix();
                    false
                } else {
                    word(self);
                    true
                }
            }
            None => false,
        }
    }

    fn ident(&mut self) -> &'a str {
        let rest = self.remaining();
        let width = rest
            .chars()
            .take_while(|ch| is_ident_continue(*ch))
            .map(char::len_utf8)
            .sum();
        self.bump_by(width);
        rest.split_at(width).0
    }
}

/// How far the last tokens go towards `mod name;`.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ModuleFile {
    /// No part of a declaration.
    #[default]
    None,
    /// The keyword `mod`.
    Keyword,
    /// The keyword and a name.
    Name,
    /// The text holds a whole declaration.
    Declared,
}

/// What the pre-scan of one admitted file counted.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Scan {
    /// Guard token units compared against the file-token limit.
    pub(crate) tokens: usize,
    /// At least the native token-tree nodes of the text, if it lexes.
    pub(crate) native_nodes: usize,
    /// At least the native groups of the text, if it lexes.
    pub(crate) native_groups: usize,
    /// The highest value the recursion counter reached.
    pub(crate) recursion: usize,
    /// Whether the text holds `mod name;`. A macro's body counts, so this only
    /// suggests that the file has modules in files of their own.
    pub(crate) module_file: ModuleFile,
}

impl Scan {
    /// Count a comment of `units` guard units, which is zero unless it documents.
    /// The lowered attribute is one group whose closing bracket is not a node.
    fn comment(&mut self, units: usize) {
        self.tokens += units;
        self.native_nodes += units.saturating_sub(1);
        self.native_groups += usize::from(units > 0);
    }

    /// Count a token with the source text `lexed`. A group is one node with two
    /// delimiters, and a file that lexes closes every group. A numeric run can fuse
    /// three leaves, as `1e2.3` does.
    fn token(&mut self, token: Token<'_>, lexed: &[u8]) {
        let units = lexed_tokens(token, lexed);
        self.tokens += units;
        self.native_nodes += match token {
            Token::CloseBrace | Token::CloseOther => 0,
            _ if lexed.first().is_some_and(u8::is_ascii_digit) => 3,
            _ => units,
        };
        self.native_groups += usize::from(matches!(token, Token::Open(_)));
        self.module_file = match (self.module_file, token) {
            (ModuleFile::Declared, _) | (ModuleFile::Name, Token::Semi) => ModuleFile::Declared,
            (ModuleFile::Keyword, Token::Ident(_)) => ModuleFile::Name,
            (_, Token::Ident("mod")) => ModuleFile::Keyword,
            _ => ModuleFile::None,
        };
    }
}

/// The language-ignored first-line header, excluding an optional leading BOM
/// and the terminating newline. This is prefix recognition, not another lexer.
pub(crate) struct Shebang<'a> {
    pub(crate) bom: &'a str,
    pub(crate) header: &'a str,
    pub(crate) remainder: &'a str,
}

fn bom_width(text: &str) -> usize {
    if text.starts_with('\u{feff}') {
        '\u{feff}'.len_utf8()
    } else {
        0
    }
}

pub(crate) fn shebang(text: &str) -> Option<Shebang<'_>> {
    let (bom, rest) = text.split_at(bom_width(text));
    rest.strip_prefix("#!")?;
    let mut cursor = Cursor::new(rest);
    cursor.at = 2;
    cursor.skip_header_trivia();
    if cursor.peek(0) == Some(b'[') {
        return None;
    }
    let end = rest.find('\n').unwrap_or(rest.len());
    let (header, remainder) = rest.split_at(end);
    Some(Shebang {
        bom,
        header,
        remainder,
    })
}

/// File parsing ignores its BOM and language-recognized shebang. Fragment
/// scans retain their raw token semantics through `prescan`.
pub(crate) fn prescan_file(
    file: &RelPath,
    text: &str,
    max_tokens: usize,
) -> Result<Scan, LoadError> {
    prescan_file_with_memory(file, text, max_tokens, &mut Memory::new(&mut Resident))
}

pub(crate) fn prescan_file_with_memory(
    file: &RelPath,
    text: &str,
    max_tokens: usize,
    memory: &mut Memory<'_, impl Admission + ?Sized>,
) -> Result<Scan, LoadError> {
    let at = shebang(text).map_or_else(
        || bom_width(text),
        |header| text.len() - header.remainder.len(),
    );
    prescan_from(file, text, max_tokens, at, memory)
}

/// Scan `text` and refuse it when a counter passes its budget or it holds more
/// than `max_tokens` tokens. Returns what the scan counted.
///
/// # Errors
///
/// Returns the budget and source line when a limit is exceeded, or a storage
/// refusal when the delimiter stacks cannot be allocated.
pub(crate) fn prescan(file: &RelPath, text: &str, max_tokens: usize) -> Result<Scan, LoadError> {
    prescan_from(file, text, max_tokens, 0, &mut Memory::new(&mut Resident))
}

fn prescan_from(
    file: &RelPath,
    text: &str,
    max_tokens: usize,
    at: usize,
    memory: &mut Memory<'_, impl Admission + ?Sized>,
) -> Result<Scan, LoadError> {
    let storage = |cause| crate::parse::storage(file, cause);
    memory.try_scope(|memory| {
        let mut counters = Counters::new(memory).map_err(storage)?;
        let mut recursion = Recursion::new(memory).map_err(storage)?;
        let scan = scan_tokens(
            file,
            text,
            max_tokens,
            at,
            &mut counters,
            &mut recursion,
            memory,
        )?;
        memory.release_vec(counters.levels).map_err(storage)?;
        recursion.release(memory).map_err(storage)?;
        Ok(scan)
    })
}

fn scan_tokens(
    file: &RelPath,
    text: &str,
    max_tokens: usize,
    at: usize,
    counters: &mut Counters,
    recursion: &mut Recursion,
    memory: &mut Memory<'_, impl Admission + ?Sized>,
) -> Result<Scan, LoadError> {
    let mut cursor = Cursor::new(text);
    cursor.at = at;
    let mut scan = Scan::default();
    let over = |budget: Budget, limit: usize, line: usize| {
        LoadError::new(file, Some(line), LoadErrorKind::Budget { budget, limit })
    };
    let within = |scan: &Scan, line: usize| {
        if scan.tokens > max_tokens {
            Err(over(Budget::FileTokens, max_tokens, line))
        } else {
            Ok(())
        }
    };
    while let Some(byte) = cursor.peek(0) {
        if !byte.is_ascii()
            && let Some(width) = cursor.whitespace_width()
        {
            cursor.bump_by(width);
            continue;
        }
        let line = cursor.line;
        let start = cursor.at;
        let token = match byte {
            // A vertical tab is Rust whitespace too.
            b if b.is_ascii_whitespace() || b == 0x0b => {
                cursor.bump();
                continue;
            }
            b'/' => match cursor.peek(1) {
                Some(b'/') => {
                    scan.comment(cursor.doc_comment_tokens());
                    within(&scan, line)?;
                    cursor.skip_line_comment();
                    continue;
                }
                Some(b'*') => {
                    scan.comment(cursor.doc_comment_tokens());
                    within(&scan, line)?;
                    cursor.skip_block_comment();
                    continue;
                }
                _ => {
                    cursor.bump();
                    Token::Operator
                }
            },
            b'"' => {
                cursor.bump();
                cursor.skip_quoted(b'"');
                Token::Literal
            }
            b'\'' => {
                if cursor.skip_quote_or_lifetime() {
                    Token::Lifetime
                } else {
                    Token::Literal
                }
            }
            b if is_ident_start(b) => word(&mut cursor),
            b'0'..=b'9' => {
                if number(&mut cursor) {
                    Token::Float
                } else {
                    Token::Literal
                }
            }
            b'(' | b'[' | b'{' => {
                cursor.bump();
                Token::Open(match byte {
                    b'(' => Delimiter::Paren,
                    b'[' => Delimiter::Bracket,
                    _ => Delimiter::Brace,
                })
            }
            b'}' => {
                cursor.bump();
                Token::CloseBrace
            }
            b')' | b']' => {
                cursor.bump();
                Token::CloseOther
            }
            _ => punctuation(&mut cursor, byte),
        };
        scan.token(token, &text.as_bytes()[start..cursor.at]);
        within(&scan, line)?;
        if let Token::Open(_) = token {
            reserve_open(file, line, counters, recursion, memory)?;
        }
        counters
            .feed(token, line)
            .map_err(|exceeded| over(exceeded.budget, exceeded.budget.limit(), exceeded.line))?;
        if recursion.feed(token, cursor.at - start) > Budget::Recursion.limit() {
            return Err(over(Budget::Recursion, Budget::Recursion.limit(), line));
        }
    }
    scan.recursion = recursion.peak();
    Ok(scan)
}

/// Guard units for `token`, whose text is `lexed`:
/// two for a lifetime (a quote and the token of its name), one per character of
/// punctuation, and one for anything else, a literal of any length included.
/// Numeric guard runs can fuse native leaves, so this is not their exact count.
fn lexed_tokens(token: Token<'_>, lexed: &[u8]) -> usize {
    match token {
        Token::Lifetime => 2,
        Token::Bang
        | Token::Minus
        | Token::Star
        | Token::Amp
        | Token::AmpAmp
        | Token::Pipe
        | Token::PipePipe
        | Token::Lt
        | Token::Gt
        | Token::Semi
        | Token::Comma
        | Token::FatArrow
        | Token::Colon
        | Token::PathSep
        | Token::Hash
        | Token::Operator
        | Token::Other => lexed.len(),
        Token::Open(_)
        | Token::CloseBrace
        | Token::CloseOther
        | Token::Ident(_)
        | Token::Literal
        | Token::Float => 1,
    }
}

/// Lex one punctuation token; the cursor is on `byte`.
fn punctuation<'a>(cursor: &mut Cursor<'_>, byte: u8) -> Token<'a> {
    let next = cursor.peek(1);
    let (token, width) = match (byte, next) {
        (b'&', Some(b'&')) => (Token::AmpAmp, 2),
        (b'|', Some(b'|')) => (Token::PipePipe, 2),
        (b'=', Some(b'>')) => (Token::FatArrow, 2),
        (b':', Some(b':')) => (Token::PathSep, 2),
        (b'.', Some(b'.')) => (
            Token::Operator,
            if matches!(cursor.peek(2), Some(b'=' | b'.')) {
                3
            } else {
                2
            },
        ),
        // Compound operators that are not prefix operators or brackets.
        (b'&' | b'*' | b'-' | b'!' | b'|' | b'<', Some(b'=')) | (b'-', Some(b'>')) => {
            (Token::Operator, 2)
        }
        (b'&', _) => (Token::Amp, 1),
        (b'|', _) => (Token::Pipe, 1),
        (b'!', _) => (Token::Bang, 1),
        (b'-', _) => (Token::Minus, 1),
        (b'*', _) => (Token::Star, 1),
        (b'<', _) => (Token::Lt, 1),
        (b'>', _) => (Token::Gt, 1),
        (b';', _) => (Token::Semi, 1),
        (b',', _) => (Token::Comma, 1),
        (b':', _) => (Token::Colon, 1),
        (b'#', _) => (Token::Hash, 1),
        (b'+' | b'/' | b'%' | b'^' | b'=' | b'?' | b'@' | b'.', _) => (Token::Operator, 1),
        _ => (Token::Other, 1),
    };
    cursor.bump_by(width);
    token
}

/// Lex an identifier, a keyword, or a literal that starts with a letter: a
/// prefixed string, a raw string or a raw identifier. The cursor is on the
/// first identifier character.
///
/// `r#match` and `k#match` are one identifier each and no keyword to the native
/// parser. The token keeps the prefix, so its text equals no keyword.
fn word<'a>(cursor: &mut Cursor<'a>) -> Token<'a> {
    let text = cursor.remaining();
    let word = cursor.ident();
    match (word, cursor.peek(0)) {
        ("b" | "c", Some(b'"')) => {
            cursor.bump();
            cursor.skip_quoted(b'"');
            Token::Literal
        }
        ("b", Some(b'\'')) => {
            cursor.bump();
            cursor.skip_quoted(b'\'');
            Token::Literal
        }
        ("r" | "br" | "cr", Some(b'"' | b'#')) => {
            let hashes = cursor.hashes_at(0);
            if cursor.peek(hashes) == Some(b'"') {
                cursor.skip_raw_string(hashes);
                Token::Literal
            } else if word == "r" && hashes == 1 {
                prefixed_ident(cursor, text)
            } else {
                Token::Ident(word)
            }
        }
        ("k", Some(b'#')) if cursor.peek(1).is_some_and(is_ident_start) => {
            prefixed_ident(cursor, text)
        }
        _ => Token::Ident(word),
    }
}

/// Lex the rest of an identifier with a one-letter prefix, which starts `text`.
/// The cursor is on the `#` after the prefix.
fn prefixed_ident<'a>(cursor: &mut Cursor<'_>, text: &'a str) -> Token<'a> {
    cursor.bump();
    let width = "r#".len() + cursor.ident().len();
    Token::Ident(text.split_at(width).0)
}

/// Skip a numeric literal and return true when it holds a `.`. `1.0` and
/// `1e5` are one literal; a range `1..2`, a method call `1.max(2)` and the
/// second `.` of `0.0.0` end it before the dot.
fn number(cursor: &mut Cursor<'_>) -> bool {
    let mut dotted = false;
    while let Some(ch) = cursor.remaining().chars().next() {
        if ch == '.' {
            if dotted || !cursor.peek(1).is_some_and(|byte| byte.is_ascii_digit()) {
                break;
            }
            dotted = true;
        } else if !is_ident_continue(ch) {
            break;
        }
        cursor.bump_by(ch.len_utf8());
    }
    dotted
}
