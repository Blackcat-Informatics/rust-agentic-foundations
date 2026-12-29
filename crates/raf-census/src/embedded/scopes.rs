// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! Borrowed lexical value inventories; unresolved names never prove binders.
//!
//! Items are hoisted when a frame opens. Locals become visible only through
//! `bind`; the collector must first visit initializers and let-else divergence.
//! A standard prelude requires an actual Source-owned declared edition profile.
//! Otherwise closed absence requires an actual `no_implicit_prelude` source
//! attribute, inherited by child modules.
//! Name equality uses the admitted native canonical-equivalence profile while
//! source spellings and locations remain unchanged.

use raf_source::{ImportedValue, ResolveError, SourceFile, Workspace};
use syn::punctuated::Pair;

use crate::syntax::item_attributes;

use super::attributes::{self, Presence};
use super::coordinates::Coordinates;
use super::derives::{self, Derives};
use super::names;
use super::prelude::Prelude;
use super::resource::{Grant, Meter, Refusal, Scratch, Text};

mod macros;
pub(super) use macros::possible_exports;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PatternMeaning {
    Binding,
    Fixed,
    /// The name can be a binding or a fixed value.
    Unproved(&'static str),
    /// No accepted program has this pattern.
    Unsupported(&'static str),
}

/// What the use of a name refers to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ValueMeaning {
    Local(usize),
    /// A name that is not a local; its spelling is compared.
    Written,
    Unproved(&'static str),
}

#[derive(Clone, Copy)]
enum Kind<'source> {
    Local(usize),
    Fixed,
    Other,
    Forbidden,
    /// Whether the written path names a macro that adds implementations only.
    Import {
        declared: bool,
        excludes_macro: bool,
    },
    Macro {
        byte: usize,
        effect: macros::Effect<'source>,
    },
    MacroUse,
    /// A bare name in a derive list.
    Derive,
    /// A bare attribute of an item, and whether a declared macro reads its name.
    Attribute {
        helper: bool,
    },
    /// A pattern name whose own meaning is unproved, so its uses are too.
    Unproved(&'static str),
    Open {
        reason: &'static str,
        inherited: bool,
        byte: Option<usize>,
    },
}

/// What the attributes of a file decide for its module paths.
#[derive(Clone, Copy, Default)]
pub(super) struct FilePolicy {
    /// The configuration removes the whole file, so no other attribute counts.
    pub(super) absent: bool,
    /// The file disables its own prelude, whatever it inherits.
    pub(super) closed: bool,
    /// The file has an attribute that only a crate root can have.
    pub(super) root_only: bool,
}

#[derive(Clone, Copy)]
struct Entry<'source> {
    name: &'source str,
    kind: Kind<'source>,
}

#[derive(Clone, Copy)]
enum ScopeKind {
    Module,
    Lexical {
        /// Whether an item or an import of the block has the name of the tool. The index
        /// holds those of a module.
        claims_tool: bool,
    },
}

#[derive(Clone, Copy)]
enum Position {
    File,
    Module,
    Derivable,
    Other,
}

#[derive(Clone, Copy)]
struct Frame<'source> {
    start: usize,
    kind: ScopeKind,
    closed_prelude: bool,
    no_std: bool,
    local_fence: bool,
    /// Which of [`attributes::REPLACEABLE`] mark an item of this frame.
    marked: [bool; attributes::REPLACEABLE.len()],
    /// The name of an inline module.
    module: Option<&'source str>,
}

#[derive(Clone, Copy)]
enum Meaning {
    Local(usize),
    BlockedLocal,
    Fixed,
    Other,
    Forbidden,
    /// The index does not hold an import inside a block.
    Import {
        indexed: bool,
    },
    Absent,
    Unproved(&'static str),
}

const UNMODELED_ATTRIBUTE: &str = "an unmodeled item attribute may introduce value declarations";
const UNMODELED_DERIVE: &str = "derive contains an unmodeled macro that may declare values";
const OPEN_IMPORT: &str = "an explicit import cannot establish whether this pattern binds a local";
const OPEN_GLOB: &str = "an unresolved glob may introduce values";

fn import_error(error: &ResolveError) -> Refusal {
    match error {
        ResolveError::Budget { limit, .. } => Refusal::Count {
            resource: "steps of one import query",
            limit: *limit,
        },
        ResolveError::Storage { .. } => {
            Refusal::Storage(purrdf_lex::allocation::StorageError::AllocationFailed)
        }
        _ => Refusal::Invariant("an import query failed without a resource refusal"),
    }
}

/// The path of the innermost inline module below the module of a file.
struct Module<'a>(&'a str, &'a [Frame<'a>]);

impl std::fmt::Display for Module<'_> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.0)?;
        for name in self.1.iter().filter_map(|frame| frame.module) {
            write!(formatter, "::{name}")?;
        }
        Ok(())
    }
}

/// Original-source names and native-admitted typed lexical frames.
pub(super) struct Scopes<'source, 'meter> {
    source: &'source str,
    coordinates: &'meter Coordinates<'source, 'meter>,
    meter: &'meter Meter,
    entries: Scratch<'meter, Entry<'source>>,
    frames: Scratch<'meter, Frame<'source>>,
    /// The loaded source that resolves the imports of this file.
    origin: Option<(&'source Workspace, &'source SourceFile)>,
    derives: &'meter Derives,
    standard: Option<Prelude>,
    refusal_byte: std::cell::Cell<Option<usize>>,
}

impl<'source, 'meter> Scopes<'source, 'meter> {
    pub(super) const fn new(
        source: &'source str,
        meter: &'meter Meter,
        coordinates: &'meter Coordinates<'source, 'meter>,
    ) -> Self {
        Self {
            source,
            coordinates,
            meter,
            entries: Scratch::new(meter),
            frames: Scratch::new(meter),
            origin: None,
            derives: &derives::NONE,
            standard: None,
            refusal_byte: std::cell::Cell::new(None),
        }
    }

    pub(super) fn with_prelude(
        source: &'source str,
        meter: &'meter Meter,
        profile: Prelude,
        coordinates: &'meter Coordinates<'source, 'meter>,
    ) -> Self {
        Self {
            standard: Some(profile),
            ..Self::new(source, meter, coordinates)
        }
    }

    pub(super) fn asynchronous_profile(&self) -> Result<(), Refusal> {
        self.meter.work(1)?;
        match self.standard.map(Prelude::edition) {
            Some(2018 | 2021 | 2024) => Ok(()),
            Some(_) => Err(Refusal::Unsupported(
                "async syntax requires a declared edition of at least 2018",
            )),
            None => Err(Refusal::Unsupported(
                "async syntax needs an actual declared Source edition profile",
            )),
        }
    }

    /// Preserve actual declared policy at a function's lexical module, even
    /// when impl or trait generic-value frames sit above that module.
    pub(super) fn profile(&self) -> Result<Prelude, Refusal> {
        let mut declared = self.standard.ok_or(Refusal::Invariant(
            "source provenance requires an actual declared edition profile",
        ))?;
        let (disabled, no_std) = self.inherited_prelude()?;
        if self.in_module() {
            declared.hidden = declared.hidden.union(self.inherited_macros()?);
        }
        Ok(declared.with_flags(disabled, no_std))
    }

    /// A nested module inherits prelude policy, but not its parent's values. The result is
    /// false when the module's own attributes leave it out; its frame is then empty.
    pub(super) fn enter_module(
        &mut self,
        items: &[syn::Item],
        attrs: &[syn::Attribute],
        crate_root: bool,
    ) -> Result<bool, Refusal> {
        self.enter_module_at(items, attrs, None, crate_root)
    }

    pub(super) fn enter_declared_module(&mut self, module: &syn::ItemMod) -> Result<bool, Refusal> {
        let name = self.ident(&module.ident)?;
        self.enter_module_at(
            module
                .content
                .as_ref()
                .map_or(&[], |(_, items)| items.as_slice()),
            &module.attrs,
            Some(name),
            false,
        )
    }

    fn enter_module_at(
        &mut self,
        items: &[syn::Item],
        attrs: &[syn::Attribute],
        declared: Option<&'source str>,
        crate_root: bool,
    ) -> Result<bool, Refusal> {
        let (mut closed, mut no_std) = self.inherited_prelude()?;
        // The configuration decides before any other attribute has a meaning.
        let present = attributes::applied(attrs, self.coordinates, &mut |_, _| Ok(()))?;
        let mut policy = |meta: &syn::Meta, written: &syn::Attribute| {
            if self.attribute_named(meta, "feature")? {
                self.language_features(meta, written, crate_root)?;
            }
            if self.attribute_named(meta, "no_core")?
                || self.attribute_named(meta, "prelude_import")?
            {
                return Err(Refusal::Unsupported(
                    "custom or absent core preludes need a separate admitted language profile",
                ));
            }
            if self.attribute_named(meta, "no_std")? {
                if !crate_root || !matches!(written.style, syn::AttrStyle::Inner(_)) {
                    return Err(Refusal::Unsupported(
                        "no_std is admitted only as an inner crate-root attribute",
                    ));
                }
                if !matches!(meta, syn::Meta::Path(_)) {
                    return Err(Refusal::Unsupported("no_std must be a bare attribute"));
                }
                no_std = true;
            }
            if self.attribute_named(meta, "no_implicit_prelude")? {
                if !matches!(meta, syn::Meta::Path(_)) {
                    return Err(Refusal::Unsupported(
                        "no_implicit_prelude must be a bare attribute",
                    ));
                }
                closed = true;
            }
            Ok(())
        };
        if present {
            attributes::applied(attrs, self.coordinates, &mut policy)?;
        }
        self.frames.push(Frame {
            start: self.entries.len(),
            kind: ScopeKind::Module,
            closed_prelude: closed,
            no_std,
            local_fence: false,
            marked: Default::default(),
            module: declared,
        })?;
        if !present {
            return Ok(false);
        }
        let position = if declared.is_some() {
            Position::Module
        } else {
            Position::File
        };
        self.attributes(attrs, position)?;
        let mut calls = Scratch::new(self.meter);
        for item in items {
            self.item(item, &mut calls)?;
        }
        self.check_calls(calls.as_slice(), false)?;
        self.check_macros()?;
        Ok(true)
    }

    pub(super) fn enter_block(&mut self, block: &syn::Block) -> Result<(), Refusal> {
        self.enter_values()?;
        let mut calls = Scratch::new(self.meter);
        for statement in &block.stmts {
            self.meter.work(1)?;
            match attributes::statement(statement, self.coordinates)? {
                Presence::LeftOut => continue,
                Presence::Unproved(reason) => self.open(reason)?,
                Presence::Present => {}
            }
            match statement {
                syn::Stmt::Item(item) => self.item(item, &mut calls)?,
                syn::Stmt::Macro(call) => calls.push(&call.mac)?,
                syn::Stmt::Local(_) | syn::Stmt::Expr(_, _) => {}
            }
        }
        self.check_calls(calls.as_slice(), true)?;
        self.check_macros()
    }

    pub(super) fn enter_values(&mut self) -> Result<(), Refusal> {
        if self.frames.as_slice().is_empty() {
            return Err(Refusal::Invariant("a value scope requires a module frame"));
        }
        self.frames.push(Frame {
            start: self.entries.len(),
            kind: ScopeKind::Lexical { claims_tool: false },
            closed_prelude: false,
            no_std: false,
            local_fence: false,
            marked: Default::default(),
            module: None,
        })
    }

    /// Inline constants and const arguments retain item/generic names while
    /// blocking dynamic locals across this fence. New locals inside remain
    /// visible, including to nested closures.
    pub(super) fn enter_const(&mut self) -> Result<(), Refusal> {
        self.enter_values()?;
        self.meter.work(1)?;
        self.frames
            .as_mut_slice()
            .last_mut()
            .ok_or(Refusal::Invariant("const scope lost its frame"))?
            .local_fence = true;
        Ok(())
    }

    pub(super) fn leave(&mut self) -> Result<(), Refusal> {
        let frame = self
            .frames
            .as_slice()
            .last()
            .ok_or(Refusal::Invariant("cannot leave an absent lexical frame"))?;
        self.entries.truncate(frame.start)?;
        let _ = self.frames.pop()?;
        Ok(())
    }

    pub(super) fn depth(&self) -> usize {
        self.frames.len()
    }

    /// Leave every frame that an abandoned traversal entered above `depth`.
    pub(super) fn leave_to(&mut self, depth: usize) -> Result<(), Refusal> {
        while self.frames.len() > depth {
            self.leave()?;
        }
        Ok(())
    }

    /// Activate a declaration only after its pattern meaning has been proved. A name with
    /// an unproved meaning needs an explicit binding form, which no fixed name accepts.
    pub(super) fn bind(
        &mut self,
        name: &'source str,
        id: usize,
        explicit: bool,
    ) -> Result<(), Refusal> {
        match self.pattern(name)? {
            PatternMeaning::Binding => self.entry(name, Kind::Local(id)),
            PatternMeaning::Unproved(_) if explicit => self.entry(name, Kind::Local(id)),
            PatternMeaning::Unproved(_) => Err(Refusal::Invariant(
                "a pattern name was activated before its meaning was proved",
            )),
            PatternMeaning::Fixed => Err(Refusal::Unsupported(
                "a local binding cannot replace a fixed pattern name",
            )),
            PatternMeaning::Unsupported(reason) => Err(Refusal::Unsupported(reason)),
        }
    }

    /// Keep a pattern name that may or may not bind. Its uses in this scope are unproved.
    pub(super) fn unproved(
        &mut self,
        name: &'source str,
        reason: &'static str,
    ) -> Result<(), Refusal> {
        self.entry(name, Kind::Unproved(reason))
    }

    /// Register a syntactically explicit const parameter in its value frame.
    pub(super) fn constant(&mut self, name: &'source str) -> Result<(), Refusal> {
        self.entry(name, Kind::Fixed)
    }

    pub(super) fn pattern(&self, name: &str) -> Result<PatternMeaning, Refusal> {
        Ok(match self.lookup(name)? {
            Meaning::Local(_) | Meaning::BlockedLocal | Meaning::Other | Meaning::Absent => {
                PatternMeaning::Binding
            }
            Meaning::Fixed => PatternMeaning::Fixed,
            Meaning::Import { indexed: true } => self.imported(name)?,
            Meaning::Import { indexed: false } => PatternMeaning::Unproved(OPEN_IMPORT),
            Meaning::Forbidden => PatternMeaning::Unsupported(
                "a static or non-unit constructor cannot be a bare pattern binding",
            ),
            Meaning::Unproved(reason) => PatternMeaning::Unproved(reason),
        })
    }

    /// The source index resolves an import of the module, in every module that the file is.
    fn imported(&self, name: &str) -> Result<PatternMeaning, Refusal> {
        const OPEN: PatternMeaning = PatternMeaning::Unproved(OPEN_IMPORT);
        let Some((workspace, file)) = self.origin else {
            return Ok(OPEN);
        };
        let mut agreed = None;
        for reach in &file.reached {
            self.meter.work(1)?;
            let module = Text::display(self.meter, &Module(&reach.module_path, &self.frames))?;
            let (value, usage) = workspace
                .imported_value(reach.target, &module, name)
                .map_err(|error| import_error(&error))?;
            self.meter.work(usage.work)?;
            let meaning = match value {
                ImportedValue::Function => PatternMeaning::Binding,
                // The name still reaches the prelude, which can hold a value of it.
                ImportedValue::Absent => match self.prelude(name)? {
                    Meaning::Fixed => PatternMeaning::Fixed,
                    Meaning::Unproved(reason) => PatternMeaning::Unproved(reason),
                    _ => PatternMeaning::Binding,
                },
                ImportedValue::Constant => PatternMeaning::Fixed,
                ImportedValue::Open => return Ok(OPEN),
            };
            if agreed
                .replace(meaning)
                .is_some_and(|other| other != meaning)
            {
                return Ok(OPEN);
            }
        }
        Ok(agreed.unwrap_or(OPEN))
    }

    fn import_excludes_macro(&self, name: &str) -> Result<bool, Refusal> {
        let Some((workspace, file)) = self.origin.filter(|_| self.in_module()) else {
            return Ok(false);
        };
        for reach in &file.reached {
            self.meter.work(1)?;
            let module = Text::display(self.meter, &Module(&reach.module_path, &self.frames))?;
            let (absent, usage) = workspace
                .import_excludes_macro(reach.target, &module, name)
                .map_err(|error| import_error(&error))?;
            self.meter.work(usage.work)?;
            if !absent {
                return Ok(false);
            }
        }
        Ok(!file.reached.is_empty())
    }

    /// Resolve the imports of `file` through the workspace that loaded it.
    pub(super) const fn resolve_imports(
        &mut self,
        workspace: &'source Workspace,
        file: &'source SourceFile,
    ) {
        self.origin = Some((workspace, file));
    }

    /// Take the caller's word on what these derives add.
    pub(super) const fn declare(&mut self, derives: &'meter Derives) {
        self.derives = derives;
    }

    /// Only actual lexical locals yield IDs; fixed global names stay written.
    pub(super) fn value(&self, name: &str) -> Result<ValueMeaning, Refusal> {
        match self.lookup(name)? {
            Meaning::Local(id) => Ok(ValueMeaning::Local(id)),
            Meaning::BlockedLocal => Err(Refusal::Unsupported(
                "a const context cannot capture an outer dynamic local",
            )),
            Meaning::Fixed
            | Meaning::Other
            | Meaning::Forbidden
            | Meaning::Absent
            | Meaning::Import { .. } => Ok(ValueMeaning::Written),
            Meaning::Unproved(reason) => Ok(ValueMeaning::Unproved(reason)),
        }
    }

    /// Keep the identifier's exact checked source spelling without allocation.
    pub(super) fn ident(&self, ident: &syn::Ident) -> Result<&'source str, Refusal> {
        let range = self.range(ident.span())?;
        self.meter.work(range.end - range.start)?;
        let text = self
            .source
            .get(range)
            .filter(|text| !text.is_empty())
            .ok_or(Refusal::Invariant(
                "a lexical identifier has no nonempty UTF-8 source span",
            ))?;
        let text = text.strip_prefix("r#").unwrap_or(text);
        if text.is_empty() {
            return Err(Refusal::Invariant("a raw identifier has no source name"));
        }
        Ok(text)
    }

    pub(super) fn range(&self, span: proc_macro2::Span) -> Result<std::ops::Range<usize>, Refusal> {
        self.coordinates.range(span)
    }

    pub(super) const fn coordinates(&self) -> &'meter Coordinates<'source, 'meter> {
        self.coordinates
    }

    pub(super) fn refusal_byte(&self) -> Option<usize> {
        self.refusal_byte.get()
    }

    fn inherited_prelude(&self) -> Result<(bool, bool), Refusal> {
        for frame in self.frames.iter().rev() {
            self.meter.work(1)?;
            if matches!(frame.kind, ScopeKind::Module) {
                return Ok((frame.closed_prelude, frame.no_std));
            }
        }
        Ok(self.standard.map_or((false, false), Prelude::flags))
    }

    /// Only module policy is inherited; a parent's imported values are not.
    /// Unknown expansion can alter a descendant prelude even when the
    /// standard prelude has already been disabled.
    pub(super) fn descendant_prelude(&self) -> Result<(bool, bool), Refusal> {
        let frame = self
            .frames
            .as_slice()
            .last()
            .filter(|frame| matches!(frame.kind, ScopeKind::Module))
            .ok_or(Refusal::Invariant(
                "descendant policy requires an actual module frame",
            ))?;
        for entry in &self.entries.as_slice()[frame.start..] {
            self.meter.work(1)?;
            if let Kind::Open {
                reason,
                inherited: true,
                byte,
            } = entry.kind
            {
                self.refusal_byte.set(byte);
                return Err(Refusal::Unsupported(reason));
            }
        }
        Ok((frame.closed_prelude, frame.no_std))
    }

    fn entry(&mut self, name: &'source str, kind: Kind<'source>) -> Result<(), Refusal> {
        if self.frames.as_slice().is_empty() {
            return Err(Refusal::Invariant("a lexical entry requires a frame"));
        }
        self.meter.work(name.len())?;
        self.entries.push(Entry { name, kind })
    }

    /// Leave open the meaning of every name in this frame.
    pub(super) fn open(&mut self, reason: &'static str) -> Result<(), Refusal> {
        self.entry(
            "",
            Kind::Open {
                reason,
                inherited: false,
                byte: None,
            },
        )
    }

    pub(super) fn same_name(&self, a: &str, b: &str) -> Result<bool, Refusal> {
        names::same(a, b, self.meter)
    }

    fn lookup(&self, name: &str) -> Result<Meaning, Refusal> {
        if self.frames.as_slice().is_empty() {
            return Err(Refusal::Invariant("a lexical lookup requires a frame"));
        }
        self.meter.work(name.len())?;
        let mut end = self.entries.len();
        let mut blocked_locals = false;
        let mut imported = false;
        for frame in self.frames.iter().rev() {
            self.meter.work(1)?;
            let block_import = imported;
            let mut local = None;
            let mut fixed = false;
            let mut other = false;
            let mut forbidden = false;
            let mut uncertain = false;
            for entry in self.entries.as_slice()[frame.start..end].iter().rev() {
                self.meter.work(1)?;
                if let Kind::Open { reason, .. } = entry.kind {
                    return Ok(Meaning::Unproved(reason));
                }
                if !self.same_name(entry.name, name)? {
                    continue;
                }
                match entry.kind {
                    Kind::Local(id) => {
                        if local.is_none() {
                            local = Some(id);
                        }
                    }
                    Kind::Fixed => fixed = true,
                    Kind::Other => other = true,
                    Kind::Forbidden => forbidden = true,
                    Kind::Import { .. } => {
                        uncertain |= imported;
                        imported = true;
                    }
                    Kind::Macro { .. } | Kind::MacroUse | Kind::Derive | Kind::Attribute { .. } => {
                    }
                    // A newer binding of the same scope shadows a name that is not proved.
                    Kind::Unproved(_) if local.is_some() => {}
                    Kind::Unproved(reason) => return Ok(Meaning::Unproved(reason)),
                    Kind::Open { .. } => unreachable!("open inventories were handled before names"),
                }
            }
            if uncertain
                || (fixed || forbidden) && (other || local.is_some())
                || fixed && forbidden
                || imported && (fixed || forbidden || other || local.is_some())
            {
                return Ok(Meaning::Unproved(
                    "the name has an unresolved, conditional or conflicting value declaration",
                ));
            }
            // A type-only block import could leave an outer local visible.
            // Continue looking for conflicts until the module boundary.
            if imported && matches!(frame.kind, ScopeKind::Module) {
                return Ok(Meaning::Import {
                    indexed: !block_import,
                });
            }
            if let Some(id) = local {
                return Ok(if blocked_locals {
                    Meaning::BlockedLocal
                } else {
                    Meaning::Local(id)
                });
            }
            if fixed {
                return Ok(Meaning::Fixed);
            }
            if forbidden {
                return Ok(Meaning::Forbidden);
            }
            if other {
                return Ok(Meaning::Other);
            }
            if matches!(frame.kind, ScopeKind::Module) {
                return self.prelude(name);
            }
            blocked_locals |= frame.local_fence;
            end = frame.start;
        }
        Err(Refusal::Invariant("lexical frames have no module boundary"))
    }

    /// The meaning of a name that the innermost module declares no value for.
    fn prelude(&self, name: &str) -> Result<Meaning, Refusal> {
        let mut closed = false;
        for frame in self.frames.iter().rev() {
            self.meter.work(1)?;
            if matches!(frame.kind, ScopeKind::Module) {
                closed = frame.closed_prelude;
                break;
            }
        }
        Ok(if closed {
            Meaning::Absent
        } else if self.standard.is_none() {
            Meaning::Unproved("the implicit prelude has no admitted value inventory")
        } else if Prelude::fixed(name, self.meter)? {
            Meaning::Fixed
        } else {
            Meaning::Absent
        })
    }

    /// What the file attributes that [`Self::enter_module`] accepted decide.
    pub(super) fn file_policy(&self, attrs: &[syn::Attribute]) -> Result<FilePolicy, Refusal> {
        let mut own = FilePolicy::default();
        attributes::applied(attrs, self.coordinates, &mut |meta, _| {
            own.closed |= self.attribute_named(meta, "no_implicit_prelude")?;
            own.root_only |=
                self.attribute_named(meta, "no_std")? || self.attribute_named(meta, "feature")?;
            Ok(())
        })?;
        Ok(own)
    }

    /// Whether a written import in this module or an open scope of it replaces the prelude
    /// macro `name` by one that the caller did not declare. A glob import is not resolved, so
    /// it does not count.
    fn shadowed(&self, name: &str) -> Result<bool, Refusal> {
        let mut end = self.entries.len();
        for frame in self.frames.iter().rev() {
            self.meter.work(1)?;
            for entry in &self.entries.as_slice()[frame.start..end] {
                self.meter.work(1)?;
                if matches!(
                    entry.kind,
                    Kind::Import {
                        declared: false,
                        excludes_macro: false
                    }
                ) && self.same_name(entry.name, name)?
                {
                    return Ok(true);
                }
            }
            if matches!(frame.kind, ScopeKind::Module) {
                return Ok(false);
            }
            end = frame.start;
        }
        Err(Refusal::Invariant("lexical frames have no module boundary"))
    }

    /// Whether nothing in the loaded source stands for `name` at the start of a path in this
    /// module, in every module that the file is.
    fn unclaimed(&self, name: &str) -> Result<bool, Refusal> {
        let Some((workspace, file)) = self.origin else {
            return Ok(false);
        };
        // The compiler does not supply `std` here, so a macro of the crate root can.
        if name == "std" && self.inherited_prelude()?.1 {
            return Ok(false);
        }
        for reach in &file.reached {
            let module = Text::display(self.meter, &Module(&reach.module_path, &self.frames))?;
            // The query holds one more copy of the path, and compares it in one ordered map.
            self.meter
                .work(name.len().saturating_add(module.len().saturating_mul(2)))?;
            let mut copy = Grant::new(self.meter);
            copy.reserve_native(module.len())?;
            if !workspace.name_is_unclaimed(reach.target, &module, name) {
                return Ok(false);
            }
        }
        Ok(true)
    }

    /// Whether a written path, its last segment first, names a macro that adds
    /// implementations only.
    fn implements_only<'a>(
        &self,
        path: &(impl Iterator<Item = &'a str> + Clone),
    ) -> Result<bool, Refusal> {
        if self.derives.declares(path, self.meter)? {
            return Ok(true);
        }
        match derives::built_in_path(path, self.meter)? {
            Some(root) => self.unclaimed(root),
            None => Ok(false),
        }
    }

    fn attribute_named(&self, meta: &syn::Meta, name: &str) -> Result<bool, Refusal> {
        self.meter.work(name.len().saturating_add(1))?;
        Ok(meta.path().is_ident(name))
    }

    /// Only an already modeled syntax extension is admitted. This reads the
    /// native token list; it never loads, builds or expands any feature.
    fn language_features(
        &self,
        meta: &syn::Meta,
        written: &syn::Attribute,
        crate_root: bool,
    ) -> Result<(), Refusal> {
        if !crate_root || !matches!(written.style, syn::AttrStyle::Inner(_)) {
            return Err(Refusal::Unsupported(
                "language features require an inner crate-root declaration",
            ));
        }
        let syn::Meta::List(list) = meta else {
            return Err(Refusal::Unsupported(
                "language features require a closed identifier list",
            ));
        };
        if !matches!(list.delimiter, syn::MacroDelimiter::Paren(_)) {
            return Err(Refusal::Unsupported(
                "language features require parenthesized identifiers",
            ));
        }
        let mut name = true;
        for token in list.tokens.clone() {
            self.meter.work(1)?;
            let span = self.range(token.span())?;
            self.meter.work(span.end - span.start)?;
            match token {
                proc_macro2::TokenTree::Ident(feature) if name && feature == "try_blocks" => {
                    name = false;
                }
                proc_macro2::TokenTree::Punct(comma) if !name && comma.as_char() == ',' => {
                    name = true;
                }
                _ => {
                    return Err(Refusal::Unsupported(
                        "a declared language feature has no admitted syntax profile",
                    ));
                }
            }
        }
        Ok(())
    }

    /// Whether the configuration keeps the code. An unknown expansion opens the entire frame.
    fn attributes(
        &mut self,
        attrs: &[syn::Attribute],
        position: Position,
    ) -> Result<bool, Refusal> {
        let first = self.entries.len();
        let marked = self.frames.as_slice().last().map(|frame| frame.marked);
        let present = attributes::applied(attrs, self.coordinates, &mut |meta, written| {
            self.attribute(meta, written, position)
        })?;
        if !present {
            self.entries.truncate(first)?;
            if let (Some(frame), Some(marked)) = (self.frames.as_mut_slice().last_mut(), marked) {
                frame.marked = marked;
            }
        }
        Ok(present)
    }

    fn attribute(
        &mut self,
        meta: &syn::Meta,
        written: &syn::Attribute,
        position: Position,
    ) -> Result<(), Refusal> {
        let known = match position {
            Position::Derivable if self.attribute_named(meta, "derive")? => {
                self.mark("derive")?;
                return self.derive(meta);
            }
            Position::Derivable => false,
            // The built-in ones declare no value beside the item that they mark.
            Position::Other => {
                let mut known = false;
                for name in ["test", "global_allocator"] {
                    if self.attribute_named(meta, name)? {
                        self.mark(name)?;
                        known = true;
                    }
                }
                known
            }
            Position::Module | Position::File => {
                self.attribute_named(meta, "no_implicit_prelude")?
                    || self.attribute_named(meta, "no_std")?
                    || self.attribute_named(meta, "feature")?
                    || matches!(position, Position::Module) && self.module_attribute(meta)?
            }
        };
        if known {
            return Ok(());
        }
        if attributes::inert(meta, self.coordinates)? {
            // The frame of a declared module is its inside. The scope around it judged the
            // attributes of the declaration.
            if attributes::is_rustfmt_skip(meta.path()) && !matches!(position, Position::Module) {
                self.mark(attributes::RUSTFMT)?;
            }
            return Ok(());
        }
        let reason = UNMODELED_ATTRIBUTE;
        match position {
            // It can replace the whole module, with every policy below it.
            Position::Module | Position::File => self.unmodeled(written, reason),
            // These two change the names of the whole crate.
            Position::Derivable | Position::Other
                if self.attribute_named(meta, "macro_use")?
                    || self.attribute_named(meta, "prelude_import")? =>
            {
                self.unmodeled(written, reason)
            }
            // Like an item macro, any other one can only add items beside its own item.
            Position::Derivable | Position::Other => {
                if self.declared_path(meta.path())? {
                    return Ok(());
                }
                match meta.path().get_ident() {
                    // An import below the item can declare it.
                    Some(name) if self.in_module() && !self.derives.is_empty() => {
                        let helper = self.derives.helper(meta.path(), self.meter)?;
                        self.named(name, Kind::Attribute { helper })
                    }
                    _ => self.open(reason),
                }
            }
        }
    }

    fn in_module(&self) -> bool {
        self.frames
            .as_slice()
            .last()
            .is_some_and(|frame| matches!(frame.kind, ScopeKind::Module))
    }

    /// Whether the source replaces one of [`attributes::REPLACEABLE`] in the innermost scope.
    fn replaced(&self, name: &str) -> Result<bool, Refusal> {
        if name != attributes::RUSTFMT {
            // Without the prelude, the origin of the name is not proved.
            return Ok(self.inherited_prelude()?.0 || self.shadowed(name)?);
        }
        for frame in self.frames.iter().rev() {
            self.meter.work(1)?;
            match frame.kind {
                ScopeKind::Lexical { claims_tool: true } => return Ok(true),
                ScopeKind::Lexical { claims_tool: false } => {}
                ScopeKind::Module => break,
            }
        }
        Ok(!self.unclaimed(name)?)
    }

    /// Record that this block declares `name` in the type name space.
    fn claim(&mut self, name: &str) {
        if name == attributes::RUSTFMT
            && let Some(frame) = self.frames.as_mut_slice().last_mut()
            && let ScopeKind::Lexical { claims_tool } = &mut frame.kind
        {
            *claims_tool = true;
        }
    }

    /// Record a name that marks an item of this frame, for [`Self::check_macros`].
    fn mark(&mut self, name: &str) -> Result<(), Refusal> {
        let frame = self
            .frames
            .as_mut_slice()
            .last_mut()
            .ok_or(Refusal::Invariant("an attribute has no lexical frame"))?;
        for (marked, known) in frame.marked.iter_mut().zip(attributes::REPLACEABLE) {
            *marked |= known == name;
        }
        Ok(())
    }

    /// An attribute that names a module's file, or keeps its `macro_rules!` names in scope.
    fn module_attribute(&mut self, meta: &syn::Meta) -> Result<bool, Refusal> {
        if self.attribute_named(meta, "macro_use")? {
            self.entry("", Kind::MacroUse)?;
            return Ok(true);
        }
        Ok(self.attribute_named(meta, "path")?
            && matches!(meta, syn::Meta::NameValue(value)
                if matches!(&value.value, syn::Expr::Lit(value) if matches!(value.lit, syn::Lit::Str(_)))))
    }

    fn unmodeled(&mut self, attr: &syn::Attribute, reason: &'static str) -> Result<(), Refusal> {
        let byte = self.range(attr.pound_token.span)?.start;
        self.entry(
            "",
            Kind::Open {
                reason,
                inherited: true,
                byte: Some(byte),
            },
        )
    }

    fn derive(&mut self, meta: &syn::Meta) -> Result<(), Refusal> {
        let Some(args) = self.coordinates.arguments(meta)? else {
            return self.open("derive requires a parenthesized list of built-in names");
        };
        self.meter.work(args.len())?;
        for name in args.split_terminator(',') {
            self.meter.work(name.len())?;
            let name = name.trim_ascii();
            if !name.contains("::") {
                self.entry(name, Kind::Derive)?;
            } else if !self.implements_only(&name.trim_start_matches("::").rsplit("::"))? {
                return self.open(UNMODELED_DERIVE);
            }
        }
        Ok(())
    }

    fn declared_path(&self, path: &syn::Path) -> Result<bool, Refusal> {
        if path.segments.len() < 2 || self.derives.is_empty() {
            return Ok(false);
        }
        let mut written = Scratch::new(self.meter);
        for segment in path.segments.pairs().rev().map(Pair::into_value) {
            written.push(self.ident(&segment.ident)?)?;
        }
        self.derives.declares(&written.iter().copied(), self.meter)
    }

    /// What the attributes of a function or of its block decide about the body.
    pub(super) fn presence(&self, attrs: &[syn::Attribute]) -> Result<Presence, Refusal> {
        attributes::list_with(attrs, self.coordinates, &|path, inert| {
            self.keeps_code(path, inert)
        })
    }

    /// [`Self::presence`] for the attributes of a pattern.
    pub(super) fn pattern_presence(&self, pattern: &syn::Pat) -> Result<Presence, Refusal> {
        attributes::pattern(pattern, self.coordinates, &|path, inert| {
            self.keeps_code(path, inert)
        })
    }

    fn keeps_code(&self, path: &syn::Path, inert: bool) -> Result<bool, Refusal> {
        for name in ["test", "global_allocator"] {
            self.meter.work(name.len())?;
            if path.is_ident(name) {
                return Ok(!self.replaced(name)?);
            }
        }
        if inert && attributes::is_rustfmt_skip(path) {
            return Ok(!self.replaced(attributes::RUSTFMT)?);
        }
        Ok(inert || self.keeps(path)?)
    }

    /// What the attributes on the parameters of a function decide about its body. Only the
    /// parameter itself is left out by its own condition.
    pub(super) fn parameters(&self, signature: &syn::Signature) -> Result<Presence, Refusal> {
        let mut presence = self.generic_parameters(&signature.generics)?;
        for argument in signature.inputs.pairs().map(Pair::into_value) {
            self.meter.work(1)?;
            let attrs = match argument {
                syn::FnArg::Typed(argument) => &argument.attrs,
                syn::FnArg::Receiver(receiver) => &receiver.attrs,
            };
            presence = presence.and(self.parameter(attrs)?);
        }
        if let Some(variadic) = &signature.variadic {
            presence = presence.and(self.parameter(&variadic.attrs)?);
        }
        Ok(presence)
    }

    /// [`Self::parameters`] for the generic parameters of any item.
    pub(super) fn generic_parameters(&self, generics: &syn::Generics) -> Result<Presence, Refusal> {
        let mut presence = Presence::Present;
        for parameter in generics.params.pairs().map(Pair::into_value) {
            self.meter.work(1)?;
            presence = presence.and(self.parameter(attributes::generic(parameter))?);
        }
        Ok(presence)
    }

    fn parameter(&self, attrs: &[syn::Attribute]) -> Result<Presence, Refusal> {
        Ok(match self.parameter_presence(attrs)? {
            Presence::LeftOut => Presence::Present,
            other => other,
        })
    }

    /// [`Self::presence`] for a parameter. A condition that cannot be decided leaves open
    /// whether the parameter exists, so it leaves unproved each body that can use it.
    pub(super) fn parameter_presence(&self, attrs: &[syn::Attribute]) -> Result<Presence, Refusal> {
        match self.presence(attrs) {
            Err(Refusal::Unsupported(reason)) => Ok(Presence::Unproved(reason)),
            other => other,
        }
    }

    /// Whether an attribute in this module is one that the caller declared, or a helper of one.
    fn keeps(&self, path: &syn::Path) -> Result<bool, Refusal> {
        if self.derives.is_empty() || self.declared_path(path)? {
            return Ok(!self.derives.is_empty());
        }
        let Some(name) = path.get_ident() else {
            return Ok(false);
        };
        let name = self.ident(name)?;
        let mut imported = false;
        let mut open = false;
        let mut end = self.entries.len();
        for frame in self.frames.iter().rev() {
            for entry in &self.entries.as_slice()[frame.start..end] {
                self.meter.work(1)?;
                let declared = match entry.kind {
                    Kind::Import {
                        declared,
                        excludes_macro: false,
                    } => declared,
                    Kind::Macro { .. } => false,
                    Kind::Open { .. } => {
                        open = true;
                        continue;
                    }
                    _ => continue,
                };
                if self.same_name(entry.name, name)? {
                    if !declared {
                        return Ok(false);
                    }
                    imported = true;
                }
            }
            if matches!(frame.kind, ScopeKind::Module) {
                break;
            }
            end = frame.start;
        }
        // A glob import or an item macro can bring in another macro with the name of a helper.
        Ok(imported || !open && self.derives.helper(path, self.meter)?)
    }

    /// Import scope covers even declarations preceding the import. Check the
    /// complete frame before treating any bare name as a prelude macro.
    fn check_macros(&mut self) -> Result<(), Refusal> {
        let frame = self
            .frames
            .as_slice()
            .last()
            .ok_or(Refusal::Invariant("missing derive frame"))?;
        let marked = frame.marked;
        let entries = &self.entries.as_slice()[frame.start..];
        self.meter.work(entries.len())?;
        // Every name of the module is open already, for the reason that is recorded there.
        if entries.iter().any(|entry| {
            matches!(
                entry.kind,
                Kind::Open {
                    inherited: false,
                    ..
                }
            )
        }) {
            return Ok(());
        }
        for (marked, name) in marked.into_iter().zip(attributes::REPLACEABLE) {
            if marked && self.replaced(name)? {
                return self.open(UNMODELED_ATTRIBUTE);
            }
        }
        let prelude = !frame.closed_prelude && self.standard.is_some();
        let mut open = None;
        for entry in entries {
            self.meter.work(1)?;
            let (helper, reason) = match entry.kind {
                Kind::Derive if derives::built_in(entry.name) => (
                    false,
                    "derive needs an unshadowed built-in macro from the standard prelude",
                ),
                Kind::Derive => (false, UNMODELED_DERIVE),
                Kind::Attribute { helper } => (helper, UNMODELED_ATTRIBUTE),
                _ => continue,
            };
            let mut imported = false;
            let mut shadowed = false;
            for candidate in entries {
                self.meter.work(1)?;
                let declared = match candidate.kind {
                    Kind::Import {
                        declared,
                        excludes_macro: false,
                    } => declared,
                    Kind::Macro { .. } => false,
                    _ => continue,
                };
                if self.same_name(candidate.name, entry.name)? {
                    imported |= declared;
                    shadowed |= !declared;
                }
            }
            let built_in = matches!(entry.kind, Kind::Derive) && derives::built_in(entry.name);
            if shadowed || !(helper || imported || prelude && built_in) {
                open = Some(reason);
                break;
            }
        }
        open.map_or(Ok(()), |reason| self.open(reason))
    }

    fn named(&mut self, name: &syn::Ident, kind: Kind<'source>) -> Result<(), Refusal> {
        let name = self.ident(name)?;
        self.entry(name, kind)
    }

    fn item<'ast>(
        &mut self,
        item: &'ast syn::Item,
        calls: &mut Scratch<'meter, &'ast syn::Macro>,
    ) -> Result<(), Refusal> {
        self.meter.work(1)?;
        let position = match item {
            syn::Item::Mod(_) => Position::Module,
            syn::Item::Enum(_) | syn::Item::Struct(_) | syn::Item::Union(_) if self.in_module() => {
                Position::Derivable
            }
            _ => Position::Other,
        };
        if !self.attributes(item_attributes(item), position)? {
            return Ok(());
        }
        if let Some(name) = type_name(item) {
            let name = self.ident(name)?;
            self.claim(name);
        }
        match item {
            syn::Item::Const(item) => self.named(&item.ident, Kind::Fixed),
            syn::Item::Static(item) => self.named(&item.ident, Kind::Forbidden),
            syn::Item::Fn(item) => self.named(&item.sig.ident, Kind::Other),
            syn::Item::Struct(item) => match &item.fields {
                syn::Fields::Unit => self.named(&item.ident, Kind::Fixed),
                syn::Fields::Unnamed(_) => self.named(&item.ident, Kind::Forbidden),
                syn::Fields::Named(_) => Ok(()),
            },
            syn::Item::Use(item) => self.import(item),
            syn::Item::ForeignMod(item) => {
                for item in &item.items {
                    self.meter.work(1)?;
                    match item {
                        syn::ForeignItem::Fn(item) => {
                            if self.attributes(&item.attrs, Position::Other)? {
                                self.named(&item.sig.ident, Kind::Other)?;
                            }
                        }
                        syn::ForeignItem::Static(item) => {
                            if self.attributes(&item.attrs, Position::Other)? {
                                self.named(&item.ident, Kind::Forbidden)?;
                            }
                        }
                        syn::ForeignItem::Type(item) => {
                            self.attributes(&item.attrs, Position::Other)?;
                        }
                        _ => self.open("an unexpanded foreign item may introduce values")?,
                    }
                }
                Ok(())
            }
            syn::Item::Macro(item) => {
                if let Some(name) = &item.ident
                    && item.mac.path.is_ident("macro_rules")
                {
                    let byte = self.range(name.span())?.start;
                    let effect = self.effect(&item.mac)?;
                    self.named(name, Kind::Macro { byte, effect })
                } else {
                    calls.push(&item.mac)
                }
            }
            syn::Item::Enum(_)
            | syn::Item::Union(_)
            | syn::Item::Type(_)
            | syn::Item::Trait(_)
            | syn::Item::TraitAlias(_)
            | syn::Item::Impl(_)
            | syn::Item::Mod(_)
            | syn::Item::ExternCrate(_) => Ok(()),
            _ => self.open("an unexpanded item may introduce value declarations"),
        }
    }

    fn import(&mut self, item: &syn::ItemUse) -> Result<(), Refusal> {
        // visit_import_paths owns an unmetered identifier-prefix Vec. This
        // inventory walks borrowed nodes and links each prefix to its own.
        let mut prefixes = Scratch::<(Option<usize>, &'source str)>::new(self.meter);
        let mut pending = Scratch::new(self.meter);
        pending.push((&item.tree, None))?;
        while let Some((tree, prefix)) = pending.pop()? {
            self.meter.work(1)?;
            let (written, name) = match tree {
                syn::UseTree::Path(path) => {
                    prefixes.push((prefix, self.ident(&path.ident)?))?;
                    pending.push((path.tree.as_ref(), Some(prefixes.len() - 1)))?;
                    continue;
                }
                syn::UseTree::Group(group) => {
                    for item in group.items.pairs().rev().map(Pair::into_value) {
                        pending.push((item, prefix))?;
                    }
                    continue;
                }
                syn::UseTree::Name(name) => {
                    let spelling = self.ident(&name.ident)?;
                    (spelling, spelling)
                }
                syn::UseTree::Rename(rename) => {
                    (self.ident(&rename.ident)?, self.ident(&rename.rename)?)
                }
                syn::UseTree::Glob(_) => {
                    self.open(OPEN_GLOB)?;
                    continue;
                }
            };
            if self.same_name(written, "self")? {
                // It binds in the type name space only, so it declares no value.
                if prefix.is_none()
                    && (item.leading_colon.is_some() || matches!(tree, syn::UseTree::Name(_)))
                {
                    return Err(Refusal::Unsupported("a self import has no named prefix"));
                }
                let bound = match (tree, prefix) {
                    (syn::UseTree::Name(_), Some(at)) => prefixes.as_slice()[at].1,
                    _ => name,
                };
                if bound != "_" {
                    self.claim(bound);
                }
            } else if !self.same_name(name, "_")? {
                let prefixes = prefixes.as_slice();
                let above = std::iter::successors(prefix, |&at| prefixes[at].0);
                let path = std::iter::once(written).chain(above.map(|at| prefixes[at].1));
                let declared = self.implements_only(&path)?;
                self.claim(name);
                let excludes_macro = !declared
                    && (attributes::REPLACEABLE.contains(&name) || derives::built_in(name))
                    && self.import_excludes_macro(name)?;
                self.entry(
                    name,
                    Kind::Import {
                        declared,
                        excludes_macro,
                    },
                )?;
            }
        }
        Ok(())
    }
}

/// The name that an item declares in the type name space.
const fn type_name(item: &syn::Item) -> Option<&syn::Ident> {
    match item {
        syn::Item::Mod(item) => Some(&item.ident),
        syn::Item::Struct(item) => Some(&item.ident),
        syn::Item::Enum(item) => Some(&item.ident),
        syn::Item::Union(item) => Some(&item.ident),
        syn::Item::Type(item) => Some(&item.ident),
        syn::Item::Trait(item) => Some(&item.ident),
        syn::Item::TraitAlias(item) => Some(&item.ident),
        syn::Item::ExternCrate(item) => match &item.rename {
            Some((_, name)) => Some(name),
            None => Some(&item.ident),
        },
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg_attr(
        test,
        expect(
            clippy::unwrap_used,
            reason = "a failed fixture operation is a test failure at the point of use"
        )
    )]
    fn fixture<'source>(
        source: &'source str,
        check: impl FnOnce(&syn::File, &mut Scopes<'source, '_>) + Send,
    ) {
        let path = raf_source::RelPath::new("scopes.rs").unwrap();
        raf_source::parse_source(&path, source, |file| {
            let meter = Meter::new(100_000, 100_000);
            let coordinates =
                Coordinates::new(source, file.shebang.as_deref(), usize::MAX, &meter).unwrap();
            let mut scopes = Scopes::new(source, &meter, &coordinates);
            scopes.enter_module(&file.items, &file.attrs, true).unwrap();
            check(file, &mut scopes);
        })
        .unwrap();
    }

    #[cfg_attr(
        test,
        expect(
            clippy::expect_used,
            reason = "fixture prerequisites and required observations carry their assertion messages"
        )
    )]
    fn function(file: &syn::File) -> &syn::ItemFn {
        file.items
            .iter()
            .find_map(|item| match item {
                syn::Item::Fn(item) => Some(item),
                _ => None,
            })
            .expect("fixture function")
    }

    #[test]
    #[cfg_attr(
        test,
        expect(
            clippy::unwrap_used,
            reason = "a failed fixture operation is a test failure at the point of use"
        )
    )]
    fn closed_source_names_separate_constants_constructors_and_type_only_items() {
        fixture(
            "//! Inventory fixture.\n#![no_implicit_prelude]\nconst fixed: u8 = 1; struct Unit; \
             struct Tuple(u8); struct Named { fixed: u8 }\n\
             fn helper() { struct fixed { field: u8 } let ordinary = 1; const later: u8 = 2; }",
            |file, scopes| {
                assert_eq!(scopes.pattern("ordinary").unwrap(), PatternMeaning::Binding);
                assert_eq!(scopes.pattern("fixed").unwrap(), PatternMeaning::Fixed);
                assert_eq!(scopes.pattern("Unit").unwrap(), PatternMeaning::Fixed);
                assert!(matches!(
                    scopes.pattern("Tuple").unwrap(),
                    PatternMeaning::Unsupported(_)
                ));
                assert_eq!(scopes.value("Tuple").unwrap(), ValueMeaning::Written);
                scopes.enter_block(&function(file).block).unwrap();
                assert_eq!(scopes.pattern("fixed").unwrap(), PatternMeaning::Fixed);
                assert_eq!(scopes.pattern("later").unwrap(), PatternMeaning::Fixed);
                assert_eq!(scopes.value("fixed").unwrap(), ValueMeaning::Written);
                scopes.leave().unwrap();
            },
        );
    }

    #[test]
    #[cfg_attr(
        test,
        expect(
            clippy::unwrap_used,
            reason = "a failed fixture operation is a test failure at the point of use"
        )
    )]
    fn imports_conditionals_and_unexpanded_attributes_never_prove_binding_absence() {
        fixture(
            "#![no_implicit_prelude]\nuse external::value as maybe; \
             #[cfg(any())] const conditional: u8 = 0; \
             #[cfg(any())] struct Conditional; fn helper() { use external::*; }",
            |file, scopes| {
                assert!(matches!(
                    scopes.pattern("maybe").unwrap(),
                    PatternMeaning::Unproved(_)
                ));
                // The configuration leaves both items out, so neither name is fixed.
                for name in ["conditional", "Conditional"] {
                    assert_eq!(scopes.pattern(name).unwrap(), PatternMeaning::Binding);
                }
                assert_eq!(scopes.value("maybe").unwrap(), ValueMeaning::Written);
                assert_eq!(scopes.value("conditional").unwrap(), ValueMeaning::Written);
                assert_eq!(scopes.pattern("ordinary").unwrap(), PatternMeaning::Binding);
                scopes.enter_values().unwrap();
                scopes.bind("ordinary", 7, false).unwrap();
                scopes.enter_block(&function(file).block).unwrap();
                assert!(matches!(
                    scopes.pattern("ordinary").unwrap(),
                    PatternMeaning::Unproved(_)
                ));
                assert!(matches!(
                    scopes.value("ordinary").unwrap(),
                    ValueMeaning::Unproved(_)
                ));
            },
        );
        fixture(
            "#![no_implicit_prelude]\n#[derive(Unknown)] struct Named { value: u8 }",
            |_, scopes| {
                assert!(matches!(
                    scopes.pattern("ordinary").unwrap(),
                    PatternMeaning::Unproved(_)
                ));
            },
        );
        fixture(
            "#![no_implicit_prelude]\nfn helper() { unknown!(); let ordinary = 1; }",
            |file, scopes| {
                scopes.enter_block(&function(file).block).unwrap();
                assert!(matches!(
                    scopes.pattern("ordinary").unwrap(),
                    PatternMeaning::Unproved(_)
                ));
            },
        );
    }

    #[test]
    #[cfg_attr(
        test,
        expect(
            clippy::panic,
            clippy::unwrap_used,
            reason = "a failed prerequisite or unexpected observation must fail this test at the point of use"
        )
    )]
    fn local_activation_and_scope_exit_preserve_shadow_identity_and_raw_names() {
        fixture(
            "#![no_implicit_prelude]\nfn helper() { let r#value = 1; { let value = 2; } let café = 3; }",
            |file, scopes| {
                let block = &function(file).block;
                let syn::Stmt::Local(local) = &block.stmts[0] else {
                    panic!("local")
                };
                let syn::Pat::Ident(pattern) = &local.pat else {
                    panic!("identifier")
                };
                let name = scopes.ident(&pattern.ident).unwrap();
                assert_eq!(name, "value");
                let syn::Stmt::Local(unicode) = &block.stmts[2] else {
                    panic!("Unicode local")
                };
                let syn::Pat::Ident(unicode) = &unicode.pat else {
                    panic!("Unicode identifier")
                };
                let unicode_name = scopes.ident(&unicode.ident).unwrap();
                scopes.enter_values().unwrap();
                scopes.enter_block(block).unwrap();
                assert_eq!(scopes.value(name).unwrap(), ValueMeaning::Written);
                scopes.bind(name, 1, false).unwrap();
                assert_eq!(scopes.value(name).unwrap(), ValueMeaning::Local(1));
                let syn::Stmt::Expr(syn::Expr::Block(inner), _) = &block.stmts[1] else {
                    panic!("block")
                };
                scopes.enter_block(&inner.block).unwrap();
                assert_eq!(scopes.value(name).unwrap(), ValueMeaning::Local(1));
                scopes.bind(name, 2, false).unwrap();
                assert_eq!(scopes.value(name).unwrap(), ValueMeaning::Local(2));
                scopes.leave().unwrap();
                assert_eq!(scopes.value(name).unwrap(), ValueMeaning::Local(1));
                scopes.bind(unicode_name, 3, false).unwrap();
                assert_eq!(scopes.value("cafe\u{301}").unwrap(), ValueMeaning::Local(3));
                scopes.leave().unwrap();
                scopes.leave().unwrap();
                assert_eq!(scopes.value(name).unwrap(), ValueMeaning::Written);
            },
        );
    }

    #[test]
    #[cfg_attr(
        test,
        expect(
            clippy::panic,
            clippy::unwrap_used,
            reason = "a failed prerequisite or unexpected observation must fail this test at the point of use"
        )
    )]
    fn unmodeled_preludes_refuse_while_explicit_const_parameters_remain_fixed() {
        fixture("fn helper<const N: usize>() {}", |file, scopes| {
            assert!(matches!(
                scopes.pattern("ordinary").unwrap(),
                PatternMeaning::Unproved(_)
            ));
            scopes.enter_values().unwrap();
            let syn::GenericParam::Const(parameter) = &function(file).sig.generics.params[0] else {
                panic!("const parameter")
            };
            scopes
                .constant(scopes.ident(&parameter.ident).unwrap())
                .unwrap();
            assert_eq!(scopes.pattern("N").unwrap(), PatternMeaning::Fixed);
        });
    }
}
