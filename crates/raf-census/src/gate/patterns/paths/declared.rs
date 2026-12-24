// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! Receiver types that a declaration states: the type of a field or of a return value.
//!
//! The binding fixes the origin while its scopes are open. The declarations are read
//! only when a selected method is called on the value.

use std::collections::BTreeMap;
use std::collections::btree_map::Entry;

use purrdf_jsonschema::ecma::MatchLimits;
use raf_source::{
    CodeResolveError, ImplBlock, Item, ItemId, Namespace, ResolveError, SourceAuthorityId,
    SymbolKind, Workspace,
};
use syn::ext::IdentExt;

use super::receivers::referenced;
use super::{Lookup, PathOwner, charge, first_party_nominal, path_text, query_error, segments};
use crate::Error;
use crate::syntax::{inert_attributes, inert_attributes_with};

/// Attributes that leave a declaration and its written fields in every configuration.
const DECLARATION: &[&str] = &["derive", "non_exhaustive", "repr"];

/// The declarations that one pattern run has read. Each is parsed once.
#[derive(Default)]
pub(super) struct Declarations {
    fields: BTreeMap<ItemId, BTreeMap<String, Field>>,
    returns: BTreeMap<ItemId, Option<ItemId>>,
}

struct Field {
    scope: FieldScope,
    target: Target,
}

/// The type of a field, resolved the first time it is asked for.
enum Target {
    Written(Written),
    Resolved(Option<ItemId>),
}

/// Where a field can be named. A form that is not modeled reads as `Module`.
#[derive(Clone, Copy)]
enum FieldScope {
    Public,
    Crate,
    Parent,
    Module,
}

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
        declarations: &mut Declarations,
    ) -> Result<Option<ItemId>, Error> {
        let mut reached = match self.origin {
            Origin::Nominal(id) => Some(id),
            Origin::Returned(function) => {
                charge(lookup.label, limits, 1)?;
                if let Some(known) = declarations.returns.get(&function) {
                    *known
                } else {
                    let target = returned(lookup, workspace, function, limits)?;
                    declarations.returns.insert(function, target);
                    target
                }
            }
        };
        for field in &self.fields {
            let Some(owner) = reached else {
                return Ok(None);
            };
            reached = field_type(lookup, workspace, (owner, field), limits, declarations)?;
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
        Err(error) => undecided(lookup, error),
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
    // An absent function leaves its name to a glob import or to a trait.
    if item.kind != SymbolKind::Fn && !kept_block(lookup.label, workspace, item, limits)? {
        return Ok(None);
    }
    let written = read(item, &text, |declaration| {
        let syn::Item::Fn(function) = declaration else {
            return Ok(None);
        };
        let syn::ReturnType::Type(_, ty) = &function.sig.output else {
            return Ok(None);
        };
        if function.sig.asyncness.is_some() || !inert_attributes(&function.attrs) {
            return Ok(None);
        }
        stated(ty, &function.sig.generics, lookup.label, limits)
    })?;
    match written {
        None => Ok(None),
        Some(Written::Implementing) => implementing(
            workspace,
            workspace.impls_in(&item.file),
            item,
            lookup.label,
            limits,
        ),
        Some(Written::Path(path)) => {
            // The parameters of an impl header can hide a type name of the module.
            if item.kind != SymbolKind::Fn
                && let Err(error) = lookup.code.require_unconditional_inherent_method(function)
            {
                return undecided(lookup, error);
            }
            named(lookup, workspace, item, &path, limits)
        }
    }
}

/// Whether the impl block that holds the method is present as it is written.
fn kept_block(
    label: &str,
    workspace: &Workspace,
    method: &Item,
    limits: &mut MatchLimits,
) -> Result<bool, Error> {
    let blocks = workspace.impls_in(&method.file);
    let Some(block) = holding(workspace, blocks, method, label, limits)? else {
        return Ok(false);
    };
    let first = block.members.first().and_then(|&id| workspace.item(id));
    let Some(header) = first.and_then(|first| {
        workspace
            .source(&method.file)?
            .get(block.span.start_byte..first.span.start_byte)
    }) else {
        return Ok(false);
    };
    charge(label, limits, units(header.len()))?;
    // The text before the first member and a closing brace are the block without members.
    let text = format!("{header}}}");
    let kept = read(method, &text, |declaration| {
        Ok(match declaration {
            syn::Item::Impl(block) => Some(inert_attributes(&block.attrs)),
            _ => None,
        })
    })?;
    Ok(kept.unwrap_or_default())
}

/// The one nominal type of the block, among `blocks`, that holds the method.
///
/// The blocks are in source order, as are the members of each.
pub(super) fn implementing(
    workspace: &Workspace,
    blocks: &[ImplBlock],
    method: &Item,
    label: &str,
    limits: &mut MatchLimits,
) -> Result<Option<ItemId>, Error> {
    Ok(
        holding(workspace, blocks, method, label, limits)?.and_then(|block| {
            match block.self_items.as_slice() {
                [id] => Some(*id),
                _ => None,
            }
        }),
    )
}

fn holding<'a>(
    workspace: &Workspace,
    blocks: &'a [ImplBlock],
    method: &Item,
    label: &str,
    limits: &mut MatchLimits,
) -> Result<Option<&'a ImplBlock>, Error> {
    let start = method.span.start_byte;
    let end = blocks.partition_point(|block| block.span.start_byte <= start);
    // Indexed impl blocks do not nest: the last ones that start before the method
    // are the reaches of the one that holds it.
    for block in blocks[..end]
        .iter()
        .rev()
        .take_while(|block| start < block.span.end_byte)
    {
        charge(
            label,
            limits,
            u64::from(block.members.len().bit_width()) + 1,
        )?;
        let begins = |id: ItemId| workspace.item(id).map_or(0, |item| item.span.start_byte);
        let first = block.members.partition_point(|&id| begins(id) < start);
        if block.members[first..]
            .iter()
            .take_while(|&&id| begins(id) == start)
            .any(|&id| id == method.id)
        {
            return Ok(Some(block));
        }
    }
    Ok(None)
}

fn field_type(
    lookup: &Lookup<'_, '_>,
    workspace: &Workspace,
    (owner, name): (ItemId, &str),
    limits: &mut MatchLimits,
    declarations: &mut Declarations,
) -> Result<Option<ItemId>, Error> {
    let Some(item) = workspace.item(owner) else {
        return Ok(None);
    };
    charge(lookup.label, limits, units(name.len()))?;
    let fields = match declarations.fields.entry(owner) {
        Entry::Occupied(known) => known.into_mut(),
        Entry::Vacant(slot) => slot.insert(fields(lookup.label, workspace, item, limits)?),
    };
    let Some(field) = fields.get_mut(name) else {
        return Ok(None);
    };
    // A field that the call cannot name is skipped for one behind a dereference.
    if !visible(lookup, item, field.scope)? {
        return Ok(None);
    }
    let target = match &field.target {
        Target::Resolved(known) => return Ok(*known),
        Target::Written(Written::Implementing) => Some(owner),
        Target::Written(Written::Path(path)) => named(lookup, workspace, item, path, limits)?,
    };
    field.target = Target::Resolved(target);
    Ok(target)
}

/// The fields of a declaration whose place and type hold in every configuration.
fn fields(
    label: &str,
    workspace: &Workspace,
    item: &Item,
    limits: &mut MatchLimits,
) -> Result<BTreeMap<String, Field>, Error> {
    if !first_party_nominal(item) || !matches!(item.kind, SymbolKind::Struct | SymbolKind::Union) {
        return Ok(BTreeMap::new());
    }
    let Some(text) = workspace
        .source(&item.file)
        .and_then(|source| source.get(item.span.start_byte..item.span.end_byte))
    else {
        return Ok(BTreeMap::new());
    };
    charge(label, limits, units(text.len()))?;
    let read = read(item, text, |declaration| {
        let (attributes, generics, declared) = match declaration {
            syn::Item::Struct(item) => (&item.attrs, &item.generics, item.fields.iter()),
            syn::Item::Union(item) => (&item.attrs, &item.generics, item.fields.named.iter()),
            _ => return Ok(None),
        };
        if !inert_attributes_with(attributes, DECLARATION) {
            return Ok(None);
        }
        let mut fields = BTreeMap::new();
        for (index, field) in declared.enumerate() {
            let conditional = field.attrs.iter().any(|attribute| {
                attribute.path().is_ident("cfg") || attribute.path().is_ident("cfg_attr")
            });
            if conditional {
                // An absent field moves the later places of a tuple. An absent named
                // field leaves its name to a type behind a dereference.
                if field.ident.is_none() {
                    break;
                }
                continue;
            }
            let Some(written) = stated(&field.ty, generics, label, limits)? else {
                continue;
            };
            let name = field
                .ident
                .as_ref()
                .map_or_else(|| index.to_string(), |name| name.unraw().to_string());
            let scope = match &field.vis {
                syn::Visibility::Public(_) => FieldScope::Public,
                syn::Visibility::Restricted(vis) if vis.path.is_ident("crate") => FieldScope::Crate,
                syn::Visibility::Restricted(vis) if vis.path.is_ident("super") => {
                    FieldScope::Parent
                }
                _ => FieldScope::Module,
            };
            fields.insert(
                name,
                Field {
                    scope,
                    target: Target::Written(written),
                },
            );
        }
        Ok(Some(fields))
    })?;
    Ok(read.unwrap_or_default())
}

fn visible(lookup: &Lookup<'_, '_>, declaration: &Item, scope: FieldScope) -> Result<bool, Error> {
    let PathOwner::Item(owner) = lookup.owner else {
        return Ok(false);
    };
    if matches!(scope, FieldScope::Public) {
        return Ok(true);
    }
    let module = |id, byte| {
        lookup
            .code
            .reading_module(id, byte)
            .map_err(|error| query_error(lookup.label, lookup.site, error))
    };
    let shares_crate = lookup
        .receiver_workspace
        .and_then(|workspace| workspace.item(owner))
        .is_some_and(|item| item.target == declaration.target);
    if !shares_crate || matches!(scope, FieldScope::Crate) {
        return Ok(shares_crate);
    }
    let home = module(declaration.id, declaration.span.start_byte)?;
    let home = if matches!(scope, FieldScope::Parent) {
        home.rsplit_once("::").map_or(home, |(parent, _)| parent)
    } else {
        home
    };
    Ok(module(owner, lookup.site.byte)?
        .strip_prefix(home)
        .is_some_and(|below| below.is_empty() || below.starts_with("::")))
}

/// A route that Source cannot decide supplies no type; a resource refusal stays one.
fn undecided<T>(lookup: &Lookup<'_, '_>, error: CodeResolveError) -> Result<Option<T>, Error> {
    if answers_nothing(&error) {
        Ok(None)
    } else {
        Err(query_error(lookup.label, lookup.site, error))
    }
}

/// Whether the error says that the source decides no single type.
pub(super) fn answers_nothing(error: &CodeResolveError) -> bool {
    matches!(
        error,
        CodeResolveError::AliasMember { .. }
            | CodeResolveError::MethodApplicability(_)
            | CodeResolveError::MacroDefinition(_)
            | CodeResolveError::MissingContext(_)
            | CodeResolveError::Resolve(
                ResolveError::NotFound(_)
                    | ResolveError::Ambiguous(_)
                    | ResolveError::Cyclic(_)
                    | ResolveError::IndeterminateImport { .. }
                    | ResolveError::UnresolvedGlob { .. }
                    | ResolveError::UnresolvedSelf(_)
                    | ResolveError::Invalid(_)
            )
    )
}

/// Read one declaration on the bounded parse worker. A macro body that is no
/// declaration by itself states no type.
fn read<T: Send>(
    item: &Item,
    text: &str,
    inspect: impl FnOnce(&syn::Item) -> Result<Option<T>, Error> + Send,
) -> Result<Option<T>, Error> {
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
    let found = match lookup.code.unconditional_type_from_item_at(
        declaration.id,
        declaration.span.start_byte,
        path,
        false,
    ) {
        Ok(found) => found,
        Err(error) => return undecided(lookup, error),
    };
    let Some(item) = found.and_then(|id| workspace.item(id)) else {
        return Ok(None);
    };
    let target = if item.kind == SymbolKind::TypeAlias
        && item.file.authority() == SourceAuthorityId::FIRST_PARTY
    {
        match lookup.code.unconditional_nominal_alias(item.id) {
            Ok((target, usage)) => {
                charge(lookup.label, limits, units(usage.work))?;
                target
            }
            Err(error) => return undecided(lookup, error),
        }
    } else {
        Some(item.id)
    };
    Ok(target.filter(|&id| workspace.item(id).is_some_and(first_party_nominal)))
}

fn units(bytes: usize) -> u64 {
    u64::try_from(bytes).unwrap_or(u64::MAX).saturating_add(1)
}
