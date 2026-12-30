// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! What a declarative macro can add to the scope that calls it. No expansion.

use std::collections::BTreeMap;

use proc_macro2::{Delimiter, Ident, TokenStream, TokenTree as Tree};

/// These produce expressions, including blocks and divergence. None emits an item or a
/// binding in the caller.
const CORE: &[&str] = &[
    "assert",
    "assert_eq",
    "assert_ne",
    "debug_assert",
    "debug_assert_eq",
    "debug_assert_ne",
    "matches",
    "panic",
    "todo",
    "unimplemented",
    "unreachable",
    "write",
    "writeln",
    "format_args",
    "concat",
    "stringify",
    "cfg",
    "column",
    "file",
    "line",
    "module_path",
    "env",
    "option_env",
    "include_bytes",
    "include_str",
];
const STD: &[&str] = &[
    "dbg", "print", "println", "eprint", "eprintln", "format", "vec",
];

/// A set of the macros of the standard prelude that only produce an expression.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct StandardMacros(u64);

impl StandardMacros {
    /// No macro.
    pub const NONE: Self = Self(0);
    /// Every macro.
    pub const ALL: Self = Self(u64::MAX);
    /// How many names [`Self::named`] compares.
    pub const COUNT: usize = CORE.len() + STD.len();

    /// The macro called `name`, or the empty set.
    #[must_use]
    pub fn named(name: &str) -> Self {
        const {
            assert!(StandardMacros::COUNT <= u64::BITS as usize);
        }
        Self::names()
            .position(|known| known == name)
            .map_or(Self::NONE, |at| Self(1 << at))
    }

    fn names() -> impl Iterator<Item = &'static str> {
        CORE.iter().chain(STD).copied()
    }

    /// The names in the set.
    pub fn iter(self) -> impl Iterator<Item = &'static str> {
        Self::names()
            .enumerate()
            .filter_map(move |(at, name)| (self.0 >> at & 1 == 1).then_some(name))
    }

    /// Whether the set has no macro.
    #[must_use]
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// The macros of both sets.
    #[must_use]
    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    /// Whether a macro is in both sets.
    #[must_use]
    pub const fn intersects(self, other: Self) -> bool {
        self.0 & other.0 != 0
    }

    /// Whether `core` supplies every macro of the set, so `#![no_std]` keeps them.
    #[must_use]
    pub const fn in_core(self) -> bool {
        self.0 >> CORE.len() == 0
    }
}

/// What each call of a `macro_rules!` definition adds to the scope that holds the call,
/// whichever arm it selects.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MacroEffect<Name> {
    /// The definition proves none of the others.
    #[default]
    Unknown,
    /// Nothing.
    Empty,
    /// Expressions and expression statements, or nothing. The output calls these macros
    /// outside every group. Their names have the meaning of the scope that holds the call.
    Expression(StandardMacros),
    /// Only `impl` blocks, or nothing.
    Implementations,
    /// One function of this name.
    Function(Name),
    /// One constant of this name.
    Constant(Name),
    /// One function with the name that the input starts with.
    FirstFunction,
}

impl<Name: PartialEq> MacroEffect<Name> {
    /// The effect of a call that selects one of two arms.
    fn or(self, other: Self) -> Self {
        match (self, other) {
            (Self::Expression(one), Self::Expression(other)) => Self::Expression(one.union(other)),
            (Self::Empty, other @ (Self::Expression(_) | Self::Implementations))
            | (other @ (Self::Expression(_) | Self::Implementations), Self::Empty) => other,
            (one, other) if one == other => one,
            _ => Self::Unknown,
        }
    }
}

impl MacroEffect<String> {
    /// The same effect with a borrowed name.
    #[must_use]
    pub fn borrowed(&self) -> MacroEffect<&str> {
        match self {
            Self::Unknown => MacroEffect::Unknown,
            Self::Empty => MacroEffect::Empty,
            Self::Expression(calls) => MacroEffect::Expression(*calls),
            Self::Implementations => MacroEffect::Implementations,
            Self::Function(name) => MacroEffect::Function(name),
            Self::Constant(name) => MacroEffect::Constant(name),
            Self::FirstFunction => MacroEffect::FirstFunction,
        }
    }
}

impl<Name> MacroEffect<Name> {
    /// The same effect with the name that `change` gives.
    ///
    /// # Errors
    /// The error of `change`.
    pub fn try_map<Other, E>(
        self,
        change: impl FnOnce(Name) -> Result<Other, E>,
    ) -> Result<MacroEffect<Other>, E> {
        Ok(match self {
            Self::Unknown => MacroEffect::Unknown,
            Self::Empty => MacroEffect::Empty,
            Self::Expression(calls) => MacroEffect::Expression(calls),
            Self::Implementations => MacroEffect::Implementations,
            Self::Function(name) => MacroEffect::Function(change(name)?),
            Self::Constant(name) => MacroEffect::Constant(change(name)?),
            Self::FirstFunction => MacroEffect::FirstFunction,
        })
    }
}

/// The effect of the `macro_rules!` definition that holds `tokens`. A group of the output
/// stays one group after substitution, so its contents cannot escape to the caller.
///
/// `work` receives the count of the tokens that are read next.
///
/// # Errors
/// The error of `work`.
pub fn macro_effect<E>(
    tokens: &TokenStream,
    work: &mut impl FnMut(usize) -> Result<(), E>,
) -> Result<MacroEffect<Ident>, E> {
    let mut tokens = tokens.clone().into_iter();
    let mut effect = None;
    while let Some(matcher) = tokens.next() {
        work(5)?;
        let (
            Tree::Group(matcher),
            Some(Tree::Punct(eq)),
            Some(Tree::Punct(arrow)),
            Some(Tree::Group(body)),
        ) = (matcher, tokens.next(), tokens.next(), tokens.next())
        else {
            return Ok(MacroEffect::Unknown);
        };
        if eq.as_char() != '='
            || arrow.as_char() != '>'
            || tokens
                .next()
                .is_some_and(|token| !matches!(token, Tree::Punct(p) if p.as_char() == ';'))
        {
            return Ok(MacroEffect::Unknown);
        }
        let body = parts(body.stream(), work)?;
        let arm = arm(&parts(matcher.stream(), work)?, &body);
        let joined = effect
            .take()
            .map_or(arm.clone(), |other: MacroEffect<_>| other.or(arm));
        if matches!(joined, MacroEffect::Unknown) {
            return Ok(joined);
        }
        effect = Some(joined);
    }
    Ok(effect.unwrap_or_default())
}

struct Part {
    kind: Kind,
    /// The spelling of a name without its raw prefix, for a comparison with a capture.
    text: String,
    ident: Option<Ident>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Name,
    RawName,
    Punct(char),
    Literal,
    Group(Delimiter),
}

impl Part {
    fn word(&self) -> Option<&str> {
        (self.kind == Kind::Name).then_some(self.text.as_str())
    }

    fn name(&self) -> Option<&Ident> {
        self.ident.as_ref()
    }

    fn is(&self, punct: char) -> bool {
        self.kind == Kind::Punct(punct)
    }

    fn group(&self, delimiter: Delimiter) -> bool {
        self.kind == Kind::Group(delimiter)
    }
}

fn parts<E>(
    stream: TokenStream,
    work: &mut impl FnMut(usize) -> Result<(), E>,
) -> Result<Vec<Part>, E> {
    let mut parts = Vec::new();
    for token in stream {
        work(1)?;
        parts.push(match token {
            Tree::Ident(ident) => {
                let text = ident.to_string();
                work(text.len())?;
                let raw = text.strip_prefix("r#").map(str::to_owned);
                Part {
                    kind: if raw.is_some() {
                        Kind::RawName
                    } else {
                        Kind::Name
                    },
                    text: raw.unwrap_or(text),
                    ident: Some(ident),
                }
            }
            other => Part {
                kind: match other {
                    Tree::Punct(punct) => Kind::Punct(punct.as_char()),
                    Tree::Group(group) => Kind::Group(group.delimiter()),
                    Tree::Literal(_) | Tree::Ident(_) => Kind::Literal,
                },
                text: String::new(),
                ident: None,
            },
        });
    }
    Ok(parts)
}

/// The fragment of each capture that no repetition holds.
struct Captures<'a>(BTreeMap<&'a str, &'a str>);

impl<'a> Captures<'a> {
    fn of(matcher: &'a [Part]) -> Self {
        Self(
            matcher
                .windows(4)
                .filter_map(|part| {
                    let [dollar, name, colon, fragment] = part else {
                        return None;
                    };
                    name.name()?;
                    (dollar.is('$') && colon.is(':'))
                        .then_some((name.text.as_str(), fragment.word()?))
                })
                .collect(),
        )
    }

    fn is(&self, name: &Part, fragments: &[&str]) -> bool {
        name.name().is_some()
            && self
                .0
                .get(name.text.as_str())
                .is_some_and(|fragment| fragments.contains(fragment))
    }
}

fn arm(matcher: &[Part], body: &[Part]) -> MacroEffect<Ident> {
    let declared = match body {
        [public, rest @ ..] if public.word() == Some("pub") => rest,
        _ => body,
    };
    let function = |rest: &[Part]| {
        matches!(rest, [input, block]
            if input.group(Delimiter::Parenthesis) && block.group(Delimiter::Brace))
    };
    match declared {
        [] => return MacroEffect::Empty,
        [keyword, name, rest @ ..] if keyword.word() == Some("fn") && function(rest) => {
            if let Some(name) = name.name() {
                return MacroEffect::Function(name.clone());
            }
        }
        [keyword, dollar, name, rest @ ..]
            if keyword.word() == Some("fn") && dollar.is('$') && function(rest) =>
        {
            let first = matches!(matcher, [dollar, first, colon, fragment, ..]
                if dollar.is('$')
                    && first.name().is_some()
                    && first.text == name.text
                    && colon.is(':')
                    && fragment.word() == Some("ident"));
            if first && name.name().is_some() {
                return MacroEffect::FirstFunction;
            }
        }
        [keyword, name, colon, kind, equals, value, end]
            if keyword.word() == Some("const")
                && colon.is(':')
                && kind.name().is_some()
                && equals.is('=')
                && matches!(value.kind, Kind::Literal | Kind::Group(_))
                && end.is(';') =>
        {
            if let Some(name) = name.name() {
                return MacroEffect::Constant(name.clone());
            }
        }
        _ => {}
    }
    let captures = Captures::of(matcher);
    if body.first().and_then(Part::word) == Some("impl") {
        return if implementations(body, &captures) {
            MacroEffect::Implementations
        } else {
            MacroEffect::Unknown
        };
    }
    expressions(body, &captures).map_or(MacroEffect::Unknown, MacroEffect::Expression)
}

/// Only a fixed impl header or a substitution of a single type or identifier is admitted.
/// Token-tree captures could end the header.
fn implementations(mut tokens: &[Part], captures: &Captures<'_>) -> bool {
    while let [keyword, rest @ ..] = tokens
        && keyword.word() == Some("impl")
    {
        tokens = rest;
        loop {
            tokens = match tokens {
                [body, rest @ ..] if body.group(Delimiter::Brace) => {
                    tokens = rest;
                    break;
                }
                [dollar, name, rest @ ..]
                    if dollar.is('$')
                        && (name.word() == Some("crate")
                            || captures.is(name, &["ident", "ty", "path"])) =>
                {
                    rest
                }
                [part, rest @ ..] if part.name().is_some() || part.is(':') => rest,
                _ => return false,
            };
        }
    }
    tokens.is_empty()
}

/// What stands before a token of an output of statements.
enum Before<'a> {
    /// The start, an operator or a keyword, after which `!` negates an expression.
    Operator,
    /// A keyword whose condition can bind names for its own block.
    Condition,
    /// The end of an operand.
    Operand,
    /// A name that no path or field access precedes.
    Name(&'a str),
}

/// The standard macros that an output of expression statements calls outside every group,
/// or `None` when it can declare a name. An item and a `let` statement start with a keyword,
/// an attribute or a macro call can add either, and a capture of a name or of tokens can
/// hold any keyword.
fn expressions(tokens: &[Part], captures: &Captures<'_>) -> Option<StandardMacros> {
    let mut calls = StandardMacros::NONE;
    let mut before = Before::Operator;
    let mut qualified = false;
    let mut rest = tokens;
    while let [part, after @ ..] = rest {
        rest = after;
        let follows = std::mem::take(&mut qualified);
        before = match part.kind {
            Kind::Group(Delimiter::None) | Kind::Punct('#') => return None,
            Kind::Group(_) | Kind::Literal | Kind::RawName => Before::Operand,
            Kind::Punct('$') => {
                let [name, after @ ..] = rest else {
                    return None;
                };
                rest = after;
                if name.word() != Some("crate") && !captures.is(name, &["expr", "literal", "block"])
                {
                    return None;
                }
                Before::Operand
            }
            Kind::Punct('!') if rest.first().is_some_and(|next| next.is('=')) => Before::Operator,
            Kind::Punct('!') => match before {
                Before::Operator | Before::Condition => Before::Operator,
                Before::Operand => return None,
                Before::Name(name) => {
                    let standard = StandardMacros::named(name);
                    if standard.is_empty() || !matches!(rest.first()?.kind, Kind::Group(_)) {
                        return None;
                    }
                    calls = calls.union(standard);
                    Before::Operand
                }
            },
            Kind::Punct(punct) => {
                qualified = matches!(punct, ':' | '.' | '\'');
                Before::Operator
            }
            Kind::Name => match part.text.as_str() {
                "let" if matches!(before, Before::Condition) => Before::Operator,
                "let" | "const" | "static" | "fn" | "struct" | "enum" | "union" | "trait"
                | "type" | "mod" | "use" | "extern" | "impl" | "macro" | "macro_rules" => {
                    return None;
                }
                "if" | "while" => Before::Condition,
                "match" | "return" | "in" | "else" | "break" | "for" | "move" | "as" | "mut" => {
                    Before::Operator
                }
                _ if follows => Before::Operand,
                name => Before::Name(name),
            },
        };
    }
    Some(calls)
}
