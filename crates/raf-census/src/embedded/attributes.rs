// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! Attributes under the one declared configuration, without expansion.
//!
//! `cfg` and `cfg_attr` are decided first, as the compiler does, so code that the
//! configuration leaves out stays left out whatever else is written on it.

use std::mem::size_of;

use super::coordinates::Coordinates;
use super::resource::{Grant, Refusal};
use crate::configuration::TESTING;
use crate::syntax::item_attributes;
use syn::punctuated::Pair;
use syn::visit::Visit;

const UNEXPANDED: &str = "an attribute that is not expanded may change this code";

/// What the attributes of one piece of code decide about it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Presence {
    /// Compiled as written.
    Present,
    /// Removed by the declared configuration.
    LeftOut,
    /// An attribute that is not expanded can replace it.
    Unproved(&'static str),
}

impl Presence {
    pub(super) const fn and(self, other: Self) -> Self {
        match (self, other) {
            (Self::LeftOut, _) | (_, Self::LeftOut) => Self::LeftOut,
            (Self::Unproved(reason), _) => Self::Unproved(reason),
            (Self::Present, other) => other,
        }
    }

    /// Whether the code is present, where an unexpanded attribute has no local meaning.
    pub(super) const fn admitted(self) -> Result<bool, Refusal> {
        match self {
            Self::Present => Ok(true),
            Self::LeftOut => Ok(false),
            Self::Unproved(reason) => Err(Refusal::Unsupported(reason)),
        }
    }
}

/// Names that keep their item as written unless the source replaces them: macros of the
/// prelude, which an import replaces, and the tool [`RUSTFMT`].
pub(super) const REPLACEABLE: [&str; 4] = ["test", "global_allocator", "derive", RUSTFMT];

/// A tool, which any item or import of its name replaces.
pub(super) const RUSTFMT: &str = "rustfmt";

pub(super) fn is_rustfmt_skip(path: &syn::Path) -> bool {
    let mut path = path.segments.iter();
    matches!((path.next(), path.next(), path.next()), (Some(tool), Some(name), None)
        if tool.ident == RUSTFMT && name.ident == "skip")
}

/// These built-ins cannot add value declarations or select a different body. No declaration can
/// replace one, apart from the tool of `rustfmt::skip`.
/// The caller accounts for the path and its source spelling first.
pub(super) fn inert(meta: &syn::Meta, coordinates: &Coordinates<'_, '_>) -> Result<bool, Refusal> {
    for name in [
        "doc",
        "allow",
        "warn",
        "deny",
        "forbid",
        "expect",
        "inline",
        "cold",
        "must_use",
        "deprecated",
        "track_caller",
        "non_exhaustive",
        "repr",
        "no_mangle",
        "ignore",
        "should_panic",
        "target_feature",
        "macro_export",
        "link",
        "no_main",
        "recursion_limit",
    ] {
        coordinates.work(name.len())?;
        if meta.path().is_ident(name) {
            return Ok(true);
        }
    }
    coordinates.work("unsafe".len() + "rustfmt".len() + "skip".len())?;
    if is_rustfmt_skip(meta.path()) {
        return Ok(true);
    }
    Ok(meta.path().is_ident("unsafe") && coordinates.arguments(meta)? == Some("no_mangle"))
}

/// The storage of one parsed argument list, for each byte of its text and each level of
/// nesting. A token takes at least one byte; the parser copies the tokens of each nested
/// list into one buffer that grows by doubling, and keeps at most one attribute, one
/// predicate and one path segment for a token. A predicate name is copied and joined.
const PARSED_BYTE: usize = 3
    * (size_of::<proc_macro2::TokenTree>() * 2
        + size_of::<syn::Meta>() * 2
        + size_of::<syn::Expr>()
        + size_of::<syn::PathSegment>() * 2
        + 4 * size_of::<String>())
    + 8;

/// Admit the parse of one `cfg` or `cfg_attr` argument list before it starts.
fn admit<'meter>(
    list: &syn::MetaList,
    coordinates: &Coordinates<'_, 'meter>,
) -> Result<Grant<'meter>, Refusal> {
    let text = coordinates.delimited(&list.delimiter)?;
    coordinates.work(text.len())?;
    let levels = text
        .bytes()
        .filter(|byte| matches!(byte, b'(' | b'[' | b'{'))
        .count()
        + 1;
    let units = text
        .len()
        .checked_mul(levels)
        .ok_or(Refusal::Invariant("an attribute has no counted size"))?;
    // Each atom is compared with the declared set as well as parsed.
    coordinates.work(units.saturating_mul(TESTING.atoms().len().saturating_add(16)))?;
    let mut grant = Grant::new(coordinates.meter());
    // An empty list still allocates while it is parsed.
    grant.reserve_native(units.saturating_add(1).saturating_mul(PARSED_BYTE))?;
    Ok(grant)
}

const fn malformed() -> Refusal {
    Refusal::Unsupported("a conditional attribute has no predicate that can be decided")
}

/// Visit each attribute that the configuration applies, those inside `cfg_attr` included.
/// The result is false when a `cfg` leaves the code out.
pub(super) fn applied<'attrs>(
    attrs: impl IntoIterator<Item = &'attrs syn::Attribute>,
    coordinates: &Coordinates<'_, '_>,
    visit: &mut dyn FnMut(&syn::Meta, &syn::Attribute) -> Result<(), Refusal>,
) -> Result<bool, Refusal> {
    let mut present = true;
    for attr in attrs {
        present &= apply(&attr.meta, attr, coordinates, visit)?;
    }
    Ok(present)
}

fn apply(
    meta: &syn::Meta,
    written: &syn::Attribute,
    coordinates: &Coordinates<'_, '_>,
    visit: &mut dyn FnMut(&syn::Meta, &syn::Attribute) -> Result<(), Refusal>,
) -> Result<bool, Refusal> {
    coordinates.work(1)?;
    for segment in meta.path().segments.pairs().map(Pair::into_value) {
        // A documentation comment has a synthetic path.
        let span = coordinates.range(segment.ident.span())?;
        coordinates.work((span.end - span.start).max("cfg_attr".len()))?;
    }
    if meta.path().is_ident("cfg") {
        let list = meta.require_list().map_err(|_refused| malformed())?;
        let _grant = admit(list, coordinates)?;
        return raf_source::cfg_selected(&list.tokens, &TESTING).map_err(|_refused| malformed());
    }
    if meta.path().is_ident("cfg_attr") {
        let list = meta.require_list().map_err(|_refused| malformed())?;
        let grant = admit(list, coordinates)?;
        let metas = raf_source::cfg_attr_selected(&list.tokens, &TESTING)
            .map_err(|_refused| malformed())?;
        let mut present = true;
        for meta in &metas {
            present &= apply(meta, written, coordinates, visit)?;
        }
        drop(metas);
        drop(grant);
        return Ok(present);
    }
    visit(meta, written)?;
    Ok(true)
}

/// Whether an attribute keeps its code, from its path and whether its spelling is inert.
pub(super) type Keeps<'a> = &'a dyn Fn(&syn::Path, bool) -> Result<bool, Refusal>;

/// What a whole attribute list decides in a place that accepts no attribute macro.
pub(super) fn list<'attrs>(
    attrs: impl IntoIterator<Item = &'attrs syn::Attribute>,
    coordinates: &Coordinates<'_, '_>,
) -> Result<Presence, Refusal> {
    judged(attrs, coordinates, None)
}

/// [`list`] with another judge of what keeps its code.
pub(super) fn list_with<'attrs>(
    attrs: impl IntoIterator<Item = &'attrs syn::Attribute>,
    coordinates: &Coordinates<'_, '_>,
    keeps: Keeps<'_>,
) -> Result<Presence, Refusal> {
    judged(attrs, coordinates, Some(keeps))
}

/// Without a judge, an attribute keeps its code when its spelling is inert.
fn judged<'attrs>(
    attrs: impl IntoIterator<Item = &'attrs syn::Attribute>,
    coordinates: &Coordinates<'_, '_>,
    keeps: Option<Keeps<'_>>,
) -> Result<Presence, Refusal> {
    let mut unproved = Presence::Present;
    let present = applied(attrs, coordinates, &mut |meta, _| {
        let inert = inert(meta, coordinates)?;
        let kept = match keeps {
            Some(keeps) => keeps(meta.path(), inert)?,
            None => inert,
        };
        if !kept {
            unproved = unproved.and(Presence::Unproved(UNEXPANDED));
        }
        Ok(())
    })?;
    Ok(if present { unproved } else { Presence::LeftOut })
}

pub(super) fn generic(parameter: &syn::GenericParam) -> &[syn::Attribute] {
    match parameter {
        syn::GenericParam::Const(parameter) => &parameter.attrs,
        syn::GenericParam::Type(parameter) => &parameter.attrs,
        syn::GenericParam::Lifetime(parameter) => &parameter.attrs,
    }
}

pub(super) fn argument(argument: &syn::FnArg) -> &[syn::Attribute] {
    match argument {
        syn::FnArg::Typed(argument) => &argument.attrs,
        syn::FnArg::Receiver(receiver) => &receiver.attrs,
    }
}

/// A statement is removed as a whole. The parser keeps its attributes on the leftmost
/// operand, so `#[cfg(a)] x = y;` holds them on `x`.
pub(super) fn statement(
    statement: &syn::Stmt,
    coordinates: &Coordinates<'_, '_>,
) -> Result<Presence, Refusal> {
    match statement {
        syn::Stmt::Local(local) => list(&local.attrs, coordinates),
        syn::Stmt::Macro(mac) => list(&mac.attrs, coordinates),
        // The names of an item that is present are inventoried with its attributes.
        syn::Stmt::Item(item) => Ok(match list(item_attributes(item), coordinates)? {
            Presence::LeftOut => Presence::LeftOut,
            Presence::Present | Presence::Unproved(_) => Presence::Present,
        }),
        syn::Stmt::Expr(expression, _) => {
            let mut expression = expression;
            loop {
                coordinates.work(1)?;
                expression = match expression {
                    syn::Expr::Assign(node) => &node.left,
                    syn::Expr::Binary(node) => &node.left,
                    syn::Expr::Cast(node) => &node.expr,
                    _ => return self::expression(expression, coordinates),
                };
            }
        }
    }
}

pub(super) fn expression(
    node: &syn::Expr,
    coordinates: &Coordinates<'_, '_>,
) -> Result<Presence, Refusal> {
    let mut inspect = Direct::new(coordinates);
    syn::visit::visit_expr(&mut inspect, node);
    inspect.finish()
}

pub(super) fn pattern(
    node: &syn::Pat,
    coordinates: &Coordinates<'_, '_>,
    keeps: Keeps<'_>,
) -> Result<Presence, Refusal> {
    let mut inspect = Direct {
        keeps: Some(keeps),
        ..Direct::new(coordinates)
    };
    syn::visit::visit_pat(&mut inspect, node);
    inspect.finish()
}

pub(super) fn ty(node: &syn::Type, coordinates: &Coordinates<'_, '_>) -> Result<Presence, Refusal> {
    let mut inspect = Direct::new(coordinates);
    syn::visit::visit_type(&mut inspect, node);
    inspect.finish()
}

/// The attributes of one node. A child with attributes of its own is judged where the
/// collector reaches it; the children that it never reaches must be present as written.
struct Direct<'m, 'source> {
    coordinates: &'m Coordinates<'source, 'm>,
    keeps: Option<Keeps<'m>>,
    presence: Presence,
    failure: Option<Refusal>,
}

impl<'m, 'source> Direct<'m, 'source> {
    const fn new(coordinates: &'m Coordinates<'source, 'm>) -> Self {
        Self {
            coordinates,
            keeps: None,
            presence: Presence::Present,
            failure: None,
        }
    }

    fn finish(self) -> Result<Presence, Refusal> {
        self.failure.map_or(Ok(self.presence), Err)
    }

    fn judge(&mut self, attrs: &[syn::Attribute], child: bool) {
        if self.failure.is_some() || attrs.is_empty() {
            return;
        }
        match judged(attrs, self.coordinates, self.keeps) {
            Ok(Presence::LeftOut) if child => {
                self.presence = self.presence.and(Presence::Unproved(
                    "a conditional part of a type, a closure header or a pattern is not compared",
                ));
            }
            Ok(presence) => self.presence = self.presence.and(presence),
            Err(cause) => self.failure = Some(cause),
        }
    }
}

impl<'ast> Visit<'ast> for Direct<'_, '_> {
    fn visit_expr(&mut self, _: &'ast syn::Expr) {}
    fn visit_pat(&mut self, _: &'ast syn::Pat) {}
    fn visit_type(&mut self, _: &'ast syn::Type) {}
    fn visit_block(&mut self, _: &'ast syn::Block) {}
    fn visit_arm(&mut self, _: &'ast syn::Arm) {}
    fn visit_field_value(&mut self, _: &'ast syn::FieldValue) {}
    fn visit_field_pat(&mut self, _: &'ast syn::FieldPat) {}

    fn visit_lifetime_param(&mut self, node: &'ast syn::LifetimeParam) {
        self.judge(&node.attrs, true);
    }

    // The `..` of a struct pattern is no field, so the collector never reaches it.
    fn visit_pat_rest(&mut self, node: &'ast syn::PatRest) {
        self.judge(&node.attrs, true);
    }

    fn visit_named_arg(&mut self, node: &'ast syn::NamedArg) {
        self.judge(&node.attrs, true);
    }

    fn visit_fn_ptr_variadic(&mut self, node: &'ast syn::FnPtrVariadic) {
        self.judge(&node.attrs, true);
    }

    fn visit_attribute(&mut self, attr: &'ast syn::Attribute) {
        self.judge(std::slice::from_ref(attr), false);
    }
}
