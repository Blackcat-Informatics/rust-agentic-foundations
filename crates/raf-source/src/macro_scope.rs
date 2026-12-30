// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! The declarative macro that a call names, when the loaded source proves it.

use std::collections::BTreeMap;
use std::ops::Range;

use crate::facts::{
    AttrFact, ConfigurationDependence, ItemFact, ItemKind, ModBody, ModFact, UseTree,
    can_replace_item,
};
use crate::imported::{Route, declares, written_body};
use crate::index::{Bodies, Index, NamedNamespaces, UseKind};
use crate::item::{ItemId, Namespace};
use crate::macro_effect::MacroEffect;
use crate::meter::Meter;
use crate::modtree::{Reach, TargetId};
use crate::path::RelPath;
use crate::resolve::ResolveError;
use crate::settle::slot;
use crate::workspace::SourceFile;

/// How deep `#[macro_use]` modules can nest before a lookup proves nothing.
const MACRO_USE_DEPTH: usize = 16;

/// The scope in which a call by name looks for a declarative macro.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MacroScope<'a> {
    /// The crate root, as `crate::name!` does.
    Crate,
    /// The definitions before the declaration of the file. The caller knows that the file
    /// itself gives the name no meaning.
    AboveFile,
    /// The definitions before this byte of the file, and then those above the file. The
    /// caller knows that no block around the byte gives the name a meaning, and that no
    /// macro and no attribute in the modules around it can add a definition.
    Before(usize),
    /// The one import of the name in the module at this path, with the same conditions. A
    /// definition before `byte` that the call could name instead must be the imported one.
    Import {
        /// The path of the module.
        module: &'a str,
        /// The byte of the call.
        byte: usize,
    },
}

/// What the definitions before a position say of a name.
#[derive(Clone, Copy)]
enum Textual<'a> {
    Found(&'a ItemFact),
    Absent,
    /// The source does not decide which definition is the last one.
    Open,
}

type Files = BTreeMap<RelPath, SourceFile>;

impl Index {
    pub(crate) fn called_macro<'a>(
        &self,
        files: &'a Files,
        file: &'a SourceFile,
        reach: &Reach,
        name: &str,
        scope: MacroScope<'_>,
        meter: &Meter,
    ) -> Result<Option<&'a MacroEffect<String>>, ResolveError> {
        let Some(&root) = self.target_roots.get(reach.target.index()) else {
            return Ok(None);
        };
        if !name.is_ascii() {
            return Ok(None);
        }
        let search = Search {
            index: self,
            files,
            target: reach.target,
            name,
            admitted: Some(file),
            meter,
        };
        let found = match scope {
            MacroScope::Crate => return self.exported_effect(files, root, name, file, meter),
            MacroScope::AboveFile => search.above(file, reach)?,
            MacroScope::Before(byte) => search.before(file, reach, byte)?,
            MacroScope::Import { module, byte } => {
                let imported = self.imported_macro(files, root, module, name, meter)?;
                return Ok(match (search.before(file, reach, byte)?, imported) {
                    (Textual::Absent, Some(item)) => effect(item),
                    (Textual::Found(found), Some(item)) if std::ptr::eq(found, item) => {
                        effect(item)
                    }
                    _ => None,
                });
            }
        };
        Ok(match found {
            Textual::Found(item) => effect(item),
            Textual::Absent | Textual::Open => None,
        })
    }

    fn exported_effect<'a>(
        &self,
        files: &'a Files,
        root: usize,
        name: &str,
        from: &SourceFile,
        meter: &Meter,
    ) -> Result<Option<&'a MacroEffect<String>>, ResolveError> {
        Ok(self
            .exported_macro(root, name, &from.path, meter)?
            .and_then(|id| self.definition(files, id))
            .and_then(effect))
    }

    /// The fact of an indexed macro.
    fn definition<'a>(&self, files: &'a Files, id: ItemId) -> Option<&'a ItemFact> {
        let item = &self.items[id.index()];
        let file = files.get(&item.file)?;
        let body = holding(&file.facts.body, item.span.start_byte).0;
        body.items.iter().find(|fact| fact.span == item.span)
    }

    /// The one macro that the crate at `root` exports as `name`, when no condition, import or
    /// attribute can change that. A second unconditional export is an error in Rust.
    pub(crate) fn exported_macro(
        &self,
        root: usize,
        name: &str,
        from: &RelPath,
        meter: &Meter,
    ) -> Result<Option<ItemId>, ResolveError> {
        let Some(scope) = self.scopes[root].get(name) else {
            return Ok(None);
        };
        let mut ids = scope.defs[slot(Namespace::Macro)].keys();
        let (Some(&id), None) = (ids.next(), ids.next()) else {
            return Ok(None);
        };
        if !self.items[id.index()].macro_export || !self.imports_of(root, name).is_empty() {
            return Ok(None);
        }
        let mut at = Some(self.macro_modules.get(&id).copied().unwrap_or(root));
        while let Some(module) = at {
            meter.work(1, from, None).map_err(ResolveError::storage)?;
            let module = &self.modules[module];
            if module.configuration != ConfigurationDependence::Unconditional
                || module.replaceable
                || module.bodies != Bodies::One
                || module.normalized_names
            {
                return Ok(None);
            }
            at = module.parent;
        }
        Ok(Some(id))
    }

    /// The crate root that a path of the module `from` starting at `package` names, when it
    /// can only name one loaded dependency.
    pub(crate) fn dependency_root(&self, from: usize, package: &str) -> Option<usize> {
        if self.edition(from) == 2015
            || !self.globs_of(from).is_empty()
            || self.modules[from].normalized_names
            || self.claimed(from, package)
        {
            return None;
        }
        let entry = self.extern_name(from, package, true)?;
        match entry.roots.as_slice() {
            &[(dependency, true)] if !entry.unbound => Some(dependency),
            _ => None,
        }
    }

    /// The definition behind the one import of `name` in the module at `module`.
    fn imported_macro<'a>(
        &self,
        files: &'a Files,
        root: usize,
        module: &str,
        name: &str,
        meter: &Meter,
    ) -> Result<Option<&'a ItemFact>, ResolveError> {
        let Some(&from) = self.module_by_path.get(&(root, module.into())) else {
            return Ok(None);
        };
        let Some((import, segs)) = self.written_import(from, name, meter)? else {
            return Ok(None);
        };
        let declaration = &self.uses[import];
        let Some((written, path)) = segs.split_last() else {
            return Ok(None);
        };
        if path.is_empty() {
            return self.reexported_macro(files, from, import, written, meter);
        }
        if let [package] = path
            && !matches!(package.as_str(), "crate" | "self" | "super")
            && let Some(dependency) = self.dependency_root(from, package)
        {
            return Ok(self
                .exported_macro(dependency, written, &declaration.file, meter)?
                .and_then(|id| self.definition(files, id)));
        }
        let route = Route {
            file: &declaration.file,
            from,
            leading_colon: declaration.leading_colon,
            segs,
        };
        let Some(home) = self.leads(&route, meter)? else {
            return Ok(None);
        };
        if home == root
            && let Some(id) = self.exported_macro(root, written, &declaration.file, meter)?
        {
            return Ok(self.definition(files, id));
        }
        let Some((import, segs)) = self.written_import(home, written, meter)? else {
            return Ok(None);
        };
        let [inner] = segs else {
            return Ok(None);
        };
        self.reexported_macro(files, home, import, inner, meter)
    }

    /// The one import of `name` in the module `from`, and its path.
    fn written_import(
        &self,
        from: usize,
        name: &str,
        meter: &Meter,
    ) -> Result<Option<(usize, &[String])>, ResolveError> {
        let &[import] = self.imports_of(from, name) else {
            return Ok(None);
        };
        let UseKind::Named {
            namespaces: NamedNamespaces::All,
            segs,
            ..
        } = &self.uses[import].kind
        else {
            return Ok(None);
        };
        let declaration = &self.uses[import];
        Ok(
            (declaration.configuration == ConfigurationDependence::Unconditional
                && self.modules[from].bodies == Bodies::One
                && self.stays_written(from, import, meter)?)
            .then_some((import, segs.as_slice())),
        )
    }

    /// The macro that `use name;` in the module `home` gives a path: the last definition
    /// before that declaration.
    fn reexported_macro<'a>(
        &self,
        files: &'a Files,
        home: usize,
        import: usize,
        name: &str,
        meter: &Meter,
    ) -> Result<Option<&'a ItemFact>, ResolveError> {
        let declaration = &self.uses[import];
        let target = self.modules[home].target;
        let path = self.modules[home].path.as_str();
        if declaration.leading_colon {
            return Ok(None);
        }
        let Some(file) = files.get(&declaration.file) else {
            return Ok(None);
        };
        let Some((false, body)) = written_body(file, target, path, meter)? else {
            return Ok(None);
        };
        meter
            .work(body.uses.len(), &file.path, None)
            .map_err(ResolveError::storage)?;
        // The index keeps the line of a declaration. Two on one line cannot be told apart.
        let mut written = body
            .uses
            .iter()
            .filter(|fact| fact.line == declaration.line);
        let (Some(written), None) = (written.next(), written.next()) else {
            return Ok(None);
        };
        let mut reaches = file.reached.iter().filter(|reach| {
            reach.target == target
                && path
                    .strip_prefix(reach.module_path.as_str())
                    .is_some_and(|below| below.is_empty() || below.starts_with("::"))
        });
        let (Some(reach), None) = (reaches.next(), reaches.next()) else {
            return Ok(None);
        };
        let search = Search {
            index: self,
            files,
            target,
            name,
            admitted: None,
            meter,
        };
        Ok(match search.before(file, reach, written.span.start_byte)? {
            Textual::Found(item) => Some(item),
            Textual::Absent | Textual::Open => None,
        })
    }
}

fn effect(item: &ItemFact) -> Option<&MacroEffect<String>> {
    item.detail
        .as_deref()
        .map(|detail| &detail.macro_effect)
        .filter(|effect| !matches!(effect, MacroEffect::Unknown))
}

/// Whether a module's attributes can give its items to the scope that declares it. A
/// `cfg_attr` that adds `macro_use` counts, so that its condition is judged like a plain one.
fn provides_macro_use(attrs: &[AttrFact]) -> bool {
    attrs.iter().any(|attr| {
        attr.path == "macro_use" || (attr.path == "cfg_attr" && attr.args.contains("macro_use"))
    })
}

/// The innermost written module body that holds `byte`, and the bodies around it, each with
/// the module declaration that holds the byte.
fn holding(root: &ModBody, byte: usize) -> (&ModBody, Vec<(&ModBody, &ModFact)>) {
    let mut around = Vec::new();
    let mut body = root;
    while let Some((module, inner)) = body.mods.iter().find_map(|module| {
        let span = module.body_span.as_ref()?;
        (span.start_byte..span.end_byte)
            .contains(&byte)
            .then_some(())?;
        Some((module, module.inline.as_ref()?))
    }) {
        around.push((body, module));
        body = inner;
    }
    (body, around)
}

struct Search<'a, 'b> {
    index: &'b Index,
    files: &'a Files,
    target: TargetId,
    name: &'b str,
    /// The file whose modules around the call the caller has checked for expansions.
    admitted: Option<&'a SourceFile>,
    meter: &'b Meter,
}

impl<'a> Search<'a, '_> {
    /// The last definition before the declaration that leads to `file` by `reach`, in the
    /// files above it.
    fn above(&self, file: &'a SourceFile, reach: &Reach) -> Result<Textual<'a>, ResolveError> {
        let mut path = reach.module_path.as_str();
        let mut file = file;
        let mut declaration = reach.declaration.as_ref();
        while let Some((parent, start)) = declaration {
            self.work(file.reached.len(), file)?;
            if can_replace_item(&file.facts.attrs) {
                return Ok(Textual::Open);
            }
            let Some(outer) = self.files.get(parent) else {
                return Ok(Textual::Open);
            };
            let (body, around) = holding(&outer.facts.body, *start);
            self.work(body.mods.len(), outer)?;
            // A declaration in a block has definitions of its own before it.
            let Some(module) = body.mods.iter().find(|module| module.name_start == *start) else {
                return Ok(Textual::Open);
            };
            let mut above = path;
            for _ in 0..=around.len() {
                above = above.rsplit_once("::").map_or("", |(above, _)| above);
            }
            let mut reaches = outer
                .reached
                .iter()
                .filter(|reach| reach.target == self.target && reach.module_path.as_str() == above);
            let (Some(reach), None) = (reaches.next(), reaches.next()) else {
                return Ok(Textual::Open);
            };
            match self.outward(outer, body, &around, module.span.start_byte)? {
                Textual::Absent => {}
                decided => return Ok(decided),
            }
            (file, path) = (outer, above);
            declaration = reach.declaration.as_ref();
        }
        Ok(Textual::Absent)
    }

    fn before(
        &self,
        file: &'a SourceFile,
        reach: &Reach,
        byte: usize,
    ) -> Result<Textual<'a>, ResolveError> {
        let (body, around) = holding(&file.facts.body, byte);
        match self.outward(file, body, &around, byte)? {
            Textual::Absent => self.above(file, reach),
            decided => Ok(decided),
        }
    }

    /// Search `body` before `byte`, and then the bodies of the same file around it.
    fn outward(
        &self,
        file: &'a SourceFile,
        body: &'a ModBody,
        around: &[(&'a ModBody, &'a ModFact)],
        byte: usize,
    ) -> Result<Textual<'a>, ResolveError> {
        let mut found = self.last(file, body, byte, 0)?;
        for &(outer, module) in around.iter().rev() {
            if !matches!(found, Textual::Absent) {
                break;
            }
            found = if can_replace_item(&module.attrs) {
                Textual::Open
            } else {
                self.last(file, outer, module.span.start_byte, 0)?
            };
        }
        Ok(found)
    }

    /// The last definition of the name among the items of `body` that start before `byte`.
    fn last(
        &self,
        file: &'a SourceFile,
        body: &'a ModBody,
        byte: usize,
        depth: usize,
    ) -> Result<Textual<'a>, ResolveError> {
        self.work(
            body.items.len() + body.mods.len() + body.unexpanded.len() + 1,
            file,
        )?;
        let admitted = depth == 0 && self.admitted.is_some_and(|at| std::ptr::eq(at, file));
        // The place of a summarized attribute is not known.
        if !admitted && body.expansion_attributes || depth > MACRO_USE_DEPTH {
            return Ok(Textual::Open);
        }
        let earlier = |start: usize| start < byte;
        let defined = body
            .items
            .iter()
            .filter(|fact| {
                fact.kind == ItemKind::MacroRules
                    && earlier(fact.span.start_byte)
                    && (fact.name == self.name || !fact.name.is_ascii())
            })
            .max_by_key(|fact| fact.span.start_byte);
        let mut provider = None;
        for module in body
            .mods
            .iter()
            .filter(|fact| earlier(fact.span.start_byte) && provides_macro_use(&fact.attrs))
        {
            let inside = match &module.inline {
                Some(inner) => self.last(file, inner, usize::MAX, depth + 1)?,
                None => self.last_of_file(file, module, depth)?,
            };
            // A condition can leave the module out, or its `macro_use` alone.
            let inside = match inside {
                Textual::Absent => continue,
                Textual::Found(_)
                    if can_replace_item(&module.attrs)
                        || ConfigurationDependence::of(&module.attrs)
                            == ConfigurationDependence::Conditional =>
                {
                    Textual::Open
                }
                decided => decided,
            };
            provider = Some((module.span.start_byte, inside));
        }
        let mut found = defined.map(|fact| {
            let decided = if fact.name == self.name
                && ConfigurationDependence::of(&fact.attrs)
                    == ConfigurationDependence::Unconditional
            {
                Textual::Found(fact)
            } else {
                Textual::Open
            };
            (fact.span.start_byte, decided)
        });
        if let Some(provider) = provider
            && found.is_none_or(|(start, _)| provider.0 > start)
        {
            found = Some(provider);
        }
        let after = found.map_or(0, |(start, _)| start + 1);
        if !admitted && self.opened(file, body, after..byte)? {
            return Ok(Textual::Open);
        }
        Ok(found.map_or(Textual::Absent, |(_, decided)| decided))
    }

    /// Whether a macro call or an attribute of an item that starts in `range` can add a
    /// definition to `body`.
    fn opened(
        &self,
        file: &SourceFile,
        body: &ModBody,
        range: Range<usize>,
    ) -> Result<bool, ResolveError> {
        if body
            .unexpanded
            .iter()
            .any(|call| !call.associated && range.contains(&call.span.start_byte))
            || body
                .mods
                .iter()
                .any(|fact| range.contains(&fact.span.start_byte) && can_replace_item(&fact.attrs))
        {
            return Ok(true);
        }
        let items = || {
            body.items
                .iter()
                .filter(|fact| range.contains(&fact.span.start_byte) && !fact.attrs.is_empty())
        };
        if !items().any(|fact| declares(&fact.attrs, &|_| false)) {
            return Ok(false);
        }
        // A derive or `test` is the built-in one unless a crate or an import replaces it.
        let root = self.index.target_roots[self.target.index()];
        let known = self.index.only_known_macros(self.files, root, self.meter)?;
        let imports = body.uses.len();
        self.work(
            items().map(|fact| fact.attrs.len() * (imports + 1)).sum(),
            file,
        )?;
        Ok(items().any(|fact| {
            declares(&fact.attrs, &|name| {
                known && !body.uses.iter().any(|import| binds(&import.tree, name))
            })
        }))
    }

    /// [`Self::last`] for a module that another file holds. The index finds that file by the
    /// items it defines.
    fn last_of_file(
        &self,
        file: &'a SourceFile,
        module: &ModFact,
        depth: usize,
    ) -> Result<Textual<'a>, ResolveError> {
        let root = self.index.target_roots[self.target.index()];
        let exported = || {
            self.index.scopes[root]
                .get(self.name)
                .into_iter()
                .flat_map(|scope| scope.defs[slot(Namespace::Macro)].keys().copied())
        };
        let mut holder = None;
        for reach in &file.reached {
            self.work(1, file)?;
            if reach.target != self.target {
                continue;
            }
            // The path of the module in an inline one is longer, and then nothing is found.
            let path = format!("{}::{}", reach.module_path.as_str(), module.name);
            let Some(&at) = self.index.module_by_path.get(&(root, path.as_str().into())) else {
                return Ok(Textual::Open);
            };
            let mut ids = self.index.modules[at]
                .defs
                .first()
                .copied()
                .into_iter()
                .chain(exported().filter(|id| self.index.macro_modules.get(id) == Some(&at)));
            let Some(held) = ids
                .next()
                .and_then(|id| self.files.get(&self.index.items[id.index()].file))
            else {
                return Ok(Textual::Open);
            };
            if self.index.modules[at].bodies != Bodies::One
                || holder
                    .replace(held)
                    .is_some_and(|other| !std::ptr::eq(other, held))
            {
                return Ok(Textual::Open);
            }
        }
        let Some(held) = holder else {
            return Ok(Textual::Open);
        };
        let declared = held.reached.iter().any(|reach| {
            reach
                .declaration
                .as_ref()
                .is_some_and(|(path, start)| *path == file.path && *start == module.name_start)
        });
        if !declared || can_replace_item(&held.facts.attrs) {
            return Ok(Textual::Open);
        }
        self.last(held, &held.facts.body, usize::MAX, depth + 1)
    }

    fn work(&self, units: usize, file: &SourceFile) -> Result<(), ResolveError> {
        self.meter
            .work(units, &file.path, None)
            .map_err(ResolveError::storage)
    }
}

/// Whether an import can give its module the name.
fn binds(tree: &UseTree, name: &str) -> bool {
    match tree {
        UseTree::Path { rest, .. } => binds(rest, name),
        UseTree::Name(bound) | UseTree::Rename { alias: bound, .. } => bound == name,
        UseTree::Glob => true,
        UseTree::Group(members) => members.iter().any(|member| binds(member, name)),
    }
}
