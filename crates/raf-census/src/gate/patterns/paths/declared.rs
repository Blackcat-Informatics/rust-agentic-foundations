// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! Receiver types that a declaration states: the type of a field or of a return value.
//!
//! The binding fixes the origin while its scopes are open. The declarations are read
//! only when a selected method is called on the value.

use purrdf_jsonschema::ecma::MatchLimits;
use raf_source::{
    CodeResolveError, Item, ItemId, Namespace, ResolveError, SourceAuthorityId, SymbolKind,
    Workspace,
};
use syn::ext::IdentExt;

use super::receivers::referenced;
use super::{Lookup, charge, first_party_nominal, path_text, query_error, segments};
use crate::Error;
use crate::syntax::inert_attributes_with;

/// Attributes that leave the written fields of a declaration unchanged.
const DECLARATION: &[&str] = &["cfg", "derive", "non_exhaustive", "repr"];

#[derive(Clone, Copy)]
pub(super) enum Origin {
    Nominal(ItemId),
    /// The return value of a function whose definition the call names.
    Returned(ItemId),
}

pub(super) struct Derivation {
    origin: Origin,
    fields: Vec<String>,
}

/// A type as its declaration writes it.
enum Written {
    Implementing,
    Path(String),
}

impl Derivation {
    pub(super) fn new(origin: Origin, fields: &[String]) -> Self {
        Self {
            origin,
            fields: fields.to_vec(),
        }
    }

    pub(super) fn project(&self, fields: &[String]) -> Self {
        Self {
            origin: self.origin,
            fields: [self.fields.as_slice(), fields].concat(),
        }
    }

    /// The bytes that a projection copies.
    pub(super) fn width(fields: &[String]) -> usize {
        fields
            .iter()
            .fold(1, |total: usize, field| total.saturating_add(field.len()))
    }

    pub(super) fn retained(&self) -> usize {
        Self::width(&self.fields)
    }

    /// Follow the declarations from the origin through each field.
    pub(super) fn nominal(
        &self,
        lookup: &Lookup<'_, '_>,
        workspace: &Workspace,
        limits: &mut MatchLimits,
    ) -> Result<Option<ItemId>, Error> {
        let mut reached = match self.origin {
            Origin::Nominal(id) => Some(id),
            Origin::Returned(function) => returned(lookup, workspace, function, limits)?,
        };
        for field in &self.fields {
            let Some(owner) = reached else {
                return Ok(None);
            };
            reached = field_type(lookup, workspace, owner, field, limits)?;
        }
        Ok(reached)
    }
}

/// Resolve the function that `Self::name` calls, through the name of the type itself.
pub(super) fn associated(
    lookup: &Lookup<'_, '_>,
    workspace: &Workspace,
    owner: ItemId,
    name: &str,
    limits: &mut MatchLimits,
) -> Result<Option<ItemId>, Error> {
    let Some(item) = workspace.item(owner) else {
        return Ok(None);
    };
    let path = format!("{}::{name}", item.name);
    charge(lookup.label, limits, units(path.len()))?;
    match lookup
        .code
        .resolve_from_item_at(owner, item.span.start_byte, &path, Namespace::Value)
    {
        Ok(resolution) => Ok(match resolution.sites.as_slice() {
            [id] => Some(*id),
            _ => None,
        }),
        Err(CodeResolveError::Resolve(
            ResolveError::NotFound(_)
            | ResolveError::Ambiguous(_)
            | ResolveError::Cyclic(_)
            | ResolveError::IndeterminateImport { .. },
        )) => Ok(None),
        Err(error) => Err(query_error(lookup.label, lookup.site, error)),
    }
}

/// Whether a call of the item yields the type that its signature writes.
pub(super) fn callable(item: &Item) -> bool {
    item.file.authority() == SourceAuthorityId::FIRST_PARTY
        && matches!(
            item.kind,
            SymbolKind::Fn | SymbolKind::InherentMethod | SymbolKind::TraitImplMethod
        )
}

fn returned(
    lookup: &Lookup<'_, '_>,
    workspace: &Workspace,
    function: ItemId,
    limits: &mut MatchLimits,
) -> Result<Option<ItemId>, Error> {
    let Some(item) = workspace.item(function).filter(|item| callable(item)) else {
        return Ok(None);
    };
    let Some(signature) = item.body.as_ref().and_then(|body| {
        workspace
            .source(&item.file)?
            .get(item.span.start_byte..body.start_byte)
    }) else {
        return Ok(None);
    };
    charge(lookup.label, limits, units(signature.len()))?;
    // The body cannot change the written return type, so an empty one stands for it.
    let text = format!("{signature}{{}}");
    let written = read(item, &text, |declaration| {
        let syn::Item::Fn(function) = declaration else {
            return Ok(None);
        };
        let syn::ReturnType::Type(_, ty) = &function.sig.output else {
            return Ok(None);
        };
        if function.sig.asyncness.is_some() || !inert_attributes_with(&function.attrs, &["cfg"]) {
            return Ok(None);
        }
        stated(ty, &function.sig.generics, lookup.label, limits)
    })?;
    match written {
        None => Ok(None),
        Some(Written::Implementing) => Ok(implementing(workspace, item)),
        Some(Written::Path(path)) => {
            // The parameters of an impl header can hide a type name of the module.
            if item.kind != SymbolKind::Fn {
                match lookup.code.require_unconditional_inherent_method(function) {
                    Ok(()) => {}
                    Err(CodeResolveError::MethodApplicability(_)) => return Ok(None),
                    Err(error) => return Err(query_error(lookup.label, lookup.site, error)),
                }
            }
            named(lookup, workspace, item, &path, limits)
        }
    }
}

fn implementing(workspace: &Workspace, method: &Item) -> Option<ItemId> {
    let blocks = workspace.impls_in(&method.file);
    let end = blocks.partition_point(|block| block.span.start_byte <= method.span.start_byte);
    // Indexed impl blocks do not nest: the blocks that reach past the method's start
    // are the reaches of the one that holds it.
    let block = blocks[..end]
        .iter()
        .rev()
        .take_while(|block| method.span.start_byte < block.span.end_byte)
        .find(|block| block.members.contains(&method.id))?;
    match block.self_items.as_slice() {
        [id] => Some(*id),
        _ => None,
    }
}

fn field_type(
    lookup: &Lookup<'_, '_>,
    workspace: &Workspace,
    owner: ItemId,
    field: &str,
    limits: &mut MatchLimits,
) -> Result<Option<ItemId>, Error> {
    let Some(item) = workspace.item(owner).filter(|item| {
        first_party_nominal(item) && matches!(item.kind, SymbolKind::Struct | SymbolKind::Union)
    }) else {
        return Ok(None);
    };
    let Some(text) = workspace
        .source(&item.file)
        .and_then(|source| source.get(item.span.start_byte..item.span.end_byte))
    else {
        return Ok(None);
    };
    charge(lookup.label, limits, units(text.len()))?;
    let written = read(item, text, |declaration| {
        let (attributes, generics, fields) = match declaration {
            syn::Item::Struct(item) => (&item.attrs, &item.generics, item.fields.iter()),
            syn::Item::Union(item) => (&item.attrs, &item.generics, item.fields.named.iter()),
            _ => return Ok(None),
        };
        if !inert_attributes_with(attributes, DECLARATION) {
            return Ok(None);
        }
        let mut declared = fields.enumerate().filter(|(index, declared)| {
            declared
                .ident
                .as_ref()
                .map_or_else(|| index.to_string() == field, |name| name.unraw() == field)
        });
        // Alternatives of one field under different configurations prove no type.
        let (Some((_, declared)), None) = (declared.next(), declared.next()) else {
            return Ok(None);
        };
        stated(&declared.ty, generics, lookup.label, limits)
    })?;
    match written {
        None => Ok(None),
        Some(Written::Implementing) => Ok(Some(owner)),
        Some(Written::Path(path)) => named(lookup, workspace, item, &path, limits),
    }
}

/// Read one declaration on the bounded parse worker. A macro body that is no
/// declaration by itself states no type.
fn read(
    item: &Item,
    text: &str,
    inspect: impl FnOnce(&syn::Item) -> Result<Option<Written>, Error> + Send,
) -> Result<Option<Written>, Error> {
    match raf_source::parse_source(&item.file, text, |file| match file.items.as_slice() {
        [declaration] => inspect(declaration),
        _ => Ok(None),
    }) {
        Ok(written) => written,
        Err(error) if matches!(error.kind, raf_source::LoadErrorKind::Syntax { .. }) => Ok(None),
        Err(error) => Err(error.into()),
    }
}

/// The nominal spelling of a written type below references, unless a parameter hides it.
fn stated(
    ty: &syn::Type,
    generics: &syn::Generics,
    label: &str,
    limits: &mut MatchLimits,
) -> Result<Option<Written>, Error> {
    let Some(path) = referenced(ty, label, limits)? else {
        return Ok(None);
    };
    if path.is_ident("Self") {
        return Ok(Some(Written::Implementing));
    }
    let parameter = path.leading_colon.is_none()
        && path.segments.first().is_some_and(|first| {
            generics
                .type_params()
                .any(|parameter| parameter.ident.unraw() == first.ident.unraw())
        });
    if parameter
        || path
            .segments
            .iter()
            .any(|segment| !segment.arguments.is_empty())
    {
        return Ok(None);
    }
    Ok(Some(Written::Path(path_text(
        &segments(path),
        path.leading_colon.is_some(),
    ))))
}

/// Resolve a written type in the module that holds its declaration.
fn named(
    lookup: &Lookup<'_, '_>,
    workspace: &Workspace,
    declaration: &Item,
    path: &str,
    limits: &mut MatchLimits,
) -> Result<Option<ItemId>, Error> {
    charge(lookup.label, limits, units(path.len()))?;
    let found = lookup
        .code
        .unconditional_type_from_item_at(declaration.id, declaration.span.start_byte, path, false)
        .map_err(|error| query_error(lookup.label, lookup.site, error))?;
    let Some(item) = found.and_then(|id| workspace.item(id)) else {
        return Ok(None);
    };
    let target = if item.kind == SymbolKind::TypeAlias
        && item.file.authority() == SourceAuthorityId::FIRST_PARTY
    {
        lookup.nominal_alias(item.id, limits)?
    } else {
        Some(item.id)
    };
    Ok(target.filter(|&id| workspace.item(id).is_some_and(first_party_nominal)))
}

fn units(bytes: usize) -> u64 {
    u64::try_from(bytes).unwrap_or(u64::MAX).saturating_add(1)
}
