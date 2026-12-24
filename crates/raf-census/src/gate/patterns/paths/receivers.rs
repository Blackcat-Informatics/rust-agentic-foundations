// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! Written receiver proofs retained in the binding's lexical frame.

use std::cell::RefCell;

use purrdf_jsonschema::ecma::MatchLimits;
use purrdf_lex::allocation::{Memory, Resident, Shared, StorageError};
use raf_source::{
    CodeResolveError, FieldShape, ImplBlock, Item, ItemId, Namespace, SourceAuthorityId,
    SymbolKind, Workspace,
};
use syn::ext::IdentExt;
use syn::spanned::Spanned;

use super::declared::{self, Declarations, Derivation, Origin};
use super::{
    Compiled, Lookup, OwnerCache, PathOwner, Role, Scopes, Site, charge, first_party_nominal,
    indexed_definitions,
};
use crate::Error;

#[derive(Default)]
pub(super) struct ReceiverBinding(Vec<ReceiverReach>);

struct ReceiverReach {
    owner: ItemId,
    proof: ReceiverProof,
}

#[derive(Clone)]
enum ReceiverProof {
    Nominal(ItemId),
    // Declarations state the type; they are read when a selected method is called.
    Derived(Shared<Derivation>),
    // A propagated refusal remains shared with the source binding until an
    // admitted method token reports it on this exact reach.
    Refused(Shared<RefCell<Option<Box<CodeResolveError>>>>),
}

#[derive(Clone, Copy)]
pub(super) enum ReceiverPath<'a> {
    Written(&'a syn::Path),
    Braced(&'a syn::Path),
    /// A call of a tuple constructor or a function.
    Call(&'a syn::Path),
    Value(&'a syn::Path),
    /// A field below a local value.
    Field(&'a syn::Expr),
    /// The `self` parameter of a method, whose type its impl block states.
    Method(proc_macro2::Span),
}

impl ReceiverProof {
    fn project(
        &self,
        fields: &[String],
        label: &str,
        limits: &mut MatchLimits,
    ) -> Result<Option<Self>, Error> {
        if fields.is_empty() {
            return Ok(Some(self.clone()));
        }
        let copied = Derivation::width(fields);
        let derivation = match self {
            Self::Nominal(id) => {
                charge(label, limits, copied.try_into().unwrap_or(u64::MAX))?;
                Derivation::new(Origin::Nominal(*id), fields)
            }
            Self::Derived(base) => {
                let copied = copied.saturating_add(base.retained());
                charge(label, limits, copied.try_into().unwrap_or(u64::MAX))?;
                base.project(fields)
            }
            // An undecided type has no fields to read. An exhausted resource could hide
            // one, so its refusal stays with the field.
            Self::Refused(source) => {
                let undecided = source
                    .borrow()
                    .as_deref()
                    .is_some_and(declared::answers_nothing);
                return Ok((!undecided).then(|| self.clone()));
            }
        };
        derived(derivation).map(Some)
    }
}

impl<'a> ReceiverPath<'a> {
    fn path(self) -> Option<&'a syn::Path> {
        match self {
            Self::Written(path) | Self::Braced(path) | Self::Call(path) | Self::Value(path) => {
                Some(path)
            }
            Self::Method(_) | Self::Field(_) => None,
        }
    }

    fn span(self) -> proc_macro2::Span {
        match self {
            Self::Method(span) => span,
            Self::Field(field) => field.span(),
            Self::Written(path) | Self::Braced(path) | Self::Call(path) | Self::Value(path) => {
                path.span()
            }
        }
    }

    /// Whether the enclosing impl block, not a path lookup, names the type.
    fn implementing(self) -> bool {
        matches!(self, Self::Method(_)) || self.path().is_some_and(|path| path.is_ident("Self"))
    }

    pub(super) fn namespace(self) -> Namespace {
        match self {
            Self::Written(_) | Self::Braced(_) | Self::Method(_) => Namespace::Type,
            Self::Call(_) | Self::Value(_) | Self::Field(_) => Namespace::Value,
        }
    }

    fn admits(self, item: &Item) -> bool {
        if !first_party_nominal(item) {
            return false;
        }
        let shape = match self {
            Self::Written(_) | Self::Method(_) => return true,
            Self::Braced(_) => FieldShape::Named,
            Self::Call(_) => FieldShape::Tuple,
            Self::Value(_) => FieldShape::Unit,
            Self::Field(_) => return false,
        };
        item.kind == SymbolKind::Struct && item.shape == Some(shape)
    }
}

impl ReceiverBinding {
    pub(super) fn states(&self) -> usize {
        self.0.capacity() + 1
    }

    pub(super) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The proofs of a field chain below this value.
    pub(super) fn project(
        &self,
        fields: &[String],
        label: &str,
        limits: &mut MatchLimits,
    ) -> Result<Self, Error> {
        let mut reaches = Vec::new();
        Memory::new(&mut Resident)
            .reserve(&mut reaches, self.0.len())
            .map_err(|source| Error::PatternIndexStorage { source })?;
        for reach in &self.0 {
            if let Some(proof) = reach.proof.project(fields, label, limits)? {
                reaches.push(ReceiverReach {
                    owner: reach.owner,
                    proof,
                });
            }
        }
        Ok(Self(reaches))
    }

    pub(super) fn prove<'w>(
        identifier: &syn::Ident,
        receiver: ReceiverPath<'_>,
        label: &str,
        context: (
            (&'w Workspace, &[ImplBlock]),
            &raf_source::CodeResolver<'_>,
            &Scopes,
        ),
        location: (&raf_source::SourceFile, &mut OwnerCache<'w>),
        limits: &mut MatchLimits,
    ) -> Result<Self, Error> {
        let ((workspace, blocks), code, scopes) = context;
        let (file, cache) = location;
        let span = receiver.span();
        let owners = cache.get(workspace, file, span.byte_range().start, limits)?;
        scopes.admit_receiver(label, owners.len().saturating_add(1), limits)?;
        let mut reaches = Vec::new();
        Memory::new(&mut Resident)
            .reserve(&mut reaches, owners.len())
            .map_err(|source| Error::PatternIndexStorage { source })?;
        scopes.admit_receiver(label, reaches.capacity().saturating_add(1), limits)?;
        let site = Site::at(file, span, Role::ReceiverType, receiver.namespace(), false);
        let place = match receiver {
            ReceiverPath::Value(path) => path
                .get_ident()
                .map(|name| (name.unraw().to_string(), Vec::new())),
            ReceiverPath::Field(field) => place(field, label, limits)?,
            _ => None,
        };
        let local = match place {
            Some((name, fields)) => scopes
                .written_receiver(&name, label, limits)?
                .map(|(frame, binding)| ([name], fields, frame, binding)),
            None => None,
        };
        let work = span
            .byte_range()
            .len()
            .saturating_add(identifier.to_string().len())
            .saturating_add(
                local
                    .as_ref()
                    .map_or(0, |(_, _, _, binding)| binding.0.len()),
            );
        for owner in owners {
            charge(label, limits, work.try_into().unwrap_or(u64::MAX))?;
            let lookup = Lookup {
                code,
                owner: PathOwner::Item(owner.id),
                site: &site,
                label,
                visibility: None,
                receiver_workspace: Some(workspace),
                enum_impl: None,
            };
            let proof = match scopes.with_receiver_lookup(|| {
                if let Some((name, fields, frame, binding)) = &local
                    && let Some(reach) = binding.0.iter().find(|reach| reach.owner == owner.id)
                    && lookup.receiver_reaches_binding(scopes, name, *frame, limits)?
                {
                    return reach.proof.project(fields, label, limits);
                }
                if matches!(receiver, ReceiverPath::Field(_)) {
                    return Ok(None);
                }
                // A nearer import can resolve to a unit constructor on this reach.
                nominal(&lookup, scopes, receiver, (workspace, blocks), limits)
            }) {
                Ok(Some(proof)) => proof,
                Ok(None) => continue,
                Err(Error::CodePath { source, .. }) => {
                    let Ok(refusal) = Shared::try_new(RefCell::new(Some(source))) else {
                        return Err(Error::PatternIndexStorage {
                            source: StorageError::AllocationFailed,
                        });
                    };
                    ReceiverProof::Refused(refusal)
                }
                Err(error) => return Err(error),
            };
            reaches.push(ReceiverReach {
                owner: owner.id,
                proof,
            });
        }
        Ok(Self(reaches))
    }

    #[expect(
        clippy::expect_used,
        reason = "the first admitted receiver refusal takes the stored cause and immediately ends the scan"
    )]
    pub(super) fn matching_owners(
        &self,
        pattern: &Compiled<'_>,
        context: (
            &Workspace,
            &raf_source::CodeResolver<'_>,
            Option<&crate::FileCtx>,
        ),
        binding: (&Scopes, usize, &[String]),
        site: &Site<'_>,
        owners: &[&Item],
        (limits, declarations): (&mut MatchLimits, &mut Declarations),
    ) -> Result<Vec<ItemId>, Error> {
        let Some(types) = pattern.sites.get(&Namespace::Type) else {
            return Ok(Vec::new());
        };
        let label = pattern.pattern.id.as_str();
        let work = self.0.len().saturating_mul(
            owners
                .len()
                .saturating_add(types.len().bit_width() as usize + 1),
        );
        charge(label, limits, work.try_into().unwrap_or(u64::MAX))?;
        let (workspace, code, file_context) = context;
        let (scopes, binding_frame, name) = binding;
        let mut matched = Vec::new();
        for reach in &self.0 {
            if !owners.iter().any(|owner| owner.id == reach.owner)
                || matches!(reach.proof, ReceiverProof::Nominal(id) if !types.contains(&id))
            {
                continue;
            }
            let lookup = Lookup {
                code,
                owner: PathOwner::Item(reach.owner),
                site,
                label,
                visibility: None,
                receiver_workspace: Some(workspace),
                enum_impl: None,
            };
            if !lookup.receiver_reaches_binding(scopes, name, binding_frame, limits)? {
                continue;
            }
            let refusal = match &reach.proof {
                ReceiverProof::Nominal(_) => {
                    matched.push(reach.owner);
                    continue;
                }
                ReceiverProof::Derived(derivation) => {
                    match derivation.nominal(&lookup, workspace, limits, declarations) {
                        Ok(id) => {
                            if id.is_some_and(|id| types.contains(&id)) {
                                matched.push(reach.owner);
                            }
                            continue;
                        }
                        Err(error @ Error::CodePath { .. }) => Err(error),
                        Err(error) => return Err(error),
                    }
                }
                ReceiverProof::Refused(source) => Ok(source),
            };
            if crate::gate::evaluate::in_scope(
                pattern.pattern,
                (&site.file.path, site.byte, site.line),
                Some(std::slice::from_ref(&reach.owner)),
                (workspace, code),
                file_context,
                limits,
            )? {
                let source = refusal?
                    .borrow_mut()
                    .take()
                    .expect("INVARIANT: the first admitted receiver refusal ends the scan");
                return Err(Error::CodePath {
                    pattern: label.to_owned(),
                    file: site.file.path.to_string(),
                    line: site.line,
                    source,
                });
            }
        }
        Ok(matched)
    }
}

fn nominal(
    lookup: &Lookup<'_, '_>,
    scopes: &Scopes,
    receiver: ReceiverPath<'_>,
    (workspace, blocks): (&Workspace, &[ImplBlock]),
    limits: &mut MatchLimits,
) -> Result<Option<ReceiverProof>, Error> {
    let admitted = |id: Option<ItemId>| {
        id.filter(|&id| workspace.item(id).is_some_and(|item| receiver.admits(item)))
            .map(ReceiverProof::Nominal)
    };
    if receiver.implementing() {
        return implementing_type(lookup, workspace, blocks, limits).map(admitted);
    }
    let Some(path) = receiver.path() else {
        return Ok(None);
    };
    if let ReceiverPath::Call(path) = receiver
        && path.leading_colon.is_none()
        && let [implementing, function] = [path.segments.first(), path.segments.last()]
        && path.segments.len() == 2
        && implementing.is_some_and(|segment| segment.ident == "Self")
        && let Some(function) = function
    {
        let Some(owner) = implementing_type(lookup, workspace, blocks, limits)? else {
            return Ok(None);
        };
        let name = function.ident.unraw().to_string();
        return match declared::associated(lookup, workspace, owner, &name, limits)? {
            Some(id) => returned(workspace, id),
            None => Ok(None),
        };
    }
    let sites = indexed_definitions(lookup, scopes, path, limits)?;
    let [id] = sites.as_slice() else {
        return Ok(None);
    };
    let Some(item) = workspace.item(*id) else {
        return Ok(None);
    };
    if receiver.admits(item) {
        return Ok(Some(ReceiverProof::Nominal(*id)));
    }
    if matches!(receiver, ReceiverPath::Call(_)) {
        return returned(workspace, *id);
    }
    if receiver.namespace() == Namespace::Type
        && item.kind == SymbolKind::TypeAlias
        && item.file.authority() == SourceAuthorityId::FIRST_PARTY
    {
        return lookup.nominal_alias(*id, limits).map(admitted);
    }
    Ok(None)
}

/// The value of a call whose definition writes its return type.
fn returned(workspace: &Workspace, function: ItemId) -> Result<Option<ReceiverProof>, Error> {
    if !workspace.item(function).is_some_and(declared::callable) {
        return Ok(None);
    }
    derived(Derivation::new(Origin::Returned(function), &[])).map(Some)
}

fn derived(derivation: Derivation) -> Result<ReceiverProof, Error> {
    let Ok(derivation) = Shared::try_new(derivation) else {
        return Err(Error::PatternIndexStorage {
            source: StorageError::AllocationFailed,
        });
    };
    Ok(ReceiverProof::Derived(derivation))
}

/// The one nominal type of the enclosing impl block, taken in the reach of its method.
///
/// `blocks` holds the reaches of the innermost impl block alone. A trait, or a block
/// in a function body, which the index does not hold, supplies none.
fn implementing_type(
    lookup: &Lookup<'_, '_>,
    workspace: &Workspace,
    blocks: &[ImplBlock],
    limits: &mut MatchLimits,
) -> Result<Option<ItemId>, Error> {
    let PathOwner::Item(owner) = lookup.owner else {
        return Ok(None);
    };
    let Some(method) = workspace.item(owner) else {
        return Ok(None);
    };
    declared::implementing(workspace, blocks, method, lookup.label, limits)
}

/// The path of a written type below any references: a method call reaches the methods
/// of `T` through `&T` and `&mut T`.
pub(super) fn referenced<'a>(
    mut ty: &'a syn::Type,
    label: &str,
    limits: &mut MatchLimits,
) -> Result<Option<&'a syn::Path>, Error> {
    loop {
        ty = match ty {
            syn::Type::Reference(reference) => &reference.elem,
            syn::Type::Paren(wrapper) => &wrapper.elem,
            syn::Type::Group(wrapper) => &wrapper.elem,
            syn::Type::Path(path) if path.qself.is_none() => return Ok(Some(&path.path)),
            _ => return Ok(None),
        };
        charge(label, limits, 1)?;
    }
}

/// The proof of a `self` parameter whose type is `Self` or a reference to it.
pub(super) fn method<'a>(
    receiver: &syn::Receiver,
    label: &str,
    limits: &mut MatchLimits,
) -> Result<Option<ReceiverPath<'a>>, Error> {
    let stated = match &receiver.kind {
        syn::ReceiverKind::Value | syn::ReceiverKind::Reference(..) => true,
        syn::ReceiverKind::Typed(_, ty) => {
            referenced(ty, label, limits)?.is_some_and(|path| path.is_ident("Self"))
        }
        _ => false,
    };
    Ok((stated && crate::syntax::inert_attributes(&receiver.attrs))
        .then_some(ReceiverPath::Method(receiver.self_token.span)))
}

pub(super) fn binding<'a>(
    pattern: &'a syn::Pat,
    ty: Option<&'a syn::Type>,
    initializer: Option<&'a syn::Expr>,
    label: &str,
    limits: &mut MatchLimits,
) -> Result<Option<(&'a syn::Ident, ReceiverPath<'a>)>, Error> {
    let (pattern, ty) = match (pattern, ty) {
        (syn::Pat::Type(typed), None) => (&*typed.pat, Some(&*typed.ty)),
        (pattern, ty) => (pattern, ty),
    };
    let syn::Pat::Ident(identifier) = pattern else {
        return Ok(None);
    };
    if identifier.by_ref.is_some() || identifier.subpat.is_some() {
        return Ok(None);
    }
    let receiver = match (ty, initializer) {
        (Some(ty), _) => referenced(ty, label, limits)?.map(ReceiverPath::Written),
        (None, Some(initializer)) => inferred(initializer, label, limits)?,
        (None, None) => None,
    };
    let Some(receiver) = receiver else {
        return Ok(None);
    };
    Ok(receiver
        .path()
        .is_none_or(|path| {
            path.segments
                .iter()
                .all(|segment| segment.arguments.is_empty())
        })
        .then_some((&identifier.ident, receiver)))
}

fn inferred<'a>(
    initializer: &'a syn::Expr,
    label: &str,
    limits: &mut MatchLimits,
) -> Result<Option<ReceiverPath<'a>>, Error> {
    use crate::syntax::inert_attributes;

    let Some(initializer) = unreferenced(initializer, label, limits)? else {
        return Ok(None);
    };
    let (path, proof) = match initializer {
        syn::Expr::Struct(expr) if expr.qself.is_none() && inert_attributes(&expr.attrs) => {
            return Ok(Some(ReceiverPath::Braced(&expr.path)));
        }
        syn::Expr::Call(call) if inert_attributes(&call.attrs) => {
            let Some(syn::Expr::Path(callee)) = unparenthesized(&call.func, label, limits)? else {
                return Ok(None);
            };
            (callee, ReceiverPath::Call(&callee.path))
        }
        syn::Expr::Field(_) => return Ok(Some(ReceiverPath::Field(initializer))),
        syn::Expr::Path(path) => (path, ReceiverPath::Value(&path.path)),
        _ => return Ok(None),
    };
    Ok((path.qself.is_none() && inert_attributes(&path.attrs)).then_some(proof))
}

/// The local name and the field chain that a receiver expression reads.
pub(super) fn place(
    receiver: &syn::Expr,
    label: &str,
    limits: &mut MatchLimits,
) -> Result<Option<(String, Vec<String>)>, Error> {
    let mut fields = Vec::new();
    let mut expression = receiver;
    loop {
        let Some(inner) = unreferenced(expression, label, limits)? else {
            return Ok(None);
        };
        match inner {
            syn::Expr::Field(field) if crate::syntax::inert_attributes(&field.attrs) => {
                let name = match &field.member {
                    syn::Member::Named(name) => name.unraw().to_string(),
                    syn::Member::Unnamed(index) => index.index.to_string(),
                };
                charge(
                    label,
                    limits,
                    name.len().saturating_add(1).try_into().unwrap_or(u64::MAX),
                )?;
                fields.push(name);
                expression = &field.base;
            }
            syn::Expr::Path(path)
                if path.qself.is_none()
                    && (std::ptr::eq(inner, receiver)
                        || crate::syntax::inert_attributes(&path.attrs)) =>
            {
                fields.reverse();
                return Ok(path
                    .path
                    .get_ident()
                    .map(|name| (name.unraw().to_string(), fields)));
            }
            _ => return Ok(None),
        }
    }
}

/// An expression below parentheses and borrows. Field access and method calls reach
/// the same declarations through a reference.
fn unreferenced<'a>(
    mut expression: &'a syn::Expr,
    label: &str,
    limits: &mut MatchLimits,
) -> Result<Option<&'a syn::Expr>, Error> {
    loop {
        let Some(inner) = unparenthesized(expression, label, limits)? else {
            return Ok(None);
        };
        let syn::Expr::Reference(reference) = inner else {
            return Ok(Some(inner));
        };
        charge(label, limits, 1)?;
        if !crate::syntax::inert_attributes(&reference.attrs) {
            return Ok(None);
        }
        expression = &reference.expr;
    }
}

fn unparenthesized<'a>(
    mut expression: &'a syn::Expr,
    label: &str,
    limits: &mut MatchLimits,
) -> Result<Option<&'a syn::Expr>, Error> {
    while let syn::Expr::Paren(wrapper) = expression {
        charge(label, limits, 1)?;
        if !crate::syntax::inert_attributes(&wrapper.attrs) {
            return Ok(None);
        }
        expression = &wrapper.expr;
    }
    Ok(Some(expression))
}

#[cfg(test)]
mod tests {
    use std::cell::RefCell;

    use purrdf_jsonschema::ecma::MatchLimits;
    use purrdf_lex::allocation::Shared;
    use raf_source::{Budget, CodeResolveError, RelPath, ResolveError};

    use super::ReceiverProof;

    /// A field below a value whose lookup ran out of a resource still refuses, and a
    /// field below a value of an undecided type has no proof.
    #[test]
    #[expect(
        clippy::expect_used,
        reason = "a failed prerequisite must fail this test at the point of use"
    )]
    fn a_field_keeps_a_resource_refusal_and_drops_an_undecided_type() {
        let exhausted = ResolveError::Budget {
            budget: Budget::Work,
            limit: 1,
            file: RelPath::new("src/lib.rs").expect("path"),
            line: None,
        };
        for (cause, kept) in [
            (exhausted, true),
            (ResolveError::NotFound("demo::Gone".into()), false),
        ] {
            let source = Box::new(CodeResolveError::Resolve(cause));
            let refused = ReceiverProof::Refused(
                Shared::try_new(RefCell::new(Some(source))).expect("shared refusal"),
            );
            let below = refused
                .project(&["held".into()], "probe", &mut MatchLimits::default())
                .expect("projection");
            assert_eq!(matches!(below, Some(ReceiverProof::Refused(_))), kept);
        }
    }
}
