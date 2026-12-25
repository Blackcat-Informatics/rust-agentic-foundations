// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! Shared Rust cfg predicate parsing and structural test classification.
//!
//! Structural loads keep every alternative and tag what implies test. Explicit
//! configured loads evaluate this same parsed grammar on the bounded parse worker.

use std::fmt;

use syn::ext::IdentExt as _;
use syn::parse::Parser as _;
use syn::punctuated::Punctuated;
use syn::{Expr, ExprLit, Lit, Meta, Token};

use crate::DeclaredCfg;

/// Whether the contents of a `cfg(...)` attribute imply a test build.
///
/// Use this inside a [`parse_source`](crate::parse_source) visitor with tokens
/// borrowed from the guarded syntax tree. Predicate parsing and classification
/// recurse within the depth and stack bounds established for that tree.
/// # Errors
/// Refuses malformed syntax or an invalid operator in a configuration predicate.
pub fn cfg_requires_test(tokens: &proc_macro2::TokenStream) -> Result<bool, String> {
    parse_predicate(tokens).map(|predicate| {
        predicate.known_for_test(false) == Some(false)
            && predicate.known_for_test(true) != Some(false)
    })
}

/// Whether the contents of a `cfg(...)` attribute hold under a declared cfg set.
///
/// A predicate that the set does not list is false, `feature` values included.
/// Use this inside a [`parse_source`](crate::parse_source) visitor, as
/// [`cfg_requires_test`] states.
/// # Errors
/// Refuses malformed syntax, an invalid operator and a qualified name.
pub fn cfg_selected(
    tokens: &proc_macro2::TokenStream,
    declared: &DeclaredCfg<'_>,
) -> Result<bool, String> {
    let meta = parse_meta
        .parse2(tokens.clone())
        .map_err(|error| error.to_string())?;
    Ok(CfgExpr::from_meta_configured(&meta)?.holds(declared))
}

/// The attributes that the contents of a `cfg_attr(...)` attribute apply under a
/// declared cfg set, in written order. The list is empty when the predicate is false.
///
/// Use this inside a [`parse_source`](crate::parse_source) visitor, as
/// [`cfg_requires_test`] states.
/// # Errors
/// Refuses malformed syntax, a missing predicate or comma, an invalid operator and a
/// qualified name.
pub fn cfg_attr_selected(
    tokens: &proc_macro2::TokenStream,
    declared: &DeclaredCfg<'_>,
) -> Result<Vec<Meta>, String> {
    let metas = parse_punctuated(tokens)?;
    if metas.len() == 1 && !metas.trailing_punct() {
        return Err("cfg_attr requires a comma after its predicate".to_owned());
    }
    let mut metas = metas.into_iter();
    let predicate = metas
        .next()
        .ok_or_else(|| "cfg_attr has no predicate".to_owned())?;
    if CfgExpr::from_meta_configured(&predicate)?.holds(declared) {
        Ok(metas.collect())
    } else {
        Ok(Vec::new())
    }
}

pub(crate) fn parse_predicate(tokens: &proc_macro2::TokenStream) -> Result<CfgExpr, String> {
    let meta = parse_meta
        .parse2(tokens.clone())
        .map_err(|error| error.to_string())?;
    CfgExpr::from_meta(&meta)
}

/// A parsed `cfg` predicate.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum CfgExpr {
    /// An unescaped boolean literal.
    Boolean(bool),
    /// `test`.
    Test,
    /// `not(..)`.
    Not(Box<CfgExpr>),
    /// `all(..)`.
    All(Vec<CfgExpr>),
    /// `any(..)`.
    Any(Vec<CfgExpr>),
    /// Any other name or `key = "value"` pair, kept as written.
    Other(String),
}

impl CfgExpr {
    /// Whether this condition applies a `cfg` guard that excludes shipping.
    /// The declaration remains possible in tests if the condition can be
    /// inactive or the applied guard can admit it there.
    pub(crate) fn cfg_attr_requires_test(&self, guard: &Self) -> bool {
        self.known_for_test(false) == Some(true)
            && guard.known_for_test(false) == Some(false)
            && (self.known_for_test(true) != Some(true)
                || guard.known_for_test(true) != Some(false))
    }

    /// The value under a complete declared set.
    fn holds(&self, declared: &DeclaredCfg<'_>) -> bool {
        match self {
            Self::Boolean(value) => *value,
            Self::Test => declared.lists("test"),
            Self::Not(predicate) => !predicate.holds(declared),
            Self::All(operands) => operands.iter().all(|operand| operand.holds(declared)),
            Self::Any(operands) => operands.iter().any(|operand| operand.holds(declared)),
            Self::Other(text) => declared.lists(text),
        }
    }

    /// A definite result after substituting the test flag alone.
    fn known_for_test(&self, enabled: bool) -> Option<bool> {
        match self {
            Self::Boolean(value) => Some(*value),
            Self::Test => Some(enabled),
            Self::Not(predicate) => predicate.known_for_test(enabled).map(|value| !value),
            Self::All(operands) => Self::known_junction(operands, enabled, true),
            Self::Any(operands) => Self::known_junction(operands, enabled, false),
            Self::Other(_) => None,
        }
    }

    fn known_junction(operands: &[Self], enabled: bool, identity: bool) -> Option<bool> {
        let mut known = Some(identity);
        for predicate in operands {
            match predicate.known_for_test(enabled) {
                Some(value) if value != identity => return Some(value),
                None => known = None,
                Some(_) => {}
            }
        }
        known
    }

    /// True when the predicate holds only in a test build.
    ///
    /// `test` does; `all(..)` does when any operand does; `any(..)` does when
    /// every operand does; `not(..)` and every other predicate do not.
    pub(crate) fn implies_test(&self) -> bool {
        match self {
            Self::Test => true,
            Self::Boolean(_) | Self::Not(_) | Self::Other(_) => false,
            Self::All(operands) => operands.iter().any(Self::implies_test),
            Self::Any(operands) => !operands.is_empty() && operands.iter().all(Self::implies_test),
        }
    }

    /// Read a predicate from the meta item inside `cfg(..)` or `cfg_attr(..)`.
    ///
    /// # Errors
    ///
    /// Returns a message when the predicate is not a name, a `key = "value"`
    /// pair, or `not`, `all` or `any` over predicates.
    pub(crate) fn from_meta(meta: &Meta) -> Result<Self, String> {
        Self::read_meta(meta, false)
    }

    /// Parse configured predicates, refusing qualified Rust paths.
    pub(crate) fn from_meta_configured(meta: &Meta) -> Result<Self, String> {
        Self::read_meta(meta, true)
    }

    fn read_meta(meta: &Meta, configured: bool) -> Result<Self, String> {
        let path = meta.path();
        if configured
            && (path.leading_colon.is_some()
                || path.segments.len() != 1
                || path
                    .segments
                    .iter()
                    .any(|segment| !segment.arguments.is_none()))
        {
            return Err("cfg names and operators must be unqualified identifiers".to_owned());
        }
        match meta {
            Meta::Path(path) => {
                if let Some(identifier) = path.get_ident() {
                    if identifier == "true" {
                        return Ok(Self::Boolean(true));
                    }
                    if identifier == "false" {
                        return Ok(Self::Boolean(false));
                    }
                }
                let name = path_text(path);
                if name == "test" {
                    Ok(Self::Test)
                } else {
                    Ok(Self::Other(name))
                }
            }
            Meta::NameValue(pair) => match &pair.value {
                Expr::Lit(ExprLit {
                    lit: Lit::Str(value),
                    ..
                }) => Ok(Self::Other(format!(
                    "{} = {:?}",
                    path_text(&pair.path),
                    value.value()
                ))),
                _ => Err(format!(
                    "the value of `{}` is not a string literal",
                    path_text(&pair.path)
                )),
            },
            Meta::List(list) => {
                let parser = |input: syn::parse::ParseStream<'_>| {
                    Punctuated::<Meta, Token![,]>::parse_terminated_with(input, parse_meta)
                };
                let operands = parser
                    .parse2(list.tokens.clone())
                    .map_err(|error| error.to_string())?
                    .iter()
                    .map(|meta| Self::read_meta(meta, configured))
                    .collect::<Result<Vec<_>, _>>()?;
                let name = path_text(&list.path);
                match (name.as_str(), operands.len()) {
                    ("not", 1) => {
                        let mut operands = operands;
                        match operands.pop() {
                            Some(only) => Ok(Self::Not(Box::new(only))),
                            None => Err("`not` needs one predicate".to_owned()),
                        }
                    }
                    ("not", _) => Err("`not` needs exactly one predicate".to_owned()),
                    ("all", _) => Ok(Self::All(operands)),
                    ("any", _) => Ok(Self::Any(operands)),
                    (other, _) => Err(format!("`{other}` is not a cfg operator")),
                }
            }
        }
    }
}

fn path_text(path: &syn::Path) -> String {
    path.segments
        .iter()
        .map(|segment| segment.ident.unraw().to_string())
        .collect::<Vec<_>>()
        .join("::")
}

/// The comma-separated meta items of a list's tokens.
///
/// # Errors
///
/// Returns the parser's message when the tokens are not meta items.
pub(crate) fn parse_list(tokens: &proc_macro2::TokenStream) -> Result<Vec<Meta>, String> {
    parse_punctuated(tokens).map(|list| list.into_iter().collect())
}

/// Parse a meta list while retaining its required or optional trailing comma.
pub(crate) fn parse_punctuated(
    tokens: &proc_macro2::TokenStream,
) -> Result<Punctuated<Meta, Token![,]>, String> {
    let parser = |input: syn::parse::ParseStream<'_>| {
        let mut list = Punctuated::new();
        if !input.is_empty() {
            list.push_value(parse_meta(input)?);
        }
        while !input.is_empty() {
            list.push_punct(input.parse::<Token![,]>()?);
            if input.is_empty() {
                break;
            }
            list.push_value(input.parse::<Meta>()?);
        }
        Ok(list)
    };
    parser
        .parse2(tokens.clone())
        .map_err(|error| error.to_string())
}

/// Parse a predicate atom using syn's boolean literal or ordinary meta grammar.
pub(crate) fn parse_meta(input: syn::parse::ParseStream<'_>) -> syn::Result<Meta> {
    if input.peek(syn::LitBool) {
        let literal: syn::LitBool = input.parse()?;
        let ident =
            proc_macro2::Ident::new(if literal.value { "true" } else { "false" }, literal.span());
        Ok(Meta::Path(ident.into()))
    } else {
        input.parse()
    }
}

impl fmt::Display for CfgExpr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let list = |f: &mut fmt::Formatter<'_>, name: &str, operands: &[Self]| {
            write!(f, "{name}(")?;
            for (index, operand) in operands.iter().enumerate() {
                if index > 0 {
                    f.write_str(", ")?;
                }
                write!(f, "{operand}")?;
            }
            f.write_str(")")
        };
        match self {
            Self::Boolean(value) => write!(f, "{value}"),
            Self::Test => f.write_str("test"),
            Self::Not(inner) => write!(f, "not({inner})"),
            Self::All(operands) => list(f, "all", operands),
            Self::Any(operands) => list(f, "any", operands),
            Self::Other(text) => f.write_str(text),
        }
    }
}
