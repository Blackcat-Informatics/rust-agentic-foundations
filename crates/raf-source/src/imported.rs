// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! What a named import proves about the value name space of its module.

use std::collections::BTreeMap;

use crate::facts::{AttrFact, ConfigurationDependence, Expansion, FieldShape, ItemKind, ModBody};
use crate::index::{Bodies, Index, NamedNamespaces, UseKind};
use crate::item::{Item, ItemId, Namespace, SymbolKind};
use crate::meter::{Meter, Steps};
use crate::modtree::TargetId;
use crate::path::RelPath;
use crate::resolve::{Heads, Resolution, ResolveError};
use crate::settle::slot;
use crate::workspace::SourceFile;

/// The value that a named import brings into its module.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ImportedValue {
    /// A function. A local binding can take its name.
    Function,
    /// A constant or a unit struct. A bare pattern of its name compares with it.
    Constant,
    /// No value: the name is a type, a trait or a module alone.
    Absent,
    /// The loaded source does not prove one of the others.
    Open,
}

/// The path that one import writes, and the module that holds the import.
struct Route<'a> {
    file: &'a RelPath,
    from: usize,
    leading_colon: bool,
    segs: &'a [String],
}

impl Index {
    pub(crate) fn imported_value(
        &self,
        files: &BTreeMap<RelPath, SourceFile>,
        target: TargetId,
        module: &str,
        name: &str,
        exclude_macro: bool,
        meter: &Meter,
    ) -> Result<ImportedValue, ResolveError> {
        let Some(&root) = self.target_roots.get(target.index()) else {
            return Ok(ImportedValue::Open);
        };
        let Some(&from) = self.module_by_path.get(&(root, module.into())) else {
            return Ok(ImportedValue::Open);
        };
        let &[import] = self.imports_of(from, name) else {
            return Ok(ImportedValue::Open);
        };
        if !self.stays_written(from, import, meter)? {
            return Ok(ImportedValue::Open);
        }
        let UseKind::Named {
            namespaces, segs, ..
        } = &self.uses[import].kind
        else {
            return Ok(ImportedValue::Open);
        };
        if !matches!(namespaces, NamedNamespaces::All) {
            return Ok(ImportedValue::Absent);
        }
        let route = Route {
            file: &self.uses[import].file,
            from,
            leading_colon: self.uses[import].leading_colon,
            segs,
        };
        let path = format!("self::{name}");
        // A positive answer needs both a closed home below and absence in the
        // macro namespace. The same import can supply a function and a macro.
        if exclude_macro {
            let heads = Heads::Use {
                test: true,
                own: None,
            };
            match self.resolve_at(
                from,
                &path,
                Some(Namespace::Macro),
                heads,
                Steps::Query(meter),
            ) {
                Err(ResolveError::NotFound(_)) => {}
                Err(error @ (ResolveError::Budget { .. } | ResolveError::Storage { .. })) => {
                    return Err(error);
                }
                _ => return Ok(ImportedValue::Open),
            }
        }
        for namespace in [Namespace::Value, Namespace::Type] {
            let heads = Heads::Use {
                test: exclude_macro,
                own: None,
            };
            match self.resolve_at(from, &path, Some(namespace), heads, Steps::Query(meter)) {
                Ok(found) => return self.proved(files, &found, &route, meter),
                Err(ResolveError::NotFound(_)) => {}
                Err(error @ (ResolveError::Budget { .. } | ResolveError::Storage { .. })) => {
                    return Err(error);
                }
                Err(_) => return Ok(ImportedValue::Open),
            }
        }
        Ok(ImportedValue::Open)
    }

    /// Whether the import `import` of the module `from` is in the program as it is written, and
    /// no name of that module can equal another one in its normalized form.
    fn stays_written(
        &self,
        from: usize,
        import: usize,
        meter: &Meter,
    ) -> Result<bool, ResolveError> {
        // An attribute on `from` or on a module around it can replace the import, and also the
        // module where its path starts, when another file declares that module. Stable Rust has
        // no macro that replaces a crate, so the attributes of the root do not count.
        let declaration = &self.uses[import];
        let mut written =
            declaration.expansion == Expansion::AsWritten && !self.modules[from].normalized_names;
        let mut around = from;
        while let (true, Some(parent)) = (written, self.modules[around].parent) {
            meter
                .work(1, &declaration.file, None)
                .map_err(ResolveError::storage)?;
            written = !self.modules[around].replaceable;
            around = parent;
        }
        Ok(written)
    }

    /// Whether a path in the module `module` that starts at `name` can only start outside the
    /// loaded source: at a crate or a tool that the toolchain itself supplies.
    pub(crate) fn name_is_unclaimed(&self, target: TargetId, module: &str, name: &str) -> bool {
        self.target_roots
            .get(target.index())
            .and_then(|&root| self.module_by_path.get(&(root, module.into())))
            .is_some_and(|&module| self.unclaimed(module, name))
    }

    fn unclaimed(&self, module: usize, name: &str) -> bool {
        // In edition 2015 an import path starts at the crate root, where a glob import or a
        // macro can bring in any name. A dependency without a loaded package can lead to a
        // loaded crate in a way that the index does not follow, such as a patch.
        self.edition(module) != 2015
            && !(self.unbound_dependencies[self.modules[module].target.index()]
                && self.crate_roots.contains_key(name))
            && self.extern_name(module, name, true).is_none()
            && !self.claimed(module, name)
    }

    /// Whether a declaration of the source can give `name` a meaning at the start of a path
    /// in `module` other than the crate of that name.
    fn claimed(&self, module: usize, name: &str) -> bool {
        // Below the crate root, only its extern crates are in scope.
        let claims = |home: usize, crates_only: bool| {
            let items = self.scopes[home].get(name).is_some_and(|entry| {
                entry.defs[slot(Namespace::Type)].keys().any(|id| {
                    self.extern_names
                        .get(id)
                        .map_or(!crates_only, |real| real.as_ref() != name)
                })
            });
            let imports = !crates_only
                && self.imports_of(home, name).iter().any(|&import| {
                    !matches!(&self.uses[import].kind, UseKind::Named { segs, .. }
                        if matches!(segs.as_slice(), [only] if only == name))
                });
            items || imports
        };
        claims(module, false) || claims(self.modules[module].root, true)
    }

    fn proved(
        &self,
        files: &BTreeMap<RelPath, SourceFile>,
        found: &Resolution,
        route: &Route<'_>,
        meter: &Meter,
    ) -> Result<ImportedValue, ResolveError> {
        // The import and the definition; a longer chain passes through another import.
        let &[site] = found.sites.as_slice() else {
            return Ok(ImportedValue::Open);
        };
        if found.via_glob
            || found.chain.len() > 2
            || !self.home_is_closed(files, site, route, meter)?
        {
            return Ok(ImportedValue::Open);
        }
        let item = &self.items[site.index()];
        Ok(match (found.namespace, item.kind) {
            (Namespace::Value, SymbolKind::Fn | SymbolKind::ForeignFn) => ImportedValue::Function,
            (Namespace::Value, SymbolKind::Const) => ImportedValue::Constant,
            (Namespace::Value, SymbolKind::Struct) if item.shape == Some(FieldShape::Unit) => {
                ImportedValue::Constant
            }
            (
                Namespace::Type,
                SymbolKind::Mod
                | SymbolKind::Struct
                | SymbolKind::Enum
                | SymbolKind::Union
                | SymbolKind::Trait
                | SymbolKind::TypeAlias
                | SymbolKind::ForeignType,
            ) => ImportedValue::Absent,
            _ => ImportedValue::Open,
        })
    }

    /// Whether the written path of an import names the module `home` in a form whose meaning
    /// the loaded source fixes in every edition. The path starts at `crate`, `self` or `super`,
    /// or, in the crate root, at a module that the root declares. It then passes through
    /// declared modules alone, each of them with one declaration that no condition or attribute
    /// can change. A path that starts at a crate has no such form: the manifests, the lock file
    /// and the configuration of Cargo decide which library has the name.
    fn leads_to(
        &self,
        route: &Route<'_>,
        home: usize,
        meter: &Meter,
    ) -> Result<bool, ResolveError> {
        let Route {
            file,
            from,
            leading_colon,
            segs,
        } = *route;
        let Some((_, mut rest)) = segs.split_last() else {
            return Ok(false);
        };
        let root = self.modules[from].root;
        let mut at = from;
        match rest
            .split_first()
            .map(|(first, below)| (first.as_str(), below))
        {
            None => {}
            Some(("crate", below)) => (at, rest) = (root, below),
            Some(("self", below)) => rest = below,
            Some(("super", _)) => {
                while let Some(("super", below)) = rest
                    .split_first()
                    .map(|(first, below)| (first.as_str(), below))
                {
                    let Some(parent) = self.modules[at].parent else {
                        return Ok(false);
                    };
                    (at, rest) = (parent, below);
                }
            }
            // The loop refuses a name that the root does not declare.
            Some(_) if from == root && !leading_colon => {}
            Some(_) => return Ok(false),
        }
        // The first module of the path can come from an alternative that is not selected.
        if self.modules[at].normalized_names
            || !rest.is_empty() && self.modules[at].bodies == Bodies::Several
        {
            return Ok(false);
        }
        for name in rest {
            meter
                .work(self.modules[at].path.len() + name.len(), file, None)
                .map_err(ResolveError::storage)?;
            let Some(child) = self.child(at, name) else {
                return Ok(false);
            };
            let module = &self.modules[child];
            if !self.imports_of(at, name).is_empty()
                || self.module_item_ids(child).nth(1).is_some()
                || module.configuration != ConfigurationDependence::Unconditional
                || module.replaceable
                || module.normalized_names
            {
                return Ok(false);
            }
            at = child;
        }
        Ok(at == home)
    }

    /// The module that the module `parent` declares under `name`.
    fn child(&self, parent: usize, name: &str) -> Option<usize> {
        let parent = &self.modules[parent];
        let path = format!("{}::{name}", parent.path);
        self.module_by_path
            .get(&(parent.root, path.as_str().into()))
            .copied()
    }

    /// Whether the crate root `root` shows that no crate and no unstable feature gives the
    /// crate another macro with the name of a built-in one.
    pub(crate) fn only_known_macros(
        &self,
        files: &BTreeMap<RelPath, SourceFile>,
        root: usize,
        meter: &Meter,
    ) -> Result<bool, ResolveError> {
        let Some(file) = self
            .module_item_ids(root)
            .next()
            .and_then(|id| files.get(&self.items[id.index()].file))
        else {
            return Ok(false);
        };
        let SourceFile { path, facts, .. } = file;
        let read = facts.attrs.len() + facts.body.items.len() + 1;
        meter
            .work(read, path, None)
            .map_err(ResolveError::storage)?;
        let crates = || {
            let items = facts.body.items.iter();
            items.filter(|fact| fact.kind == ItemKind::ExternCrate)
        };
        meter
            .work(crates().map(|fact| fact.attrs.len()).sum(), path, None)
            .map_err(ResolveError::storage)?;
        // `feature` and `cfg_attr` count as attributes that can expand.
        Ok(!crate::facts::has_expansion_attributes(&facts.attrs)
            && !facts.body.expansion_attributes
            && self.root_calls(root, file, meter)?
            && !crates().any(|fact| {
                fact.attrs
                    .iter()
                    .any(|attr| matches!(attr.path.as_str(), "macro_use" | "cfg_attr"))
            }))
    }

    /// A direct external crate path must have one loaded dependency and
    /// no local spelling. Its macro must be an unconditional export, with
    /// no intervening import or indirect expansion to choose the callee.
    fn root_calls(
        &self,
        root: usize,
        file: &SourceFile,
        meter: &Meter,
    ) -> Result<bool, ResolveError> {
        let body = &file.facts.body;
        if body.unexpanded.is_empty() {
            return Ok(true);
        }
        if self.edition(root) == 2015
            || !self.globs_of(root).is_empty()
            || self.modules[root].normalized_names
        {
            return Ok(false);
        }
        for call in &body.unexpanded {
            meter
                .work(call.invoked.len() + 1, &file.path, None)
                .map_err(ResolveError::storage)?;
            if call.associated {
                continue;
            }
            let Some((package, name)) = call.invoked.split_once("::") else {
                return Ok(false);
            };
            if !call.restricted_input
                || !call.invoked.is_ascii()
                || !self.imports_of(root, package).is_empty()
                || self.scopes[root]
                    .get(package)
                    .is_some_and(|scope| !scope.defs[slot(Namespace::Type)].is_empty())
            {
                return Ok(false);
            }
            let Some(entry) = self.extern_name(root, package, true) else {
                return Ok(false);
            };
            if entry.unbound {
                return Ok(false);
            }
            let &[(dependency, true)] = entry.roots.as_slice() else {
                return Ok(false);
            };
            let Some(scope) = self.scopes[dependency].get(name) else {
                return Ok(false);
            };
            let mut ids = scope.defs[slot(Namespace::Macro)].keys();
            let (Some(&id), None) = (ids.next(), ids.next()) else {
                return Ok(false);
            };
            let item = &self.items[id.index()];
            if !item.macro_export
                || !item
                    .detail
                    .as_ref()
                    .is_some_and(|detail| detail.implementation_macro)
                || !self.imports_of(dependency, name).is_empty()
            {
                return Ok(false);
            }
            let mut at = self.macro_modules.get(&id).copied().unwrap_or(dependency);
            loop {
                meter
                    .work(1, &file.path, None)
                    .map_err(ResolveError::storage)?;
                let module = &self.modules[at];
                if module.configuration != ConfigurationDependence::Unconditional
                    || module.replaceable
                    || module.bodies != Bodies::One
                    || module.normalized_names
                {
                    return Ok(false);
                }
                let Some(parent) = module.parent else { break };
                at = parent;
            }
        }
        Ok(true)
    }

    /// Whether the written items of the module that holds `site` are all the values that can
    /// have its name.
    fn home_is_closed(
        &self,
        files: &BTreeMap<RelPath, SourceFile>,
        site: ItemId,
        route: &Route<'_>,
        meter: &Meter,
    ) -> Result<bool, ResolveError> {
        let item = &self.items[site.index()];
        let Some((path, _)) = item.path.rsplit_once("::") else {
            return Ok(false);
        };
        let root = self.target_roots[item.target.index()];
        let Some(&home) = self.module_by_path.get(&(root, path.into())) else {
            return Ok(false);
        };
        if self.module_item_ids(home).nth(1).is_some()
            || self.modules[home].bodies == Bodies::Several
            || !self.globs_of(home).is_empty()
            || !self.imports_of(home, &item.name).is_empty()
            || !self.leads_to(route, home, meter)?
        {
            return Ok(false);
        }
        let Some(file) = files.get(&item.file) else {
            return Ok(false);
        };
        let Some((expanding, body)) = written_body(file, item, path, meter)? else {
            return Ok(false);
        };
        let read = body.items.len() + body.mods.len() + body.unexpanded.len() + 1;
        meter
            .work(read, &item.file, None)
            .map_err(ResolveError::storage)?;
        let named = body
            .items
            .iter()
            .filter(|fact| fact.name == *item.name)
            .map(|fact| &fact.attrs)
            .chain(
                body.mods
                    .iter()
                    .filter(|fact| fact.name == *item.name)
                    .map(|fact| &fact.attrs),
            );
        let every = || {
            let items = body.items.iter().map(|fact| &fact.attrs);
            items.chain(body.mods.iter().map(|fact| &fact.attrs))
        };
        // The attributes, and then the text of each that lists derives.
        meter
            .work(every().map(Vec::len).sum(), &item.file, None)
            .map_err(ResolveError::storage)?;
        let derives = every()
            .flatten()
            .filter(|attr| attr.path == "derive")
            .map(|attr| attr.args.len())
            .sum();
        meter
            .work(derives, &item.file, None)
            .map_err(ResolveError::storage)?;
        let known = self.only_known_macros(files, root, meter)?;
        let standard = |name: &str| known && self.imports_of(home, name).is_empty();
        Ok(!expanding
            && !body.expansion_attributes
            && !body.conditional_foreign
            && body.unexpanded.iter().all(|call| call.associated)
            && !every().any(|attrs| declares(attrs, &standard))
            && named
                .map(|attrs| ConfigurationDependence::of(attrs))
                .all(|dependence| dependence == ConfigurationDependence::Unconditional))
    }
}

/// The contents of the module `path` in the file of its item, and whether an attribute on
/// the file, on the module or on a module between them can replace those contents.
fn written_body<'a>(
    file: &'a SourceFile,
    item: &Item,
    path: &str,
    meter: &Meter,
) -> Result<Option<(bool, &'a ModBody)>, ResolveError> {
    let read = |units: usize| {
        meter
            .work(units, &item.file, None)
            .map_err(ResolveError::storage)
    };
    for reach in &file.reached {
        read(reach.module_path.len().saturating_add(1))?;
        let below = path
            .strip_prefix(reach.module_path.as_str())
            .filter(|below| below.is_empty() || below.starts_with("::"));
        let Some(below) = below.filter(|_| reach.target == item.target) else {
            continue;
        };
        read(file.facts.attrs.len())?;
        let mut expanding = crate::facts::can_replace_item(&file.facts.attrs);
        let mut body = Some(&file.facts.body);
        for name in below.split("::").skip(1) {
            let Some(outer) = body else { break };
            read(outer.mods.len())?;
            let mut named = outer.mods.iter().filter(|fact| fact.name == name);
            body = None;
            if let (Some(inner), None) = (named.next(), named.next()) {
                read(inner.attrs.len())?;
                expanding |= crate::facts::can_replace_item(&inner.attrs);
                body = inner.inline.as_ref();
            }
        }
        if let Some(body) = body {
            return Ok(Some((expanding, body)));
        }
    }
    Ok(None)
}

/// Whether an attribute can declare a value beside its item. `standard` tells whether a
/// derive name can only be the built-in one.
fn declares(attrs: &[AttrFact], standard: &impl Fn(&str) -> bool) -> bool {
    attrs.iter().any(|attr| {
        // These two are macros of the prelude, so an import of the name replaces them.
        if matches!(attr.path.as_str(), "derive" | "test") && !standard(&attr.path) {
            return true;
        }
        if attr.path != "derive" {
            return crate::facts::has_expansion_attributes(std::slice::from_ref(attr));
        }
        attr.args
            .split(|character: char| "(), \t\r\n".contains(character))
            .filter(|name| !name.is_empty())
            .any(|name| {
                !matches!(
                    name,
                    "Clone"
                        | "Copy"
                        | "Debug"
                        | "Default"
                        | "Eq"
                        | "Hash"
                        | "Ord"
                        | "PartialEq"
                        | "PartialOrd"
                ) || !standard(name)
            })
    })
}
