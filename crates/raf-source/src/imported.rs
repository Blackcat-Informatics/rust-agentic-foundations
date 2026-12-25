// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! What a named import proves about the value name space of its module.

use std::collections::BTreeMap;

use crate::facts::{AttrFact, ConfigurationDependence, FieldShape, ModBody};
use crate::index::{Bodies, ExternName, Index, NamedNamespaces, UseKind};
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
        for namespace in [Namespace::Value, Namespace::Type] {
            let heads = Heads::Use {
                test: false,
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

    /// Whether a path in the module `module` that starts at `name` can only start outside the
    /// loaded source: at a crate or a tool that the toolchain itself supplies.
    pub(crate) fn name_is_unclaimed(&self, target: TargetId, module: &str, name: &str) -> bool {
        self.target_roots
            .get(target.index())
            .and_then(|&root| self.module_by_path.get(&(root, module.into())))
            .is_some_and(|&module| self.unclaimed(module, name))
    }

    fn unclaimed(&self, module: usize, name: &str) -> bool {
        self.extern_name(module, name, true).is_none() && !self.claimed(module, name)
    }

    /// Whether a declaration of the source can give `name` a meaning at the start of a path
    /// in `module` other than the crate of that name.
    fn claimed(&self, module: usize, name: &str) -> bool {
        let root = self.modules[module].root;
        // An item of the crate root is in scope below it as an extern crate, or in a `use` of
        // edition 2015.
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
        claims(module, false) || claims(root, self.edition(module) != 2015)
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

    /// Whether the written path of an import names the module `home` through declared modules
    /// alone, each of them with one declaration that no condition or attribute can change.
    /// Without one of them, the path can start at a crate of the same name.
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
            Some((name, below)) => {
                let old = self.edition(from) == 2015;
                if old {
                    at = root;
                }
                let external = leading_colon && !old;
                if external || self.child(at, name).is_none() {
                    // In edition 2015 an `extern crate` of the root brings the crate in, so the
                    // root would have to show each of its names. A crate that Cargo can leave
                    // out leaves its name to another meaning.
                    if old
                        || !self
                            .extern_name(from, name, true)
                            .is_some_and(ExternName::is_certain)
                    {
                        return Ok(false);
                    }
                    // A glob import can hide the crate as well.
                    if !external && (self.claimed(at, name) || !self.globs_of(at).is_empty()) {
                        return Ok(false);
                    }
                    (at, rest) = (self.modules[home].root, below);
                }
            }
        }
        // The first module of the path can come from an alternative that is not selected.
        if !rest.is_empty() && self.modules[at].bodies == Bodies::Several {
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
        let read = body.items.len() + body.mods.len() + 1;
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
        let mut every = body
            .items
            .iter()
            .map(|fact| &fact.attrs)
            .chain(body.mods.iter().map(|fact| &fact.attrs));
        let standard = |name: &str| {
            self.imports_of(home, name).iter().all(|&import| {
                matches!(&self.uses[import].kind, UseKind::Named { segs, .. }
                if segs.first().is_some_and(|first| {
                    (first == "std" || first == "core") && self.unclaimed(home, first)
                }))
            })
        };
        Ok(!expanding
            && !body.expansion_attributes
            && body.unexpanded.is_empty()
            && !every.any(|attrs| declares(attrs, &standard))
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
    for reach in &file.reached {
        let below = path
            .strip_prefix(reach.module_path.as_str())
            .filter(|below| below.is_empty() || below.starts_with("::"));
        let Some(below) = below.filter(|_| reach.target == item.target) else {
            continue;
        };
        let read = |units: usize| {
            meter
                .work(units, &item.file, None)
                .map_err(ResolveError::storage)
        };
        read(file.facts.attrs.len())?;
        let mut expanding = crate::facts::has_expansion_attributes(&file.facts.attrs);
        let mut body = Some(&file.facts.body);
        for name in below.split("::").skip(1) {
            let Some(outer) = body else { break };
            read(outer.mods.len())?;
            let mut named = outer.mods.iter().filter(|fact| fact.name == name);
            body = None;
            if let (Some(inner), None) = (named.next(), named.next()) {
                read(inner.attrs.len())?;
                expanding |= crate::facts::has_expansion_attributes(&inner.attrs);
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
