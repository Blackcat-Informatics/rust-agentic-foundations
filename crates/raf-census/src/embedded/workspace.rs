// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! Source-owned function collection. Every accepted physical body keeps all
//! of its actual indexed reaches, independently of its presentation symbol.

use raf_source::{Item, SourceFile, StandardMacros, SymbolKind, Workspace};
use syn::punctuated::Pair;
use syn::visit::{self, Visit};

use super::analysis::{Analysis, Function, Origin, SourceFailure};
use super::attributes::{self, Presence};
use super::collect::{self, Failure};
use super::context::{Ancestry, Policy, Records, Site};
use super::coordinates::Coordinates;
use super::derives::Derives;
use super::names;
use super::native_spans;
use super::prelude::Prelude;
use super::resource::{Meter, Refusal, Scratch};
use super::scopes::{FilePolicy, Scopes};
use super::tokens;
use crate::syntax::item_attributes;

#[derive(Clone, Copy)]
enum Kind {
    Free,
    Inherent,
    TraitImpl,
    TraitDefault,
}

impl Kind {
    const fn matches(self, symbol: SymbolKind) -> bool {
        matches!(
            (self, symbol),
            (Self::Free, SymbolKind::Fn)
                | (Self::Inherent, SymbolKind::InherentMethod)
                | (Self::TraitImpl, SymbolKind::TraitImplMethod)
                | (Self::TraitDefault, SymbolKind::TraitDefaultMethod)
        )
    }
}

/// Collect only original source data. Native parser/lexer storage still has
/// its separate envelope; these limits cover retained facts and metered work.
pub(super) fn collect_with(
    workspace: &Workspace,
    work_limit: usize,
    memory_limit: usize,
    derives: Derives,
) -> Result<Analysis<'_>, SourceFailure<'_>> {
    let mut analysis = Analysis::new(work_limit, memory_limit);
    analysis.derives = derives;
    analysis.workspace = Some(workspace);
    let mut ancestry = Ancestry::new(workspace, &analysis.meter)?;
    while let Some(ready) = ancestry.next(&analysis.meter)? {
        let (file, profile, enclosing) = (ready.file, ready.profile, ready.enclosing);
        let Records { sites, left_out } = ancestry.records(&ready);
        let own;
        (analysis, own) =
            analysis.inspect_source_with_tokens(file, move |analysis, syntax, original| {
                let coordinates = Coordinates::new(
                    &file.text,
                    syntax.shebang.as_deref(),
                    analysis.registered,
                    &analysis.meter,
                )
                .map_err(|cause| Failure { byte: 0, cause })?;
                let mut failure = None;
                let result = (|| {
                    // A crate root is always selected. The ancestry refuses a root attribute
                    // when another selected path makes the file a module.
                    let mut crate_root = false;
                    for reach in &file.reached {
                        analysis.meter.work(1)?;
                        let target = workspace
                            .target(reach.target)
                            .ok_or(Refusal::Invariant("a source reach lost its actual target"))?;
                        analysis
                            .meter
                            .work(reach.module_path.len().max(target.crate_path.len()))?;
                        crate_root |= reach.module_path.as_str() == target.crate_path;
                    }
                    analysis.meter.work(file.text.len())?;
                    let original = tokens::inventory(original, &analysis.meter, &coordinates)?;
                    if !analysis.macro_path {
                        analysis.macro_path =
                            tokens::macro_path(original.as_slice(), &file.text, &analysis.meter)?;
                    }
                    // Scopes borrow the same account as the lexical inventory;
                    // on every exit they must drop before that inventory.
                    let mut scopes =
                        Scopes::with_prelude(&file.text, &analysis.meter, profile, &coordinates);
                    scopes.resolve_imports(workspace, file);
                    scopes.declare(&analysis.derives);
                    if !scopes.enter_module(&syntax.items, &syntax.attrs, crate_root)? {
                        // The file's own attributes remove everything in it.
                        let whole = collect::Span {
                            start: 0,
                            end: file.text.len(),
                        };
                        analysis
                            .meter
                            .push_retained(left_out, LeftOut { file, span: whole })?;
                        return Ok(FilePolicy {
                            absent: true,
                            ..FilePolicy::default()
                        });
                    }
                    scopes.descendant_prelude().inspect_err(|&cause| {
                        failure = Some(Failure {
                            byte: scopes.refusal_byte().unwrap_or(0),
                            cause,
                        });
                    })?;
                    let own = scopes.file_policy(&syntax.attrs)?;
                    let first = analysis.functions.len();
                    let first_left_out = left_out.len();
                    let mut walk = Walk {
                        workspace,
                        file,
                        functions: &mut analysis.functions,
                        unexpanded: &mut analysis.unexpanded,
                        values: &mut analysis.values,
                        sites,
                        modules: Scratch::new(&analysis.meter),
                        enclosing,
                        left_out,
                        meter: &analysis.meter,
                        original: original.as_slice(),
                        coordinates: &coordinates,
                        failure: None,
                    };
                    let result = walk
                        .items(&syntax.items, &mut scopes)
                        .and_then(|()| walk.closed(first, first_left_out, &scopes));
                    failure = walk.failure;
                    result.map(|()| own)
                })();
                let own = result.map_err(|cause| failure.unwrap_or(Failure { byte: 0, cause }))?;
                drop(coordinates);
                Ok(own)
            })?;
        ancestry.collected(&ready, own);
    }
    analysis.left_out = ancestry.release(&analysis.meter);
    analysis.order_functions()?;
    Ok(analysis)
}

/// Code that the declared configuration removes, the input of a macro in item position, or
/// an item with a value. No function in it is compared.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct LeftOut<'source> {
    pub(super) file: &'source SourceFile,
    pub(super) span: collect::Span,
}

/// The first token after the name of a function.
fn parameters(signature: &syn::Signature) -> proc_macro2::Span {
    signature
        .generics
        .lt_token
        .as_ref()
        .map_or_else(|| signature.paren_token.span.open(), |open| open.spans[0])
}

#[derive(Clone, Copy)]
struct Inline {
    declaration: collect::Span,
    profile: Prelude,
}

struct Walk<'source, 'borrow> {
    workspace: &'source Workspace,
    file: &'source SourceFile,
    functions: &'borrow mut Vec<Function<'source>>,
    /// The input of each macro in item position.
    unexpanded: &'borrow mut Vec<LeftOut<'source>>,
    /// The items, associated constants and types, and headers that can hold a function in a
    /// value.
    values: &'borrow mut Vec<LeftOut<'source>>,
    /// The prelude policy of each outline module, for the file that it declares.
    sites: &'borrow mut [Site],
    /// The prelude policy of each inline module, an outer one before the ones inside it.
    modules: Scratch<'borrow, Inline>,
    /// What the code around the declaration of this file decides about every body in it.
    enclosing: Presence,
    /// The items that the declared configuration leaves out, in source order.
    left_out: &'borrow mut Vec<LeftOut<'source>>,
    meter: &'borrow Meter,
    original: &'borrow [tokens::Lexeme],
    coordinates: &'borrow Coordinates<'source, 'borrow>,
    failure: Option<Failure>,
}

impl<'source, 'meter> Walk<'source, 'meter> {
    fn items(
        &mut self,
        items: &[syn::Item],
        scopes: &mut Scopes<'source, 'meter>,
    ) -> Result<(), Refusal> {
        for item in items {
            let ends = native_spans::statement::item_ends(item, self.coordinates)?;
            let anchor = ends.map_or_else(proc_macro2::Span::call_site, |ends| ends.0);
            let byte = self.coordinates.range(anchor)?.start;
            let result = (|| {
                self.meter.work(1)?;
                let attrs = item_attributes(item);
                if attributes::list(attrs, self.coordinates)? == Presence::LeftOut {
                    let ends = ends.ok_or(Refusal::Invariant(
                        "an item with an attribute has no source span",
                    ))?;
                    return self.leave_out(ends);
                }
                if !self.sites.is_empty()
                    && !matches!(item, syn::Item::Mod(_))
                    && let Some(ends) = ends
                    && Site::within(self.sites, self.meter, self.code(ends)?.span)?
                {
                    let mut nested = BlockModules {
                        sites: self.sites,
                        coordinates: self.coordinates,
                        scopes,
                        presence: self.enclosing,
                        in_module: true,
                        failure: None,
                    };
                    nested.visit_item(item);
                    if let Some(cause) = nested.failure {
                        return Err(cause);
                    }
                }
                match item {
                    syn::Item::Fn(function) => self.function(
                        &function.sig,
                        &function.block,
                        &function.attrs,
                        native_spans::function(function, self.meter)?,
                        Kind::Free,
                        Presence::Present,
                        scopes,
                    )?,
                    syn::Item::Mod(module) => {
                        scopes.enter_declared_module(module)?;
                        scopes.descendant_prelude()?;
                        let profile = scopes.profile()?;
                        if let Some((_, items)) = &module.content {
                            self.modules.push(Inline {
                                declaration: self
                                    .code(native_spans::module(module, self.meter)?)?
                                    .span,
                                profile,
                            })?;
                            self.items(items, scopes)?;
                        } else {
                            let byte = self.coordinates.range(module.ident.span())?.start;
                            let policy = Policy::Selected(profile, self.enclosing);
                            Site::record(self.sites, self.meter, byte, policy)?;
                        }
                        scopes.leave()?;
                    }
                    syn::Item::Impl(block) => self.implementation(block, scopes)?,
                    syn::Item::Trait(block) => self.definition(block, scopes)?,
                    syn::Item::Macro(call) => self.unexpanded(&call.mac)?,
                    syn::Item::Use(_) | syn::Item::ExternCrate(_) => {}
                    _ => {
                        if let Some(ends) = ends {
                            self.value(ends)?;
                        }
                    }
                }
                Ok(())
            })();
            if let Err(cause) = result {
                let byte = scopes.refusal_byte().unwrap_or(byte);
                self.failure.get_or_insert(Failure { byte, cause });
                return Err(cause);
            }
        }
        Ok(())
    }

    fn implementation(
        &mut self,
        block: &syn::ItemImpl,
        scopes: &mut Scopes<'source, 'meter>,
    ) -> Result<(), Refusal> {
        let presence = self.block(&block.attrs, &block.generics, scopes)?;
        self.header((block.impl_token.span, block.brace_token.span.open()))?;
        let kind = if block.trait_.is_some() {
            Kind::TraitImpl
        } else {
            Kind::Inherent
        };
        for item in &block.items {
            self.meter.work(1)?;
            if let syn::ImplItem::Macro(call) = item {
                self.unexpanded(&call.mac)?;
            }
            if let syn::ImplItem::Const(value) = item {
                let last = value.semi_token.spans[0];
                self.value((value.const_token.span, last))?;
            }
            if let syn::ImplItem::Type(alias) = item {
                self.header((alias.type_token.span, alias.semi_token.spans[0]))?;
            }
            if let syn::ImplItem::Fn(function) = item {
                self.function(
                    &function.sig,
                    &function.block,
                    &function.attrs,
                    native_spans::method(function, self.meter)?,
                    kind,
                    presence,
                    scopes,
                )?;
            }
        }
        scopes.leave()
    }

    fn definition(
        &mut self,
        block: &syn::ItemTrait,
        scopes: &mut Scopes<'source, 'meter>,
    ) -> Result<(), Refusal> {
        let presence = self.block(&block.attrs, &block.generics, scopes)?;
        self.header((block.trait_token.span, block.brace_token.span.open()))?;
        for item in &block.items {
            self.meter.work(1)?;
            if let syn::TraitItem::Macro(call) = item {
                self.unexpanded(&call.mac)?;
            }
            if let syn::TraitItem::Const(value) = item {
                let last = value.semi_token.spans[0];
                self.value((value.const_token.span, last))?;
            }
            if let syn::TraitItem::Type(alias) = item {
                self.header((alias.type_token.span, alias.semi_token.spans[0]))?;
            }
            if let syn::TraitItem::Fn(function) = item
                && let Some(end) = &function.semi_token
            {
                self.header((parameters(&function.sig), end.spans[0]))?;
            }
            if let syn::TraitItem::Fn(function) = item
                && let Some(body) = &function.default
            {
                self.function(
                    &function.sig,
                    body,
                    &function.attrs,
                    native_spans::trait_function(function, self.meter)?,
                    Kind::TraitDefault,
                    presence,
                    scopes,
                )?;
            }
        }
        scopes.leave()
    }

    /// Enter the generic parameters of an impl or a trait. The result is what its attributes
    /// and those of the parameters decide about each body in it.
    fn block(
        &self,
        attrs: &[syn::Attribute],
        generics: &syn::Generics,
        scopes: &mut Scopes<'source, 'meter>,
    ) -> Result<Presence, Refusal> {
        let presence = scopes
            .presence(attrs)?
            .and(scopes.generic_parameters(generics)?);
        scopes.enter_values()?;
        for parameter in generics.params.pairs().map(Pair::into_value) {
            self.meter.work(1)?;
            // An unproved parameter leaves every body of the block unproved.
            if scopes.parameter_presence(attributes::generic(parameter))? == Presence::LeftOut {
                continue;
            }
            if let syn::GenericParam::Const(parameter) = parameter {
                scopes.constant(scopes.ident(&parameter.ident)?)?;
            }
        }
        Ok(presence)
    }

    fn unexpanded(&mut self, call: &syn::Macro) -> Result<(), Refusal> {
        let input = call.delimiter.span();
        let code = self.code((input.open(), input.close()))?;
        self.meter.push_retained(self.unexpanded, code)
    }

    fn value(&mut self, ends: native_spans::Ends) -> Result<(), Refusal> {
        let code = self.code(ends)?;
        self.meter.push_retained(self.values, code)
    }

    /// Keep a header or a type that holds a block, as the length of an array can. A function
    /// can only be in a block. `ends` includes the token that ends the header.
    fn header(&mut self, ends: native_spans::Ends) -> Result<(), Refusal> {
        let code = self.code(ends)?;
        let text = code
            .file
            .text
            .get(code.span.start..code.span.end.saturating_sub(1))
            .ok_or(Refusal::Invariant("a header lost its source range"))?;
        self.meter.work(text.len())?;
        if text.contains('{') {
            self.meter.push_retained(self.values, code)?;
        }
        Ok(())
    }

    fn leave_out(&mut self, ends: native_spans::Ends) -> Result<(), Refusal> {
        let code = self.code(ends)?;
        self.meter.push_retained(self.left_out, code)
    }

    fn code(&self, ends: native_spans::Ends) -> Result<LeftOut<'source>, Refusal> {
        let span = self.coordinates.between(ends.0, ends.1)?;
        Ok(LeftOut {
            file: self.file,
            span: collect::Span {
                start: span.start,
                end: span.end,
            },
        })
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "the three kinds of function share no parsed type that holds these parts"
    )]
    fn function(
        &mut self,
        signature: &syn::Signature,
        body: &syn::Block,
        attrs: &[syn::Attribute],
        native_span: native_spans::Ends,
        kind: Kind,
        enclosing: Presence,
        scopes: &mut Scopes<'source, 'meter>,
    ) -> Result<(), Refusal> {
        // Attribute safety is unconditional, including empty functions whose
        // collection performs no value-name lookup.
        let span = self.coordinates.between(native_span.0, native_span.1)?;
        let presence = scopes
            .presence(attrs)
            .map(|own| own.and(enclosing).and(self.enclosing))
            .inspect_err(|&cause| {
                self.failure.get_or_insert(Failure {
                    byte: span.start,
                    cause,
                });
            })?;
        if presence == Presence::LeftOut {
            return self.leave_out(native_span);
        }
        let presence = presence.and(scopes.parameters(signature)?);
        self.header((parameters(signature), body.brace_token.span.open()))?;
        // Block::span prints all statements merely to recover this same
        // stored group span. Keep endpoint lookup independent of body size.
        let body_span = self.coordinates.range(body.brace_token.span.join())?;
        let name = scopes.ident(&signature.ident)?;
        let mut owners = Vec::new();
        for item in self.workspace.items_in(&self.file.path) {
            self.meter.work(1)?;
            if item.span.start_byte != span.start
                || item.span.end_byte != span.end
                || !eligible(item)
            {
                continue;
            }
            let actual_body = item
                .body
                .as_ref()
                .ok_or(Refusal::Invariant("eligible Source function has no body"))?;
            if !kind.matches(item.kind)
                || actual_body.start_byte != body_span.start
                || actual_body.end_byte != body_span.end
                || !names::same(name, item.name.as_str(), self.meter)?
            {
                return Err(Refusal::Invariant(
                    "parsed function and indexed source owner disagree",
                ));
            }
            self.meter.push_retained(&mut owners, item)?;
        }
        if owners.is_empty() {
            return Err(Refusal::Unsupported(
                "original function has no compatible indexed owner; source selection must agree across reaches",
            ));
        }
        let profile = scopes.profile()?;
        let whole = collect::Span {
            start: body_span.start,
            end: body_span.end,
        };
        let mut facts = if let Presence::Unproved(reason) = presence {
            collect::unproved(whole, reason, self.meter)?
        } else {
            let depth = scopes.depth();
            match collect::function(&self.file.text, signature, body, scopes, self.meter) {
                Ok(facts) => facts,
                // Syntax that the collector does not model leaves this body unproved. It never
                // refuses the report, because every other function can still be compared.
                Err(Failure {
                    cause: Refusal::Unsupported(reason),
                    ..
                }) => {
                    scopes.leave_to(depth)?;
                    collect::unproved(whole, reason, self.meter)?
                }
                Err(failure) => {
                    self.failure.get_or_insert(failure);
                    return Err(failure.cause);
                }
            }
        };
        let line = self.coordinates.line(body.brace_token.span.open())?;
        let (tokens, comments) = tokens::join(&self.file.text, &facts, self.original, self.meter)?;
        facts.documentation(&comments, self.meter)?;
        drop(comments);
        self.meter.push_retained(
            self.functions,
            Function {
                source: &self.file.text,
                origin: Origin::Source {
                    workspace: self.workspace,
                    file: self.file,
                    owners,
                    profile,
                },
                line,
                facts,
                tokens,
            },
        )
    }

    /// The indexed bodies and traversed bodies must account for each other.
    /// A body that the traversal does not reach is in a block module of an expression outside
    /// every function body, such as the value of a constant. It is recorded as unproved.
    fn closed(
        &mut self,
        first: usize,
        first_left_out: usize,
        scopes: &Scopes<'source, 'meter>,
    ) -> Result<(), Refusal> {
        for item in self.workspace.items_in(&self.file.path) {
            self.meter.work(1)?;
            if !eligible(item) {
                continue;
            }
            // A function of a block module is part of the body that holds it, as any local item.
            self.meter.work(self.functions.len() - first)?;
            if self.functions[first..]
                .iter()
                .any(|function| function.facts.body.holds(&item.span))
            {
                continue;
            }
            let mut count = 0_usize;
            for removed in &self.left_out[first_left_out..] {
                self.meter.work(1)?;
                count += usize::from(removed.span.holds(&item.span));
            }
            for function in &self.functions[first..] {
                self.meter.work(1)?;
                let (file, owners) = function.origin.source().ok_or(Refusal::Invariant(
                    "workspace function lost its actual source provenance",
                ))?;
                if !std::ptr::eq(file, self.file)
                    || !std::ptr::eq(function.source, self.file.text.as_str())
                {
                    return Err(Refusal::Invariant(
                        "workspace function source provenance changed",
                    ));
                }
                for owner in owners {
                    self.meter.work(1)?;
                    if std::ptr::eq(*owner, item) {
                        count += 1;
                    }
                }
            }
            if count == 0 {
                self.meter.work(self.modules.len())?;
                let inner = self.modules.iter().rev();
                let inner = inner
                    .copied()
                    .find(|module| module.declaration.holds(&item.span));
                let profile = match inner {
                    Some(module) => module.profile,
                    None => scopes.profile()?,
                };
                self.unreached(item, profile)?;
                continue;
            }
            if count != 1 {
                return Err(Refusal::Unsupported(
                    "indexed function selection is not accounted for exactly once by original source",
                ));
            }
        }
        Ok(())
    }

    /// Record an indexed function that is no item of a traversed module as unproved.
    fn unreached(&mut self, item: &'source Item, profile: Prelude) -> Result<(), Refusal> {
        let body = item
            .body
            .as_ref()
            .ok_or(Refusal::Invariant("eligible Source function has no body"))?;
        let mut owners = Vec::new();
        for other in self.workspace.items_in(&self.file.path) {
            self.meter.work(1)?;
            if eligible(other) && other.span == item.span {
                self.meter.push_retained(&mut owners, other)?;
            }
        }
        let facts = collect::unproved(
            collect::Span {
                start: body.start_byte,
                end: body.end_byte,
            },
            "a function in an expression outside every function body is not compared",
            self.meter,
        )?;
        let (tokens, _) = tokens::join(&self.file.text, &facts, self.original, self.meter)?;
        self.meter.push_retained(
            self.functions,
            Function {
                source: &self.file.text,
                origin: Origin::Source {
                    workspace: self.workspace,
                    file: self.file,
                    owners,
                    profile,
                },
                line: body.lines.start,
                facts,
                tokens,
            },
        )
    }
}

/// Find each file declaration in the blocks of an item, by the path that Source took to it.
/// The enclosing function already accounts for its local items. Here we need only what the
/// code around a declaration decides about the file, and the module frames it inherits.
struct BlockModules<'walk, 'source, 'meter> {
    sites: &'walk mut [Site],
    coordinates: &'walk Coordinates<'source, 'meter>,
    scopes: &'walk mut Scopes<'source, 'meter>,
    /// What the attributes of all enclosing code decide.
    presence: Presence,
    /// Whether an item here is directly in a module. The names of a block are not entered,
    /// so only a module can show that its source does not replace an attribute.
    in_module: bool,
    failure: Option<Refusal>,
}

impl BlockModules<'_, '_, '_> {
    /// Visit code that `judged` decides about. A condition that cannot be decided leaves the
    /// code unproved, as it does in a body.
    fn within(
        &mut self,
        judged: impl FnOnce(&Self) -> Result<Presence, Refusal>,
        visit: impl FnOnce(&mut Self),
    ) {
        if self.failure.is_some() {
            return;
        }
        let own = match self.coordinates.work(1).and_then(|()| judged(self)) {
            Ok(own) => own,
            Err(Refusal::Unsupported(reason)) => Presence::Unproved(reason),
            Err(cause) => {
                self.failure = Some(cause);
                return;
            }
        };
        let outer = self.presence;
        self.presence = outer.and(own);
        visit(self);
        self.presence = outer;
    }

    /// What the attributes of an item, or of a member of one, decide.
    fn item(&self, attrs: &[syn::Attribute]) -> Result<Presence, Refusal> {
        if self.in_module {
            self.scopes.presence(attrs)
        } else {
            // The names of a block are not entered, so nothing shows that the tool is the
            // built-in one.
            attributes::list_with(attrs, self.coordinates, &|path, inert| {
                Ok(inert && !attributes::is_rustfmt_skip(path))
            })
        }
    }

    fn function(
        &self,
        attrs: &[syn::Attribute],
        signature: &syn::Signature,
    ) -> Result<Presence, Refusal> {
        Ok(self.item(attrs)?.and(self.scopes.parameters(signature)?))
    }

    fn block(
        &self,
        attrs: &[syn::Attribute],
        generics: &syn::Generics,
    ) -> Result<Presence, Refusal> {
        Ok(self
            .item(attrs)?
            .and(self.scopes.generic_parameters(generics)?))
    }

    fn module(&mut self, module: &syn::ItemMod) -> Result<(), Refusal> {
        let ends = if module.content.is_some() {
            native_spans::module(module, self.coordinates.meter())?
        } else {
            (module.ident.span(), module.ident.span())
        };
        let span = self.coordinates.between(ends.0, ends.1)?;
        let span = collect::Span {
            start: span.start,
            end: span.end,
        };
        // Only a module that leads to a loaded file has a policy to record.
        if !Site::within(self.sites, self.coordinates.meter(), span)? {
            return Ok(());
        }
        let outer = (self.presence, self.in_module);
        let entered = outer.0 != Presence::LeftOut;
        if entered {
            let own = if self.scopes.enter_declared_module(module)? {
                self.declaration(&module.attrs)?
            } else {
                Presence::LeftOut
            };
            self.presence = outer.0.and(own);
            self.scopes.descendant_prelude()?;
        }
        // A module inside a block is named after the block in the index, so its names are
        // not entered either.
        if let Some((_, items)) = &module.content {
            for item in items {
                self.visit_item(item);
            }
        } else {
            let policy = match self.presence {
                Presence::LeftOut => Policy::LeftOut,
                presence => {
                    // A block can define a textual macro before the module, and its names are
                    // not entered.
                    let mut profile = self.scopes.profile()?;
                    profile.hidden = StandardMacros::ALL;
                    Policy::Selected(profile, presence)
                }
            };
            Site::record(self.sites, self.coordinates.meter(), span.start, policy)?;
        }
        (self.presence, self.in_module) = outer;
        if entered {
            self.scopes.leave()?;
        }
        Ok(())
    }

    /// What the attributes of a module in a block decide beyond the module frame, which
    /// refuses each one that it does not know. The frame leaves the tool to the scope around
    /// the module, and a block shows no more about it here than in [`Self::item`].
    fn declaration(&self, attrs: &[syn::Attribute]) -> Result<Presence, Refusal> {
        attributes::list_with(attrs, self.coordinates, &|path, _| {
            Ok(!attributes::is_rustfmt_skip(path))
        })
    }
}

impl<'ast> Visit<'ast> for BlockModules<'_, '_, '_> {
    // Source does not load block modules from generic parameter lists.
    fn visit_generics(&mut self, _: &'ast syn::Generics) {}
    fn visit_attribute(&mut self, _: &'ast syn::Attribute) {}

    fn visit_item(&mut self, item: &'ast syn::Item) {
        if self.failure.is_some() {
            return;
        }
        match item {
            syn::Item::Mod(module) => {
                if let Err(cause) = self.module(module) {
                    self.failure.get_or_insert(cause);
                }
            }
            syn::Item::Fn(n) => self.within(
                |this| this.function(&n.attrs, &n.sig),
                |this| visit::visit_item_fn(this, n),
            ),
            syn::Item::Impl(n) => self.within(
                |this| this.block(&n.attrs, &n.generics),
                |this| visit::visit_item_impl(this, n),
            ),
            syn::Item::Trait(n) => self.within(
                |this| this.block(&n.attrs, &n.generics),
                |this| visit::visit_item_trait(this, n),
            ),
            syn::Item::Const(_) | syn::Item::Static(_) => self.within(
                |this| this.item(item_attributes(item)),
                |this| visit::visit_item(this, item),
            ),
            _ => {}
        }
    }

    fn visit_impl_item(&mut self, item: &'ast syn::ImplItem) {
        self.within(
            |this| match item {
                syn::ImplItem::Fn(n) => this.function(&n.attrs, &n.sig),
                syn::ImplItem::Const(n) => this.item(&n.attrs),
                syn::ImplItem::Type(n) => this.item(&n.attrs),
                _ => Ok(Presence::Present),
            },
            |this| visit::visit_impl_item(this, item),
        );
    }

    fn visit_trait_item(&mut self, item: &'ast syn::TraitItem) {
        self.within(
            |this| match item {
                syn::TraitItem::Fn(n) => this.function(&n.attrs, &n.sig),
                syn::TraitItem::Const(n) => this.item(&n.attrs),
                syn::TraitItem::Type(n) => this.item(&n.attrs),
                _ => Ok(Presence::Present),
            },
            |this| visit::visit_trait_item(this, item),
        );
    }

    fn visit_stmt(&mut self, statement: &'ast syn::Stmt) {
        let in_module = std::mem::replace(&mut self.in_module, false);
        self.within(
            |this| attributes::statement(statement, this.coordinates),
            |this| visit::visit_stmt(this, statement),
        );
        self.in_module = in_module;
    }

    fn visit_expr(&mut self, expression: &'ast syn::Expr) {
        self.within(
            |this| attributes::expression(expression, this.coordinates),
            |this| visit::visit_expr(this, expression),
        );
    }

    fn visit_arm(&mut self, arm: &'ast syn::Arm) {
        self.within(
            |this| attributes::list(&arm.attrs, this.coordinates),
            |this| visit::visit_arm(this, arm),
        );
    }

    fn visit_field_value(&mut self, field: &'ast syn::FieldValue) {
        self.within(
            |this| attributes::list(&field.attrs, this.coordinates),
            |this| visit::visit_field_value(this, field),
        );
    }

    // The function around a parameter judges only whether the parameter can change the body.
    // The condition of the parameter decides about the parameter itself.
    fn visit_fn_arg(&mut self, argument: &'ast syn::FnArg) {
        self.within(
            |this| this.scopes.presence(attributes::argument(argument)),
            |this| visit::visit_fn_arg(this, argument),
        );
    }

    fn visit_variadic(&mut self, variadic: &'ast syn::Variadic) {
        self.within(
            |this| this.scopes.presence(&variadic.attrs),
            |this| visit::visit_variadic(this, variadic),
        );
    }

    fn visit_named_arg(&mut self, argument: &'ast syn::NamedArg) {
        self.within(
            |this| attributes::list(&argument.attrs, this.coordinates),
            |this| visit::visit_named_arg(this, argument),
        );
    }

    fn visit_pat(&mut self, pattern: &'ast syn::Pat) {
        self.within(
            |this| this.scopes.pattern_presence(pattern),
            |this| visit::visit_pat(this, pattern),
        );
    }

    fn visit_field_pat(&mut self, field: &'ast syn::FieldPat) {
        self.within(
            |this| this.scopes.presence(&field.attrs),
            |this| visit::visit_field_pat(this, field),
        );
    }
}

fn eligible(item: &Item) -> bool {
    item.body.is_some()
        && matches!(
            item.kind,
            SymbolKind::Fn
                | SymbolKind::InherentMethod
                | SymbolKind::TraitImplMethod
                | SymbolKind::TraitDefaultMethod
        )
}

/// Collect without a declared derive.
#[cfg(test)]
pub(super) fn collect(
    workspace: &Workspace,
    work_limit: usize,
    memory_limit: usize,
) -> Result<Analysis<'_>, SourceFailure<'_>> {
    collect_with(workspace, work_limit, memory_limit, Derives::new(&[]))
}

#[cfg(test)]
#[path = "workspace_tests.rs"]
mod tests;
