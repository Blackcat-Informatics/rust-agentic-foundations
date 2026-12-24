// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! Syntax bans with indexed workspace identity kept separate from spelling.

mod cache;
mod declared;
mod enum_sites;
mod enum_usage;
mod receivers;
pub(in crate::gate) mod scopes;
pub(in crate::gate) mod visit;

use std::cell::{Cell, OnceCell};
use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use purrdf_jsonschema::ecma::MatchLimits;
use purrdf_lex::walk::WorkList;
use raf_source::{
    CodeResolveError, CodeResolver, ImplBlock, ItemId, Namespace, PackageId, Resolution,
    ResolutionAttempt, ResolveError, SourceAuthorityId, SourceFile, SymbolKind, TargetId,
    TargetKind, TestRole, Workspace,
};
use syn::Fields;
use syn::ext::IdentExt;

use super::{Found, charge, failure, push};
use crate::syntax::{Alias, AliasAttributes, path_text};
use crate::{Census, Error, FileCtx, LedgerPattern, PatternMatcher, VisibilityError};
use cache::OwnerCache;
use scopes::{AliasTarget, Expanded, Glob, Scopes};

pub(in crate::gate) use enum_usage::EnumUsage;

fn enum_evidence(label: &str) -> bool {
    matches!(label, crate::detectors::ENUM_CATCH_ALL | enum_usage::RULE)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Role {
    Call,
    Path,
    Pattern,
    Macro,
    Type,
    ReceiverType,
    Method,
    Attribute,
    Import,
    Glob,
}

struct Compiled<'p> {
    pattern: &'p LedgerPattern,
    role: Role,
    spelling: Vec<String>,
    sites: BTreeMap<Namespace, BTreeSet<ItemId>>,
    follows_written_aliases: bool,
    method: Option<&'p str>,
}

impl Compiled<'_> {
    fn selects(&self, role: Role) -> bool {
        self.role == role
            || (self.role == Role::Path
                && !matches!(role, Role::Call | Role::Method | Role::ReceiverType))
    }
}

pub(super) fn collect<'p, 'w>(
    patterns: &[&'p LedgerPattern],
    workspace: &'w Workspace,
    census: &Census,
    code: &CodeResolver<'_>,
    references: &[String],
    limits: &mut MatchLimits,
) -> Result<Vec<Found<'p, 'w>>, Error> {
    if patterns.is_empty() {
        return Ok(Vec::new());
    }
    let compiled = compile(patterns, workspace, references, limits)?;
    let mut found = Vec::new();
    let mut declarations = declared::Declarations::default();
    for file in workspace.files() {
        let Some(context) = census.source_context(&file.path) else {
            continue;
        };
        let hits = raf_source::parse_source(&file.path, &file.text, |syntax| {
            visit::collect(
                &compiled,
                workspace,
                code,
                (file, context),
                syntax,
                (limits, &mut declarations),
            )
        })??;
        for hit in hits {
            super::retain(
                &mut found,
                hit.pattern,
                hit.file,
                hit.byte,
                hit.line,
                hit.owners,
                limits,
            )?;
        }
    }
    Ok(found)
}

fn compile<'p>(
    patterns: &[&'p LedgerPattern],
    workspace: &Workspace,
    references: &[String],
    limits: &mut MatchLimits,
) -> Result<Vec<Compiled<'p>>, Error> {
    let mut compiled = Vec::new();
    for pattern in patterns {
        let (role, text, method) = match &pattern.matcher {
            PatternMatcher::Call(text) => (Role::Call, text, None),
            PatternMatcher::Path(text) => (Role::Path, text, None),
            PatternMatcher::Macro(text) => (Role::Macro, text, None),
            PatternMatcher::Type(text) => (Role::Type, text, None),
            PatternMatcher::MethodOn { receiver, method } => {
                (Role::Method, receiver, Some(method.as_str()))
            }
            _ => {
                return Err(failure(
                    &pattern.id,
                    "non-path matcher entered path execution",
                ));
            }
        };
        let mut sites: BTreeMap<Namespace, BTreeSet<ItemId>> = BTreeMap::new();
        let mut selected_reference = false;
        for namespace in Namespace::ALL {
            if role == Role::Method && namespace != Namespace::Type {
                continue;
            }
            charge(
                &pattern.id,
                limits,
                text.len().try_into().unwrap_or(u64::MAX),
            )?;
            match workspace.resolve_in_observed(text.trim_start_matches("::"), namespace) {
                Ok(ResolutionAttempt::Resolved(resolution)) => {
                    sites.insert(namespace, resolution.sites.into_iter().collect());
                }
                Ok(ResolutionAttempt::NotFound {
                    attempted_targets, ..
                }) => {
                    for id in attempted_targets {
                        let target = workspace.target(id).ok_or_else(|| {
                            failure(
                                &pattern.id,
                                "failed lookup observed a target absent from its source index",
                            )
                        })?;
                        selected_reference |= references.contains(&target.package);
                    }
                }
                Ok(_) => {
                    return Err(failure(
                        &pattern.id,
                        "unsupported native resolution observation",
                    ));
                }
                Err(error) => {
                    return Err(failure(
                        &pattern.id,
                        &format!("declared path {text:?}: {error}"),
                    ));
                }
            }
        }
        if sites.is_empty() && selected_reference {
            return Err(failure(
                &pattern.id,
                &format!(
                    "selected reference target {text:?} has no resolved definition; supply the packages needed by its exports and use an indexed symbol path"
                ),
            ));
        }
        let types = sites.get(&Namespace::Type);
        if role == Role::Method {
            admit_receiver_selector(workspace, pattern, text, types)?;
        }
        let follows_written_aliases = role == Role::Type
            && types.is_some_and(|types| {
                types
                    .iter()
                    .any(|id| workspace.item(*id).is_some_and(first_party_nominal))
            });
        compiled.push(Compiled {
            pattern,
            role,
            spelling: text
                .trim_start_matches("::")
                .split("::")
                .map(|part| part.strip_prefix("r#").unwrap_or(part).to_owned())
                .collect(),
            sites,
            follows_written_aliases,
            method,
        });
    }
    Ok(compiled)
}

fn first_party_nominal(item: &raf_source::Item) -> bool {
    item.file.authority() == SourceAuthorityId::FIRST_PARTY
        && matches!(
            item.kind,
            SymbolKind::Struct | SymbolKind::Enum | SymbolKind::Union
        )
}

fn admit_receiver_selector(
    workspace: &Workspace,
    pattern: &LedgerPattern,
    text: &str,
    types: Option<&BTreeSet<ItemId>>,
) -> Result<(), Error> {
    let invalid = || {
        failure(
            &pattern.id,
            &format!(
                "methodOn receiver {text:?} must resolve to one indexed first-party struct, enum or union"
            ),
        )
    };
    let types = types.ok_or_else(invalid)?;
    let first = types
        .first()
        .and_then(|id| workspace.item(*id))
        .filter(|item| first_party_nominal(item))
        .ok_or_else(invalid)?;
    if types.iter().all(|id| {
        workspace.item(*id).is_some_and(|item| {
            first_party_nominal(item) && item.file == first.file && item.span == first.span
        })
    }) {
        Ok(())
    } else {
        Err(invalid())
    }
}

fn segments(path: &syn::Path) -> Vec<String> {
    path.segments
        .iter()
        .map(|part| part.ident.unraw().to_string())
        .collect()
}

struct Site<'a> {
    file: &'a SourceFile,
    byte: usize,
    line: usize,
    namespace: Namespace,
    role: Role,
    file_scope: bool,
    uncertain: bool,
    test: bool,
}

impl<'a> Site<'a> {
    fn at(
        file: &'a SourceFile,
        span: proc_macro2::Span,
        role: Role,
        namespace: Namespace,
        file_scope: bool,
    ) -> Self {
        Self {
            file,
            byte: span.byte_range().start,
            line: span.start().line,
            namespace,
            role,
            file_scope,
            uncertain: false,
            test: false,
        }
    }

    fn is_import(&self) -> bool {
        matches!(self.role, Role::Import | Role::Glob)
    }
}

fn query_error(id: &str, site: &Site<'_>, source: CodeResolveError) -> Error {
    Error::CodePath {
        pattern: id.to_owned(),
        file: site.file.path.to_string(),
        line: site.line,
        source: Box::new(source),
    }
}

enum LexicalPath {
    Local,
    Accessible(Option<Expanded>),
}

enum PathDefinition<'a> {
    Written(Vec<ItemId>),
    Expanded(Vec<ItemId>),
    Unverified(&'a [String]),
    Missing,
}

#[derive(Default)]
struct GlobLookup {
    definition: Option<PathDefinition<'static>>,
    opaque: Option<String>,
    conditional_variant: bool,
    variant: Option<VariantMatch>,
    head: Option<GlobBinding>,
    guarded: bool,
}

struct ScopedGlob<'a> {
    declaration: &'a Glob,
    frame: usize,
    expanded: Expanded,
    text: String,
    activation_uncertain: bool,
    route_uncertain: Cell<bool>,
    direct: Option<GlobProvider>,
    chained: OnceCell<(GlobRoute, GlobProvider)>,
}

type GlobPrefixes<'a> = WorkList<ScopedGlob<'a>, 8>;

impl ScopedGlob<'_> {
    fn guarded(&self) -> bool {
        self.declaration.attributes != AliasAttributes::Inert
            || self.expanded.guarded_alias
            || self
                .chained
                .get()
                .is_some_and(|(route, _)| route.guarded.get())
    }

    fn prefix(&self) -> &str {
        self.chained
            .get()
            .map_or(self.text.as_str(), |(route, _)| route.path.as_str())
    }

    fn provider(&self) -> Option<&GlobProvider> {
        if self.route_uncertain.get() {
            return None;
        }
        self.direct
            .as_ref()
            .or_else(|| self.chained.get().map(|(_, provider)| provider))
    }

    fn has_prefix(&self) -> bool {
        // Source can identify the declaration of a module-scope shadow.
        self.declaration.trusted
            && !self.expanded.has_uncertain_alias()
            && !(self.expanded.segments.is_empty()
                || self.expanded.is_shadowed() && self.expanded.block)
    }

    fn can_supply_prefix_of(&self, other: &Self) -> bool {
        self.frame <= other.frame
            && other.expanded.sees_target_glob(self.frame)
            && !std::ptr::eq(self.declaration, other.declaration)
    }

    fn relative_prefix(&self) -> Option<(&str, &[String])> {
        let (head, tail) = self.expanded.segments.split_first()?;
        let head = head.as_str();
        (!self.route_uncertain.get()
            && self.has_prefix()
            && !self.expanded.is_absolute()
            && !matches!(head, "crate" | "self" | "super"))
        .then_some((head, tail))
    }
}

#[derive(Clone)]
struct GlobRoute {
    path: String,
    sites: Vec<ItemId>,
    guarded: Cell<bool>,
}

#[derive(Clone)]
enum GlobProvider {
    Module,
    Enum(Rc<WorkList<EnumAlternative, 2>>),
    OpaqueEnum,
    Other,
}

type EnumMembers = BTreeMap<String, VariantMember>;

fn read_enum_members(
    workspace: &Workspace,
    item: &raf_source::Item,
    label: &str,
    capacity: usize,
    limits: &mut MatchLimits,
) -> Result<Option<EnumMembers>, Error> {
    let source = workspace
        .source(&item.file)
        .and_then(|source| source.get(item.span.start_byte..item.span.end_byte))
        .ok_or_else(|| failure(label, "indexed enum source span is unavailable"))?;
    charge(label, limits, source.len().try_into().unwrap_or(u64::MAX))?;
    raf_source::parse_source(&item.file, source, |syntax| {
        let [syn::Item::Enum(declaration)] = syntax.items.as_slice() else {
            return Err(failure(
                label,
                "indexed enum span does not name an enum declaration",
            ));
        };
        let mut members = EnumMembers::new();
        let scan = enum_evidence(label);
        if scan && crate::syntax::definitely_excluded(&declaration.attrs) {
            return Ok(None);
        }
        let has_cfg = |attributes: &[syn::Attribute]| {
            attributes.iter().any(|attribute| {
                attribute.path().is_ident("cfg") || attribute.path().is_ident("cfg_attr")
            })
        };
        let conditional_declaration = scan && has_cfg(&declaration.attrs);
        for variant in &declaration.variants {
            if scan && crate::syntax::definitely_excluded(&variant.attrs) {
                continue;
            }
            let conditional = conditional_declaration || scan && has_cfg(&variant.attrs);
            let name = variant.ident.unraw().to_string();
            if let Some(known) = members.get_mut(&name) {
                known.forms.observe(&variant.fields);
                known.conditional |= conditional;
            } else {
                if members.len() >= capacity {
                    return Err(failure(label, "enum glob roster state limit exhausted"));
                }
                let mut known = VariantMember {
                    conditional,
                    ..VariantMember::default()
                };
                known.forms.observe(&variant.fields);
                members.insert(name, known);
            }
        }
        Ok(Some(members))
    })?
}

struct EnumAlternative {
    id: ItemId,
    members: Rc<EnumMembers>,
}

#[derive(Default)]
struct VariantMember {
    forms: VariantForms,
    conditional: bool,
}

#[derive(Clone, Copy, Default)]
struct VariantForms {
    unit: bool,
    tuple: bool,
    named: bool,
}

impl VariantForms {
    fn observe(&mut self, fields: &Fields) {
        match fields {
            Fields::Unit => self.unit = true,
            Fields::Unnamed(_) => self.tuple = true,
            Fields::Named(_) => self.named = true,
        }
    }

    fn binding(self, head: &str, namespace: Namespace) -> Result<Option<bool>, Error> {
        if namespace == Namespace::Type {
            return Ok(Some(false));
        }
        if self.named && (self.unit || self.tuple) || self.unit && self.tuple {
            return Err(variant_disagreement(head));
        }
        Ok((self.unit || self.tuple).then_some(self.unit))
    }
}

fn variant_disagreement(head: &str) -> Error {
    failure(
        VISIBILITY,
        &format!("enum glob head {head:?} differs across indexed declarations; qualify the path"),
    )
}

#[derive(Clone)]
struct VariantMatch {
    enums: Rc<WorkList<EnumAlternative, 2>>,
    member: String,
    unit: bool,
}

enum VariantLookup {
    Missing,
    Conditional,
    Proven(VariantMatch),
}

impl GlobProvider {
    fn retained_states(&self) -> usize {
        match self {
            Self::Enum(enums) => enums.len(),
            Self::Module | Self::OpaqueEnum | Self::Other => 0,
        }
    }

    fn variant(
        &self,
        head: &str,
        namespace: Namespace,
        enum_inventory: bool,
        limits: &mut MatchLimits,
    ) -> Result<VariantLookup, Error> {
        if !matches!(namespace, Namespace::Type | Namespace::Value) {
            return Ok(VariantLookup::Missing);
        }
        let enums = match self {
            Self::Enum(enums) => enums,
            Self::OpaqueEnum => return Ok(VariantLookup::Conditional),
            Self::Module | Self::Other => return Ok(VariantLookup::Missing),
        };
        let mut present = None;
        let mut disagreement = None;
        for alternative in enums.iter() {
            charge(
                VISIBILITY,
                limits,
                u64::from(alternative.members.len().bit_width()) + 1,
            )?;
            let member = alternative.members.get(head);
            if enum_inventory
                && member.is_some_and(|member| {
                    member.conditional
                        && (namespace == Namespace::Type || member.forms.unit || member.forms.tuple)
                })
            {
                return Ok(VariantLookup::Conditional);
            }
            if disagreement.is_none() {
                match member.map_or(Ok(None), |member| member.forms.binding(head, namespace)) {
                    Ok(found) => {
                        if present
                            .replace(found)
                            .is_some_and(|previous| previous != found)
                        {
                            disagreement = Some(variant_disagreement(head));
                        }
                    }
                    Err(error) => disagreement = Some(error),
                }
            }
            if !enum_inventory && let Some(error) = disagreement.take() {
                return Err(error);
            }
        }
        if let Some(error) = disagreement {
            return Err(error);
        }
        Ok(present.flatten().map_or(VariantLookup::Missing, |unit| {
            VariantLookup::Proven(VariantMatch {
                enums: Rc::clone(enums),
                member: head.to_owned(),
                unit,
            })
        }))
    }
}

#[derive(Clone, PartialEq, Eq, PartialOrd, Ord)]
enum ReadingContext {
    Item(ItemId, String, bool),
    Impl(raf_source::ImplId),
    File(TargetId, String, bool),
}

#[derive(Default)]
struct GlobCache {
    contexts: BTreeMap<(GlobProfile, ReadingContext), SettledFrame>,
    retained: usize,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum GlobProfile {
    Ordinary,
    EnumUsage,
    Receiver,
}

struct SettledFrame {
    prefixes: WorkList<SettledGlob, 8>,
    heads: BTreeMap<Namespace, BTreeMap<String, GlobHead>>,
}

struct SettledGlob {
    source_byte: Option<usize>,
    prefix: String,
    provider: Option<GlobProvider>,
    activation_uncertain: bool,
    guarded: bool,
}

#[derive(Clone, Default)]
struct GlobHead {
    binding: Option<GlobBinding>,
    opaque: Option<String>,
    conditional_variant: bool,
    ambiguous: bool,
    guarded: bool,
}

#[derive(Clone, Copy)]
struct GlobRead {
    namespace: Namespace,
    early: bool,
    exclusion: Option<usize>,
    keep_head: bool,
}

#[derive(Clone)]
enum GlobBinding {
    Item(GlobRoute),
    Variant(VariantMatch),
}

impl GlobBinding {
    fn sites(&self) -> impl Iterator<Item = ItemId> + '_ {
        let (items, enums) = match self {
            Self::Item(route) => (route.sites.as_slice(), None),
            Self::Variant(variant) => (&[][..], Some(variant.enums.as_ref())),
        };
        items.iter().copied().chain(
            enums
                .into_iter()
                .flat_map(|enums| enums.iter().map(|entry| entry.id)),
        )
    }

    fn same(&self, other: &Self) -> bool {
        if let (Self::Variant(left), Self::Variant(right)) = (self, other)
            && left.member != right.member
        {
            return false;
        }
        std::mem::discriminant(self) == std::mem::discriminant(other)
            && self.sites().eq(other.sites())
    }

    fn retained_states(&self) -> usize {
        match self {
            Self::Item(route) => route.sites.capacity(),
            Self::Variant(_) => 0,
        }
    }
}

struct Lookup<'a, 'w> {
    code: &'a CodeResolver<'w>,
    owner: PathOwner<'a>,
    site: &'a Site<'a>,
    label: &'a str,
    visibility: Option<(&'a Workspace, VisibilityConsumer)>,
    receiver_workspace: Option<&'a Workspace>,
    enum_impl: Option<(&'a str, &'a [ImplBlock])>,
}

#[derive(Clone, Copy)]
enum PathOwner<'a> {
    Item(ItemId),
    Impl(raf_source::ImplId),
    File(&'a raf_source::Reach),
}

impl Lookup<'_, '_> {
    fn has_unconditional_enum_context(&self) -> Result<bool, Error> {
        match self.owner {
            PathOwner::Item(item) => self
                .code
                .has_unconditional_reading_module(item, self.site.byte),
            PathOwner::File(reach) => self.code.has_unconditional_file_reach(reach),
            PathOwner::Impl(_) => return Ok(false),
        }
        .map_err(|error| self.error("enum value use", error))
    }

    fn error(&self, path: &str, source: CodeResolveError) -> Error {
        if self.label == VISIBILITY {
            return Error::Visibility(VisibilityError::Path {
                file: self.site.file.path.to_string(),
                line: self.site.line,
                path: path.to_owned(),
                source: Box::new(source),
            });
        }
        query_error(self.label, self.site, source)
    }

    fn eligible(&self, alias: &Alias, namespace: Namespace) -> Result<bool, Error> {
        if self.site.is_import() && alias.source_byte == Some(self.site.byte) {
            return Ok(false);
        }
        self.eligible_declaration(alias, namespace)
    }

    fn eligible_declaration(&self, alias: &Alias, namespace: Namespace) -> Result<bool, Error> {
        let text = path_text(&alias.path, alias.absolute);
        eligible_namespace(namespace, |space| self.declared_namespace(&text, space))
    }

    fn declared_namespace(&self, text: &str, namespace: Namespace) -> Result<bool, Error> {
        match self.query(text, namespace, true) {
            Err(error)
                if self.visibility.is_some_and(|(workspace, consumer)| {
                    internal_ambiguity(workspace, consumer, &error)
                }) =>
            {
                Ok(true)
            }
            Err(CodeResolveError::AliasMember { .. }) if self.visibility.is_some() => Ok(false),
            result => source_namespace(result).map_err(|error| self.error(text, error)),
        }
    }

    fn visible_alias(
        &self,
        scopes: &Scopes,
        target: &AliasTarget<'_>,
        namespace: Namespace,
        limits: &mut MatchLimits,
    ) -> Result<bool, Error> {
        if self.site.is_import() && target.alias.source_byte == Some(self.site.byte) {
            return Ok(false);
        }
        let text = target.expanded.text();
        eligible_namespace(namespace, |space| {
            if !target.expanded.is_absolute() {
                let glob = self.through_block_glob(
                    scopes,
                    &target.expanded.segments,
                    |frame| target.sees_glob(frame),
                    GlobRead {
                        namespace: space,
                        early: true,
                        exclusion: None,
                        keep_head: false,
                    },
                    limits,
                )?;
                if glob.conditional_variant {
                    // A conditional variant can occupy this namespace, but only as a leaf.
                    return Ok(target.expanded.segments.len() == 1);
                }
                if let Some(resolved) = glob.definition {
                    return Ok(
                        glob.variant.is_some() || matches!(resolved, PathDefinition::Written(_))
                    );
                }
            }
            self.declared_namespace(&text, space)
        })
    }

    fn lexical(
        &self,
        scopes: &Scopes,
        written: &[String],
        absolute: bool,
        limits: &mut MatchLimits,
    ) -> Result<LexicalPath, Error> {
        if self.visibility.is_some() {
            return self
                .visible_expansion(scopes, written, absolute, None, limits)
                .map(LexicalPath::Accessible);
        }
        let mut eligible = |alias: &Alias, namespace| self.eligible(alias, namespace);
        if !self.site.is_import()
            && !absolute
            && scopes.local(written, self.site.namespace, limits, &mut eligible)?
        {
            return Ok(LexicalPath::Local);
        }
        let expanded = if self.site.is_import() {
            scopes.expand_import(
                written,
                absolute,
                self.site.namespace,
                None,
                limits,
                &mut eligible,
            )
        } else {
            scopes.expand(
                written,
                absolute,
                self.site.namespace,
                limits,
                &mut eligible,
            )
        };
        expanded.map(LexicalPath::Accessible)
    }

    fn visible_expansion(
        &self,
        scopes: &Scopes,
        written: &[String],
        absolute: bool,
        cutoff: Option<usize>,
        limits: &mut MatchLimits,
    ) -> Result<Option<Expanded>, Error> {
        let mut probe = |target: AliasTarget<'_>, space, limits: &mut MatchLimits| {
            self.visible_alias(scopes, &target, space, limits)
        };
        scopes.expand_checked(
            (written, absolute, self.site.namespace),
            self.site.is_import(),
            cutoff,
            limits,
            &mut probe,
        )
    }

    fn indexed(&self, written: &str, import: bool) -> Result<Option<Vec<ItemId>>, Error> {
        self.indexed_in(written, self.site.namespace, import)
    }

    fn indexed_in(
        &self,
        written: &str,
        namespace: Namespace,
        import: bool,
    ) -> Result<Option<Vec<ItemId>>, Error> {
        let result = self.query(written, namespace, import);
        if let Some((workspace, package)) = self.visibility {
            if namespace == Namespace::Value
                && let Err(CodeResolveError::Resolve(ResolveError::Ambiguous(items))) = &result
                && let Some(id) = self.inherent_at(workspace, written, items, import)?
            {
                return Ok(Some(vec![id]));
            }
            return visibility_resolution(workspace, package, result)
                .map(|result| result.map(|resolution| resolution.sites))
                .map_err(|error| self.error(written, error));
        }
        match result {
            Ok(actual) => Ok(Some(actual.sites)),
            Err(CodeResolveError::Resolve(ResolveError::NotFound(_))) => Ok(None),
            Err(error) => Err(query_error(self.label, self.site, error)),
        }
    }

    fn inherent_at(
        &self,
        workspace: &Workspace,
        written: &str,
        items: &[ItemId],
        import: bool,
    ) -> Result<Option<ItemId>, Error> {
        let candidate =
            super::super::rules::inherent_candidate(workspace, written, items, |nominal| {
                self.query(nominal, Namespace::Type, import)
            })
            .map_err(|source| self.error(written, source))?;
        let Some(candidate) = candidate else {
            return Ok(None);
        };
        match self.code.require_unconditional_inherent_method(candidate) {
            Ok(()) => Ok(Some(candidate)),
            Err(CodeResolveError::MethodApplicability(_)) => Ok(None),
            Err(source) => Err(self.error(written, source)),
        }
    }

    fn through_block_glob(
        &self,
        scopes: &Scopes,
        written: &[String],
        visible: impl Fn(usize) -> bool,
        read: GlobRead,
        limits: &mut MatchLimits,
    ) -> Result<GlobLookup, Error> {
        let Some(head) = written.first() else {
            return Ok(GlobLookup::default());
        };
        if matches!(head.as_str(), "crate" | "self" | "super") {
            return Ok(GlobLookup::default());
        }
        let namespace = if written.len() > 1 {
            Namespace::Type
        } else {
            read.namespace
        };
        let mut gathered = GlobHead::default();
        let mut context = None;
        for (frame, declarations, cache) in
            scopes.block_globs().filter(|(frame, _, _)| visible(*frame))
        {
            if read.exclusion.is_some_and(|byte| {
                declarations
                    .iter()
                    .all(|glob| glob.source_byte == Some(byte))
            }) {
                continue;
            }
            if context.is_none() {
                context = Some(self.reading_context()?);
            }
            let context = context
                .as_ref()
                .ok_or_else(|| failure(self.label, "block glob lookup has no source context"))?;
            let selected = self.cached_glob_head(
                scopes,
                frame,
                &mut cache.borrow_mut(),
                context,
                (head, namespace, read.exclusion),
                limits,
            )?;
            if gathered.opaque.is_none() {
                gathered.opaque = selected.opaque;
            }
            gathered.conditional_variant |= selected.conditional_variant;
            gathered.ambiguous |= selected.ambiguous;
            if let Some(binding) = selected.binding {
                self.merge_glob_binding(&mut gathered, (binding, selected.guarded), head, limits)?;
            }
            if !read.early && (gathered.binding.is_some() || gathered.ambiguous) {
                break;
            }
        }
        let mut glob_lookup = GlobLookup {
            opaque: gathered.opaque,
            conditional_variant: gathered.conditional_variant,
            guarded: gathered.guarded,
            ..GlobLookup::default()
        };
        if let Some(binding) = gathered.binding {
            if read.early {
                gathered.ambiguous |= self.conflicting_outer_glob(head, namespace, &binding)?;
            }
            if gathered.ambiguous {
                glob_lookup.definition = Some(PathDefinition::Missing);
            }
            if read.keep_head {
                glob_lookup.head = Some(binding);
            } else if !gathered.ambiguous {
                self.finish_glob(
                    scopes,
                    &mut glob_lookup,
                    binding,
                    &written[1..],
                    read.namespace,
                    limits,
                )?;
            }
        }
        Ok(glob_lookup)
    }

    fn receiver_reaches_binding(
        &self,
        scopes: &Scopes,
        name: &[String],
        binding_frame: usize,
        limits: &mut MatchLimits,
    ) -> Result<bool, Error> {
        scopes.with_receiver_lookup(|| {
            let mut eligible = |alias: &Alias, namespace| self.eligible(alias, namespace);
            if !scopes.local(name, Namespace::Value, limits, &mut eligible)? {
                return Ok(false);
            }
            // An import in a nearer block can hide a captured or enclosing local.
            // A local in the import's own block takes precedence over its glob.
            let glob = self.through_block_glob(
                scopes,
                name,
                |frame| frame > binding_frame,
                GlobRead {
                    namespace: Namespace::Value,
                    early: false,
                    exclusion: None,
                    keep_head: false,
                },
                limits,
            )?;
            Ok(glob.opaque.is_none() && glob.definition.is_none() && !glob.conditional_variant)
        })
    }

    fn finish_glob(
        &self,
        scopes: &Scopes,
        lookup: &mut GlobLookup,
        binding: GlobBinding,
        tail: &[String],
        namespace: Namespace,
        limits: &mut MatchLimits,
    ) -> Result<(), Error> {
        lookup.definition = Some(match binding {
            GlobBinding::Item(route) => {
                self.glob_definition(scopes, lookup, route, (tail, namespace), limits)?
            }
            GlobBinding::Variant(variant) => {
                lookup.variant = tail.is_empty().then_some(variant);
                PathDefinition::Missing
            }
        });
        Ok(())
    }

    fn glob_definition(
        &self,
        scopes: &Scopes,
        lookup: &mut GlobLookup,
        route: GlobRoute,
        (tail, namespace): (&[String], Namespace),
        limits: &mut MatchLimits,
    ) -> Result<PathDefinition<'static>, Error> {
        if tail.is_empty() {
            return Ok(
                if self.proved_glob_types(namespace, &route.path, &route.sites)? {
                    PathDefinition::Written(route.sites)
                } else {
                    PathDefinition::Missing
                },
            );
        }
        let path = format!("{}::{}", route.path, path_text(tail, false));
        charge(
            self.label,
            limits,
            path.len().try_into().unwrap_or(u64::MAX),
        )?;
        let Some(sites) = self.indexed_in(&path, namespace, true)? else {
            if self.label == enum_usage::RULE {
                let mut found = GlobHead::default();
                self.merge_imported_variants(scopes, &mut found, &path, namespace, limits)?;
                lookup.conditional_variant |= found.conditional_variant || found.ambiguous;
                if let Some(GlobBinding::Variant(variant)) = found.binding {
                    lookup.variant = Some(variant);
                }
            }
            return Ok(PathDefinition::Missing);
        };
        Ok(if self.proved_glob_types(namespace, &path, &sites)? {
            PathDefinition::Written(sites)
        } else {
            PathDefinition::Missing
        })
    }

    fn proved_glob_types(
        &self,
        namespace: Namespace,
        path: &str,
        sites: &[ItemId],
    ) -> Result<bool, Error> {
        if self.label != enum_usage::RULE || namespace != Namespace::Type {
            return Ok(true);
        }
        let (workspace, _) = self
            .visibility
            .ok_or_else(|| failure(self.label, "enum glob proof has no source workspace"))?;
        if sites.iter().any(|id| {
            workspace
                .item(*id)
                .is_some_and(|item| matches!(item.kind, SymbolKind::Enum | SymbolKind::TypeAlias))
        }) {
            return Ok(enum_sites::named_type(self, path, true)?.as_slice() == sites);
        }
        Ok(true)
    }

    fn glob_occurrence(
        &self,
        scopes: &Scopes,
        written: &[String],
        absolute: bool,
        expanded: Option<&Expanded>,
        limits: &mut MatchLimits,
    ) -> Result<GlobLookup, Error> {
        if absolute {
            return Ok(GlobLookup::default());
        }
        let named_outer =
            expanded.filter(|path| self.site.is_import() && path.first_frame().is_some());
        let mut glob = self.through_block_glob(
            scopes,
            written,
            |frame| expanded.is_none_or(|path| path.sees_glob(frame)),
            GlobRead {
                namespace: self.site.namespace,
                early: self.site.is_import(),
                exclusion: self.site.is_import().then_some(self.site.byte),
                keep_head: named_outer.is_some(),
            },
            limits,
        )?;
        if let (Some(alias), Some(head)) = (named_outer, glob.head.take()) {
            self.compare_enclosing_scopes(scopes, alias, written, &head, &mut glob, limits)?;
            if glob.definition.is_none() {
                self.finish_glob(
                    scopes,
                    &mut glob,
                    head,
                    &written[1..],
                    self.site.namespace,
                    limits,
                )?;
            }
        }
        if glob.definition.is_none()
            && let Some(alias) = expanded.filter(|path| {
                !path.is_absolute() && !self.unproven_shadow(path) && path.alias_frame().is_some()
            })
        {
            let target = self.through_block_glob(
                scopes,
                &alias.segments,
                |frame| alias.sees_target_glob(frame),
                GlobRead {
                    namespace: self.site.namespace,
                    early: true,
                    exclusion: self.site.is_import().then_some(self.site.byte),
                    keep_head: false,
                },
                limits,
            )?;
            if target.definition.is_some() {
                glob.guarded = target.guarded || alias.guarded_alias;
            }
            glob.definition = target.definition;
            glob.opaque = glob.opaque.or(target.opaque);
            glob.conditional_variant |= target.conditional_variant;
            glob.variant = target.variant;
        }
        Ok(glob)
    }

    fn compare_enclosing_scopes(
        &self,
        scopes: &Scopes,
        nearest: &Expanded,
        written: &[String],
        head: &GlobBinding,
        glob: &mut GlobLookup,
        limits: &mut MatchLimits,
    ) -> Result<(), Error> {
        if nearest.alias_frame().is_some() {
            self.compare_enclosing_alias(scopes, nearest, written, head, glob, limits)?;
        }
        let Some(name) = written.get(..1) else {
            return Ok(());
        };
        let namespace = if written.len() == 1 {
            self.site.namespace
        } else {
            Namespace::Type
        };
        let mut cutoff = nearest.first_frame().filter(|_| nearest.block);
        // Each named declaration shadows globs of its own frame. A selected
        // early glob must still agree with candidates in every farther frame.
        while let Some(frame) = cutoff {
            let farther = self.visible_expansion(scopes, written, false, cutoff, limits)?;
            let candidate = self.through_block_glob(
                scopes,
                name,
                |outer| outer < frame && farther.as_ref().is_none_or(|path| path.sees_glob(outer)),
                GlobRead {
                    namespace,
                    early: true,
                    exclusion: Some(self.site.byte),
                    keep_head: true,
                },
                limits,
            )?;
            glob.opaque = glob.opaque.take().or(candidate.opaque);
            glob.conditional_variant |= candidate.conditional_variant;
            if let Some(other) = candidate.head {
                self.compare_import_heads(&name[0], head, &other, glob, limits)?;
            }
            if matches!(candidate.definition, Some(PathDefinition::Missing)) {
                glob.definition = Some(PathDefinition::Missing);
            }
            if let Some(alias) = farther.as_ref().filter(|path| path.alias_frame().is_some()) {
                self.compare_enclosing_alias(scopes, alias, written, head, glob, limits)?;
            }
            cutoff = farther.and_then(|path| path.first_frame().filter(|_| path.block));
        }
        Ok(())
    }

    fn compare_enclosing_alias(
        &self,
        scopes: &Scopes,
        alias: &Expanded,
        written: &[String],
        head: &GlobBinding,
        glob: &mut GlobLookup,
        limits: &mut MatchLimits,
    ) -> Result<(), Error> {
        let Some((name, tail)) = written.split_first() else {
            return Ok(());
        };
        let namespace = if tail.is_empty() {
            self.site.namespace
        } else {
            Namespace::Type
        };
        let prefix_len = alias
            .segments
            .len()
            .checked_sub(tail.len())
            .filter(|&len| len != 0)
            .ok_or_else(|| failure(self.label, "expanded alias lost its declared head"))?;
        let prefix = &alias.segments[..prefix_len];
        let candidate = if alias.is_absolute() {
            GlobLookup::default()
        } else {
            self.through_block_glob(
                scopes,
                prefix,
                |frame| alias.sees_target_glob(frame),
                GlobRead {
                    namespace,
                    early: true,
                    exclusion: None,
                    keep_head: false,
                },
                limits,
            )?
        };
        glob.opaque = glob.opaque.take().or(candidate.opaque);
        glob.conditional_variant |= candidate.conditional_variant;
        let text = path_text(prefix, alias.is_absolute());
        let enclosing = if candidate.conditional_variant {
            None
        } else if let Some(variant) = candidate.variant {
            Some(GlobBinding::Variant(variant))
        } else {
            let sites = match candidate.definition {
                Some(PathDefinition::Written(sites)) => Some(sites),
                Some(_) => None,
                None => self.indexed_in(&text, namespace, true)?,
            };
            sites.map(|sites| {
                GlobBinding::Item(GlobRoute {
                    path: text,
                    sites,
                    guarded: Cell::new(candidate.guarded),
                })
            })
        };
        if let Some(enclosing) = enclosing {
            self.compare_import_heads(name, head, &enclosing, glob, limits)?;
        }
        Ok(())
    }

    fn compare_import_heads(
        &self,
        head: &str,
        selected: &GlobBinding,
        enclosing: &GlobBinding,
        glob: &mut GlobLookup,
        limits: &mut MatchLimits,
    ) -> Result<(), Error> {
        let count = selected
            .sites()
            .count()
            .saturating_add(enclosing.sites().count());
        charge(self.label, limits, count.try_into().unwrap_or(u64::MAX))?;
        if !selected.same(enclosing) {
            self.refuse_outer_conflict(head, selected.sites().chain(enclosing.sites()))?;
            glob.definition = Some(PathDefinition::Missing);
        }
        Ok(())
    }

    fn reading_context(&self) -> Result<ReadingContext, Error> {
        Ok(match self.owner {
            PathOwner::Item(item) => ReadingContext::Item(
                item,
                self.code
                    .reading_module(item, self.site.byte)
                    .map_err(|error| self.error("block glob", error))?
                    .to_owned(),
                self.site.test,
            ),
            PathOwner::Impl(id) => ReadingContext::Impl(id),
            PathOwner::File(reach) => {
                ReadingContext::File(reach.target, reach.module_path.to_string(), reach.test)
            }
        })
    }

    fn cached_glob_head(
        &self,
        scopes: &Scopes,
        frame: usize,
        cache: &mut GlobCache,
        context: &ReadingContext,
        (head, namespace, exclusion): (&str, Namespace, Option<usize>),
        limits: &mut MatchLimits,
    ) -> Result<GlobHead, Error> {
        charge(
            self.label,
            limits,
            u64::from(cache.contexts.len().bit_width()) + 1,
        )?;
        let profile = if scopes.receiver_lookup() {
            GlobProfile::Receiver
        } else if self.label == enum_usage::RULE {
            GlobProfile::EnumUsage
        } else {
            GlobProfile::Ordinary
        };
        let key = (profile, context.clone());
        if !cache.contexts.contains_key(&key) {
            let globs = self.resolve_block_globs(scopes, frame, limits)?;
            let frame_globs = || globs.iter().take_while(move |glob| glob.frame == frame);
            let retained = frame_globs().fold(1usize, |total, glob| {
                total
                    .saturating_add(1)
                    .saturating_add(glob.provider().map_or(0, GlobProvider::retained_states))
            });
            if retained > scopes.remaining_glob_states(limits) {
                return Err(failure(
                    self.label,
                    "block glob cache state limit exhausted",
                ));
            }
            let mut prefixes = WorkList::new();
            for glob in frame_globs() {
                let prefix = if glob.has_prefix() {
                    glob.prefix().to_owned()
                } else {
                    path_text(&glob.declaration.path, glob.declaration.absolute)
                };
                push(
                    self.label,
                    &mut prefixes,
                    SettledGlob {
                        source_byte: glob.declaration.source_byte,
                        prefix,
                        provider: glob.provider().cloned(),
                        activation_uncertain: glob.activation_uncertain,
                        guarded: glob.guarded(),
                    },
                    0,
                    limits,
                )?;
            }
            scopes.retain_glob_states(retained, limits)?;
            cache.retained += retained;
            cache.contexts.insert(
                key.clone(),
                SettledFrame {
                    prefixes,
                    heads: BTreeMap::new(),
                },
            );
        }
        let settled = cache
            .contexts
            .get_mut(&key)
            .ok_or_else(|| failure(self.label, "block glob context has no settled prefixes"))?;
        if exclusion.is_some() {
            return self.lookup_glob_head(scopes, settled, head, namespace, exclusion, limits);
        }
        let heads = settled.heads.get(&namespace);
        charge(
            self.label,
            limits,
            u64::from(heads.map_or(0, BTreeMap::len).bit_width()) + 1,
        )?;
        if let Some(result) = heads.and_then(|heads| heads.get(head)) {
            return Ok(result.clone());
        }
        let result = self.lookup_glob_head(scopes, settled, head, namespace, None, limits)?;
        let retained = usize::from(heads.is_none())
            + result
                .binding
                .as_ref()
                .map_or(1, |binding| binding.retained_states() + 1);
        scopes.retain_glob_states(retained, limits)?;
        cache.retained += retained;
        settled
            .heads
            .entry(namespace)
            .or_default()
            .insert(head.to_owned(), result.clone());
        Ok(result)
    }

    fn lookup_glob_head(
        &self,
        scopes: &Scopes,
        settled: &SettledFrame,
        head: &str,
        namespace: Namespace,
        exclusion: Option<usize>,
        limits: &mut MatchLimits,
    ) -> Result<GlobHead, Error> {
        let mut found = GlobHead::default();
        for glob in settled.prefixes.iter() {
            charge(self.label, limits, 1)?;
            if exclusion.is_some_and(|byte| glob.source_byte == Some(byte)) {
                continue;
            }
            if glob.activation_uncertain {
                if self.glob_may_bind(
                    &glob.prefix,
                    glob.provider.as_ref(),
                    head,
                    namespace,
                    limits,
                )? {
                    found.opaque.get_or_insert_with(|| glob.prefix.clone());
                }
                continue;
            }
            match &glob.provider {
                Some(GlobProvider::Module) => {
                    if let Some(route) = self.glob_member(&glob.prefix, head, namespace, limits)? {
                        self.merge_glob_binding(
                            &mut found,
                            (GlobBinding::Item(route), glob.guarded),
                            head,
                            limits,
                        )?;
                    } else if self.label == enum_usage::RULE {
                        self.merge_imported_variants(
                            scopes,
                            &mut found,
                            &format!("{}::{head}", glob.prefix),
                            namespace,
                            limits,
                        )?;
                    }
                }
                Some(provider) => {
                    self.merge_glob_variant(
                        &mut found,
                        provider,
                        head,
                        (namespace, glob.guarded),
                        limits,
                    )?;
                }
                None => {
                    found.opaque.get_or_insert_with(|| glob.prefix.clone());
                }
            }
        }
        Ok(found)
    }

    fn glob_may_bind(
        &self,
        prefix: &str,
        provider: Option<&GlobProvider>,
        head: &str,
        namespace: Namespace,
        limits: &mut MatchLimits,
    ) -> Result<bool, Error> {
        match provider {
            Some(GlobProvider::Module) => {
                Ok(self.glob_member(prefix, head, namespace, limits)?.is_some())
            }
            Some(provider) => Ok(!matches!(
                provider.variant(head, namespace, false, limits)?,
                VariantLookup::Missing
            )),
            None => Ok(true),
        }
    }

    fn merge_imported_variants(
        &self,
        scopes: &Scopes,
        found: &mut GlobHead,
        path: &str,
        namespace: Namespace,
        limits: &mut MatchLimits,
    ) -> Result<(), Error> {
        let Some(candidates) =
            enum_sites::imported_variants_from_path(self, path, namespace, true, limits)?
        else {
            found.conditional_variant = true;
            return Ok(());
        };
        let (workspace, _) = self
            .visibility
            .ok_or_else(|| failure(self.label, "enum glob proof has no source workspace"))?;
        for (id, member) in candidates {
            let item = workspace
                .item(id)
                .ok_or_else(|| failure(self.label, "imported enum has no indexed declaration"))?;
            if !item.enum_roster_has_only_written_variants() {
                found.conditional_variant = true;
                return Ok(());
            }
            let mut enums = WorkList::new();
            push(
                self.label,
                &mut enums,
                EnumAlternative {
                    id,
                    members: self.enum_members(scopes, workspace, item, limits)?,
                },
                0,
                limits,
            )?;
            self.merge_glob_variant(
                found,
                &GlobProvider::Enum(Rc::new(enums)),
                &member,
                (namespace, false),
                limits,
            )?;
        }
        Ok(())
    }

    fn merge_glob_variant(
        &self,
        found: &mut GlobHead,
        provider: &GlobProvider,
        head: &str,
        (namespace, guarded): (Namespace, bool),
        limits: &mut MatchLimits,
    ) -> Result<(), Error> {
        let enum_inventory = enum_evidence(self.label);
        match provider.variant(head, namespace, enum_inventory, limits)? {
            VariantLookup::Conditional => {
                found.conditional_variant = true;
            }
            VariantLookup::Proven(variant) => {
                self.merge_glob_binding(
                    found,
                    (GlobBinding::Variant(variant), guarded),
                    head,
                    limits,
                )?;
            }
            VariantLookup::Missing => {}
        }
        Ok(())
    }

    fn glob_provider(
        &self,
        scopes: &Scopes,
        sites: &[ItemId],
        limits: &mut MatchLimits,
    ) -> Result<GlobProvider, Error> {
        let workspace = self
            .visibility
            .map(|(workspace, _)| workspace)
            .or(self.receiver_workspace)
            .ok_or_else(|| {
                failure(
                    self.label,
                    "indexed block glob lookup has no source workspace",
                )
            })?;
        let mut enums = WorkList::new();
        let mut modules = 0;
        for &id in sites {
            charge(self.label, limits, 1)?;
            let item = workspace.item(id).ok_or_else(|| {
                failure(self.label, "block glob prefix has no indexed declaration")
            })?;
            if item.kind == SymbolKind::Enum
                && self.label == enum_usage::RULE
                && !item.enum_roster_has_only_written_variants()
            {
                return Ok(GlobProvider::OpaqueEnum);
            }
            match item.kind {
                SymbolKind::Mod => modules += 1,
                SymbolKind::Enum => push(
                    self.label,
                    &mut enums,
                    EnumAlternative {
                        id,
                        members: self.enum_members(scopes, workspace, item, limits)?,
                    },
                    0,
                    limits,
                )?,
                _ => {}
            }
        }
        if modules == sites.len() {
            Ok(GlobProvider::Module)
        } else if enums.len() == sites.len() {
            Ok(GlobProvider::Enum(Rc::new(enums)))
        } else if modules == 0 && enums.is_empty() {
            Ok(GlobProvider::Other)
        } else {
            Err(failure(
                self.label,
                "block glob prefix has competing declaration kinds; qualify the import",
            ))
        }
    }

    fn enum_members(
        &self,
        scopes: &Scopes,
        workspace: &Workspace,
        item: &raf_source::Item,
        limits: &mut MatchLimits,
    ) -> Result<Rc<EnumMembers>, Error> {
        let mut enums = scopes.enums.borrow_mut();
        if let Some(members) = enums.get(&item.id) {
            return Ok(Rc::clone(members));
        }
        let capacity = scopes
            .remaining_glob_states(limits)
            .checked_sub(1)
            .ok_or_else(|| failure(self.label, "enum glob roster state limit exhausted"))?;
        let members =
            read_enum_members(workspace, item, self.label, capacity, limits)?.unwrap_or_default();
        scopes.retain_glob_states(members.len() + 1, limits)?;
        let members = Rc::new(members);
        enums.insert(item.id, Rc::clone(&members));
        Ok(members)
    }

    fn resolve_block_globs<'s>(
        &self,
        scopes: &'s Scopes,
        wanted_frame: usize,
        limits: &mut MatchLimits,
    ) -> Result<GlobPrefixes<'s>, Error> {
        let mut globs = WorkList::new();
        for (frame, declarations, _) in scopes
            .block_globs()
            .skip_while(|(frame, _, _)| *frame > wanted_frame)
        {
            self.prepare_glob_frame(scopes, frame, declarations, &mut globs, limits)?;
            self.settle_globs(scopes, &globs, limits)?;
            if !globs
                .iter()
                .take_while(|glob| glob.frame == wanted_frame)
                .any(|glob| {
                    glob.relative_prefix().is_some()
                        && (glob.expanded.sees_target_glob(frame)
                            || glob.expanded.alias_frame().is_some())
                })
            {
                break;
            }
        }
        if scopes.receiver_lookup() {
            self.propagate_glob_uncertainty(&globs, limits)?;
        }
        self.recheck_glob_routes(&globs, limits)?;
        Ok(globs)
    }

    fn recheck_glob_routes(
        &self,
        globs: &GlobPrefixes<'_>,
        limits: &mut MatchLimits,
    ) -> Result<(), Error> {
        let demand = matches!(self.visibility, Some((_, VisibilityConsumer::Target(_))));
        loop {
            let mut changed = false;
            for glob in globs.iter().filter(|glob| glob.relative_prefix().is_some()) {
                let settled = self.chain_glob(glob, globs, limits)?;
                let previous = glob.chained.get().map(|(route, _)| route);
                if glob.direct.is_none()
                    && settled.as_ref().map(|route| &route.sites)
                        != previous.map(|route| &route.sites)
                {
                    return Err(failure(
                        self.label,
                        "chained block glob prefix changes binding as imports resolve",
                    ));
                }
                // A later equivalent unguarded route can remove a guard.
                // Repeat until that proof reaches every dependent prefix.
                if demand
                    && let (Some(previous), Some(settled)) = (previous, settled)
                    && previous.guarded.get()
                    && !settled.guarded.get()
                {
                    previous.guarded.set(false);
                    changed = true;
                }
            }
            if !changed {
                return Ok(());
            }
        }
    }

    fn prepare_glob_frame<'s>(
        &self,
        scopes: &'s Scopes,
        frame: usize,
        declarations: &'s [Glob],
        globs: &mut GlobPrefixes<'s>,
        limits: &mut MatchLimits,
    ) -> Result<(), Error> {
        let receiver_lookup = scopes.receiver_lookup();
        for declaration in declarations {
            if receiver_lookup && declaration.attributes == AliasAttributes::Excluded {
                charge(self.label, limits, 1)?;
                continue;
            }
            let mut eligible =
                |alias: &Alias, namespace| self.eligible_declaration(alias, namespace);
            let Some(expanded) = scopes.expand_import(
                &declaration.path,
                declaration.absolute,
                Namespace::Type,
                Some(frame + 1),
                limits,
                &mut eligible,
            )?
            else {
                continue;
            };
            let text = expanded.text();
            charge(
                self.label,
                limits,
                text.len().try_into().unwrap_or(u64::MAX),
            )?;
            let route_uncertain = receiver_lookup && expanded.has_uncertain_alias();
            let mut prefix = ScopedGlob {
                declaration,
                frame,
                expanded,
                text,
                activation_uncertain: receiver_lookup
                    && declaration.attributes == AliasAttributes::Uncertain,
                route_uncertain: Cell::new(route_uncertain),
                direct: None,
                chained: OnceCell::new(),
            };
            if prefix.has_prefix()
                && let Some(sites) = self.indexed_in(&prefix.text, Namespace::Type, true)?
                && self.proved_glob_types(Namespace::Type, &prefix.text, &sites)?
            {
                prefix.direct = Some(self.glob_provider(scopes, &sites, limits)?);
            }
            push(self.label, globs, prefix, 0, limits)?;
        }
        Ok(())
    }

    fn settle_globs(
        &self,
        scopes: &Scopes,
        globs: &GlobPrefixes<'_>,
        limits: &mut MatchLimits,
    ) -> Result<(), Error> {
        // Settle routes through definitely active declarations first. This
        // gives a conditional declaration a chance to prove its provider's
        // namespace before it can make a competing route opaque.
        loop {
            let mut changed = false;
            for glob in globs.iter() {
                if glob.provider().is_none()
                    && let Some(route) = self.chain_glob(glob, globs, limits)?
                {
                    let provider = self.glob_provider(scopes, &route.sites, limits)?;
                    if glob.chained.set((route, provider)).is_err() {
                        return Err(failure(
                            self.label,
                            "block glob prefix already has a settled route",
                        ));
                    }
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
        Ok(())
    }

    fn propagate_glob_uncertainty(
        &self,
        globs: &GlobPrefixes<'_>,
        limits: &mut MatchLimits,
    ) -> Result<(), Error> {
        let work = globs.len().try_into().unwrap_or(u64::MAX);
        charge(self.label, limits, work)?;
        if !globs
            .iter()
            .any(|glob| glob.activation_uncertain || glob.route_uncertain.get())
        {
            return Ok(());
        }
        // All visible frames have settled. Each productive pass makes at
        // least one more route opaque, so even cycles terminate.
        loop {
            charge(self.label, limits, work)?;
            let mut changed = false;
            for glob in globs.iter() {
                let Some((head, _)) = glob.relative_prefix() else {
                    continue;
                };
                for candidate in globs.iter() {
                    charge(self.label, limits, 1)?;
                    if candidate.can_supply_prefix_of(glob)
                        && (candidate.route_uncertain.get()
                            || candidate.activation_uncertain
                                && self.glob_may_bind(
                                    candidate.prefix(),
                                    candidate.provider(),
                                    head,
                                    Namespace::Type,
                                    limits,
                                )?)
                    {
                        glob.route_uncertain.set(true);
                        changed = true;
                        break;
                    }
                }
            }
            if !changed {
                return Ok(());
            }
        }
    }

    fn chain_glob(
        &self,
        glob: &ScopedGlob<'_>,
        globs: &GlobPrefixes<'_>,
        limits: &mut MatchLimits,
    ) -> Result<Option<GlobRoute>, Error> {
        let Some((head, tail)) = glob.relative_prefix() else {
            return Ok(None);
        };
        let mut selected = GlobHead::default();
        for candidate in globs.iter() {
            charge(self.label, limits, 1)?;
            if !candidate.can_supply_prefix_of(glob) || candidate.activation_uncertain {
                continue;
            }
            match candidate.provider() {
                Some(GlobProvider::Module) => {
                    if let Some(route) =
                        self.glob_member(candidate.prefix(), head, Namespace::Type, limits)?
                    {
                        self.merge_glob_binding(
                            &mut selected,
                            (GlobBinding::Item(route), candidate.guarded()),
                            head,
                            limits,
                        )?;
                    }
                }
                Some(provider) => {
                    self.merge_glob_variant(
                        &mut selected,
                        provider,
                        head,
                        (Namespace::Type, candidate.guarded()),
                        limits,
                    )?;
                }
                None => {}
            }
        }
        let Some(binding) = selected.binding else {
            return Ok(None);
        };
        // Imports cannot select a glob binding over a distinct outer candidate.
        if selected.opaque.is_some()
            || selected.conditional_variant
            || selected.ambiguous
            || self.conflicting_outer_glob(head, Namespace::Type, &binding)?
        {
            return Ok(None);
        }
        let GlobBinding::Item(route) = binding else {
            return Ok(None);
        };
        route.guarded.set(selected.guarded);
        let route = if tail.is_empty() {
            route
        } else {
            let path = format!("{}::{}", route.path, path_text(tail, false));
            charge(
                self.label,
                limits,
                path.len().try_into().unwrap_or(u64::MAX),
            )?;
            let Some(sites) = self.indexed_in(&path, Namespace::Type, true)? else {
                return Ok(None);
            };
            GlobRoute {
                path,
                sites,
                guarded: route.guarded,
            }
        };
        Ok(self
            .proved_glob_types(Namespace::Type, &route.path, &route.sites)?
            .then_some(route))
    }

    fn conflicting_outer_glob(
        &self,
        head: &str,
        namespace: Namespace,
        binding: &GlobBinding,
    ) -> Result<bool, Error> {
        let outer = match self.query(head, namespace, true) {
            Ok(outer) => {
                if matches!(binding, GlobBinding::Item(item) if item.sites == outer.sites) {
                    return Ok(false);
                }
                outer.sites
            }
            Err(CodeResolveError::Resolve(ResolveError::Ambiguous(sites))) => sites,
            Err(
                CodeResolveError::Resolve(
                    ResolveError::NotFound(_) | ResolveError::UnresolvedSelf(_),
                )
                | CodeResolveError::AliasMember { .. },
            ) => return Ok(false),
            Err(error) => return Err(self.error(head, error)),
        };
        self.refuse_outer_conflict(head, binding.sites().chain(outer))?;
        Ok(true)
    }

    fn refuse_outer_conflict(
        &self,
        head: &str,
        mut sites: impl Iterator<Item = ItemId>,
    ) -> Result<(), Error> {
        if sites.any(|site| self.external_use(site)) {
            return Err(failure(
                self.label,
                &format!(
                    "block glob head {head:?} has distinct glob and outer bindings; qualify the import"
                ),
            ));
        }
        Ok(())
    }

    fn glob_member(
        &self,
        prefix: &str,
        head: &str,
        namespace: Namespace,
        limits: &mut MatchLimits,
    ) -> Result<Option<GlobRoute>, Error> {
        let path = format!("{prefix}::{head}");
        charge(
            self.label,
            limits,
            path.len().try_into().unwrap_or(u64::MAX),
        )?;
        Ok(self
            .indexed_in(&path, namespace, true)?
            .map(|sites| GlobRoute {
                path,
                sites,
                guarded: Cell::new(false),
            }))
    }

    fn external_use(&self, id: ItemId) -> bool {
        self.visibility.is_some_and(|(workspace, consumer)| {
            workspace
                .item(id)
                .is_some_and(|item| consumer.counts(workspace, item))
        })
    }

    fn merge_glob_binding(
        &self,
        selected: &mut GlobHead,
        (candidate, guarded): (GlobBinding, bool),
        head: &str,
        limits: &mut MatchLimits,
    ) -> Result<(), Error> {
        let Some(previous) = &selected.binding else {
            selected.binding = Some(candidate);
            selected.guarded = guarded;
            return Ok(());
        };
        let count = previous
            .sites()
            .count()
            .saturating_add(candidate.sites().count());
        charge(self.label, limits, count.try_into().unwrap_or(u64::MAX))?;
        if previous.same(&candidate) {
            selected.guarded &= guarded;
            return Ok(());
        }
        if previous
            .sites()
            .chain(candidate.sites())
            .any(|site| self.external_use(site))
        {
            return Err(failure(
                self.label,
                &format!("written path head {head:?} has competing block glob bindings"),
            ));
        }
        selected.ambiguous = true;
        Ok(())
    }

    fn query(
        &self,
        written: &str,
        namespace: Namespace,
        import: bool,
    ) -> Result<Resolution, CodeResolveError> {
        match self.owner {
            PathOwner::Item(item) if self.site.test => self.code.resolve_test_from_item_at(
                item,
                self.site.byte,
                written,
                namespace,
                import,
            ),
            PathOwner::Item(item) if import => {
                self.code
                    .resolve_import_from_item_at(item, self.site.byte, written, namespace)
            }
            PathOwner::Item(item) => {
                self.code
                    .resolve_from_item_at(item, self.site.byte, written, namespace)
            }
            PathOwner::Impl(block) => self
                .code
                .resolve_from_impl(block, written, namespace, import),
            PathOwner::File(reach) if import && self.label == enum_usage::RULE => self
                .code
                .resolve_import_from_file_reach(reach, written, namespace),
            PathOwner::File(reach) => self.code.resolve_from_file_reach(reach, written, namespace),
        }
    }

    fn resolve<'a>(
        &self,
        raw: &str,
        expanded: Option<&'a Expanded>,
        limits: &mut MatchLimits,
    ) -> Result<PathDefinition<'a>, Error> {
        charge(self.label, limits, raw.len().try_into().unwrap_or(u64::MAX))?;
        // A block binding shadows the module spelling even when its target
        // has no indexed definition. Module imports use the Source index.
        if let Some(block) = expanded.filter(|path| path.block) {
            return self.expanded(block);
        }
        if let Some(actual) = self.indexed(raw, self.site.is_import())? {
            return Ok(PathDefinition::Written(actual));
        }
        expanded.map_or(Ok(PathDefinition::Missing), |path| self.expanded(path))
    }

    fn expanded<'a>(&self, path: &'a Expanded) -> Result<PathDefinition<'a>, Error> {
        if self.unproven_shadow(path) {
            return Ok(PathDefinition::Missing);
        }
        Ok(self.indexed(&path.text(), true)?.map_or(
            PathDefinition::Unverified(&path.segments),
            PathDefinition::Expanded,
        ))
    }

    fn unproven_shadow(&self, path: &Expanded) -> bool {
        // A block import can end at a module declaration. Source can prove
        // that target without giving an indexed interpretation to block items.
        path.is_shadowed() && !(self.site.role == Role::ReceiverType && path.module_anchor())
    }
}

const VISIBILITY: &str = "visibility";

#[derive(Clone, Copy)]
pub(in crate::gate) enum VisibilityConsumer {
    Package(PackageId),
    Target(TargetId),
}

impl VisibilityConsumer {
    fn same(self, workspace: &Workspace, item: &raf_source::Item) -> bool {
        match self {
            Self::Package(package) => workspace
                .target(item.target)
                .is_some_and(|target| target.package_id == package),
            Self::Target(target) => item.target == target,
        }
    }

    fn counts(self, workspace: &Workspace, item: &raf_source::Item) -> bool {
        !self.same(workspace, item)
            && workspace
                .target(item.target)
                .is_some_and(|target| target.kind == TargetKind::Lib)
    }
}

pub(in crate::gate) fn visibility_resolution(
    workspace: &Workspace,
    consumer: VisibilityConsumer,
    result: Result<Resolution, CodeResolveError>,
) -> Result<Option<Resolution>, CodeResolveError> {
    match result {
        Ok(actual) => Ok(Some(actual)),
        Err(
            CodeResolveError::Resolve(ResolveError::NotFound(_) | ResolveError::UnresolvedSelf(_))
            | CodeResolveError::AliasMember { .. },
        ) => Ok(None),
        // Structural indexing can see alternate internal definitions of one
        // spelling, such as the test and shipping versions of a function.
        Err(ref error) if internal_ambiguity(workspace, consumer, error) => Ok(None),
        // Inherited associated candidates are outside the public declaration
        // inventory. The independently observed type prefix still has evidence.
        Err(CodeResolveError::Resolve(ResolveError::Ambiguous(items)))
            if matches!(consumer, VisibilityConsumer::Package(_))
                && items.iter().all(|&id| {
                    workspace.item(id).is_some_and(|item| {
                        item.visibility != raf_source::Vis::Public
                            && matches!(
                                item.kind,
                                SymbolKind::InherentMethod
                                    | SymbolKind::TraitImplMethod
                                    | SymbolKind::TraitDefaultMethod
                                    | SymbolKind::TraitRequiredMethod
                                    | SymbolKind::AssocType
                                    | SymbolKind::AssocConst
                            )
                    })
                }) =>
        {
            Ok(None)
        }
        Err(error) => Err(error),
    }
}

fn internal_ambiguity(
    workspace: &Workspace,
    consumer: VisibilityConsumer,
    error: &CodeResolveError,
) -> bool {
    let CodeResolveError::Resolve(ResolveError::Ambiguous(items)) = error else {
        return false;
    };
    items.iter().all(|&id| {
        workspace
            .item(id)
            .is_some_and(|item| consumer.same(workspace, item))
    })
}

/// One consuming Rust target and the context of a written use.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(in crate::gate) struct UseSite {
    pub(in crate::gate) target: TargetId,
    pub(in crate::gate) test: bool,
    pub(in crate::gate) uncertain: bool,
}

type Uses<C> = BTreeMap<ItemId, BTreeMap<C, BTreeSet<String>>>;

#[derive(Default)]
pub(in crate::gate) struct DemandPaths {
    pub(in crate::gate) by_item: Uses<UseSite>,
    pub(in crate::gate) macros: BTreeSet<TargetId>,
    pub(in crate::gate) methods: BTreeMap<String, BTreeSet<TargetId>>,
}

/// Distinct written paths by defining item and consuming package or target.
#[derive(Default)]
pub(in crate::gate) struct CrossPackagePaths {
    pub(in crate::gate) by_item: Uses<PackageId>,
    pub(in crate::gate) demand: Option<DemandPaths>,
    retained: usize,
}

impl CrossPackagePaths {
    pub(in crate::gate) const fn retained(&self) -> usize {
        self.retained
    }

    pub(in crate::gate) fn demand() -> Self {
        Self {
            demand: Some(DemandPaths::default()),
            ..Self::default()
        }
    }

    pub(in crate::gate) fn consumer(
        &self,
        workspace: &Workspace,
        id: TargetId,
    ) -> Result<VisibilityConsumer, Error> {
        if self.demand.is_some() {
            Ok(VisibilityConsumer::Target(id))
        } else {
            let target = workspace
                .target(id)
                .ok_or_else(|| failure(VISIBILITY, "written path has no consuming target"))?;
            Ok(VisibilityConsumer::Package(target.package_id))
        }
    }

    fn coverage_gap(
        &mut self,
        file: &SourceFile,
        method: Option<&str>,
        limits: &mut MatchLimits,
    ) -> Result<(), Error> {
        let Some(demand) = self.demand.as_mut() else {
            return Ok(());
        };
        let targets = match method {
            Some(name) => demand.methods.entry(name.to_owned()).or_default(),
            None => &mut demand.macros,
        };
        for reach in &file.reached {
            charge(VISIBILITY, limits, 1)?;
            if !targets.contains(&reach.target) {
                if self.retained >= limits.states {
                    return Err(failure(
                        VISIBILITY,
                        "visibility evidence state limit exhausted",
                    ));
                }
                targets.insert(reach.target);
                self.retained += 1;
            }
        }
        Ok(())
    }
    fn record_occurrence(
        &mut self,
        workspace: &Workspace,
        consumer: UseSite,
        definition: ItemId,
        written: &str,
        (site, opaque): (&Site<'_>, Option<&str>),
        limits: &MatchLimits,
    ) -> Result<(), Error> {
        let scope = self.consumer(workspace, consumer.target)?;
        if let Some(opaque) = opaque
            && workspace
                .item(definition)
                .is_some_and(|item| scope.counts(workspace, item))
        {
            return Err(Error::Source {
                file: site.file.path.to_string(),
                line: site.line,
                reason: format!(
                    "visibility path {written:?}: unindexed block glob {opaque:?} may change its binding; qualify the path or use an explicit import"
                ),
            });
        }
        self.record(workspace, consumer, definition, written, limits)
    }

    pub(in crate::gate) fn record(
        &mut self,
        workspace: &Workspace,
        consumer: UseSite,
        definition: ItemId,
        written: &str,
        limits: &MatchLimits,
    ) -> Result<(), Error> {
        let item = workspace
            .item(definition)
            .ok_or_else(|| failure(VISIBILITY, "resolved path has no defining item"))?;
        let target = workspace
            .target(item.target)
            .ok_or_else(|| failure(VISIBILITY, "resolved path has no defining target"))?;
        if target.kind != TargetKind::Lib || workspace.same_source(item).is_empty() {
            return Ok(());
        }
        let paths = if let Some(demand) = self.demand.as_mut() {
            if item.target == consumer.target {
                return Ok(());
            }
            demand
                .by_item
                .entry(definition)
                .or_default()
                .entry(consumer)
                .or_default()
        } else {
            let package = workspace
                .target(consumer.target)
                .ok_or_else(|| failure(VISIBILITY, "written path has no consuming target"))?
                .package_id;
            if target.package_id == package {
                return Ok(());
            }
            self.by_item
                .entry(definition)
                .or_default()
                .entry(package)
                .or_default()
        };
        if paths.contains(written) {
            return Ok(());
        }
        if self.retained >= limits.states {
            return Err(failure(VISIBILITY, "written path state limit exhausted"));
        }
        paths.insert(written.to_owned());
        self.retained += 1;
        Ok(())
    }
}

fn cross_package_uses(
    workspace: &Workspace,
    code: &CodeResolver<'_>,
    (owners, blocks): (&[&raf_source::Item], &[ImplBlock]),
    scopes: &Scopes,
    path: &syn::Path,
    site: &Site<'_>,
    (paths, limits): (&mut CrossPackagePaths, &mut MatchLimits),
) -> Result<bool, Error> {
    let written = segments(path);
    let absolute = path.leading_colon.is_some();
    let raw = path_text(&written, absolute);
    let glob_spelling = (site.role == Role::Glob).then(|| format!("{raw}::*"));
    let observed = glob_spelling.as_deref().unwrap_or(&raw);
    let textual_macro = site.role == Role::Macro
        && !absolute
        && written.len() == 1
        && scopes.has_textual_macro(&written[0], limits)?;
    let in_impl = |owner: &&raf_source::Item| blocks.is_empty() || owner.kind != SymbolKind::Mod;
    let owner_contexts = owners.iter().copied().filter(in_impl).map(|item| {
        (
            PathOwner::Item(item.id),
            item.target,
            item.test != TestRole::None,
        )
    });
    let impl_contexts = blocks
        .iter()
        .filter(|block| {
            !owners
                .iter()
                .copied()
                .filter(in_impl)
                .any(|item| item.target == block.target)
        })
        .map(|block| {
            (
                PathOwner::Impl(block.id),
                block.target,
                block.test != TestRole::None,
            )
        });
    let file_contexts = site
        .file
        .reached
        .iter()
        .filter(|reach| {
            !site.is_import()
                && blocks.is_empty()
                && (owners.is_empty() || site.file_scope)
                && !owners.iter().any(|item| {
                    item.target == reach.target
                        && code
                            .reading_module(item.id, site.byte)
                            .is_ok_and(|module| module == reach.module_path.as_str())
                })
        })
        .map(|reach| (PathOwner::File(reach), reach.target, reach.test));
    let mut classified = None;
    for (owner, target, test) in owner_contexts.chain(impl_contexts).chain(file_contexts) {
        let consumer = paths.consumer(workspace, target)?;
        let lookup = Lookup {
            code,
            owner,
            site,
            label: VISIBILITY,
            visibility: Some((workspace, consumer)),
            receiver_workspace: None,
            enum_impl: None,
        };
        let (expanded, glob) = scopes.with_test_locals(test || site.test, || {
            lookup.visibility_binding(scopes, &written, absolute, limits)
        })?;
        let (definition, guarded) = match glob.definition {
            Some(definition) => (definition, glob.guarded),
            None => (
                lookup.resolve(&raw, expanded.as_ref(), limits)?,
                expanded.as_ref().is_some_and(|path| path.guarded_alias),
            ),
        };
        let actual = visible_definitions(&definition, &lookup, &raw, textual_macro)?;
        if site.role == Role::Pattern
            && !classify_pattern(
                workspace,
                VISIBILITY,
                actual,
                glob.variant.as_ref().is_some_and(|variant| variant.unit),
                &mut classified,
            )?
        {
            continue;
        }
        let consumer = lookup.use_site(
            target,
            test,
            paths.demand.is_some() && !actual.is_empty(),
            (&raw, guarded),
        )?;
        let provenance = (site, glob.opaque.as_deref());
        for &definition in actual {
            paths.record_occurrence(
                workspace, consumer, definition, observed, provenance, limits,
            )?;
        }
    }
    Ok(classified.unwrap_or(false))
}

impl Lookup<'_, '_> {
    fn visibility_binding(
        &self,
        scopes: &Scopes,
        written: &[String],
        absolute: bool,
        limits: &mut MatchLimits,
    ) -> Result<(Option<Expanded>, GlobLookup), Error> {
        let expanded = self.visible_expansion(scopes, written, absolute, None, limits)?;
        let glob = self.glob_occurrence(scopes, written, absolute, expanded.as_ref(), limits)?;
        Ok((expanded, glob))
    }

    fn use_site(
        &self,
        target: TargetId,
        test: bool,
        check_context: bool,
        (written, guarded): (&str, bool),
    ) -> Result<UseSite, Error> {
        Ok(UseSite {
            target,
            test: test || self.site.test,
            uncertain: self.site.uncertain
                || (check_context && (guarded || self.conditional_visibility_context(written)?)),
        })
    }

    fn conditional_visibility_context(&self, written: &str) -> Result<bool, Error> {
        let result = match self.owner {
            PathOwner::Item(item) => self
                .code
                .has_unconditional_reading_module(item, self.site.byte),
            PathOwner::File(reach) => self.code.has_unconditional_file_reach(reach),
            PathOwner::Impl(_) => return Ok(true),
        };
        result
            .map(|unconditional| !unconditional)
            .map_err(|error| self.error(written, error))
    }
}

fn visible_definitions<'a>(
    definition: &'a PathDefinition<'_>,
    lookup: &Lookup<'_, '_>,
    written: &str,
    textual_macro: bool,
) -> Result<&'a [ItemId], Error> {
    let actual = match definition {
        PathDefinition::Written(actual) | PathDefinition::Expanded(actual) => actual.as_slice(),
        PathDefinition::Missing | PathDefinition::Unverified(_) => &[],
    };
    if textual_macro && actual.iter().any(|&id| lookup.external_use(id)) {
        return Err(failure(
            VISIBILITY,
            &format!("written macro {written:?} has competing textual and path-based bindings"),
        ));
    }
    Ok(actual)
}

fn classify_pattern(
    workspace: &Workspace,
    label: &str,
    sites: &[ItemId],
    unit_variant: bool,
    classified: &mut Option<bool>,
) -> Result<bool, Error> {
    use raf_source::FieldShape;

    let mut kind = None;
    for &site in sites {
        let item = workspace
            .item(site)
            .ok_or_else(|| failure(label, "resolved pattern constant has no source item"))?;
        let constant = matches!(item.kind, SymbolKind::Const | SymbolKind::AssocConst)
            || (item.kind == SymbolKind::Struct && item.shape == Some(FieldShape::Unit));
        if kind
            .replace(constant)
            .is_some_and(|previous| previous != constant)
        {
            return Err(failure(
                label,
                "pattern identifier has mixed constant/binding definitions; provide an unambiguous source context",
            ));
        }
    }
    let constant = kind.unwrap_or(unit_variant);
    if classified
        .replace(constant)
        .is_some_and(|previous| previous != constant)
    {
        return Err(failure(
            label,
            "pattern identifier changes binding meaning across source reaches; provide an unambiguous source context",
        ));
    }
    Ok(constant)
}

/// Indexed namespaces select imports; an entirely unindexed target stays
/// an unverified syntax observation, never a provider identity.
pub(in crate::gate) fn import_eligible(
    code: &CodeResolver<'_>,
    owner: ItemId,
    byte: usize,
    alias: &Alias,
    namespace: Namespace,
) -> Result<bool, CodeResolveError> {
    let text = path_text(&alias.path, alias.absolute);
    eligible_namespace(namespace, |space| {
        source_namespace(code.resolve_import_from_item_at(owner, byte, &text, space))
    })
}

fn source_namespace(
    result: Result<Resolution, CodeResolveError>,
) -> Result<bool, CodeResolveError> {
    match result {
        Ok(_) => Ok(true),
        Err(CodeResolveError::Resolve(ResolveError::NotFound(_))) => Ok(false),
        Err(error) => Err(error),
    }
}

fn eligible_namespace<E>(
    namespace: Namespace,
    mut resolve: impl FnMut(Namespace) -> Result<bool, E>,
) -> Result<bool, E> {
    if resolve(namespace)? {
        return Ok(true);
    }
    for other in Namespace::ALL {
        if other == namespace {
            continue;
        }
        if resolve(other)? {
            return Ok(false);
        }
    }
    Ok(true)
}

fn constant<'w>(
    workspace: &'w Workspace,
    code: &CodeResolver<'_>,
    file: &SourceFile,
    id: &str,
    name: &syn::Ident,
    cache: &mut OwnerCache<'w>,
    limits: &mut MatchLimits,
) -> Result<bool, Error> {
    let site = Site::at(file, name.span(), Role::Path, Namespace::Value, false);
    let written = name.unraw().to_string();
    let mut classified = None;
    let owners = cache.get(workspace, file, site.byte, limits)?;
    for owner in owners {
        let sites = match code.resolve_from_item_at(owner.id, site.byte, &written, Namespace::Value)
        {
            Ok(resolution) => resolution.sites,
            Err(CodeResolveError::Resolve(ResolveError::NotFound(_))) => Vec::new(),
            Err(error) => return Err(query_error(id, &site, error)),
        };
        classify_pattern(workspace, id, &sites, false, &mut classified)?;
    }
    Ok(classified.unwrap_or(false))
}

fn alias_matches(
    lookup: &Lookup<'_, '_>,
    expected: &Compiled<'_>,
    actual: &[ItemId],
    owner: &raf_source::Item,
    alias_context: Option<(&Workspace, &FileCtx)>,
    limits: &mut MatchLimits,
) -> Result<bool, Error> {
    let Some((workspace, context)) = alias_context else {
        return Ok(false);
    };
    let Some(targets) = expected.sites.get(&Namespace::Type) else {
        return Ok(false);
    };
    if !expected.follows_written_aliases || lookup.site.namespace != Namespace::Type {
        return Ok(false);
    }
    let mut aliases = actual
        .iter()
        .copied()
        .filter(|id| {
            workspace.item(*id).is_some_and(|item| {
                item.kind == SymbolKind::TypeAlias
                    && item.file.authority() == SourceAuthorityId::FIRST_PARTY
            })
        })
        .peekable();
    if aliases.peek().is_none() {
        return Ok(false);
    }
    let admitted = crate::gate::evaluate::file_scope(
        expected.pattern,
        (&lookup.site.file.path, lookup.site.byte, lookup.site.line),
        Some(std::slice::from_ref(&owner.id)),
        (workspace, lookup.code),
        Some(context),
        limits,
    )?
    .unwrap_or_else(|| {
        workspace.target(owner.target).is_some_and(|target| {
            expected
                .pattern
                .scope
                .admits_item(target.kind, workspace.is_shipping(owner))
        })
    });
    if !admitted {
        return Ok(false);
    }
    for id in aliases {
        if lookup
            .nominal_alias(id, limits)?
            .is_some_and(|id| targets.contains(&id))
        {
            return Ok(true);
        }
    }
    Ok(false)
}

impl Lookup<'_, '_> {
    fn nominal_alias(&self, id: ItemId, limits: &mut MatchLimits) -> Result<Option<ItemId>, Error> {
        let (target, usage) = self
            .code
            .unconditional_nominal_alias(id)
            .map_err(|error| query_error(self.label, self.site, error))?;
        charge(
            self.label,
            limits,
            usage.work.try_into().unwrap_or(u64::MAX),
        )?;
        Ok(target)
    }
}

fn matches(
    owners: &[&raf_source::Item],
    code: &CodeResolver<'_>,
    scopes: &Scopes,
    expected: &Compiled<'_>,
    (path, site): (&syn::Path, &Site<'_>),
    alias_context: Option<(&Workspace, &FileCtx)>,
    limits: &mut MatchLimits,
) -> Result<bool, Error> {
    let written = segments(path);
    let named_macro = expected.role == Role::Macro && expected.spelling.len() == 1;
    if named_macro && written.last() == expected.spelling.last() {
        return Ok(true);
    }
    let absolute = path.leading_colon.is_some();
    let raw = path_text(&written, absolute);
    if owners.is_empty() {
        return Err(failure(
            &expected.pattern.id,
            "path occurrence has no source owner",
        ));
    }
    let declares = |actual: &[ItemId]| {
        expected
            .sites
            .get(&site.namespace)
            .is_some_and(|wanted| actual.iter().any(|id| wanted.contains(id)))
    };
    for owner in owners {
        let lookup = Lookup {
            code,
            owner: PathOwner::Item(owner.id),
            site,
            label: &expected.pattern.id,
            visibility: None,
            receiver_workspace: None,
            enum_impl: None,
        };
        let LexicalPath::Accessible(expanded) =
            lookup.lexical(scopes, &written, absolute, limits)?
        else {
            continue;
        };
        if named_macro {
            if expanded
                .as_ref()
                .is_some_and(|expanded| expanded.segments.last() == expected.spelling.last())
            {
                return Ok(true);
            }
            continue;
        }
        let matched = match lookup.resolve(&raw, expanded.as_ref(), limits)? {
            PathDefinition::Written(actual) => {
                declares(&actual)
                    || (expected.spelling.len() == 1
                        && expected.sites.is_empty()
                        && written == expected.spelling)
                    || alias_matches(&lookup, expected, &actual, owner, alias_context, limits)?
            }
            PathDefinition::Expanded(actual) => {
                declares(&actual)
                    || alias_matches(&lookup, expected, &actual, owner, alias_context, limits)?
            }
            PathDefinition::Unverified(spelling) => {
                expected.sites.is_empty() && spelling == expected.spelling
            }
            PathDefinition::Missing => false,
        };
        if matched {
            return Ok(true);
        }
    }
    Ok(false)
}

fn indexed_definitions(
    lookup: &Lookup<'_, '_>,
    scopes: &Scopes,
    path: &syn::Path,
    limits: &mut MatchLimits,
) -> Result<Vec<ItemId>, Error> {
    let written = segments(path);
    let absolute = path.leading_colon.is_some();
    let raw = path_text(&written, absolute);
    let LexicalPath::Accessible(expanded) = lookup.lexical(scopes, &written, absolute, limits)?
    else {
        return Ok(Vec::new());
    };
    // A module declaration is resolved by Source; only a block shadow
    // prevents reading the indexed path.
    if expanded.as_ref().is_some_and(|path| {
        path.block && lookup.unproven_shadow(path)
            || scopes.receiver_lookup() && path.has_uncertain_alias()
    }) {
        return Ok(Vec::new());
    }
    let glob = lookup.glob_occurrence(scopes, &written, absolute, expanded.as_ref(), limits)?;
    if glob.opaque.is_some() {
        return Ok(Vec::new());
    }
    let definition = match glob.definition {
        Some(definition) => definition,
        None => lookup.resolve(&raw, expanded.as_ref(), limits)?,
    };
    Ok(match definition {
        PathDefinition::Written(actual) | PathDefinition::Expanded(actual) => actual,
        PathDefinition::Missing | PathDefinition::Unverified(_) => Vec::new(),
    })
}

#[cfg(test)]
mod tests {
    use std::fmt::Write as _;

    use super::{CrossPackagePaths, OwnerCache, visit};
    use purrdf_jsonschema::ecma::MatchLimits;
    use raf_source::{LoadOptions, MemoryTree, RelPath, Workspace};

    #[test]
    #[cfg_attr(
        test,
        expect(
            clippy::unwrap_used,
            reason = "a failed fixture operation is a test failure at the point of use"
        )
    )]
    fn repeated_glob_paths_reuse_work_without_merging_distinct_source_reaches() {
        // The two reaches use different actual providers of the same head.
        // Repeated calls fit the work grant only with retained declaration work.
        let mut definitions = String::from(
            "pub mod scope_0 { pub fn hit() {} }\npub mod scope_1 { pub fn hit() {} }\n",
        );
        let mut consumer = String::from("fn observe() { use super::provider::*;\n");
        for index in 2..30 {
            writeln!(definitions, "pub mod scope_{index} {{}}").unwrap();
            writeln!(consumer, "use dep::scope_{index}::*;").unwrap();
        }
        for _ in 0..500 {
            consumer.push_str("hit();\n");
        }
        consumer.push('}');
        let tree = MemoryTree::from([
            (
                "Cargo.toml",
                "[workspace]\nmembers=['dep','client']\nresolver='2'\n",
            ),
            (
                "dep/Cargo.toml",
                "[package]\nname='dep'\nversion='0.1.0'\nedition='2024'\n",
            ),
            ("dep/src/lib.rs", definitions.as_str()),
            (
                "client/Cargo.toml",
                "[package]\nname='client'\nversion='0.1.0'\nedition='2024'\n[dependencies]\ndep={path='../dep'}\n",
            ),
            ("client/src/lib.rs", "mod a; mod b;"),
            (
                "client/src/a.rs",
                "pub use dep::scope_0 as provider; #[path=\"shared.rs\"] mod shared;",
            ),
            (
                "client/src/b.rs",
                "pub use dep::scope_1 as provider; #[path=\"shared.rs\"] mod shared;",
            ),
            ("client/src/shared.rs", consumer.as_str()),
        ]);
        let workspace =
            Workspace::load_members(&tree, &RelPath::root(), &LoadOptions::default()).unwrap();
        let file = workspace
            .file(&RelPath::new("client/src/shared.rs").unwrap())
            .unwrap();
        let code = workspace.code_resolver().unwrap();
        let observe = |steps| {
            let mut paths = CrossPackagePaths::default();
            let mut limits = MatchLimits {
                steps,
                states: 4_096,
            };
            raf_source::parse_source(&file.path, &file.text, |syntax| {
                visit::references(&workspace, &code, file, syntax, &mut limits, &mut paths)
            })
            .unwrap()?;
            Ok::<_, crate::Error>(paths)
        };
        let paths = observe(250_000).unwrap();
        for symbol in ["dep::scope_0::hit", "dep::scope_1::hit"] {
            let sites = workspace.resolve(symbol).unwrap().sites;
            assert!(
                sites
                    .iter()
                    .any(|id| paths.by_item.get(id).is_some_and(|uses| {
                        uses.values().any(|written| written.contains("hit"))
                    })),
                "missing {symbol}"
            );
        }
        assert!(matches!(observe(4_096), Err(error) if error.to_string().contains("step limit")));
    }

    #[test]
    #[cfg_attr(
        test,
        expect(
            clippy::unwrap_used,
            reason = "a failed fixture operation is a test failure at the point of use"
        )
    )]
    fn ownership_scans_spend_the_grant_once_per_byte_and_bound_retention() {
        let mut source = String::new();
        for index in 0..64 {
            writeln!(source, "pub fn owner_{index}(){{}}").unwrap();
        }
        let tree = MemoryTree::from([
            ("Cargo.toml", "[package]\nname='demo'\nversion='0.1.0'\n"),
            ("src/lib.rs", source.as_str()),
        ]);
        let workspace = Workspace::load(&tree, &["."]).unwrap();
        let file = workspace.files().next().unwrap();
        let count = workspace.item_count_in(&file.path);
        assert_eq!(count, workspace.items_in(&file.path).count());
        let mut cache = OwnerCache::default();
        let mut limits = MatchLimits {
            steps: 10_000,
            states: 128,
        };
        let first = cache.get(&workspace, file, 0, &mut limits).unwrap();
        assert_eq!(first.len(), 1);
        assert_eq!(first[0].path, "demo::owner_0");
        // A repeated lookup can afford only the already stored result.
        limits.steps = 32;
        assert_eq!(
            cache.get(&workspace, file, 0, &mut limits).unwrap()[0].path,
            "demo::owner_0"
        );
        let second = file.text.find("owner_42").unwrap();
        limits.steps = 32;
        assert!(
            cache
                .get(&workspace, file, second, &mut limits)
                .unwrap_err()
                .to_string()
                .contains("step limit")
        );
        limits.steps = 10_000;
        assert_eq!(
            cache.get(&workspace, file, second, &mut limits).unwrap()[0].path,
            "demo::owner_42"
        );
        // Visibility retains a single result but reuses the span index for
        // distinct, nonsequential bytes under a grant too small for a scan.
        let mut visibility = OwnerCache::one_occurrence();
        visibility
            .get(&workspace, file, second, &mut limits)
            .unwrap();
        for index in [63, 2, 29, 0] {
            limits.steps = 64;
            let byte = file.text.find(&format!("owner_{index}(")).unwrap();
            let owners = visibility.get(&workspace, file, byte, &mut limits).unwrap();
            assert_eq!(owners.len(), 1);
            assert_eq!(owners[0].path, format!("demo::owner_{index}"));
        }
        let mut refused = OwnerCache::default();
        limits.states = 0;
        assert!(
            refused
                .get(&workspace, file, 0, &mut limits)
                .unwrap_err()
                .to_string()
                .contains("state limit")
        );
        let mut generous = OwnerCache::default();
        limits.steps = 10_000;
        limits.states = usize::MAX;
        assert_eq!(
            generous.get(&workspace, file, 0, &mut limits).unwrap()[0].path,
            "demo::owner_0"
        );
    }
}
