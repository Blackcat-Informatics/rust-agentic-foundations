// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! Reachability: the items and impl blocks of every target that a set of root
//! items reach over three edges.
//!
//! * **contains**: a struct, enum or union to its methods and associated
//!   items, a trait to its members, and a module reached from a root by
//!   contains alone to its items and the impl blocks it holds. A crate root
//!   contains nothing, and a module reached any other way reaches nothing
//!   below it.
//! * **impl-of**: a struct, enum or union to the impl blocks whose self type
//!   it is, and a block to its members.
//! * **references**: an item or a block to each item that a path in its own
//!   tokens names. The paths are the `Ident (:: Ident)*` runs that no `.`
//!   precedes, read as code of its module reads it: each proper prefix in the
//!   type name space and the whole run in each name space. A run that `Self`
//!   starts, and a method called on `self`, are read in the impl block or the
//!   trait that holds the unit: they name its members of that name.
//!   Positively identified standard `format!` calls also name their decoded
//!   implicit value and count captures. Named argument binding identifiers are
//!   not value paths; their expressions retain the ordinary reference rules.
//!
//! The tokens of an item are those of its span outside the spans of the items
//! and blocks below it: a type's members and a block's members are their own
//! units. A module's own tokens are its declaration before its body; what a
//! module body holds outside its items and blocks (its `use` declarations and
//! the macro invocations at module level) is no item's, and a crate root has
//! none. Each file is lexed once per package edition, the first time an item
//! of it is reached in that edition, and
//! each run is resolved, and what it names given to the walk, at most once
//! for each place it is read in: a module with a test flag, or an impl block
//! or a trait. What the walk holds until it ends is charged to the item-bytes
//! budget of the load; what a step holds until the queue has taken it, and the
//! scratch of its queries, to the glob-bytes budget.

use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::error::Error;
use std::fmt;
use std::mem::size_of;
use std::panic;
use std::str::FromStr;
use std::thread;

use proc_macro2::{Delimiter, Spacing, TokenStream, TokenTree};

use crate::cost::{btree_entry, btree_map, vec_first, vec_slot};
use crate::error::{LoadError, LoadErrorKind};
use crate::facts::TestRole;
use crate::index::Index;
use crate::item::{ImplId, ItemId, SharedStr, SymbolKind};
use crate::keyword::{Keyword, keyword};
use crate::meter::{Meter, Steps, Transient};
use crate::options::LoadOptions;
use crate::parse::PARSE_STACK_BYTES;
use crate::path::RelPath;
use crate::work::{self, Work};
use crate::workspace::SourceFile;

mod format;

/// A node of the reachability graph: an item or an impl block.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Node {
    /// An item of the index.
    Item(ItemId),
    /// An impl block of [`Workspace::impls`](crate::Workspace::impls).
    Impl(ImplId),
}

impl From<ItemId> for Node {
    fn from(id: ItemId) -> Self {
        Self::Item(id)
    }
}

impl From<ImplId> for Node {
    fn from(id: ImplId) -> Self {
        Self::Impl(id)
    }
}

/// The edge a node was first reached by.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[non_exhaustive]
pub enum Edge {
    /// The node is one of the roots.
    Root,
    /// The node is below the node it was reached from: a member of a type or
    /// a trait, or an item or impl block of a module.
    Contains,
    /// The node is an impl block of the type it was reached from, or a
    /// member of the impl block it was reached from.
    ImplOf,
    /// A path in the tokens of the node it was reached from names it.
    References,
}

/// One reached node, with the edge it was first reached by and the node that
/// edge comes from (`None` for a root).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct Reached {
    /// The node.
    pub node: Node,
    /// The edge it was first reached by.
    pub edge: Edge,
    /// The node that edge comes from; `None` for a root.
    pub from: Option<Node>,
}

/// What [`Workspace::reachable`](crate::Workspace::reachable) found: every
/// reached node once, in the order the walk reached them, breadth first from
/// the roots in the order of their nodes.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Reachability {
    /// The reached nodes, roots first.
    pub reached: Vec<Reached>,
    /// The place of each node in `reached`.
    at: BTreeMap<Node, usize>,
}

impl Reachability {
    /// How `node` was reached, or `None` when it was not.
    #[must_use]
    pub fn get(&self, node: Node) -> Option<&Reached> {
        self.at.get(&node).map(|at| &self.reached[*at])
    }

    /// True when `node` was reached.
    #[must_use]
    pub fn contains(&self, node: Node) -> bool {
        self.at.contains_key(&node)
    }

    /// The reached items, in the order of `reached`.
    pub fn items(&self) -> impl Iterator<Item = ItemId> + '_ {
        self.reached
            .iter()
            .filter_map(|reached| match reached.node {
                Node::Item(id) => Some(id),
                Node::Impl(_) => None,
            })
    }

    /// The reached impl blocks, in the order of `reached`.
    pub fn impls(&self) -> impl Iterator<Item = ImplId> + '_ {
        self.reached
            .iter()
            .filter_map(|reached| match reached.node {
                Node::Impl(id) => Some(id),
                Node::Item(_) => None,
            })
    }
}

/// Why the reachability of a set of roots could not be given.
#[derive(Debug)]
#[non_exhaustive]
pub enum ReachError {
    /// A root is past the items of this workspace. An [`ItemId`] is the
    /// place of an item in the workspace that gave it, so an id of another
    /// workspace that is not past the items of this one is read as the item
    /// of this one at that place.
    UnknownItem(ItemId),
    /// A root is past the impl blocks of this workspace; as for
    /// [`ReachError::UnknownItem`], an [`ImplId`] is a place.
    UnknownImpl(ImplId),
    /// The text of a file of a reached item could not be read for its paths:
    /// the thread that lexes it could not start
    /// ([`LoadErrorKind::Spawn`]), or the text does not lex
    /// ([`LoadErrorKind::Syntax`]), which a file the load parsed does not do;
    /// or the text is longer than 4 GiB, whose offsets do not fit 32 bits
    /// (also [`LoadErrorKind::Syntax`], naming both lengths); or native format-context storage could not be allocated
    /// ([`LoadErrorKind::Storage`]).
    Source(LoadError),
    /// The walk passed a budget: its query-work limit
    /// ([`Budget::Work`](crate::Budget::Work)); the item-bytes budget of the
    /// load ([`Budget::ItemBytes`](crate::Budget::ItemBytes)), counted on from
    /// what the load holds; or the glob-bytes budget
    /// ([`Budget::GlobBytes`](crate::Budget::GlobBytes)), counted from zero,
    /// with what one step holds at once: the scratch of its query and the
    /// nodes it leads to. A `Budget` load error names the budget, its limit
    /// and the file of the runs or the node being held.
    Budget(LoadError),
}

impl From<LoadError> for ReachError {
    fn from(error: LoadError) -> Self {
        if matches!(error.kind, LoadErrorKind::Budget { .. }) {
            Self::Budget(error)
        } else {
            Self::Source(error)
        }
    }
}

impl fmt::Display for ReachError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownItem(id) => {
                write!(f, "item {} is past the items of the workspace", id.index())
            }
            Self::UnknownImpl(id) => {
                write!(
                    f,
                    "impl block {} is past the impl blocks of the workspace",
                    id.index()
                )
            }
            Self::Source(error) => write!(f, "{error}"),
            Self::Budget(error) => write!(f, "the walk is over budget: {error}"),
        }
    }
}

impl Error for ReachError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Source(error) | Self::Budget(error) => Some(error),
            Self::UnknownItem(_) | Self::UnknownImpl(_) => None,
        }
    }
}

/// A byte offset into the text of one file, or a count that its bytes bound, in the
/// width that a walk holds for each run. [`lex_text`] refuses a longer text first.
#[expect(
    clippy::expect_used,
    reason = "lex_text refuses a text whose length does not fit before anything is counted"
)]
fn narrow(offset: usize) -> u32 {
    u32::try_from(offset).expect("INVARIANT: lex_text admits only text that 32 bits can count")
}

/// How a run is read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum RunKind {
    /// A path, read as code of the unit's module reads it.
    Path,
    /// A path that `Self` starts, read in the impl block or trait that holds
    /// the unit.
    SelfPath,
    /// The name of a method called on `self` (`self.name(` or
    /// `self.name::<`), read as `Self::name` is.
    Method,
    /// A path that goes on from a type in angle brackets (`<T>::name`). The
    /// walk names nothing by it, because it does not know the type.
    Qualified,
}

/// A run of a file: the byte offset of its first identifier, whether a `::`
/// opens it, whether a `let` binds its first name if it is the only one, how it
/// is read, and its segments: `len` byte ranges of the file's text from `first`
/// in [`Lexed::segs`], each without a raw-identifier prefix.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Run {
    start: u32,
    first: u32,
    len: u32,
    leading_colon: bool,
    bound: bool,
    kind: RunKind,
}

/// What lexing one file gave: its runs in text order, their segments and the
/// tokens read.
#[derive(Debug, Default)]
struct Lexed {
    runs: Vec<Run>,
    segs: Vec<(u32, u32)>,
    tokens: usize,
    formats: Option<Box<format::Formats>>,
    format_tokens: usize,
    format_bytes: usize,
}

impl Run {
    /// The places of its segments in [`Lexed::segs`].
    fn segs(self) -> std::ops::Range<usize> {
        self.first as usize..(self.first + self.len) as usize
    }
}

impl Lexed {
    /// Start a run of one segment and return its place.
    fn start(
        &mut self,
        start: usize,
        leading_colon: bool,
        kind: RunKind,
        seg: (usize, usize),
    ) -> usize {
        self.runs.push(Run {
            start: narrow(start),
            first: narrow(self.segs.len()),
            len: 1,
            leading_colon,
            bound: false,
            kind,
        });
        self.segs.push((narrow(seg.0), narrow(seg.1)));
        self.runs.len() - 1
    }

    /// Add a segment to the run at `at`, the last one.
    fn extend(&mut self, at: usize, seg: (usize, usize)) {
        self.runs[at].len += 1;
        self.segs.push((narrow(seg.0), narrow(seg.1)));
    }

    /// Read `next`, the token after the open run `open`. The first name of a `let`
    /// is the head or a part of a larger pattern, which can name an item, before a
    /// token that goes on with a pattern: `let A(x)`, `let A { x }`, `let A::<u8>(x)`,
    /// `if let A | B`, `if let A..=B` and `let a!(x)`. Before any other token it is
    /// the name that the `let` binds, also in the text of a macro: `let a = 1`,
    /// `let a @ Some(_) = b`, `let a $(: $t)? = 1`.
    fn settle_binding(&mut self, open: Option<Open>, next: &TokenTree) {
        let Some(run) = open else { return };
        let goes_on = match next {
            TokenTree::Group(group) => group.delimiter() != Delimiter::Bracket,
            TokenTree::Punct(punct) => matches!(punct.as_char(), ':' | '|' | '.' | '!'),
            TokenTree::Ident(_) | TokenTree::Literal(_) => false,
        };
        if goes_on {
            self.runs[run.at].bound = false;
        }
    }

    /// Drop the last run and its segments.
    fn drop_last(&mut self) {
        if let Some(run) = self.runs.pop() {
            self.segs.truncate(run.first as usize);
        }
    }
}

/// A lexing failure as plain data, read on the thread that lexed.
struct LexFailure {
    message: String,
    line: usize,
    column: usize,
}

/// True when `word` cannot be a segment of a path at all in `edition`, or
/// goes on no run (`Self`).
fn blocked(word: &str, edition: u16) -> bool {
    match keyword(word) {
        Some(Keyword::Since(since)) => edition >= since,
        Some(Keyword::SelfType) => true,
        Some(Keyword::PathStart) | None => false,
    }
}

/// What an identifier is to the scanner.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Word {
    /// Any other identifier.
    Plain,
    /// A keyword after which an identifier is a declared name.
    Declares,
    /// `macro_rules`, after whose `!` an identifier is a declared name.
    MacroRules,
    /// `self`, after whose `.` a called name is a method of `Self`.
    SelfValue,
    /// `let`, after which an identifier is a name that a pattern binds or a
    /// path that a pattern starts with.
    Let,
    /// A lifetime or any other keyword. It is no segment, so a `::` after it
    /// opens a path (`return ::a::b`, `&'a ::b::C`).
    Opens,
}

impl Word {
    /// What `word` is to the scanner, unless it is a lifetime. `const` declares
    /// no name here: the name of a constant is a run of one segment before a
    /// single `:`, and after `*const` and `&raw const` comes a path.
    fn of(word: &str) -> Self {
        match word.as_bytes() {
            b"fn" | b"struct" | b"enum" | b"union" | b"trait" | b"type" | b"mod" | b"static" => {
                Self::Declares
            }
            b"macro_rules" => Self::MacroRules,
            b"self" => Self::SelfValue,
            b"let" => Self::Let,
            _ => Self::Plain,
        }
    }
}

/// A token as the run scanner remembers it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Tok {
    /// An identifier, whether it is the last segment of the open run, and
    /// what it is to the scanner.
    Ident { in_run: bool, word: Word },
    /// A punctuation character and whether the next character joins it. The
    /// `>` of `->` and `=>` closes no bracket, so nothing joins it.
    Punct { ch: char, joint: bool },
    /// A literal or a delimited group.
    Other,
}

/// The run scanner of one delimiter level: the last three tokens, and
/// whether a `where` clause is open, from its keyword to the `;` or the
/// braced group that ends it.
#[derive(Debug, Default)]
struct Level {
    last: [Option<Tok>; 3],
    in_where: bool,
}

impl Level {
    fn push(&mut self, tok: Tok) {
        self.last = [self.last[1], self.last[2], Some(tok)];
    }

    /// True when the last two tokens are `::`.
    fn colons(&self) -> bool {
        matches!(
            (self.last[1], self.last[2]),
            (
                Some(Tok::Punct {
                    ch: ':',
                    joint: true
                }),
                Some(Tok::Punct { ch: ':', .. })
            )
        )
    }

    /// True when the last token is a `.` that is not part of `..`.
    fn single_dot(&self) -> bool {
        matches!(
            self.last[2],
            Some(Tok::Punct {
                ch: '.',
                joint: false
            })
        ) && !matches!(
            self.last[1],
            Some(Tok::Punct {
                ch: '.',
                joint: true
            })
        )
    }

    /// True when the next identifier is a name an item declares: it follows
    /// a declaring keyword, or `macro_rules!`.
    fn declaring(&self) -> bool {
        matches!(
            (self.last[1], self.last[2]),
            (
                _,
                Some(Tok::Ident {
                    word: Word::Declares,
                    ..
                })
            ) | (
                Some(Tok::Ident {
                    word: Word::MacroRules,
                    ..
                }),
                Some(Tok::Punct { ch: '!', .. })
            )
        )
    }

    /// True when the next identifier is a name called after `self.`, if a
    /// `(` or a `::` follows it.
    fn after_self_dot(&self) -> bool {
        self.single_dot()
            && matches!(
                self.last[1],
                Some(Tok::Ident {
                    word: Word::SelfValue,
                    ..
                })
            )
    }

    /// What `word`, the next identifier, is to the scanner in `edition`: a
    /// keyword after a `'` is a lifetime, as `'static`, and one that goes on
    /// from a `::` or a `.` stands for no keyword, as a raw identifier (`raw`)
    /// does. The `mut` and `ref` of a `let` leave the name that it binds to
    /// come. A metavariable opens no path.
    fn word(&self, word: &str, raw: bool, edition: u16) -> Word {
        let after = |mark: char| matches!(self.last[2], Some(Tok::Punct { ch, .. }) if ch == mark);
        if after('\'') {
            return Word::Opens;
        }
        if raw || self.colons() || self.single_dot() {
            return Word::Plain;
        }
        let letting = matches!(
            self.last[2],
            Some(Tok::Ident {
                word: Word::Let,
                ..
            })
        );
        match Word::of(word) {
            Word::Plain | Word::Let if after('$') => Word::Plain,
            Word::Plain if letting && matches!(word, "mut" | "ref") => Word::Let,
            Word::Plain if word != "Self" && blocked(word, edition) => Word::Opens,
            kind => kind,
        }
    }

    /// The punctuation character `ch` as the scanner remembers it.
    fn punct(&self, ch: char, joint: bool) -> Tok {
        let arrow = ch == '>'
            && matches!(
                self.last[2],
                Some(Tok::Punct {
                    ch: '-' | '=',
                    joint: true
                })
            );
        Tok::Punct {
            ch,
            joint: joint && !arrow,
        }
    }
}

/// Where a scanned identifier goes.
enum Place {
    /// It goes on the open run.
    Extend,
    /// It starts a run, with whether a `::` opens it and how it is read.
    Start(bool, RunKind),
    /// It is no segment of a run.
    Skip,
}

/// The open run: its place, and whether each of its segments is `self` or
/// `super`.
#[derive(Debug, Clone, Copy)]
struct Open {
    at: usize,
    supers: bool,
}

/// Decide where the identifier `word` goes after the tokens of `level` in
/// `edition`, `supers` telling whether the open run, when there is one, is
/// made of `self` and `super` alone. A raw identifier (`raw`) is never a
/// keyword.
fn place(level: &Level, word: &str, raw: bool, supers: bool, edition: u16) -> Place {
    let blocked = |word: &str| !raw && blocked(word, edition);
    let path_word = !raw && matches!(word, "crate" | "self" | "super");
    if level.colons() {
        return match level.last[0] {
            Some(Tok::Ident { in_run: true, .. }) => {
                if blocked(word) || (path_word && !(word == "super" && supers)) {
                    Place::Skip
                } else {
                    Place::Extend
                }
            }
            // It goes on from a segment that is no run, as `$made::x`.
            Some(Tok::Ident { word, .. }) if !matches!(word, Word::Opens | Word::Let) => {
                Place::Skip
            }
            _ if blocked(word) || path_word => Place::Skip,
            // `<T>::name`. A `>` apart from the `::` ends something else, as in
            // `impl<T> ::a::Tr` and `-> ::a::B`.
            Some(Tok::Punct {
                ch: '>',
                joint: true,
            }) => Place::Start(false, RunKind::Qualified),
            _ => Place::Start(true, RunKind::Path),
        };
    }
    let self_type = !raw && word == "Self";
    if (blocked(word) && !self_type) || level.single_dot() || level.declaring() {
        return Place::Skip;
    }
    match level.last[2] {
        Some(Tok::Punct { ch: '\'', .. }) => Place::Skip,
        Some(Tok::Punct { ch: '$', .. }) if word != "crate" => Place::Skip,
        _ if self_type => Place::Start(false, RunKind::SelfPath),
        _ => Place::Start(false, RunKind::Path),
    }
}

/// The lines of a lexed text: the byte offset where each starts, and whether it
/// is ASCII alone, so that a column of it is an offset.
///
/// The lexer gives the line and the column of a token at the price of one
/// binary search. It gives its byte range only after counting characters and
/// keeping each answer in a map, which costs more than lexing the token.
struct Lines<'t> {
    text: &'t str,
    starts: Vec<(usize, bool)>,
}

impl<'t> Lines<'t> {
    fn new(text: &'t str) -> Self {
        let mut at = 0;
        let starts = text
            .split_inclusive('\n')
            .map(|line| {
                let start = at;
                at += line.len();
                (start, line.is_ascii())
            })
            .collect();
        Self { text, starts }
    }

    /// The byte offset of `place`, whose line counts from one and whose column
    /// counts characters. A place past the text is its end.
    fn offset(&self, place: proc_macro2::LineColumn) -> usize {
        let line = place.line.checked_sub(1).and_then(|at| self.starts.get(at));
        let Some(&(start, ascii)) = line else {
            return self.text.len();
        };
        if ascii {
            return start + place.column;
        }
        self.text
            .get(start..)
            .and_then(|rest| rest.char_indices().nth(place.column))
            .map_or(self.text.len(), |(at, _)| start + at)
    }
}

/// True when `next`, the token after a name, makes the name a call: a `(` or the
/// first `:` of a `::`.
fn calls(next: Option<&TokenTree>) -> bool {
    match next {
        Some(TokenTree::Group(group)) => group.delimiter() == Delimiter::Parenthesis,
        Some(TokenTree::Punct(punct)) => {
            punct.as_char() == ':' && punct.spacing() == Spacing::Joint
        }
        _ => false,
    }
}

/// The runs of `stream`, lexed from `text` past its first `base` bytes, so
/// that its byte offsets plus `base` are those of `text`, in text order, and
/// the tokens read, with the keywords of `edition`. The levels of delimiters
/// are walked on an explicit stack.
///
/// A run of one segment directly followed by a single `:` is a name being
/// bound or a field, not a path (`helper: u8`, `S { helper: 1 }`), and is
/// dropped, except in a `where` clause, where it is the type a bound is put
/// on (`where Helper: Clone`); a `::` after it goes on with it. A name after
/// `self.` that a `(` or a `::` follows is a method called on `self`.
///
/// An identifier is a segment only where `text` spells it. The lexer reads a
/// doc comment as the attribute `#[doc = "..."]` and gives its `doc` the span
/// of the whole comment, so that `doc` is written nowhere: it starts no run,
/// and no byte of the comment is read as a segment.
fn scan(stream: TokenStream, text: &str, base: usize, edition: u16) -> Lexed {
    let lines = Lines::new(text.get(base..).unwrap_or_default());
    let mut lexed = Lexed::default();
    let mut stack: Vec<(proc_macro2::token_stream::IntoIter, Level)> =
        vec![(stream.into_iter(), Level::default())];
    let mut open: Option<Open> = None;
    // The run of one segment that the `:` just read follows, if any, and
    // whether that `:` joins the next character.
    let mut colon: Option<(usize, bool)> = None;
    // The name after `self.` just read, where it starts and its segment,
    // until the next token tells whether it is called.
    let mut method: Option<(usize, (usize, usize))> = None;
    while let Some((tokens, level)) = stack.last_mut() {
        let tree = tokens.next();
        if let Some((start, seg)) = method.take()
            && calls(tree.as_ref())
        {
            lexed.start(start, false, RunKind::Method, seg);
        }
        let next_colon = matches!(&tree, Some(TokenTree::Punct(punct)) if punct.as_char() == ':');
        if let Some((at, joint)) = colon.take()
            && !(joint && next_colon)
            && lexed.runs.len() == at + 1
        {
            lexed.drop_last();
            open = None;
        }
        let Some(tree) = tree else {
            stack.pop();
            open = None;
            if let Some((_, outer)) = stack.last_mut() {
                outer.push(Tok::Other);
            }
            continue;
        };
        lexed.tokens += 1;
        lexed.settle_binding(open, &tree);
        match tree {
            TokenTree::Group(group) => {
                open = None;
                if group.delimiter() == Delimiter::Brace {
                    level.in_where = false;
                }
                stack.push((group.stream().into_iter(), Level::default()));
            }
            TokenTree::Ident(ident) => {
                let written = ident.to_string();
                let start = base + lines.offset(ident.span().start());
                let span = (start, start + written.len());
                if text.get(span.0..span.1) == Some(written.as_str()) {
                    open = scan_ident(
                        &mut lexed,
                        level,
                        open,
                        &written,
                        span,
                        edition,
                        &mut method,
                    );
                } else {
                    open = None;
                    level.push(Tok::Ident {
                        in_run: false,
                        word: Word::Plain,
                    });
                }
            }
            TokenTree::Punct(punct) => {
                let ch = punct.as_char();
                let joint = punct.spacing() == Spacing::Joint;
                if ch == ':' {
                    // The first `:` of a pair, or a single one: a run of one
                    // segment before it is dropped unless a second follows,
                    // or a `where` clause is open.
                    let first = !matches!(
                        level.last[2],
                        Some(Tok::Punct {
                            ch: ':',
                            joint: true
                        })
                    );
                    if first
                        && !level.in_where
                        && let (Some(run), Some(Tok::Ident { in_run: true, .. })) =
                            (open, level.last[2])
                        && lexed.runs[run.at].len == 1
                    {
                        colon = Some((run.at, joint));
                    }
                } else {
                    // A run stays open only across the `::` that may go on
                    // with it.
                    open = None;
                    if ch == ';' {
                        level.in_where = false;
                    }
                }
                let tok = level.punct(ch, joint);
                level.push(tok);
            }
            TokenTree::Literal(_) => {
                open = None;
                level.push(Tok::Other);
            }
        }
    }
    lexed
}

/// Scan the identifier written as `text`, in the text at the byte range
/// `span`, after the tokens of `level`, with the open run `open`, and return
/// the open run after it. A name after `self.` is kept in `method` until the
/// next token.
fn scan_ident(
    lexed: &mut Lexed,
    level: &mut Level,
    open: Option<Open>,
    text: &str,
    span: (usize, usize),
    edition: u16,
    method: &mut Option<(usize, (usize, usize))>,
) -> Option<Open> {
    // A raw identifier is never a keyword.
    let (word, raw) = match text.strip_prefix("r#") {
        Some(word) => (word, true),
        None => (text, false),
    };
    let kind = level.word(word, raw, edition);
    let (start, end) = span;
    let seg = (end - word.len(), end);
    if !raw && word == "where" {
        level.in_where = true;
    }
    if level.after_self_dot() {
        *method = Some((start, seg));
    }
    let path_word = !raw && matches!(word, "self" | "super");
    let supers = open.is_some_and(|run| run.supers);
    let (in_run, open) = match place(level, word, raw, supers, edition) {
        Place::Extend => {
            let open = open.map(|run| {
                lexed.extend(run.at, seg);
                Open {
                    at: run.at,
                    supers: run.supers && path_word,
                }
            });
            (true, open)
        }
        Place::Start(leading_colon, kind) => {
            let at = lexed.start(start, leading_colon, kind, seg);
            lexed.runs[at].bound = matches!(
                level.last[2],
                Some(Tok::Ident {
                    word: Word::Let,
                    ..
                })
            );
            (
                true,
                Some(Open {
                    at,
                    supers: path_word,
                }),
            )
        }
        Place::Skip => (false, None),
    };
    level.push(Tok::Ident { in_run, word: kind });
    open
}

/// Lex `text` with the keywords of `edition` and scan its runs. A byte-order
/// mark and a first line that is a shebang, as `syn` reads them, are left
/// out, and offsets stay those of `text`.
fn lex_text(text: &str, edition: u16) -> Result<Lexed, LexFailure> {
    if u32::try_from(text.len()).is_err() {
        return Err(LexFailure {
            message: format!(
                "the file holds {} bytes and its paths can be read up to {}; split the file",
                text.len(),
                u32::MAX
            ),
            line: 1,
            column: 1,
        });
    }
    let mut body = text.strip_prefix('\u{feff}').unwrap_or(text);
    if let Some(after) = body.strip_prefix("#!")
        && !after.trim_start().starts_with('[')
    {
        let cut = body.find('\n').unwrap_or(body.len());
        body = body.split_at(cut).1;
    }
    let base = text.len() - body.len();
    let stream = TokenStream::from_str(body).map_err(|error| {
        let start = error.span().start();
        LexFailure {
            message: error.to_string(),
            // The omitted prefix ends before the first newline.
            line: start.line,
            column: start.column + 1,
        }
    })?;
    let mut lexed = scan(stream.clone(), text, base, edition);
    (lexed.formats, lexed.format_tokens, lexed.format_bytes) = format::scan(stream, text, base);
    lexed.runs.shrink_to_fit();
    lexed.segs.shrink_to_fit();
    Ok(lexed)
}

/// How many files are lexed at once.
const LEX_THREADS: usize = 4;

/// How many waiting nodes one look for files to lex ahead reads.
const LOOK_AHEAD: usize = 1024;

/// Lex each text of `sources`, its file and its edition beside it, on a thread
/// of its own, whose span data is dropped with it, with the stack of the parse
/// thread. The results are in the order of `sources`.
fn lex(sources: &[(&RelPath, &str, u16)]) -> Vec<Result<Lexed, ReachError>> {
    thread::scope(|scope| {
        let workers: Vec<_> = sources
            .iter()
            .map(|&(file, text, edition)| {
                thread::Builder::new()
                    .name(file.to_string())
                    .stack_size(PARSE_STACK_BYTES)
                    .spawn_scoped(scope, move || lex_text(text, edition))
            })
            .collect();
        workers
            .into_iter()
            .zip(sources)
            .map(|(worker, (file, ..))| {
                let worker = worker.map_err(|source| {
                    ReachError::Source(LoadError::new(file, None, LoadErrorKind::Spawn(source)))
                })?;
                match worker.join() {
                    Ok(Ok(lexed)) => Ok(lexed),
                    Ok(Err(failure)) => Err(ReachError::Source(LoadError::new(
                        file,
                        Some(failure.line),
                        LoadErrorKind::Syntax {
                            message: failure.message,
                            column: failure.column,
                        },
                    ))),
                    Err(payload) => panic::resume_unwind(payload),
                }
            })
            .collect()
    })
}

/// The runs of one file and their segments, each run given to the innermost
/// unit whose span holds its start: an item or an impl block, by its span.
#[derive(Debug, Default)]
struct FileRuns {
    runs: Vec<Run>,
    segs: Vec<(u32, u32)>,
    by_unit: BTreeMap<(usize, usize), Vec<u32>>,
    formats: Option<Box<format::Formats>>,
    calls_by_unit: BTreeMap<(usize, usize), Vec<u32>>,
}

/// Give each run, in text order, to the innermost of `units` (spans as
/// `(start, end)`, nested or apart) that holds its start.
fn place_runs(runs: &[Run], units: Vec<(usize, usize)>) -> BTreeMap<(usize, usize), Vec<u32>> {
    place_starts(
        runs.iter()
            .enumerate()
            .map(|(at, run)| (at, run.start as usize)),
        units,
        Work::ReachUnits,
    )
}

fn place_starts(
    starts: impl Iterator<Item = (usize, usize)>,
    mut units: Vec<(usize, usize)>,
    kind: Work,
) -> BTreeMap<(usize, usize), Vec<u32>> {
    // Outer units first where two start at one byte.
    units.sort_by(|a, b| a.0.cmp(&b.0).then(b.1.cmp(&a.1)));
    units.dedup();
    let mut by_unit: BTreeMap<(usize, usize), Vec<u32>> = BTreeMap::new();
    let mut open: Vec<(usize, usize)> = Vec::new();
    let mut next = 0;
    for (position, start) in starts {
        while let Some(&unit) = units.get(next).filter(|unit| unit.0 <= start) {
            work::add(kind, 1);
            while open.last().is_some_and(|top| top.1 <= unit.0) {
                work::add(kind, 1);
                open.pop();
            }
            open.push(unit);
            next += 1;
        }
        while open.last().is_some_and(|top| top.1 <= start) {
            work::add(kind, 1);
            open.pop();
        }
        if let Some(unit) = open.last() {
            work::add(kind, 1);
            by_unit.entry(*unit).or_default().push(narrow(position));
        }
    }
    for positions in by_unit.values_mut() {
        positions.shrink_to_fit();
    }
    by_unit
}

/// What `Self` stands for in a unit: the impl block or the trait that holds
/// it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Owner {
    /// A member of the impl block, or the block's own tokens.
    Block(ImplId),
    /// A member of the trait, or the trait's own tokens.
    Trait(ItemId),
}

/// Where the runs of a unit are read: as code of a module, test code when
/// the flag is set, or in the impl block or trait that `Self` stands for.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Ctx {
    Module(usize, bool),
    Value(usize, bool),
    Owner(Owner),
}

/// Where the runs of an item are read: the module of its paths (its own
/// module, the module of its impl block for a member of one, the module of
/// its trait for a member of a trait), and what `Self` stands for in it.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct Home {
    module: Option<usize>,
    owner: Option<Owner>,
}

impl Home {
    pub(crate) const fn module(self) -> Option<usize> {
        self.module
    }
}

/// Populate the shared source-owned reading context of every indexed item.
pub(crate) fn fill_homes(index: &Index, homes: &mut [Home], lexical: bool) {
    for (module, entry) in index.modules.iter().enumerate() {
        for id in &entry.defs {
            work::add(Work::ReachSteps, 1);
            homes[id.0].module = Some(module);
        }
    }
    for (module, id) in &index.root_items {
        work::add(Work::ReachSteps, 1);
        homes[id.0].module = Some(*module);
    }
    if lexical {
        for (id, module) in &index.macro_modules {
            work::add(Work::ReachSteps, 1);
            homes[id.0].module = Some(*module);
        }
    }
    for block in &index.impl_blocks {
        work::add(Work::ReachSteps, 1);
        for member in &block.members {
            work::add(Work::ReachSteps, 1);
            homes[member.0] = Home {
                module: Some(block.module_index),
                owner: Some(Owner::Block(block.id)),
            };
        }
    }
    for (owner, members) in &index.assoc {
        if index.items[owner.0].kind != SymbolKind::Trait {
            continue;
        }
        homes[owner.0].owner = Some(Owner::Trait(*owner));
        for id in members.values().flatten() {
            work::add(Work::ReachSteps, 1);
            homes[id.0] = Home {
                module: homes[owner.0].module,
                owner: Some(Owner::Trait(*owner)),
            };
        }
    }
}

/// What the walk reads of an impl block for the paths that `Self` starts:
/// its members by name when no type keys it, and the traits of the walk
/// that its trait path names from its module.
#[derive(Debug, Default)]
struct BlockNames<'a> {
    members: BTreeMap<&'a str, Vec<ItemId>>,
    traits: Vec<ItemId>,
}

/// A unit whose own runs are read: the file and the line it is charged at,
/// its span, where its own tokens end, its module and test flag and its
/// owner.
struct Unit<'u> {
    file: &'u RelPath,
    line: usize,
    span: (usize, usize),
    before: usize,
    module: usize,
    test: bool,
    owner: Option<Owner>,
}

/// An entry of the queue of the walk: a node, the edge it is reached by and
/// the node that edge comes from.
type Queued = (Node, Edge, Option<Node>);

/// What one step of the walk leads to, held until the queue has taken it.
///
/// An answer outlives the scratch of the query that gave it, so each entry
/// is charged here, before it is kept, to the bytes the walk may hold at
/// once. An item that several paths of the step name is held once: the walk
/// drops a repeat of it by the same edge.
struct Leads<'m> {
    memory: Transient<'m>,
    file: &'m RelPath,
    line: usize,
    nodes: Vec<(Node, Edge)>,
    named: BTreeSet<ItemId>,
}

impl<'m> Leads<'m> {
    const fn new(meter: &'m Meter, (file, line): (&'m RelPath, usize)) -> Self {
        Self {
            memory: Transient::new(meter),
            file,
            line,
            nodes: Vec::new(),
            named: BTreeSet::new(),
        }
    }

    fn charge(&self, bytes: usize) -> Result<(), ReachError> {
        self.memory
            .charge(bytes, self.file, Some(self.line))
            .map_err(ReachError::Budget)
    }

    /// Hold `node`, which the step reaches by `edge`.
    fn hold(&mut self, node: Node, edge: Edge) -> Result<(), ReachError> {
        let first = if self.nodes.is_empty() {
            vec_first::<(Node, Edge)>()
        } else {
            0
        };
        self.charge(first + vec_slot::<(Node, Edge)>())?;
        self.nodes.push((node, edge));
        Ok(())
    }

    /// Hold `node`, which the step reaches by `edge`, and count the read.
    fn push(&mut self, node: Node, edge: Edge) -> Result<(), ReachError> {
        work::add(Work::ReachSteps, 1);
        self.hold(node, edge)
    }

    /// Hold each item of `ids` that no path of the step has named yet.
    fn name(&mut self, ids: impl IntoIterator<Item = ItemId>) -> Result<(), ReachError> {
        for id in ids {
            work::add(Work::ReachSteps, 1);
            if self.named.contains(&id) {
                continue;
            }
            let first = if self.named.is_empty() {
                btree_map::<ItemId, ()>()
            } else {
                0
            };
            self.charge(first + btree_entry::<ItemId, ()>())?;
            self.named.insert(id);
            self.hold(Node::Item(id), Edge::References)?;
        }
        Ok(())
    }
}

/// What a map of lists of impl blocks holds at most.
fn lists_bytes<K>(map: &BTreeMap<K, Vec<ImplId>>) -> usize {
    btree_map::<K, Vec<ImplId>>()
        + map
            .values()
            .map(|list| btree_entry::<K, Vec<ImplId>>() + list.capacity() * size_of::<ImplId>())
            .sum::<usize>()
}

/// The members called `name` of the type or trait `owner`.
fn members_named<'a>(index: &'a Index, owner: ItemId, name: &str) -> &'a [ItemId] {
    work::add(Work::ReachSteps, 1);
    index
        .assoc
        .get(&owner)
        .and_then(|members| members.get(name))
        .map_or(&[], Vec::as_slice)
}

/// The segments of a trait path as an impl block writes it without spaces,
/// and whether `::` opens it: its generic arguments left out; `None` for a
/// negative impl (`!Sync`) or a path that is not one of identifiers.
fn trait_segments(written: &str) -> Option<(bool, Vec<String>)> {
    if written.starts_with('!') {
        return None;
    }
    let path = written.split(['<', '(']).next().unwrap_or_default();
    let (leading_colon, path) = match path.strip_prefix("::") {
        Some(rest) => (true, rest),
        None => (false, path),
    };
    let segs: Vec<String> = path
        .split("::")
        .map(|seg| seg.strip_prefix("r#").unwrap_or(seg).to_owned())
        .collect();
    segs.iter()
        .all(|seg| !seg.is_empty() && seg.chars().all(|c| c == '_' || c.is_alphanumeric()))
        .then_some((leading_colon, segs))
}

/// The walk: the index, the files, the tables built for it and what it has
/// found.
struct Walk<'a> {
    index: &'a Index,
    files: &'a BTreeMap<RelPath, SourceFile>,
    /// Where the runs of each item are read.
    homes: Vec<Home>,
    /// The impl blocks of each struct, enum and union.
    blocks_of_type: BTreeMap<ItemId, Vec<ImplId>>,
    /// The impl blocks each module holds.
    blocks_of_module: BTreeMap<usize, Vec<ImplId>>,
    /// The block modules each item holds a declaration of, by the item whose
    /// span is the innermost to hold it.
    block_modules_of: BTreeMap<ItemId, Vec<usize>>,
    /// The crate root items.
    roots: BTreeSet<ItemId>,
    /// The runs of each file lexed so far, with the edition whose keywords
    /// were used. One physical file can be shared by packages of different editions.
    files_runs: BTreeMap<(RelPath, u16), FileRuns>,
    /// What lexing gave for files that waiting nodes need and no node has read
    /// yet, fewer than [`LEX_THREADS`]. The node that reads a file takes its
    /// result, so a refusal is given where a walk of one file at a time gives it.
    ahead: BTreeMap<(RelPath, u16), Result<Lexed, ReachError>>,
    /// The texts of the runs resolved so far, by the place they were read
    /// in. What a run named was given to the walk when it was resolved, so a
    /// run of the same text read in the same place again gives nothing.
    seen: BTreeMap<Ctx, BTreeSet<Box<str>>>,
    /// What the walk read of each impl block for the paths `Self` starts.
    blocks: BTreeMap<ImplId, BlockNames<'a>>,
    format_identity: Option<format::Resolver>,
}

impl<'a> Walk<'a> {
    /// The tables of the walk, charged to `meter` at `file` and `line`.
    fn new(
        index: &'a Index,
        files: &'a BTreeMap<RelPath, SourceFile>,
        meter: &Meter,
        (file, line): (&RelPath, usize),
    ) -> Result<Self, ReachError> {
        let mut homes = vec![Home::default(); index.items.len()];
        // Reachability retains its documented export-placement approximation;
        // lexical source observations retain actual macro declaration modules.
        fill_homes(index, &mut homes, false);
        let mut blocks_of_type: BTreeMap<ItemId, Vec<ImplId>> = BTreeMap::new();
        let mut blocks_of_module: BTreeMap<usize, Vec<ImplId>> = BTreeMap::new();
        for block in &index.impl_blocks {
            blocks_of_module
                .entry(block.module_index)
                .or_default()
                .push(block.id);
            for ty in &block.self_items {
                work::add(Work::ReachSteps, 1);
                blocks_of_type.entry(*ty).or_default().push(block.id);
            }
        }
        let mut block_modules_of: BTreeMap<ItemId, Vec<usize>> = BTreeMap::new();
        if !index.block_modules.is_empty() {
            let mut in_module: BTreeMap<usize, Vec<ItemId>> = BTreeMap::new();
            for item in &index.items {
                if let Some(module) = homes[item.id.0].module {
                    in_module.entry(module).or_default().push(item.id);
                }
            }
            for site in &index.block_modules {
                work::add(
                    Work::ReachSteps,
                    1 + in_module.get(&site.parent).map_or(0, Vec::len),
                );
                let owner = in_module
                    .get(&site.parent)
                    .into_iter()
                    .flatten()
                    .map(|id| &index.items[id.0])
                    .filter(|item| {
                        item.file == site.file
                            && item.span.start_byte <= site.span.0
                            && site.span.1 <= item.span.end_byte
                    })
                    .min_by_key(|item| item.span.end_byte - item.span.start_byte);
                if let Some(owner) = owner {
                    block_modules_of
                        .entry(owner.id)
                        .or_default()
                        .push(site.module);
                }
            }
        }
        let roots: BTreeSet<ItemId> = index.root_items.values().copied().collect();
        let held = homes.capacity() * size_of::<Home>()
            + lists_bytes(&blocks_of_type)
            + lists_bytes(&blocks_of_module)
            + btree_map::<ItemId, Vec<usize>>()
            + block_modules_of
                .values()
                .map(|list| {
                    btree_entry::<ItemId, Vec<usize>>() + list.capacity() * size_of::<usize>()
                })
                .sum::<usize>()
            + btree_map::<ItemId, ()>()
            + roots.len() * btree_entry::<ItemId, ()>()
            + btree_map::<(RelPath, u16), FileRuns>()
            + btree_map::<Ctx, BTreeSet<Box<str>>>()
            + btree_map::<ImplId, BlockNames<'_>>();
        meter
            .items(held, file, Some(line))
            .map_err(ReachError::Budget)?;
        Ok(Self {
            index,
            files,
            homes,
            blocks_of_type,
            blocks_of_module,
            block_modules_of,
            roots,
            files_runs: BTreeMap::new(),
            ahead: BTreeMap::new(),
            seen: BTreeMap::new(),
            blocks: BTreeMap::new(),
            format_identity: None,
        })
    }

    /// Lex and place the runs of `file` the first time they are asked, with
    /// the keywords of the edition of the package of `module`, and charge
    /// what they hold to `meter`.
    fn load(
        &mut self,
        meter: &Meter,
        file: &RelPath,
        module: usize,
    ) -> Result<(RelPath, u16), ReachError> {
        let key = (file.clone(), self.index.edition(module));
        if self.files_runs.contains_key(&key) {
            return Ok(key);
        }
        if !self.ahead.contains_key(&key) {
            self.lex_ahead(vec![key.clone()]);
        }
        let Some(lexed) = self.ahead.remove(&key) else {
            unreachable!("the file was lexed above")
        };
        let lexed = lexed?;
        work::add(Work::ReachTokens, lexed.tokens);
        work::add(Work::ReachFormatTokens, lexed.format_tokens);
        work::add(Work::ReachFormatBytes, lexed.format_bytes);
        let mut units: Vec<(usize, usize)> = self
            .index
            .by_file
            .get(file)
            .into_iter()
            .flatten()
            .filter(|id| !self.roots.contains(id))
            .map(|id| {
                let span = &self.index.items[id.0].span;
                (span.start_byte, span.end_byte)
            })
            .collect();
        let first = self
            .index
            .impl_blocks
            .partition_point(|block| block.file < *file);
        units.extend(
            self.index.impl_blocks[first..]
                .iter()
                .take_while(|block| block.file == *file)
                .map(|block| (block.span.start_byte, block.span.end_byte)),
        );
        let calls_by_unit = lexed
            .formats
            .as_ref()
            .map_or_else(BTreeMap::new, |formats| {
                place_starts(
                    formats
                        .calls
                        .iter()
                        .enumerate()
                        .map(|(at, call)| (at, call.start)),
                    units.clone(),
                    Work::ReachFormatTokens,
                )
            });
        let by_unit = place_runs(&lexed.runs, units);
        let mut held = btree_entry::<(RelPath, u16), FileRuns>()
            + lexed.runs.capacity() * size_of::<Run>()
            + lexed.segs.capacity() * size_of::<(u32, u32)>();
        if !by_unit.is_empty() {
            held += btree_map::<(usize, usize), Vec<u32>>();
        }
        for positions in by_unit.values() {
            held +=
                btree_entry::<(usize, usize), Vec<u32>>() + positions.capacity() * size_of::<u32>();
        }
        if let Some(formats) = &lexed.formats {
            held += formats.retained_bytes();
        }
        if !calls_by_unit.is_empty() {
            held += btree_map::<(usize, usize), Vec<u32>>();
            for positions in calls_by_unit.values() {
                held += btree_entry::<(usize, usize), Vec<u32>>()
                    + positions.capacity() * size_of::<u32>();
            }
        }
        if lexed.formats.is_some() && self.format_identity.is_none() {
            let identity = format::Resolver::new(self.index, self.files, meter, file)?;
            self.format_identity = Some(identity);
        }
        meter.items(held, file, None).map_err(ReachError::Budget)?;
        self.files_runs.insert(
            key.clone(),
            FileRuns {
                runs: lexed.runs,
                segs: lexed.segs,
                by_unit,
                formats: lexed.formats,
                calls_by_unit,
            },
        );
        Ok(key)
    }

    /// Lex the file of `node`, which the walk reads next, with those of the nodes
    /// that wait in `queue`. Each of these is read when its turn comes, unless
    /// the walk refuses before, so no file is lexed for nothing.
    fn prepare(&mut self, node: Node, queue: &VecDeque<Queued>, at: &BTreeMap<Node, usize>) {
        let Some(key) = self.unread(node) else {
            return;
        };
        let mut keys = vec![key];
        let mut last = place_of(self.index, node).0;
        for &(waiting, ..) in queue.iter().take(LOOK_AHEAD) {
            if keys.len() + self.ahead.len() == LEX_THREADS {
                break;
            }
            // The nodes of one file are mostly beside each other.
            let file = place_of(self.index, waiting).0;
            if file == last || at.contains_key(&waiting) {
                continue;
            }
            last = file;
            if let Some(key) = self.unread(waiting)
                && !keys.contains(&key)
            {
                keys.push(key);
            }
        }
        self.lex_ahead(keys);
    }

    /// The file and the edition that `node` is read with, when it is not lexed.
    fn unread(&self, node: Node) -> Option<(RelPath, u16)> {
        if matches!(node, Node::Item(id) if self.roots.contains(&id)) {
            return None;
        }
        let unit = self.unit(node)?;
        let key = (unit.file.clone(), self.index.edition(unit.module));
        (!self.files_runs.contains_key(&key) && !self.ahead.contains_key(&key)).then_some(key)
    }

    fn lex_ahead(&mut self, keys: Vec<(RelPath, u16)>) {
        let sources: Vec<_> = keys
            .iter()
            .map(|(file, edition)| {
                let text = self
                    .files
                    .get(file)
                    .map_or("", |source| source.text.as_str());
                (file, text, *edition)
            })
            .collect();
        let lexed = lex(&sources);
        self.ahead.extend(keys.into_iter().zip(lexed));
    }

    /// The unit of `node`; `None` for an item that no module holds, whose
    /// tokens the walk does not read.
    fn unit(&self, node: Node) -> Option<Unit<'a>> {
        let index = self.index;
        match node {
            Node::Item(id) => {
                let item = &index.items[id.0];
                let home = self.homes[id.0];
                // A module's own tokens end where its body starts.
                let before = match (item.kind, &item.body) {
                    (SymbolKind::Mod, Some(body)) => body.start_byte,
                    _ => usize::MAX,
                };
                home.module.map(|module| Unit {
                    file: &item.file,
                    line: item.name_line,
                    span: (item.span.start_byte, item.span.end_byte),
                    before,
                    module,
                    test: item.test != TestRole::None,
                    owner: home.owner,
                })
            }
            Node::Impl(id) => {
                let block = &index.impl_blocks[id.0];
                Some(Unit {
                    file: &block.file,
                    line: block.line,
                    span: (block.span.start_byte, block.span.end_byte),
                    before: usize::MAX,
                    module: block.module_index,
                    test: block.test != TestRole::None,
                    owner: Some(Owner::Block(id)),
                })
            }
        }
    }

    /// The paths of [`ReachWalk::paths`] for the reached node `node`; `None`
    /// for a crate root, whose span is that of its file and can be that of an
    /// item in it, and for a node whose file is not lexed.
    fn written(&self, node: Node) -> Option<impl Iterator<Item = WrittenPath<'_>>> {
        if matches!(node, Node::Item(id) if self.index.is_root(id)) {
            return None;
        }
        let unit = self.unit(node)?;
        let key = (unit.file.clone(), self.index.edition(unit.module));
        let runs = self.files_runs.get(&key)?;
        let text = self.files.get(unit.file)?.text.as_str();
        let positions = runs.by_unit.get(&unit.span)?;
        Some(
            positions
                .iter()
                .map(|position| runs.runs[*position as usize])
                .take_while(move |run| (run.start as usize) < unit.before)
                .filter(|run| match run.kind {
                    RunKind::Method => false,
                    RunKind::SelfPath => run.len > 1,
                    RunKind::Path | RunKind::Qualified => !(run.bound && run.len == 1),
                })
                .map(move |run| WrittenPath {
                    text,
                    segs: &runs.segs[run.segs()],
                    leading_colon: run.leading_colon,
                    of_type: matches!(run.kind, RunKind::SelfPath | RunKind::Qualified),
                }),
        )
    }

    /// Give `out` the items the own tokens of `unit` name: the runs of its file given
    /// to its span that start before where its own tokens end, each read in
    /// its place the first time its text is read there.
    fn references(
        &mut self,
        meter: &Meter,
        unit: &Unit<'_>,
        out: &mut Leads<'_>,
    ) -> Result<(), ReachError> {
        let key = self.load(meter, unit.file, unit.module)?;
        let index = self.index;
        let text = self
            .files
            .get(unit.file)
            .map_or("", |source| source.text.as_str());
        let runs = &self.files_runs[&key];
        let suppressed = format_references(
            index,
            meter,
            self.format_identity.as_ref(),
            &mut self.seen,
            unit,
            runs,
            out,
        )?;
        for position in runs.by_unit.get(&unit.span).into_iter().flatten() {
            let run = runs.runs[*position as usize];
            let start = run.start as usize;
            if start >= unit.before {
                break;
            }
            if suppressed.binary_search(&start).is_ok() || run.kind == RunKind::Qualified {
                continue;
            }
            work::add(Work::ReachSteps, 1);
            let segs = &runs.segs[run.segs()];
            #[expect(
                clippy::string_slice,
                reason = "the runs retain validated identifier boundaries in this exact source"
            )]
            let word = |at: usize| &text[segs[at].0 as usize..segs[at].1 as usize];
            let (ctx, key) = match (run.kind, unit.owner) {
                (RunKind::Path, _) => {
                    let mut key = String::from(if run.leading_colon { "::" } else { "" });
                    for at in 0..segs.len() {
                        if at > 0 {
                            key.push_str("::");
                        }
                        key.push_str(word(at));
                    }
                    (Ctx::Module(unit.module, unit.test), key)
                }
                // Only the name after `Self` is read.
                (RunKind::SelfPath, Some(owner)) if run.len > 1 => {
                    (Ctx::Owner(owner), format!("Self::{}", word(1)))
                }
                (RunKind::Method, Some(owner)) => (Ctx::Owner(owner), format!(".{}", word(0))),
                (RunKind::SelfPath | RunKind::Method | RunKind::Qualified, _) => continue,
            };
            let mut held = btree_entry::<Box<str>, ()>() + key.len();
            if !self.seen.contains_key(&ctx) {
                held += btree_entry::<Ctx, BTreeSet<Box<str>>>() + btree_map::<Box<str>, ()>();
            }
            let seen = self.seen.entry(ctx).or_default();
            if seen.contains(key.as_str()) {
                continue;
            }
            meter
                .items(held, unit.file, Some(unit.line))
                .map_err(ReachError::Budget)?;
            seen.insert(key.into_boxed_str());
            work::add(Work::ReachPaths, 1);
            match (run.kind, ctx) {
                (RunKind::Path, _) => {
                    let words: Vec<String> =
                        (0..segs.len()).map(|at| word(at).to_owned()).collect();
                    // A query frees its scratch once `out` holds its answer, so only
                    // what is held at once counts.
                    let scratch = Transient::new(meter);
                    out.name(index.reach_run(
                        unit.module,
                        &words,
                        run.leading_colon,
                        unit.test,
                        Steps::QueryAt {
                            memory: &scratch,
                            file: unit.file,
                            line: Some(unit.line),
                        },
                    )?)?;
                }
                (kind, Ctx::Owner(owner)) => {
                    let (name, variant) = match kind {
                        RunKind::SelfPath => (word(1), true),
                        _ => (word(0), false),
                    };
                    owner_names(
                        index,
                        meter,
                        &mut self.blocks,
                        owner,
                        (name, variant),
                        unit,
                        out,
                    )?;
                }
                (_, Ctx::Module(..) | Ctx::Value(..)) => {}
            }
        }
        Ok(())
    }

    /// The nodes `node`, reached by `edge`, leads to, with their edges, and
    /// whether it opens its module (a module reached from a root by contains
    /// alone). `first` is true the first time the node is reached; a module
    /// reached again by contains is opened then.
    fn next<'m>(
        &mut self,
        meter: &'m Meter,
        node: Node,
        edge: Edge,
        first: bool,
        opened: &mut BTreeSet<ItemId>,
    ) -> Result<Leads<'m>, ReachError>
    where
        'a: 'm,
    {
        let index = self.index;
        let mut out = Leads::new(meter, place_of(index, node));
        match node {
            Node::Item(id) => {
                let item = &index.items[id.0];
                if self.roots.contains(&id) {
                    return Ok(out);
                }
                match item.kind {
                    SymbolKind::Mod => {
                        if matches!(edge, Edge::Root | Edge::Contains)
                            && opened.insert(id)
                            && let Some(module) = index.module_of.get(&id)
                        {
                            for child in &index.modules[*module].defs {
                                out.push(Node::Item(*child), Edge::Contains)?;
                            }
                            for block in self.blocks_of_module.get(module).into_iter().flatten() {
                                out.push(Node::Impl(*block), Edge::Contains)?;
                            }
                        }
                    }
                    SymbolKind::Struct
                    | SymbolKind::Enum
                    | SymbolKind::Union
                    | SymbolKind::Trait
                        if first =>
                    {
                        for member in index.assoc.get(&id).into_iter().flat_map(|m| m.values()) {
                            for child in member {
                                out.push(Node::Item(*child), Edge::Contains)?;
                            }
                        }
                        for block in self.blocks_of_type.get(&id).into_iter().flatten() {
                            out.push(Node::Impl(*block), Edge::ImplOf)?;
                        }
                    }
                    _ => {}
                }
                if first {
                    // A module declared inside the item's body is reached
                    // with the item, as a module in an item list is with the
                    // module that holds it.
                    for &module in self.block_modules_of.get(&id).into_iter().flatten() {
                        for child in &index.modules[module].defs {
                            out.push(Node::Item(*child), Edge::Contains)?;
                        }
                        for block in self.blocks_of_module.get(&module).into_iter().flatten() {
                            out.push(Node::Impl(*block), Edge::Contains)?;
                        }
                    }
                }
                if first && let Some(unit) = self.unit(node) {
                    self.references(meter, &unit, &mut out)?;
                }
            }
            Node::Impl(id) => {
                if first {
                    let block = &index.impl_blocks[id.0];
                    for member in &block.members {
                        out.push(Node::Item(*member), Edge::ImplOf)?;
                    }
                    if let Some(unit) = self.unit(node) {
                        self.references(meter, &unit, &mut out)?;
                    }
                }
            }
        }
        Ok(out)
    }
}

fn format_references(
    index: &Index,
    meter: &Meter,
    identity: Option<&format::Resolver>,
    seen_paths: &mut BTreeMap<Ctx, BTreeSet<Box<str>>>,
    unit: &Unit<'_>,
    runs: &FileRuns,
    out: &mut Leads<'_>,
) -> Result<Vec<usize>, ReachError> {
    let mut suppressed = Vec::new();
    if let (Some(formats), Some(identity)) = (&runs.formats, identity) {
        for &position in runs.calls_by_unit.get(&unit.span).into_iter().flatten() {
            let call = &formats.calls[position as usize];
            if call.start >= unit.before {
                break;
            }
            let Some(arguments) = &call.arguments else {
                continue;
            };
            // The answer is one flag, so its scratch is released before the
            // captures are resolved.
            let standard = {
                let scratch = Transient::new(meter);
                identity.standard(
                    formats,
                    call,
                    index,
                    unit,
                    Steps::QueryAt {
                        memory: &scratch,
                        file: unit.file,
                        line: Some(unit.line),
                    },
                )?
            };
            if !standard {
                continue;
            }
            let arguments = arguments
                .as_ref()
                .map_err(|refusal| ReachError::Source(refusal.error(unit.file)))?;
            suppressed.extend_from_slice(&arguments.bindings);
            for name in &arguments.captures {
                let ctx = Ctx::Value(unit.module, unit.test);
                let mut held = btree_entry::<Box<str>, ()>() + name.len();
                if !seen_paths.contains_key(&ctx) {
                    held += btree_entry::<Ctx, BTreeSet<Box<str>>>() + btree_map::<Box<str>, ()>();
                }
                let seen = seen_paths.entry(ctx).or_default();
                if seen.contains(name.as_ref()) {
                    continue;
                }
                meter
                    .items(held, unit.file, Some(unit.line))
                    .map_err(ReachError::Budget)?;
                seen.insert(name.clone());
                work::add(Work::ReachPaths, 1);
                let scratch = Transient::new(meter);
                out.name(index.reach_value(
                    unit.module,
                    name,
                    unit.test,
                    Steps::QueryAt {
                        memory: &scratch,
                        file: unit.file,
                        line: Some(unit.line),
                    },
                )?)?;
            }
        }
    }
    suppressed.sort_unstable();
    Ok(suppressed)
}

/// Give `out` the items that `Self::name` (`variant`) or `self.name(` names in
/// `owner`: in a trait, its members called `name`; in an impl block, the
/// members called `name` of the types its self type keys (every block of
/// them, the block itself among them) or, when no type keys it, of the block
/// itself, and the members called `name` of the trait it implements. A
/// `Self::name` that names none of them in a block on an enum names the enum:
/// `name` is a variant, as `E::V` names `E`.
fn owner_names<'a>(
    index: &'a Index,
    meter: &Meter,
    blocks: &mut BTreeMap<ImplId, BlockNames<'a>>,
    owner: Owner,
    (name, variant): (&str, bool),
    unit: &Unit<'_>,
    out: &mut Leads<'_>,
) -> Result<(), ReachError> {
    match owner {
        Owner::Trait(id) => out.name(members_named(index, id, name).iter().copied())?,
        Owner::Block(id) => {
            let block = &index.impl_blocks[id.0];
            let names = block_names(index, meter, blocks, id, unit)?;
            let mut unnamed = true;
            let of = |owner: &ItemId| members_named(index, *owner, name);
            let own = names.members.get(name).map(Vec::as_slice);
            for members in block
                .self_items
                .iter()
                .map(of)
                .chain(own)
                .chain(names.traits.iter().map(of))
            {
                unnamed &= members.is_empty();
                out.name(members.iter().copied())?;
            }
            if variant && unnamed {
                out.name(
                    block
                        .self_items
                        .iter()
                        .copied()
                        .filter(|ty| index.items[ty.0].kind == SymbolKind::Enum),
                )?;
            }
        }
    }
    Ok(())
}

/// What the walk reads of the impl block `id` for `Self` paths, built and
/// charged the first time it is asked: its members by name when no type
/// keys it, and the traits its trait path names from its module.
fn block_names<'a, 'b>(
    index: &'a Index,
    meter: &Meter,
    blocks: &'b mut BTreeMap<ImplId, BlockNames<'a>>,
    id: ImplId,
    unit: &Unit<'_>,
) -> Result<&'b BlockNames<'a>, ReachError> {
    let slot = match blocks.entry(id) {
        Entry::Occupied(found) => return Ok(found.into_mut()),
        Entry::Vacant(slot) => slot,
    };
    let block = &index.impl_blocks[id.0];
    let mut names = BlockNames::default();
    if block.self_items.is_empty() {
        for member in &block.members {
            work::add(Work::ReachSteps, 1);
            names
                .members
                .entry(index.items[member.0].name.as_str())
                .or_default()
                .push(*member);
        }
    }
    if let Some((leading_colon, segs)) = block
        .trait_path
        .as_ref()
        .map(SharedStr::as_str)
        .and_then(trait_segments)
    {
        work::add(Work::ReachPaths, 1);
        let scratch = Transient::new(meter);
        names.traits = index
            .reach_run(
                block.module_index,
                &segs,
                leading_colon,
                block.test != TestRole::None,
                Steps::QueryAt {
                    memory: &scratch,
                    file: unit.file,
                    line: Some(unit.line),
                },
            )?
            .into_iter()
            .filter(|found| index.items[found.0].kind == SymbolKind::Trait)
            .collect();
    }
    let mut held =
        btree_entry::<ImplId, BlockNames<'_>>() + names.traits.capacity() * size_of::<ItemId>();
    if !names.members.is_empty() {
        held += btree_map::<&str, Vec<ItemId>>();
    }
    for members in names.members.values() {
        held += btree_entry::<&str, Vec<ItemId>>() + members.capacity() * size_of::<ItemId>();
    }
    meter
        .items(held, unit.file, Some(unit.line))
        .map_err(ReachError::Budget)?;
    Ok(slot.insert(names))
}

/// The file and the line of `node`, which a charge for it names.
fn place_of(index: &Index, node: Node) -> (&RelPath, usize) {
    match node {
        Node::Item(id) => {
            let item = &index.items[id.0];
            (&item.file, item.name_line)
        }
        Node::Impl(id) => {
            let block = &index.impl_blocks[id.0];
            (&block.file, block.line)
        }
    }
}

/// A path that the own tokens of a reached node write, as
/// [`ReachWalk::paths`] gives it.
#[derive(Debug, Clone, Copy)]
pub struct WrittenPath<'w> {
    text: &'w str,
    segs: &'w [(u32, u32)],
    leading_colon: bool,
    of_type: bool,
}

impl<'w> WrittenPath<'w> {
    #[expect(
        clippy::string_slice,
        reason = "the runs retain validated identifier boundaries in this exact source"
    )]
    fn segment(&self, (start, end): (u32, u32)) -> &'w str {
        &self.text[start as usize..end as usize]
    }

    /// Its last segment, without a raw-identifier prefix.
    #[must_use]
    pub fn last(&self) -> &'w str {
        self.segs.last().map_or("", |seg| self.segment(*seg))
    }

    /// True when the path goes on from a type: `Self::name` or `<T>::name`.
    /// Its first segment is then no name of the module that holds it.
    #[must_use]
    pub const fn is_of_type(&self) -> bool {
        self.of_type
    }
}

/// The path without spaces and raw-identifier prefixes. A path that goes on
/// from a type in angle brackets shows only the segments after the type.
impl fmt::Display for WrittenPath<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (at, seg) in self.segs.iter().enumerate() {
            if at > 0 || self.leading_colon {
                f.write_str("::")?;
            }
            f.write_str(self.segment(*seg))?;
        }
        Ok(())
    }
}

/// A walk of [`Workspace::reachable`](crate::Workspace::reachable) that takes
/// its roots in steps.
///
/// Every step adds to one result and one account: what the walk holds and the
/// steps of its queries count together against the budgets of the load, as they
/// do for a walk that is given all of its roots at once.
///
/// After the last step, [`ReachWalk::found`] holds the nodes that the roots of
/// all steps reach together. The set does not depend on how the roots were
/// divided. The order, and the edge that reached a node first, follow the steps:
/// each step is walked breadth first from its roots in the order of their nodes,
/// and it lists only what no earlier step reached.
///
/// ```
/// use raf_source::{MemoryTree, Node, Workspace};
///
/// let tree = MemoryTree::from([
///     ("Cargo.toml", "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"),
///     ("src/lib.rs", "pub fn run() { helper() }\nfn helper() {}\nfn other() { helper() }\n"),
/// ]);
/// let ws = Workspace::load(&tree, &["."])?;
/// let site = |path: &str| ws.resolve(path).map(|found| Node::Item(found.sites[0]));
/// let walk = ws.reach_walk().extend(&[site("demo::run")?])?;
/// assert!(!walk.found().contains(site("demo::other")?));
/// let walk = walk.extend(&[site("demo::other")?])?;
/// assert!(walk.found().contains(site("demo::other")?));
/// assert_eq!(walk.found().reached.len(), 3);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub struct ReachWalk<'w> {
    index: &'w Index,
    files: &'w BTreeMap<RelPath, SourceFile>,
    meter: Meter,
    /// What the load holds, charged with the first root.
    loaded: usize,
    /// The tables of the walk, built at the first root.
    walk: Option<Walk<'w>>,
    found: Reachability,
    opened: BTreeSet<ItemId>,
    /// The most entries that the queue has held, each charged once.
    peak: usize,
}

impl fmt::Debug for ReachWalk<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ReachWalk")
            .field("found", &self.found)
            .finish_non_exhaustive()
    }
}

impl<'w> ReachWalk<'w> {
    /// A walk over `index`, whose files are `files`. What it holds until it
    /// ends is charged to the item-bytes budget of `options` on from the
    /// `loaded` bytes of the load, and what one step of it holds at once to
    /// the glob-bytes budget.
    pub(crate) fn new(
        index: &'w Index,
        files: &'w BTreeMap<RelPath, SourceFile>,
        options: &LoadOptions,
        loaded: usize,
    ) -> Self {
        Self {
            index,
            files,
            meter: Meter::query(options),
            loaded,
            walk: None,
            found: Reachability {
                reached: Vec::new(),
                at: BTreeMap::new(),
            },
            opened: BTreeSet::new(),
            peak: 0,
        }
    }

    /// Reach what `roots` lead to beside what the walk has already reached.
    ///
    /// A root that an earlier step reached is not listed again. When it is a
    /// module that was only named so far, the step reaches its contents. An empty
    /// list of roots changes nothing.
    ///
    /// # Errors
    ///
    /// Those of [`Workspace::reachable`](crate::Workspace::reachable). The walk
    /// ends with an error, because a result without a part of what its roots
    /// reach is no answer.
    pub fn extend(mut self, roots: &[Node]) -> Result<Self, ReachError> {
        let mut sorted: Vec<Node> = Vec::with_capacity(roots.len());
        for root in roots {
            work::add(Work::ReachSteps, 1);
            match *root {
                Node::Item(id) if id.0 >= self.index.items.len() => {
                    return Err(ReachError::UnknownItem(id));
                }
                Node::Impl(id) if id.0 >= self.index.impl_blocks.len() => {
                    return Err(ReachError::UnknownImpl(id));
                }
                node => sorted.push(node),
            }
        }
        sorted.sort_unstable();
        sorted.dedup();
        if let Some(first) = sorted.first() {
            let start = place_of(self.index, *first);
            self.step(sorted, start)?;
        }
        Ok(self)
    }

    /// Walk from `roots`, sorted and not empty, whose first is at `start`.
    fn step(
        &mut self,
        roots: Vec<Node>,
        (file, line): (&RelPath, usize),
    ) -> Result<(), ReachError> {
        let Self {
            index,
            files,
            meter,
            loaded,
            walk,
            found: Reachability { reached, at },
            opened,
            peak,
        } = self;
        let walk = if let Some(walk) = walk {
            walk
        } else {
            meter
                .items(
                    *loaded
                        + vec_first::<Reached>()
                        + btree_map::<Node, usize>()
                        + btree_map::<ItemId, ()>()
                        + vec_first::<Queued>(),
                    file,
                    Some(line),
                )
                .map_err(ReachError::Budget)?;
            walk.insert(Walk::new(index, files, meter, (file, line))?)
        };
        let mut queue: VecDeque<Queued> = roots
            .into_iter()
            .map(|node| (node, Edge::Root, None))
            .collect();
        if queue.len() > *peak {
            meter
                .items(
                    (queue.len() - *peak) * vec_slot::<Queued>(),
                    file,
                    Some(line),
                )
                .map_err(ReachError::Budget)?;
            *peak = queue.len();
        }
        while let Some((node, edge, from)) = queue.pop_front() {
            work::add(Work::ReachSteps, 1);
            let first = !at.contains_key(&node);
            let (file, line) = place_of(index, node);
            if first {
                meter
                    .items(
                        vec_slot::<Reached>() + btree_entry::<Node, usize>(),
                        file,
                        Some(line),
                    )
                    .map_err(ReachError::Budget)?;
                at.insert(node, reached.len());
                reached.push(Reached { node, edge, from });
                walk.prepare(node, &queue, at);
            }
            let was_opened = opened.len();
            // The step holds what it leads to until the queue has taken it.
            let leads = walk.next(meter, node, edge, first, opened)?;
            for &(next, by) in &leads.nodes {
                let opens = matches!(next, Node::Item(id) if index.items[id.0].kind == SymbolKind::Mod && by == Edge::Contains && !opened.contains(&id));
                if opens || !at.contains_key(&next) {
                    // What the queue holds at its most, charged before it grows.
                    if queue.len() == *peak {
                        meter
                            .items(vec_slot::<Queued>(), file, Some(line))
                            .map_err(ReachError::Budget)?;
                        *peak += 1;
                    }
                    queue.push_back((next, by, Some(node)));
                }
            }
            // Each module opened.
            let grown = (opened.len() - was_opened) * btree_entry::<ItemId, ()>();
            if grown > 0 {
                meter
                    .items(grown, file, Some(line))
                    .map_err(ReachError::Budget)?;
            }
        }
        Ok(())
    }

    /// The nodes that the steps so far have reached.
    #[must_use]
    pub const fn found(&self) -> &Reachability {
        &self.found
    }

    /// The paths that the own tokens of `node` write, in the order of the text;
    /// none when no step has reached `node`, and none for a crate root, which has
    /// no own tokens.
    ///
    /// They are given whether or not an item has that name. A method call, a bare
    /// `Self` and a name that is the whole pattern of a `let`, or stands before the
    /// `@` of one, are no paths here; a use of the bound name is one. A path in a
    /// macro invocation or a macro body counts, as it does for the walk. The name
    /// of a named format argument (`made` in `format!("{made}", made = 1)`) counts,
    /// although the walk does not follow it, and a name that a format string
    /// captures (`format!("{made}")`) does not, although the walk follows it.
    ///
    /// ```
    /// use raf_source::{MemoryTree, Node, Workspace};
    ///
    /// let tree = MemoryTree::from([
    ///     ("Cargo.toml", "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nedition = \"2021\"\n"),
    ///     ("src/lib.rs", "pub fn run() { let kept = made::by_macro(); kept.go() }\n"),
    /// ]);
    /// let ws = Workspace::load(&tree, &["."])?;
    /// let run = Node::Item(ws.resolve("demo::run")?.sites[0]);
    /// let walk = ws.reach_walk().extend(&[run])?;
    /// let paths: Vec<String> = walk.paths(run).map(|path| path.to_string()).collect();
    /// assert_eq!(paths, ["made::by_macro", "kept"]);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    pub fn paths(&self, node: Node) -> impl Iterator<Item = WrittenPath<'_>> {
        self.walk
            .as_ref()
            .filter(|_| self.found.contains(node))
            .and_then(|walk| walk.written(node))
            .into_iter()
            .flatten()
    }

    /// The nodes that the steps have reached, without the walk.
    #[must_use]
    pub fn into_found(self) -> Reachability {
        self.found
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::fmt::Write as _;
    use std::mem::size_of;

    use super::{Edge, Run, RunKind, Walk, Word, lex_text, place_runs};
    use crate::budget::Budget;
    use crate::cost::{btree_entry, vec_slot};
    use crate::error::LoadErrorKind;
    use crate::item::{ItemId, Namespace};
    use crate::meter::{Meter, Steps};
    use crate::reach::{Node, ReachError, Reachability};
    use crate::work::{self, Work};
    use crate::{LoadOptions, MemoryTree, Workspace};

    /// The runs of `text` in `edition` as their text and the byte where each
    /// starts: a path as written without spaces, a run that `Self` starts as
    /// `Self::...`, and a method called on `self` as `.name`.
    #[cfg_attr(
        test,
        expect(
            clippy::panic,
            clippy::string_slice,
            reason = "a failed prerequisite or unexpected observation must fail this test at the point of use"
        )
    )]
    fn runs_in(edition: u16, text: &str) -> Vec<(String, usize)> {
        let lexed = lex_text(text, edition).unwrap_or_else(|failure| panic!("{}", failure.message));
        lexed
            .runs
            .iter()
            .map(|run| {
                let words: Vec<&str> = lexed.segs[run.segs()]
                    .iter()
                    .map(|(start, end)| &text[*start as usize..*end as usize])
                    .collect();
                let shown = match run.kind {
                    RunKind::Method => format!(".{}", words.join("::")),
                    RunKind::Qualified => format!("<>::{}", words.join("::")),
                    RunKind::Path | RunKind::SelfPath => format!(
                        "{}{}",
                        if run.leading_colon { "::" } else { "" },
                        words.join("::")
                    ),
                };
                (shown, run.start as usize)
            })
            .collect()
    }

    fn runs(text: &str) -> Vec<(String, usize)> {
        runs_in(2021, text)
    }

    /// The texts of the runs of `text` in `edition`.
    fn texts_in(edition: u16, text: &str) -> Vec<String> {
        runs_in(edition, text)
            .into_iter()
            .map(|(text, _)| text)
            .collect()
    }

    /// The texts of the runs of `text` in edition 2021.
    fn texts(text: &str) -> Vec<String> {
        texts_in(2021, text)
    }

    #[test]
    fn a_run_is_an_identifier_path_that_no_dot_precedes_with_its_first_byte() {
        assert_eq!(runs("a::b::c"), [("a::b::c".to_owned(), 0)]);
        assert_eq!(texts("x.helper(); x.0.y"), ["x", "x"]);
        assert_eq!(texts("0..LIMIT; ..=END"), ["LIMIT", "END"]);
        assert_eq!(texts("::std::fmt::Debug"), ["::std::fmt::Debug"]);
        // The name after a type in angle brackets is kept apart: the walk reads no
        // item by it.
        assert_eq!(texts("Vec::<u8>::new()"), ["Vec", "u8", "<>::new"]);
        assert_eq!(texts("<T as Tr>::f"), ["T", "Tr", "<>::f"]);
        // A `>` that is part of an arrow or stands apart from the `::` closes no
        // type that the name belongs to.
        assert_eq!(
            texts(
                "fn f() -> ::a::T {} m => ::b::x; g()->::c::T; for<'a> ::d::Tr; impl<T> ::e::Tr for S"
            ),
            [
                "::a::T", "m", "::b::x", "g", "::c::T", "::d::Tr", "T", "::e::Tr", "S"
            ]
        );
        assert_eq!(texts("r#match::x"), ["match::x"]);
        assert_eq!(texts("a :: b"), ["a::b"]);
        assert_eq!(texts("f(a::b, c)"), ["f", "a::b", "c"]);
        // A raw segment is read without its prefix, where it starts.
        assert_eq!(runs("r#gen::x"), [("gen::x".to_owned(), 0)]);
    }

    #[test]
    fn path_keywords_start_a_run_and_other_keywords_are_no_segment() {
        assert_eq!(
            texts("crate::a; self::b; super::super::c; self::super::d"),
            ["crate::a", "self::b", "super::super::c", "self::super::d"]
        );
        // A keyword ends the run, and what goes on after it is no run.
        assert_eq!(texts("a::crate; a::self::b"), ["a", "a"]);
        assert_eq!(texts("r#fn::r#match"), ["fn::match"]);
        assert_eq!(
            texts("a::return::b; a::let::c; $made::d; $in::e; x.await::f; x.g::h"),
            ["a", "a", "x", "x"]
        );
        assert_eq!(texts("$let::a"), Vec::<String>::new());
        // A `::` after a keyword or a lifetime opens a path of its own.
        assert_eq!(texts("&'r#async ::a::b"), ["::a::b"]);
        assert_eq!(
            texts("return ::a::b; let ::c::D(x) = y; &'static ::e::F; dyn ::g; x as ::h::I"),
            ["::a::b", "::c::D", "x", "y", "::e::F", "::g", "x", "::h::I"]
        );
        assert_eq!(texts("pub use a as b;"), ["a", "b"]);
        // `Self` starts a run of its own and is no later segment.
        assert_eq!(
            texts("Self::new(); impl Tr for S; a::Self::b; ::Self::c"),
            ["Self::new", "Tr", "S", "a"]
        );
        assert_eq!(texts("Self { a: 1 }; Self(2)"), ["Self", "Self"]);
    }

    #[test]
    fn the_keywords_are_those_of_the_edition() {
        let text = "async(); await(); dyn(); try(); gen(); r#gen(); r#try()";
        assert_eq!(
            texts_in(2015, text),
            ["async", "await", "dyn", "try", "gen", "gen", "try"]
        );
        for edition in [2018, 2021] {
            assert_eq!(texts_in(edition, text), ["gen", "gen", "try"], "{edition}");
        }
        assert_eq!(texts_in(2024, text), ["gen", "try"]);
        // Every edition's keywords end a run.
        assert_eq!(texts_in(2015, "a::fn::b; a::dyn::b"), ["a", "a::dyn::b"]);
        assert_eq!(texts_in(2024, "a::gen::b; a::r#gen::b"), ["a", "a::gen::b"]);
    }

    #[test]
    #[expect(
        clippy::expect_used,
        reason = "a failed prerequisite must fail this test at the point of use"
    )]
    fn a_crate_root_writes_no_path_where_an_item_spans_its_whole_file() {
        // INVARIANT: the span of the root is that of its file, which is also that of an
        // item that fills the file, so the span alone does not tell them apart.
        let tree = MemoryTree::from([
            (
                "Cargo.toml",
                "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
            ),
            ("src/lib.rs", "pub fn f() { made() }"),
        ]);
        let ws = Workspace::load(&tree, &["."]).expect("a workspace");
        let node = |path| Node::Item(ws.resolve(path).expect("an item").sites[0]);
        let (root, function) = (node("demo"), node("demo::f"));
        let walk = ws.reach_walk().extend(&[root, function]).expect("a walk");
        assert_eq!(walk.paths(root).count(), 0);
        assert_eq!(walk.paths(function).count(), 1);
    }

    #[test]
    fn a_lifetime_a_metavariable_a_declared_name_and_a_bound_name_are_no_run() {
        assert_eq!(texts("&'a T; 'label: loop {}"), ["T"]);
        assert_eq!(texts("&'static Foo"), ["Foo"]);
        assert_eq!(texts("$x; $crate::helper()"), ["crate::helper"]);
        assert_eq!(texts("fn helper(x: u8) -> Foo {}"), ["u8", "Foo"]);
        assert_eq!(
            texts(
                "struct S { helper: u8 } enum E {} trait T {} type A = B; mod m {} const C: u8 = 1; static D: X = Y;"
            ),
            ["u8", "B", "u8", "X", "Y"]
        );
        assert_eq!(
            texts("macro_rules! m { () => { g() } }"),
            ["macro_rules", "g"]
        );
        assert_eq!(texts("S { helper: 1, other }"), ["S", "other"]);
        assert_eq!(texts("where T::Assoc: Bound"), ["T::Assoc", "Bound"]);
        assert_eq!(texts("x: ::std::Y"), ["::std::Y"]);
        assert_eq!(texts("x:&Y"), ["Y"]);
    }

    #[test]
    fn const_declares_nothing_so_a_pointer_and_a_raw_borrow_name_their_path() {
        assert_eq!(Word::of("const"), Word::Plain);
        assert_eq!(
            texts("fn f(p: *const Helper, q: *mut Other) {}"),
            ["Helper", "Other"]
        );
        assert_eq!(
            texts("&raw const VALUE; &raw mut OTHER"),
            ["raw", "VALUE", "raw", "OTHER"]
        );
        // Where `const` declares, what it declares is still no run: a
        // constant, a const fn, a const block and a const parameter.
        assert_eq!(
            texts("const C: u8 = 1; pub const D: E = F;"),
            ["u8", "E", "F"]
        );
        assert_eq!(
            texts("const fn helper() {} const unsafe fn other() {}"),
            Vec::<String>::new()
        );
        assert_eq!(texts("const { g() }"), ["g"]);
        assert_eq!(texts("fn f<const N: usize>() {}"), ["usize"]);
        assert_eq!(texts("impl<const N: usize> S<N> {}"), ["usize", "S", "N"]);
    }

    #[test]
    fn a_where_clause_keeps_the_type_its_bound_is_put_on() {
        assert_eq!(
            texts("fn f<T>() where Helper: Clone, T: Into<Other> {}"),
            ["T", "Helper", "Clone", "T", "Into", "Other"]
        );
        // The clause ends at the body or at `;`, and a bound name after it is
        // no run again.
        assert_eq!(
            texts("fn f(helper: u8) where T: X { S { field: 1 } }"),
            ["u8", "T", "X", "S"]
        );
        assert_eq!(
            texts("fn g() where Self: Sized; fn h(x: u8) {}"),
            ["Self", "Sized", "u8"]
        );
        assert_eq!(
            texts(
                "struct S<T> where T: X { field: u8 } struct P(u8) where Q: Y; static Z: u8 = 0;"
            ),
            ["T", "T", "X", "u8", "u8", "Q", "Y", "u8"]
        );
        // A generic parameter's own bound is a name being bound.
        assert_eq!(texts("fn f<T: Clone>() {}"), ["Clone"]);
    }

    #[test]
    #[cfg_attr(
        test,
        expect(
            clippy::expect_used,
            reason = "fixture prerequisites and required observations carry their assertion messages"
        )
    )]
    fn a_name_called_on_self_is_a_method_run_and_a_field_of_self_is_not() {
        assert_eq!(
            texts("self.helper(); self.field; self.turbo::<u8>(); other.method(); self.0.x()"),
            [
                "self", ".helper", "self", "self", ".turbo", "u8", "other", "self"
            ]
        );
        let text = "fn f(&self) { self.r#match() }";
        assert_eq!(
            runs(text),
            [
                ("self".to_owned(), text.find("self)").expect("the receiver")),
                ("self".to_owned(), text.find("self.").expect("self")),
                (
                    ".match".to_owned(),
                    text.find("r#match").expect("the method")
                ),
            ]
        );
        // `self` as a path, and a name after a `.` of anything else, are not.
        assert_eq!(
            texts("self::helper(); s.helper(); Self.x()"),
            ["self::helper", "s", "Self"]
        );
    }

    #[test]
    #[cfg_attr(
        test,
        expect(
            clippy::expect_used,
            reason = "fixture prerequisites and required observations carry their assertion messages"
        )
    )]
    fn a_byte_order_mark_and_a_shebang_are_left_out_and_offsets_are_those_of_the_text() {
        let text = "\u{feff}fn f() { g() }";
        assert_eq!(runs(text), [("g".to_owned(), text.find('g').expect("g"))]);
        let text = "#!/usr/bin/env run\nfn f() { g() }";
        assert_eq!(runs(text), [("g".to_owned(), text.find("g(").expect("g"))]);
        // An inner attribute is no shebang.
        assert_eq!(texts("#![allow(unused)]\nfn f() {}"), ["allow", "unused"]);
        // A text that does not lex says where.
        let failure = lex_text("fn f() {\n\"", 2021).expect_err("an open string");
        assert_eq!(failure.line, 2);
    }

    /// A doc comment lexes as a `doc` attribute whose `doc` is written
    /// nowhere in the text, so it starts no run and no byte of its text is
    /// read as a segment, whatever character ends it; a written `#[doc]`
    /// is a run as any attribute is.
    #[test]
    #[cfg_attr(
        test,
        expect(
            clippy::expect_used,
            clippy::panic,
            reason = "a failed prerequisite or unexpected observation must fail this test at the point of use"
        )
    )]
    fn a_doc_comment_is_no_run_whatever_character_ends_it() {
        let text = "//! Crate §\n/// Calls abc\n/// See §1,\n/** Block ß */\n\
                    #[doc = \"x\"]\npub fn f() { a::b() }\nfn abc() {}\n";
        let ws = load(text);
        let site = |path: &str| {
            Node::Item(
                ws.resolve_in(path, Namespace::Value)
                    .unwrap_or_else(|e| panic!("{path}: {e}"))
                    .sites[0],
            )
        };
        let reached = ws
            .reachable(&[site("demo::f")])
            .unwrap_or_else(|e| panic!("{e}"));
        assert!(!reached.contains(site("demo::abc")));
        assert_eq!(
            runs(text),
            [
                ("doc".to_owned(), text.find("doc").expect("the attribute")),
                ("a::b".to_owned(), text.find("a::b").expect("the call")),
            ]
        );
    }

    fn run_at(start: u32) -> Run {
        Run {
            start,
            first: 0,
            len: 1,
            leading_colon: false,
            bound: false,
            kind: RunKind::Path,
        }
    }

    #[test]
    fn each_run_goes_to_the_innermost_unit_that_holds_its_start() {
        // An impl block (0..100) holding two members, beside an item after
        // it, and a run outside every unit.
        let units = vec![(120, 150), (10, 20), (0, 100), (30, 40), (0, 100)];
        let runs: Vec<Run> = [5, 10, 25, 35, 99, 100, 130, 160]
            .into_iter()
            .map(run_at)
            .collect();
        let placed = place_runs(&runs, units);
        let by: Vec<((usize, usize), Vec<u32>)> = placed.into_iter().collect();
        assert_eq!(
            by,
            [
                ((0, 100), vec![0, 2, 4]),
                ((10, 20), vec![1]),
                ((30, 40), vec![3]),
                ((120, 150), vec![6]),
            ]
        );
    }

    const MANIFEST: &str = "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nedition = \"2021\"\n";

    /// Files are lexed together only when a waiting node reads them: one file for
    /// each thread, the file that is needed now among them, no file that no node
    /// waits for, and nothing left when the walk ends.
    #[test]
    #[cfg_attr(
        test,
        expect(
            clippy::expect_used,
            reason = "fixture prerequisites and required observations carry their assertion messages"
        )
    )]
    fn the_files_lexed_ahead_are_those_that_waiting_nodes_read() {
        let mut files = vec![
            ("Cargo.toml".to_owned(), MANIFEST.to_owned()),
            ("src/unread.rs".to_owned(), "pub fn f() {}\n".to_owned()),
        ];
        let mut root = "pub mod unread;\n".to_owned();
        for at in 0..6 {
            writeln!(root, "pub mod m{at};").expect("write to a string");
            files.push((format!("src/m{at}.rs"), "pub fn f() {}\n".to_owned()));
        }
        files.push(("src/lib.rs".to_owned(), root));
        let tree: MemoryTree = files.into_iter().collect();
        let ws = Workspace::load(&tree, &["."]).expect("the fixture loads");
        let nodes: Vec<Node> = (0..6)
            .map(|at| {
                Node::Item(
                    ws.resolve(&format!("demo::m{at}::f"))
                        .expect("function")
                        .sites[0],
                )
            })
            .collect();
        let started = ws
            .reach_walk()
            .extend(&nodes[..1])
            .expect("one file is read");
        let mut walk = started.walk.expect("the walk has started");
        assert_eq!(walk.files_runs.len(), 1);
        let queue = nodes[2..]
            .iter()
            .map(|node| (*node, Edge::Root, None))
            .collect();
        walk.prepare(nodes[1], &queue, &BTreeMap::new());
        let ahead: Vec<String> = walk
            .ahead
            .keys()
            .map(|(file, _)| file.to_string())
            .collect();
        assert_eq!(ahead, ["src/m1.rs", "src/m2.rs", "src/m3.rs", "src/m4.rs"]);

        let ended = ws.reach_walk().extend(&nodes).expect("six files are read");
        let walk = ended.walk.expect("the walk has started");
        assert!(walk.ahead.is_empty());
        assert_eq!(walk.files_runs.len(), 6);
    }

    #[cfg_attr(
        test,
        expect(
            clippy::panic,
            reason = "the assertion reports the unexpected outcome and terminates the test"
        )
    )]
    fn load_with(text: &str, options: &LoadOptions) -> Workspace {
        let tree = MemoryTree::from([("Cargo.toml", MANIFEST), ("src/lib.rs", text)]);
        Workspace::load_with(&tree, &["."], options).unwrap_or_else(|e| panic!("{e}"))
    }

    fn load(text: &str) -> Workspace {
        load_with(text, &LoadOptions::default())
    }

    /// A library of `items` public functions, each calling its own private
    /// helper `references` times.
    #[cfg_attr(
        test,
        expect(
            clippy::expect_used,
            reason = "fixture prerequisites and required observations carry their assertion messages"
        )
    )]
    fn fan(items: usize, references: usize) -> Workspace {
        let mut text = String::new();
        for i in 0..items {
            let calls = format!("h{i}(); ").repeat(references);
            writeln!(text, "pub fn f{i}() {{ {calls}}}\nfn h{i}() {{}}").expect("write");
        }
        load(&text)
    }

    /// The kinds of work the walk counts.
    const KINDS: [Work; 6] = [
        Work::ReachTokens,
        Work::ReachUnits,
        Work::ReachPaths,
        Work::ReachSteps,
        Work::SegmentReads,
        Work::Lookups,
    ];

    /// The work of reaching `roots` in `ws`, by kind, and how many nodes
    /// were reached.
    #[cfg_attr(
        test,
        expect(
            clippy::panic,
            reason = "the assertion reports the unexpected outcome and terminates the test"
        )
    )]
    fn work_of(ws: &Workspace, roots: &[Node]) -> ([usize; 6], usize) {
        let (reached, tally) = work::measure(usize::MAX, || ws.reachable(roots));
        let reached = reached.unwrap_or_else(|e| panic!("{e}")).reached.len();
        (KINDS.map(|kind| tally.get(kind)), reached)
    }

    /// The work of reaching every public function of `fan(items,
    /// references)`.
    #[cfg_attr(
        test,
        expect(
            clippy::expect_used,
            reason = "fixture prerequisites and required observations carry their assertion messages"
        )
    )]
    fn fan_work(items: usize, references: usize) -> ([usize; 6], usize) {
        let ws = fan(items, references);
        let roots: Vec<Node> = (0..items)
            .map(|i| {
                let path = format!("demo::f{i}");
                Node::Item(ws.resolve_in(&path, Namespace::Value).expect("f").sites[0])
            })
            .collect();
        work_of(&ws, &roots)
    }

    /// Roots given in steps reach what they reach together, and a step reads only
    /// what no earlier step has read. A module that a path named first is opened by the
    /// step that gives it as a root. A step past the budget gives no partial answer.
    #[test]
    #[cfg_attr(
        test,
        expect(
            clippy::expect_used,
            clippy::panic,
            reason = "a failed prerequisite or unexpected observation must fail this test at the point of use"
        )
    )]
    fn a_walk_given_its_roots_in_steps_reaches_the_same_nodes_and_lexes_each_file_once() {
        let mut ws = load(
            "mod inner { pub fn a() {} fn b() { crate::late() } }\n\
             fn f() { use inner; inner::a() }\nfn g() { f(); late() }\nfn late() {}\nfn never() {}\n",
        );
        let site = |path: &str| {
            Node::Item(
                ws.resolve(path)
                    .unwrap_or_else(|e| panic!("{path}: {e}"))
                    .sites[0],
            )
        };
        let [f, g, inner, b, never] = [
            "demo::f",
            "demo::g",
            "demo::inner",
            "demo::inner::b",
            "demo::never",
        ]
        .map(site);
        let (whole, once) = work::measure(usize::MAX, || ws.reachable(&[f, inner, g]));
        let whole = whole.expect("one step");
        let (steps, tally) = work::measure(usize::MAX, || {
            let walk = ws.reach_walk().extend(&[f])?;
            assert!(walk.found().contains(inner) && !walk.found().contains(b));
            walk.extend(&[])?.extend(&[inner, f])?.extend(&[g])
        });
        let steps = steps.expect("three steps").into_found();
        let set = |found: &Reachability| {
            let mut nodes: Vec<Node> = found.reached.iter().map(|one| one.node).collect();
            nodes.sort_unstable();
            nodes
        };
        assert_eq!(set(&steps), set(&whole));
        assert!(steps.contains(b) && !steps.contains(never));
        for kind in [Work::ReachTokens, Work::ReachPaths] {
            assert_eq!(tally.get(kind), once.get(kind), "{kind:?}");
        }

        let held = |ws: &Workspace, roots: &[Node]| {
            let mut walk = ws.reach_walk();
            for root in roots {
                walk = walk.extend(&[*root]).expect("within the limits");
            }
            walk.meter.usage().item_bytes
        };
        let (least, all) = (held(&ws, &[f]), held(&ws, &[f, g]));
        assert!(all > least);
        let stepped = |ws: &Workspace| Ok(ws.reach_walk().extend(&[f])?.extend(&[g])?.into_found());
        ws.options.max_item_bytes = all;
        assert!(stepped(&ws).is_ok());
        ws.options.max_item_bytes = all - 1;
        assert!(ws.reach_walk().extend(&[f]).is_ok());
        assert!(matches!(
            stepped(&ws),
            Err::<Reachability, _>(ReachError::Budget(_))
        ));
    }

    #[test]
    fn the_work_of_a_walk_is_counted_exactly() {
        for (n, r) in [(1, 1), (3, 2), (5, 4)] {
            let ([tokens, units, paths, steps, ..], reached) = fan_work(n, r);
            assert_eq!(reached, 2 * n, "{n} {r}");
            // Each function is `pub fn f() { h(); ... }`, five tokens and
            // three for each call, and each helper `fn h() {}`, four.
            assert_eq!(tokens, n * (9 + 3 * r), "{n} {r}");
            // One push of the first unit, then for each further function
            // the helper before it and the function opened and closed, and
            // each run placed once.
            assert_eq!(units, n * r + 4 * n - 3, "{n} {r}");
            // Each helper's name is resolved once in its module, however
            // often it is called; a declared name is no path.
            assert_eq!(paths, n, "{n} {r}");
            // The tables (each item of the module and the crate root), the
            // roots, each node taken from the queue (a root and its helper),
            // each run of a function, and the one site its first run names:
            // a run read again in its module gives nothing.
            assert_eq!(steps, 6 * n + 1 + n * r, "{n} {r}");
        }
    }

    #[test]
    fn the_work_grows_with_the_items_and_the_references_and_not_their_product() {
        // Three sizes in items at a fixed number of references, then in
        // references at a fixed number of items: each step adds the same
        // work, so no kind grows with a product of the two.
        let by_items: Vec<[usize; 6]> = [10, 20, 30].map(|n| fan_work(n, 3).0).to_vec();
        let by_references: Vec<[usize; 6]> = [2, 4, 6].map(|r| fan_work(10, r).0).to_vec();
        for sizes in [&by_items, &by_references] {
            for (kind, name) in KINDS.iter().enumerate() {
                let first = sizes[1][kind] - sizes[0][kind];
                let second = sizes[2][kind] - sizes[1][kind];
                assert_eq!(first, second, "{name:?}: {sizes:?}");
            }
        }
        // The references add no resolution: a run is resolved once in its
        // module.
        assert_eq!(by_references[0][2], by_references[2][2]);
    }

    /// A library of a trait of `members` methods and `types` modules below
    /// one module `top`, each holding a struct with an inherent block of
    /// `members` methods and a block of the trait, an enum with a block,
    /// a type alias, a constant, a static and a function. Each method calls
    /// its next sibling through `Self::`, through `self.` and names the
    /// constant and the static; each trait method calls its inherent
    /// namesake on `self`.
    #[cfg_attr(
        test,
        expect(
            clippy::expect_used,
            reason = "fixture prerequisites and required observations carry their assertion messages"
        )
    )]
    fn kinds(types: usize, members: usize) -> String {
        let mut text = String::from("pub trait Tr {\n");
        for j in 0..members {
            writeln!(text, "    fn t{j}(&self) -> u8;").expect("write");
        }
        text.push_str("}\npub mod top {\n");
        for i in 0..types {
            writeln!(
                text,
                "pub mod m{i} {{\n\
                 pub struct T{i} {{ f: u8 }}\n\
                 pub enum E{i} {{ A, B }}\n\
                 pub type A{i} = T{i};\n\
                 const K{i}: u8 = 1;\n\
                 static S{i}: u8 = 2;\n\
                 pub fn helper{i}() -> E{i} {{ E{i}::A }}\n\
                 impl E{i} {{ pub fn is_a(&self) -> bool {{ matches!(self, Self::A) }} }}"
            )
            .expect("write");
            writeln!(text, "impl T{i} {{").expect("write");
            for j in 0..members {
                let next = (j + 1) % members;
                writeln!(
                    text,
                    "    pub fn a{j}(&self) -> u8 {{ Self::a{next}(self) + self.a{next}() + K{i} + S{i} }}"
                )
                .expect("write");
            }
            writeln!(text, "}}\nimpl crate::Tr for T{i} {{").expect("write");
            for j in 0..members {
                writeln!(text, "    fn t{j}(&self) -> u8 {{ self.a{j}() }}").expect("write");
            }
            text.push_str("}\n}\n");
        }
        text.push_str("}\n");
        text
    }

    /// The work of reaching the module `top` of `kinds(types, members)`.
    #[cfg_attr(
        test,
        expect(
            clippy::expect_used,
            reason = "fixture prerequisites and required observations carry their assertion messages"
        )
    )]
    fn kinds_work(types: usize, members: usize) -> ([usize; 6], usize) {
        let ws = load(&kinds(types, members));
        let top = ws
            .resolve_in("demo::top", Namespace::Type)
            .expect("top")
            .sites[0];
        work_of(&ws, &[Node::Item(top)])
    }

    #[test]
    fn the_work_over_types_impl_blocks_traits_and_members_grows_with_each_and_not_their_product() {
        // Every item and block below `top` is reached: the module, and for
        // each type its module, the struct, the enum, the alias, the
        // constant, the static, the function, the method of the enum, the
        // three blocks and the 2k methods.
        for (n, k) in [(1, 1), (2, 3), (4, 2)] {
            let (_, reached) = kinds_work(n, k);
            assert_eq!(reached, 2 + k + n * (11 + 2 * k), "{n} {k}");
        }
        // Equal steps in the types at a fixed number of members, and in the
        // members at a fixed number of types, in every counted kind: no work
        // grows with the types times the blocks, nor with the members times
        // the paths.
        let by_types: Vec<[usize; 6]> = [4, 8, 12].map(|n| kinds_work(n, 3).0).to_vec();
        let by_members: Vec<[usize; 6]> = [2, 4, 6].map(|k| kinds_work(4, k).0).to_vec();
        for sizes in [&by_types, &by_members] {
            for (kind, name) in KINDS.iter().enumerate() {
                let first = sizes[1][kind] - sizes[0][kind];
                let second = sizes[2][kind] - sizes[1][kind];
                assert_eq!(first, second, "{name:?}: {sizes:?}");
            }
        }
        // The exact counts, by kind, for n types of k members: the tokens
        // of the trait (four, and nine for each method) and of `top` (four),
        // and of each module; the steps of placing their runs; the runs
        // resolved (two at the top, and in each module fourteen and three
        // for each method: `Self::a` and `.a` in the inherent block, and `.a`
        // in the block of the trait);
        // the steps of the walk, where each method but the last names a
        // sibling not reached yet both through `Self::` and on `self`, and the
        // sibling enters the queue once; and the segment reads and lookups of the
        // paths resolved, which the members do not change: a path that
        // `Self` starts and a method called on `self` are read in their
        // block, not walked as paths.
        for (n, k) in [(1, 1), (2, 3), (4, 2), (3, 5)] {
            let ([tokens, units, paths, steps, segments, lookups], _) = kinds_work(n, k);
            assert_eq!(tokens, 8 + 9 * k + n * (83 + 38 * k), "{n} {k}");
            assert_eq!(units, 4 * k + n * (39 + 16 * k), "{n} {k}");
            assert_eq!(paths, 2 + n * (14 + 3 * k), "{n} {k}");
            assert_eq!(steps, 5 + 5 * k + n * (68 + 31 * k - (k - 1)), "{n} {k}");
            assert_eq!(segments, 9 * n, "{n} {k}");
            assert_eq!(lookups, 3 + 34 * n, "{n} {k}");
        }
    }

    #[test]
    #[cfg_attr(
        test,
        expect(
            clippy::expect_used,
            clippy::panic,
            reason = "a failed prerequisite or unexpected observation must fail this test at the point of use"
        )
    )]
    fn a_path_of_fifty_thousand_segments_is_walked_once_and_not_once_for_each_prefix() {
        const SEGMENTS: usize = 50_000;
        let text = format!(
            "pub mod m {{ pub use crate::m; pub struct End; }}\npub type T = {}End;\n",
            "m::".repeat(SEGMENTS)
        );
        let ws = load(&text);
        let alias = ws.resolve("demo::T").expect("the alias").sites[0];
        let end = ws.resolve("demo::m::End").expect("the struct").sites[0];
        // Each proper prefix is one step of one walk and the last segment is
        // read in each name space, so a segment is read a few times; a walk
        // from the start for each prefix would read it once for each prefix
        // after it, and passes the ceiling at once.
        let segments = SEGMENTS + 1;
        let (reached, tally) = work::measure_kind(Work::SegmentReads, 4 * segments, || {
            ws.reachable(&[Node::Item(alias)])
        });
        let reached = reached.unwrap_or_else(|e| panic!("{e}"));
        assert!(reached.contains(Node::Item(end)));
        assert!(tally.get(Work::SegmentReads) >= segments);
        assert!(tally.get(Work::Lookups) <= 4 * segments);
        assert_eq!(tally.get(Work::ReachPaths), 1);
    }

    /// A library whose public function calls `a` `runs` times.
    fn dense(runs: usize) -> String {
        format!("pub fn f() {{ {}}}\nfn a() {{}}\n", "a; ".repeat(runs))
    }

    /// The least item-bytes limit under which the walk from `demo::f` of
    /// `text` is given, less what the load holds: what the walk charges.
    #[cfg_attr(
        test,
        expect(
            clippy::expect_used,
            clippy::panic,
            reason = "a failed prerequisite or unexpected observation must fail this test at the point of use"
        )
    )]
    fn walk_charge(text: &str) -> usize {
        let ws = load(text);
        let held = ws.usage().item_bytes;
        let walk = |limit: usize| {
            let ws = load_with(
                text,
                &LoadOptions {
                    max_item_bytes: limit,
                    ..LoadOptions::default()
                },
            );
            let f = ws.resolve_in("demo::f", Namespace::Value).expect("f").sites[0];
            ws.reachable(&[Node::Item(f)])
        };
        let (mut low, mut high) = (held, held + (1 << 24));
        assert!(walk(high).is_ok());
        while high - low > 1 {
            let mid = low + (high - low) / 2;
            if walk(mid).is_ok() {
                high = mid;
            } else {
                low = mid;
            }
        }
        let error = walk(low).expect_err("one byte less is refused");
        match error {
            ReachError::Budget(error) => {
                assert!(
                    matches!(
                        error.kind,
                        LoadErrorKind::Budget {
                            budget: Budget::ItemBytes,
                            limit
                        } if limit == low
                    ),
                    "{error}"
                );
                assert_eq!(error.file.as_str(), "src/lib.rs");
            }
            other => panic!("{other}"),
        }
        high - held
    }

    #[test]
    fn what_the_walk_holds_is_charged_to_the_item_bytes_budget_on_from_the_load() {
        // Each run holds its record, its segment and its place in its unit,
        // and nothing else: the text it resolves to is held once.
        let per_run = size_of::<Run>() + size_of::<(u32, u32)>() + size_of::<u32>();
        let charges = [1000, 2000, 3000].map(|runs| walk_charge(&dense(runs)));
        assert_eq!(charges[1] - charges[0], 1000 * per_run);
        assert_eq!(charges[2] - charges[1], 1000 * per_run);
        // `a; ` is three bytes of text for each run.
        assert_eq!(per_run, 28);

        // A name that names nothing reaches no node. It costs the walk its run and its
        // text: the query that reads it through the glob releases its scratch.
        let missing = [200, 400, 600].map(|count| {
            let calls: Vec<String> = (100..100 + count).map(|at| format!("n{at}; ")).collect();
            walk_charge(&format!(
                "mod a {{}} use a::*; pub fn f() {{ {} }}",
                calls.concat()
            ))
        });
        let text = "n100".len();
        let per_path = per_run + btree_entry::<Box<str>, ()>() + text;
        assert_eq!(missing[1] - missing[0], 200 * per_path);
        assert_eq!(missing[2] - missing[1], 200 * per_path);

        // A delimited group that no formatting call stands in holds nothing.
        let grouped = [1000, 2000, 3000].map(|groups| {
            walk_charge(&format!(
                "const V: u32 = 7; pub fn f() {{ format!(\"{{V}}\"); {} }} fn a() {{}}",
                "((a)); ".repeat(groups)
            ))
        });
        assert_eq!(grouped[1] - grouped[0], 1000 * per_run);
        assert_eq!(grouped[2] - grouped[1], 1000 * per_run);
    }

    /// The least glob-bytes limit under which the walk from `demo::f` of
    /// `text` is given: the most the walk holds at once beside its records.
    #[cfg_attr(
        test,
        expect(
            clippy::expect_used,
            clippy::panic,
            reason = "a failed prerequisite or unexpected observation must fail this test at the point of use"
        )
    )]
    fn walk_live(text: &str) -> usize {
        let mut ws = load(text);
        let f = ws.resolve_in("demo::f", Namespace::Value).expect("f").sites[0];
        let mut walk = |limit: usize| {
            ws.options.max_glob_bytes = limit;
            ws.reachable(&[Node::Item(f)])
        };
        let (mut low, mut high) = (0, 1 << 24);
        assert!(walk(high).is_ok());
        while high - low > 1 {
            let mid = low + (high - low) / 2;
            if walk(mid).is_ok() {
                high = mid;
            } else {
                low = mid;
            }
        }
        match walk(low).expect_err("one byte less is refused") {
            ReachError::Budget(error) => {
                assert!(
                    matches!(
                        error.kind,
                        LoadErrorKind::Budget {
                            budget: Budget::GlobBytes,
                            limit
                        } if limit == low
                    ),
                    "{error}"
                );
                assert_eq!(error.file.as_str(), "src/lib.rs");
            }
            other => panic!("{other}"),
        }
        high
    }

    #[test]
    fn the_answers_a_step_keeps_are_charged_once_each_to_the_glob_bytes_budget() {
        // `mods` modules share each of the names `a` and `b`, so a path
        // through either name is answered with all of its modules.
        let source = |mods: usize, body: &str| {
            let declared: Vec<String> = (0..mods)
                .map(|at| format!("#[cfg(x{at})] mod a {{}}\n#[cfg(x{at})] mod b {{}}\n"))
                .collect();
            format!("{}pub fn f() {{ {body} }}\n", declared.concat())
        };
        // An answer stays charged after the scratch of its query is released:
        // while `b` is answered, the modules of `a` are still held.
        let kept = btree_entry::<ItemId, ()>() + vec_slot::<(Node, Edge)>();
        for mods in [100, 200] {
            let one = walk_live(&source(mods, "a::x;"));
            let two = walk_live(&source(mods, "a::x; b::x;"));
            assert_eq!(two - one, mods * kept);
        }
        // Paths that name the same modules keep them once, however many.
        let repeated = [2, 40].map(|paths| {
            let body: Vec<String> = (10..10 + paths).map(|at| format!("a::x{at}; ")).collect();
            walk_live(&source(100, &body.concat()))
        });
        assert_eq!(repeated[0], repeated[1]);
        // A call is known to be the standard macro before its captures are
        // resolved, and the scratch of that finished check is not held then:
        // the capture's many answers set the peak, whatever the check read.
        let checked = [5, 10].map(|mods| {
            let globbed = "#[cfg(x)] mod a {}\n".repeat(mods);
            let values = "#[cfg(x)] const V: u32 = 7;\n".repeat(400);
            walk_live(&format!(
                "{globbed}{values}pub fn f() {{ use crate::a::*; let _ = format!(\"{{V}}\"); }}\n"
            ))
        });
        assert_eq!(checked[0], checked[1]);
    }

    #[test]
    #[cfg_attr(
        test,
        expect(
            clippy::expect_used,
            reason = "fixture prerequisites and required observations carry their assertion messages"
        )
    )]
    fn format_candidates_charge_owned_bytes_and_return_worker_work_to_the_caller() {
        let source = |calls| {
            format!(
                "const VALUE:u32=7; pub fn f(){{ {} }}",
                "let _=format!(\"{VALUE}\");".repeat(calls)
            )
        };
        let samples = [32, 64, 96].map(|calls| {
            let text = source(calls);
            let ws = load(&text);
            let root = ws.resolve_in("demo::f", Namespace::Value).expect("f").sites[0];
            let capture = ws
                .resolve_in("demo::VALUE", Namespace::Value)
                .expect("VALUE")
                .sites[0];
            let (reached, tally) = work::measure(100_000, || ws.reachable(&[Node::Item(root)]));
            assert!(reached.expect("reachability").contains(Node::Item(capture)));
            let tokens = tally.get(Work::ReachFormatTokens);
            let bytes = tally.get(Work::ReachFormatBytes);
            assert!(tokens > calls, "worker token work was lost");
            assert!(
                bytes >= calls * "{VALUE}".len(),
                "worker decode work was lost"
            );
            (tokens, bytes, walk_charge(&text))
        });
        for at in 0..2 {
            let get = |n: usize| if at == 0 { samples[n].0 } else { samples[n].1 };
            assert_eq!(get(2) - get(1), get(1) - get(0));
        }
        assert!(samples[1].2 > samples[0].2);
        assert_eq!(samples[2].2 - samples[1].2, samples[1].2 - samples[0].2);
    }

    #[test]
    #[cfg_attr(
        test,
        expect(
            clippy::expect_used,
            reason = "fixture prerequisites and required observations carry their assertion messages"
        )
    )]
    fn code_prefix_reads_share_one_query_account_and_refuse_one_less() {
        let tree = MemoryTree::from([
            (
                "Cargo.toml",
                "[package]\nname='demo'\nversion='0.1.0'\nedition='2021'\n",
            ),
            (
                "src/lib.rs",
                "mod a { pub struct X {} } mod b { pub use crate::a::*; } pub use b::*;",
            ),
        ]);
        let ws = Workspace::load(&tree, &["."]).expect("glob source");
        let index = ws.index();
        let root = index.target_roots[0];
        let (file, line) = index.module_site(root);
        let words = ["X".to_owned()];
        let run = |limit| {
            let options = LoadOptions {
                max_query_work: limit,
                ..LoadOptions::default()
            };
            let meter = Meter::query(&options);
            let answer = index.reach_run(
                root,
                &words,
                false,
                false,
                Steps::QueryItems {
                    meter: &meter,
                    file: &file,
                    line,
                },
            );
            (answer, meter.usage())
        };
        let (answer, usage) = run(usize::MAX);
        let expected = answer.expect("native admitted resolver");
        assert!(!expected.is_empty());
        assert!(usage.work > 0);
        assert!(usage.item_bytes > 0);
        assert_eq!(usage.glob_bytes, 0);
        assert_eq!(run(usage.work).0.expect("exact work"), expected);
        let error = run(usage.work - 1).0.expect_err("one work unit short");
        assert!(
            matches!(error.kind, LoadErrorKind::Budget { budget: Budget::Work, limit }
            if limit == usage.work - 1)
        );
        assert_eq!(error.file.as_str(), "src/lib.rs");
    }

    #[test]
    #[cfg_attr(
        test,
        expect(
            clippy::expect_used,
            reason = "fixture prerequisites and required observations carry their assertion messages"
        )
    )]
    fn a_shared_files_edition_caches_are_each_counted_and_charged_once() {
        let tree = MemoryTree::from([
            ("Cargo.toml", "[workspace]\nmembers = [\"old\", \"new\"]\n"),
            (
                "old/Cargo.toml",
                "[package]\nname = \"old\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
            ),
            (
                "new/Cargo.toml",
                "[package]\nname = \"new\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
            ),
            (
                "old/src/lib.rs",
                "#[path = \"../../shared.rs\"] mod shared;\n",
            ),
            (
                "new/src/lib.rs",
                "#[path = \"../../shared.rs\"] mod shared;\n",
            ),
            ("shared.rs", "pub fn f() { r#gen() }\nfn r#gen() {}\n"),
        ]);
        let ws = Workspace::load(&tree, &["."]).expect("shared source");
        let options = LoadOptions::default();
        let meter = Meter::new(&options);
        let files = ws
            .files()
            .map(|source| {
                (
                    source.path.clone(),
                    crate::SourceFile {
                        path: source.path.clone(),
                        package: source.package.clone(),
                        shipping: source.shipping,
                        test: source.test,
                        text: source.text.clone(),
                        facts: source.facts.clone(),
                        reached: source.reached.clone(),
                    },
                )
            })
            .collect();
        let item = |name| {
            ws.resolve_in(name, Namespace::Value)
                .expect("function")
                .sites[0]
        };
        let old = item("old::shared::f");
        let new = item("new::shared::f");
        let file = &ws.item(old).expect("old function").file;
        assert_eq!(file, &ws.item(new).expect("new function").file);
        let mut walk = Walk::new(ws.index(), &files, &meter, (file, 1)).expect("walk tables");
        let old_module = walk.homes[old.0].module.expect("old module");
        let new_module = walk.homes[new.0].module.expect("new module");
        let (_, first) = work::measure(usize::MAX, || {
            walk.load(&meter, file, old_module).expect("old cache")
        });
        let first_bytes = meter.usage().item_bytes;
        let (_, repeated) = work::measure(usize::MAX, || {
            walk.load(&meter, file, old_module)
                .expect("old cache again")
        });
        assert!(first.get(Work::ReachTokens) > 0);
        assert_eq!(repeated.get(Work::ReachTokens), 0);
        assert_eq!(meter.usage().item_bytes, first_bytes);
        let (_, second) = work::measure(usize::MAX, || {
            walk.load(&meter, file, new_module).expect("new cache")
        });
        let both_bytes = meter.usage().item_bytes;
        assert_eq!(second.get(Work::ReachTokens), first.get(Work::ReachTokens));
        assert!(both_bytes > first_bytes);
        assert_eq!(walk.files_runs.len(), 2);
        let (_, repeated) = work::measure(usize::MAX, || {
            walk.load(&meter, file, new_module)
                .expect("new cache again")
        });
        assert_eq!(repeated.get(Work::ReachTokens), 0);
        assert_eq!(meter.usage().item_bytes, both_bytes);

        let under = |limit| -> Result<usize, ReachError> {
            let options = LoadOptions {
                max_item_bytes: limit,
                ..LoadOptions::default()
            };
            let meter = Meter::new(&options);
            let mut walk = Walk::new(ws.index(), &files, &meter, (file, 1))?;
            walk.load(&meter, file, old_module)?;
            walk.load(&meter, file, new_module)?;
            Ok(meter.usage().item_bytes)
        };
        assert_eq!(
            under(both_bytes).expect("exact retained-byte limit"),
            both_bytes
        );
        let error = under(both_bytes - 1).expect_err("one byte short refuses second cache");
        assert!(
            matches!(error, ReachError::Budget(ref load) if matches!(load.kind,
            LoadErrorKind::Budget { budget: Budget::ItemBytes, limit } if limit == both_bytes - 1))
        );
    }
}
