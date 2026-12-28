// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! Declaration matches and first-party source observations have separate witnesses.

use super::super::{owners, patterns, rules};
use super::{DependencyGate, DependencyReport, Level, Offer, Result, Row, invalid};
use crate::{Census, CensusOptions, Ledger, SiteKey};
use purrdf_jsonschema::ecma::MatchLimits;
use raf_source::{DependencyDeclaration, DependencyKind, Package, RelPath, Workspace};
use std::collections::BTreeSet;

use syn::visit::{self, Visit};

struct Candidates<'a> {
    alias: &'a str,
    lines: BTreeSet<usize>,
}
impl Candidates<'_> {
    fn observe(&mut self, name: &syn::Ident) {
        if name == self.alias {
            self.lines.insert(name.span().start().line);
        }
    }
}
impl<'ast> Visit<'ast> for Candidates<'_> {
    fn visit_path(&mut self, path: &'ast syn::Path) {
        if let Some(segment) = path.segments.first() {
            self.observe(&segment.ident);
        }
        visit::visit_path(self, path);
    }
    fn visit_item_extern_crate(&mut self, item: &'ast syn::ItemExternCrate) {
        self.observe(&item.ident);
    }
    fn visit_use_tree(&mut self, tree: &'ast syn::UseTree) {
        match tree {
            syn::UseTree::Path(p) => self.observe(&p.ident),
            syn::UseTree::Name(n) => self.observe(&n.ident),
            syn::UseTree::Rename(n) => self.observe(&n.ident),
            syn::UseTree::Group(g) => self.visit_use_group(g),
            syn::UseTree::Glob(_) => {}
        }
    }
}

fn declaration(owner: &Package, dep: &DependencyDeclaration) -> Row {
    let spec = super::super::registry::effective(dep);
    let mut row = Row::default();
    row.put("owner", &owner.name);
    row.put("file", owner.manifest.to_string());
    row.put("key", &dep.key);
    row.put("package", spec.package.as_ref().unwrap_or(&dep.name));
    row.put("alias", &dep.name);
    row.put(
        "optional",
        dep.specification.optional.unwrap_or(false).to_string(),
    );
    row.put(
        "kind",
        match dep.kind {
            DependencyKind::Normal => "normal",
            DependencyKind::Dev => "dev",
            DependencyKind::Build => "build",
        },
    );
    if let Some(parent) = &dep.inherited {
        row.put("inherited", parent.manifest.to_string());
    }
    if let Some(value) = &dep.condition {
        row.put("target", value);
    }
    if let Some(value) = &spec.version {
        row.put("version", value);
    }
    let source = if spec.path.is_some() {
        "path"
    } else if spec.git.is_some() {
        "git"
    } else {
        "registry"
    };
    row.put("source", source);
    for feature in spec.features.iter().chain(&dep.specification.features) {
        row.put("feature", feature);
    }
    row
}

fn accepts(fields: &Row, site: &Row) -> bool {
    if site.many("evidence").next().is_some() {
        return fields.matches("owner", &site.join("owner"));
    }
    ["owner", "package", "kind", "target", "source", "version"]
        .into_iter()
        .all(|key| fields.matches(key, &site.join(key)))
        && fields
            .many("feature")
            .all(|feature| site.many("feature").any(|f| f == feature))
}

fn file_owners<'a>(ws: &'a Workspace, file: &str) -> Result<BTreeSet<&'a str>> {
    let source = ws
        .file(&super::path(file)?)
        .ok_or_else(|| invalid(format!("missing source for {file}")))?;
    source
        .reached
        .iter()
        .map(|reach| {
            ws.target(reach.target)
                .map(|t| t.package.as_str())
                .ok_or_else(|| invalid("missing source owner"))
        })
        .collect()
}

fn resolved_sites<'a>(
    ws: &'a Workspace,
    ids: &[raf_source::ItemId],
) -> Result<BTreeSet<(&'a str, &'a str)>> {
    ids.iter()
        .map(|id| {
            let item = ws
                .item(*id)
                .ok_or_else(|| invalid("missing pattern site"))?;
            let target = ws
                .target(item.target)
                .ok_or_else(|| invalid("missing pattern target"))?;
            Ok((target.package.as_str(), item.path.as_str()))
        })
        .collect()
}

fn detector_ids(offers: &[(&String, &Offer)]) -> Vec<String> {
    offers
        .iter()
        .flat_map(|(_, o)| o.fields.many("detector"))
        .map(str::to_owned)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

impl DependencyGate {
    fn eligible(&self, offer: &Offer) -> bool {
        self.internal || offer.fields.many("internal").next().is_none()
    }

    fn record(
        &self,
        id: &str,
        offer: &Offer,
        mut row: Row,
        report: &mut DependencyReport,
    ) -> Result<()> {
        let level = match self.policy.get(id) {
            Some(rule) if accepts(rule, &row) => Level::parse(rule.one("level")?)?,
            _ => Level::Suggested,
        };
        if level == Level::Ratchet {
            let witness = [
                "workspace",
                "file",
                "owner",
                "key",
                "package",
                "kind",
                "target",
                "symbol",
                "evidence",
            ]
            .map(|field| row.join(field))
            .join("\0");
            let key = format!("{id}:{}", SiteKey::digest(id, Some(&witness)).to_hex());
            row.put("site", &key);
            *report.debt.entry(key).or_default() += 1;
        }
        for key in [
            "provider",
            "guide",
            "caveat",
            "summary",
            "entryPoint",
            "internal",
            "action",
            "library",
        ] {
            for value in offer.fields.many(key) {
                row.put(key, value);
            }
        }
        row.put("rule", id);
        report.push(row, level)
    }

    pub(super) fn matches(
        &self,
        ws: &Workspace,
        root: &RelPath,
        report: &mut DependencyReport,
    ) -> Result<()> {
        for (package_id, owner) in ws.package_ids().zip(ws.packages()) {
            let deps = ws
                .dependency_declarations(package_id)
                .ok_or_else(|| invalid("missing package declarations"))?;
            for dep in deps {
                let mut row = declaration(owner, dep);
                row.put("workspace", root.to_string());
                for (id, offer) in &self.offers {
                    if !self.eligible(offer)
                        || offer.fields.many("package").next().is_none()
                        || !accepts(&offer.fields, &row)
                    {
                        continue;
                    }
                    let mut hit = row.clone();
                    let alias = dep.name.replace('-', "_");
                    for file in ws.files().filter(|f| {
                        f.reached.iter().any(|r| {
                            ws.target(r.target)
                                .is_some_and(|t| t.package_id == package_id)
                        })
                    }) {
                        if !file.text.contains(&alias) {
                            continue;
                        }
                        let lines = raf_source::parse_source(&file.path, &file.text, |syntax| {
                            let mut candidates = Candidates {
                                alias: &alias,
                                lines: BTreeSet::new(),
                            };
                            candidates.visit_file(syntax);
                            candidates.lines
                        })?;
                        for line in lines {
                            hit.put("candidateLine", format!("{}:{line}", file.path));
                        }
                    }
                    self.record(id, offer, hit, report)?;
                }
            }
        }
        self.source_hits(ws, root, report)
    }

    fn source_offers(&self) -> Vec<(&String, &Offer)> {
        self.offers
            .iter()
            .filter(|(_, offer)| {
                self.eligible(offer)
                    && (offer.matcher.is_some()
                        || offer.fields.many("detector").next().is_some()
                        || offer.fields.many("fingerprint").next().is_some())
            })
            .collect()
    }

    fn source_hits(
        &self,
        ws: &Workspace,
        root: &RelPath,
        report: &mut DependencyReport,
    ) -> Result<()> {
        let offers = self.source_offers();
        if offers.is_empty() {
            return Ok(());
        }
        let detectors = detector_ids(&offers);
        let matchers: Vec<_> = offers
            .iter()
            .filter_map(|(_, o)| o.matcher.clone())
            .collect();
        let census = Census::from_workspace(ws, &CensusOptions::default())?;
        let owners = owners::index(&census);
        let code = ws.code_resolver()?;
        let mut limits = MatchLimits::default();
        let mut emit = |id: &str,
                        file: &str,
                        line: usize,
                        symbol: &str,
                        evidence: &str,
                        resolved: Option<&[raf_source::ItemId]>|
         -> Result<()> {
            let sites = if let Some(ids) = resolved {
                resolved_sites(ws, ids)?
            } else {
                file_owners(ws, file)?
                    .into_iter()
                    .map(|owner| (owner, symbol))
                    .collect()
            };
            for (owner, symbol) in sites {
                let mut row = Row::default();
                row.put("owner", owner);
                row.put("workspace", root.to_string());
                row.put("file", file);
                row.put("line", line.to_string());
                row.put("symbol", symbol);
                row.put("evidence", evidence);
                self.record(id, &self.offers[id], row, report)?;
            }
            Ok(())
        };
        let ledger = Ledger::from_turtle(&Ledger::starter_turtle()?)?;
        let found = rules::collect(
            (ws, &code),
            (&census, &ws.package_ids().collect()),
            &rules::Selected {
                registered: &[],
                required: &detectors,
            },
            &owners,
            &ledger,
            &mut limits,
        )?;
        for (id, offer) in offers {
            for detector in offer.fields.many("detector") {
                for ((symbol, file, _), hits) in
                    found.hits.get(detector).ok_or_else(|| invalid(detector))?
                {
                    for hit in hits {
                        emit(id, file, hit.line, symbol, detector, None)?;
                    }
                }
            }
            for print in offer.fields.many("fingerprint") {
                let fingerprint = print.parse().map_err(invalid)?;
                for unit in census.units() {
                    if unit.print.as_ref().is_some_and(|p| {
                        p.body.as_ref() == Some(&fingerprint)
                            || p.shim.as_ref() == Some(&fingerprint)
                    }) {
                        emit(id, &unit.file, unit.line, &unit.symbol, print, None)?;
                    }
                }
            }
        }
        for hit in patterns::collect(
            &matchers,
            ws,
            &census,
            &code,
            &owners,
            &[],
            (&mut limits, MatchLimits::default()),
        )? {
            let id = &hit.pattern.id;
            let items = ws.item_at(hit.file, hit.byte);
            let symbol = items
                .first()
                .map_or(hit.file.as_str(), |item| item.path.as_str());
            emit(
                id,
                hit.file.as_str(),
                hit.line,
                symbol,
                "pattern",
                hit.owners.as_deref(),
            )?;
        }
        Ok(())
    }
}
