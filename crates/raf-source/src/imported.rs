// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! What a named import proves about the value name space of its module.

use std::collections::BTreeMap;

use crate::facts::{AttrFact, ConfigurationDependence, FieldShape, ModBody};
use crate::index::{Index, NamedNamespaces, UseKind};
use crate::item::{Item, ItemId, Namespace, SymbolKind};
use crate::meter::{Meter, Steps};
use crate::modtree::TargetId;
use crate::path::RelPath;
use crate::resolve::{Heads, Resolution, ResolveError};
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
        if let UseKind::Named { namespaces, .. } = &self.uses[import].kind
            && !matches!(namespaces, NamedNamespaces::All)
        {
            return Ok(ImportedValue::Absent);
        }
        let path = format!("self::{name}");
        for namespace in [Namespace::Value, Namespace::Type] {
            let heads = Heads::Use {
                test: false,
                own: None,
            };
            match self.resolve_at(from, &path, Some(namespace), heads, Steps::Query(meter)) {
                Ok(found) => return self.proved(files, &found, meter),
                Err(ResolveError::NotFound(_)) => {}
                Err(error @ (ResolveError::Budget { .. } | ResolveError::Storage { .. })) => {
                    return Err(error);
                }
                Err(_) => return Ok(ImportedValue::Open),
            }
        }
        Ok(ImportedValue::Open)
    }

    fn proved(
        &self,
        files: &BTreeMap<RelPath, SourceFile>,
        found: &Resolution,
        meter: &Meter,
    ) -> Result<ImportedValue, ResolveError> {
        // The import and the definition; a longer chain passes through another import.
        let &[site] = found.sites.as_slice() else {
            return Ok(ImportedValue::Open);
        };
        if found.via_glob || found.chain.len() > 2 || !self.home_is_closed(files, site, meter)? {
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

    /// Whether the written items of the module that holds `site` are all the values that can
    /// have its name.
    fn home_is_closed(
        &self,
        files: &BTreeMap<RelPath, SourceFile>,
        site: ItemId,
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
            || !self.globs_of(home).is_empty()
            || !self.imports_of(home, &item.name).is_empty()
        {
            return Ok(false);
        }
        let Some(file) = files.get(&item.file) else {
            return Ok(false);
        };
        let Some((file_attrs, body)) = written_body(file, item, path) else {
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
            !self.scopes[home].contains_key("std")
                && !self.scopes[home].contains_key("core")
                && self.imports_of(home, name).iter().all(|&import| {
                    matches!(&self.uses[import].kind, UseKind::Named { segs, .. }
                        if segs.first().is_some_and(|first| first == "std" || first == "core"))
                })
        };
        Ok(!crate::facts::has_expansion_attributes(file_attrs)
            && !body.expansion_attributes
            && body.unexpanded.is_empty()
            && !every.any(|attrs| declares(attrs, &standard))
            && named
                .map(|attrs| ConfigurationDependence::of(attrs))
                .all(|dependence| dependence == ConfigurationDependence::Unconditional))
    }
}

/// The attributes and the contents of the module `path` in the file of its item.
fn written_body<'a>(
    file: &'a SourceFile,
    item: &Item,
    path: &str,
) -> Option<(&'a [AttrFact], &'a ModBody)> {
    file.reached.iter().find_map(|reach| {
        if reach.target != item.target {
            return None;
        }
        let below = path.strip_prefix(reach.module_path.as_str())?;
        if !below.is_empty() && !below.starts_with("::") {
            return None;
        }
        let mut attrs = file.facts.attrs.as_slice();
        let mut body = &file.facts.body;
        for name in below.split("::").skip(1) {
            let mut named = body.mods.iter().filter(|fact| fact.name == name);
            let (Some(inner), None) = (named.next(), named.next()) else {
                return None;
            };
            attrs = &inner.attrs;
            body = inner.inline.as_ref()?;
        }
        Some((attrs, body))
    })
}

/// Whether an attribute can declare a value beside its item. `standard` tells whether a
/// derive name can only be the built-in one.
fn declares(attrs: &[AttrFact], standard: &impl Fn(&str) -> bool) -> bool {
    attrs.iter().any(|attr| {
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
