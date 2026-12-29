// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! Closed reference receipts and full cross-boundary fingerprint witnesses.

use super::projection::{Evidence, Sites, UnitRef, member_site, required_unit, site_id};
use super::{MemberRow, ReportError as E, mint, shape, write};
use crate::{Fingerprint, GroupKind};
use purrdf_lex::allocation::{Memory, OrderedTable, Resident};
use raf_rdf::{Builder, Graph, TermValue as Term};
use std::collections::BTreeSet;

/// Manifest-verified dependency identity, with its precise observation boundary.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReferenceSource {
    /// Actual Cargo package name, independent of the dependency alias.
    pub package: String,
    /// Actual explicit or inherited package version.
    pub version: String,
    /// `local`, `git`, `registry`, `sparse`, `path`, `local-registry` or `directory`.
    pub source_kind: String,
    /// Exact external repository/index spelling; empty for an unqualified local row.
    pub repository: String,
    /// Requested Git selector, independent of the full locked revision.
    pub selector: String,
    /// Full committed Git revision; empty for a non-Git observation.
    pub revision: String,
    /// Source-relative manifest locator, retaining workspace membership context.
    pub manifest: String,
    /// Native lowercase registry archive digest; empty when the lock row has none.
    pub checksum: String,
    /// `contained-tree` observes local contents; `committed-git` reads sealed bytes;
    /// `unpinned-tree` reads the current files of a caller-declared directory.
    pub observation: String,
}

impl ReferenceSource {
    fn fields(&self) -> [(&'static str, &str); 9] {
        [
            ("package", &self.package),
            ("version", &self.version),
            ("sourceKind", &self.source_kind),
            ("repository", &self.repository),
            ("selector", &self.selector),
            ("revision", &self.revision),
            ("manifest", &self.manifest),
            ("checksum", &self.checksum),
            ("observation", &self.observation),
        ]
    }

    /// Native RDF content identity of the complete receipt, without host labels.
    ///
    /// # Errors
    /// Refuses inconsistent observation fields and native graph failures.
    pub fn identity(&self) -> Result<String, E> {
        self.validate()?;
        let mut graph = Builder::new();
        write::class(&mut graph, "", "ReferenceSource")?;
        for (key, value) in self.fields() {
            write::text(&mut graph, "", key, value)?;
        }
        let snapshot = graph
            .finish()
            .map_err(E::Ground)?
            .snapshot()
            .map_err(E::Ground)?;
        Ok(format!("#reference-source/{}", mint::part(&snapshot)))
    }

    fn validate(&self) -> Result<(), E> {
        let manifest = raf_source::RelPath::new(&self.manifest)
            .map_err(|error| E::Value(error.to_string()))?;
        if manifest.file_name() != Some("Cargo.toml")
            || manifest.as_str().split('/').any(|part| part == "..")
        {
            return Err(E::Value(
                "reference manifest must be a source-relative Cargo.toml without parent traversal"
                    .into(),
            ));
        }
        if self.package.is_empty()
            || self.version.is_empty()
            || self.manifest.is_empty()
            || !matches!(
                self.source_kind.as_str(),
                "local" | "git" | "registry" | "sparse" | "path" | "local-registry" | "directory"
            )
            || !matches!(
                self.observation.as_str(),
                "contained-tree" | "committed-git" | "unpinned-tree"
            )
        {
            return Err(E::Value(format!(
                "invalid reference identity or observation kind (source kind {:?}, observation {:?})",
                self.source_kind, self.observation
            )));
        }
        if (self.source_kind == "git") != (self.observation == "committed-git")
            || (self.source_kind == "git"
                && (self.revision.len() != 40
                    || thin_rust_hex::decode_canonical(&self.revision).is_err()))
            || (self.source_kind != "git"
                && (!self.revision.is_empty() || !self.selector.is_empty()))
            || (self.observation == "unpinned-tree"
                && (self.source_kind != "path" || !self.checksum.is_empty()))
            || (self.source_kind == "local" && !self.repository.is_empty())
            || (self.source_kind != "local" && self.repository.is_empty())
            || (!self.checksum.is_empty()
                && thin_rust_hex::decode_32_canonical(&self.checksum).is_none())
        {
            return Err(E::Value(
                "reference source fields disagree with their observation".into(),
            ));
        }
        Ok(())
    }
}

/// An integer constant above `0xffff` that first-party and reference units both
/// hold, compared by value in any spelling.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReferenceConstantRow {
    /// The integer value.
    pub value: u128,
    /// The first-party units that hold it, ordered by symbol, file and line.
    pub first_party: Vec<MemberRow>,
    /// The reference units that hold it, ordered by symbol, file and line.
    pub reference: Vec<MemberRow>,
}

/// A physical first-party unit matching one exact reference body or shim.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ReferenceWitness {
    /// First-party endpoint, always present as an ordinary indexed unit.
    pub consumer: MemberRow,
    /// Reference endpoint, always carrying a reference receipt in the index.
    pub reference: MemberRow,
    /// Complete body or shim fingerprint shared by both endpoints.
    pub fingerprint: Fingerprint,
}

fn site(row: &MemberRow) -> String {
    site_id(member_site(row))
}
pub(super) fn witness_id(row: &ReferenceWitness) -> String {
    format!(
        "#reference-witness/{}/{}/{}",
        mint::part(&site(&row.consumer)),
        mint::part(&site(&row.reference)),
        mint::part(&row.fingerprint.to_string())
    )
}

pub(super) fn source(graph: &mut Builder, source: &ReferenceSource) -> Result<(), E> {
    let id = source.identity()?;
    source_at(graph, &id, source)
}

pub(super) fn source_at(graph: &mut Builder, id: &str, source: &ReferenceSource) -> Result<(), E> {
    write::class(graph, id, "ReferenceSource")?;
    for (key, value) in source.fields() {
        write::text(graph, id, key, value)?;
    }
    Ok(())
}

pub(super) fn provider_id(receipt: &str) -> String {
    format!("#reference-provider/{}", mint::part(receipt))
}

/// One selected reference package: its receipt and its number of comparable units.
pub(super) fn provider(
    graph: &mut Builder,
    receipt: &ReferenceSource,
    comparable: usize,
) -> Result<(), E> {
    let source_id = receipt.identity()?;
    source_at(graph, &source_id, receipt)?;
    let id = provider_id(&source_id);
    write::class(graph, &id, "ReferenceProvider")?;
    write::put(graph, &id, "referenceSource", Term::iri(source_id))?;
    write::num(graph, &id, "comparableUnits", comparable)?;
    write::put(graph, "", "provider", Term::iri(id))
}

/// Refuses a provider whose node name is not the one its receipt determines.
pub(super) fn provider_named(id: &str, receipt: &str) -> Result<(), E> {
    if id == provider_id(receipt) {
        Ok(())
    } else {
        Err(E::Name(id.into()))
    }
}

pub(super) fn witness(graph: &mut Builder, row: &ReferenceWitness, nf: u32) -> Result<String, E> {
    let id = witness_id(row);
    write::class(graph, &id, "ReferenceWitness")?;
    write::put(graph, &id, "consumer", Term::iri(site(&row.consumer)))?;
    write::put(graph, &id, "reference", Term::iri(site(&row.reference)))?;
    write::put(
        graph,
        &id,
        "fingerprint",
        write::fingerprint(&row.fingerprint, nf)?,
    )?;
    Ok(id)
}

pub(super) fn constant_id(value: u128) -> String {
    format!("#reference-constant/{value}")
}

pub(super) fn constant(graph: &mut Builder, row: &ReferenceConstantRow) -> Result<(), E> {
    let id = constant_id(row.value);
    write::class(graph, &id, "ReferenceConstant")?;
    write::put(graph, &id, "value", shape::integer(row.value))?;
    for (key, members) in [
        ("firstPartyMember", &row.first_party),
        ("referenceMember", &row.reference),
    ] {
        for member in members {
            write::put(graph, &id, key, Term::iri(site(member)))?;
        }
    }
    Ok(())
}

pub(super) fn read_constant(
    graph: &Graph,
    node: &raf_rdf::Node<'_>,
) -> Result<ReferenceConstantRow, E> {
    let members = |key| {
        let mut rows = Vec::new();
        for value in node.values(&shape::property(key)) {
            let id = value
                .iri()
                .ok_or_else(|| E::Value(format!("{key}: unit IRI required")))?;
            rows.push(shape::member(graph, id)?);
        }
        rows.sort_by(|a, b| {
            (&a.symbol, &a.file, a.line, a.start_byte).cmp(&(
                &b.symbol,
                &b.file,
                b.line,
                b.start_byte,
            ))
        });
        Ok::<_, E>(rows)
    };
    Ok(ReferenceConstantRow {
        value: shape::number(node, "value")?,
        first_party: members("firstPartyMember")?,
        reference: members("referenceMember")?,
    })
}

pub(super) fn read_source(node: &raf_rdf::Node<'_>) -> Result<ReferenceSource, E> {
    Ok(ReferenceSource {
        package: shape::string(node, "package")?,
        version: shape::string(node, "version")?,
        source_kind: shape::string(node, "sourceKind")?,
        repository: shape::string(node, "repository")?,
        selector: shape::string(node, "selector")?,
        revision: shape::string(node, "revision")?,
        manifest: shape::string(node, "manifest")?,
        checksum: shape::string(node, "checksum")?,
        observation: shape::string(node, "observation")?,
    })
}

pub(super) fn read_witness(
    graph: &Graph,
    node: &raf_rdf::Node<'_>,
    nf: u32,
) -> Result<ReferenceWitness, E> {
    let endpoint = |key| {
        let value = shape::one(node, key)?;
        let id = value
            .iri()
            .ok_or_else(|| E::Value(format!("{key}: unit IRI required")))?;
        shape::member(graph, id)
    };
    let value = shape::one(node, "fingerprint")?;
    let fingerprint =
        shape::fp(value, nf, GroupKind::Body).or_else(|_| shape::fp(value, nf, GroupKind::Shim))?;
    Ok(ReferenceWitness {
        consumer: endpoint("consumer")?,
        reference: endpoint("reference")?,
        fingerprint,
    })
}

fn validate_unit(graph: &Graph, node: &raf_rdf::Node<'_>) -> Result<(), E> {
    let file = shape::string(node, "file")?;
    let receipt = node.values(&shape::property("referenceSource")).next();
    if let Some(receipt) = receipt {
        let source = receipt
            .iri()
            .ok_or_else(|| E::Value("reference receipt IRI required".into()))?;
        let source_node = graph
            .get(source)
            .ok_or_else(|| E::Dangling(source.into()))?;
        if shape::string(node, "package")? != shape::string(&source_node, "package")? {
            return Err(E::Inconsistent(
                "reference unit package differs from its source receipt".into(),
            ));
        }
        let prefix = format!("reference:{}/", mint::part(source));
        let path = file.strip_prefix(&prefix).ok_or_else(|| {
            E::Inconsistent("reference unit locator does not carry its receipt identity".into())
        })?;
        raf_source::RelPath::new(path).map_err(|error| E::Value(error.to_string()))?;
    } else if file.starts_with("reference:") {
        return Err(E::Missing("reference unit source receipt".into()));
    }
    Ok(())
}

fn validate_constant(graph: &Graph, id: &str, node: &raf_rdf::Node<'_>) -> Result<(), E> {
    let row = read_constant(graph, node)?;
    if constant_id(row.value) != id {
        return Err(E::Name(id.into()));
    }
    for (members, held) in [(&row.first_party, false), (&row.reference, true)] {
        for member in members {
            let unit = graph
                .get(&site(member))
                .ok_or_else(|| E::Dangling(site(member)))?;
            let has_receipt = unit
                .values(&shape::property("referenceSource"))
                .next()
                .is_some();
            if has_receipt != held {
                return Err(E::Inconsistent(
                    "reference constant members must stand on their own side of the reference boundary"
                        .into(),
                ));
            }
        }
    }
    Ok(())
}

pub(super) fn validate(graph: &Graph, nf: u32, used_receipts: &BTreeSet<&str>) -> Result<(), E> {
    for (id, node) in graph.nodes() {
        match shape::class(&node)? {
            "Unit" => validate_unit(graph, &node)?,
            "ReferenceSource" => {
                if read_source(&node)?.identity()? != id {
                    return Err(E::Name(id));
                }
                if !used_receipts.contains(id.as_str()) {
                    return Err(E::Orphan(id));
                }
            }
            "ReferenceConstant" => validate_constant(graph, &id, &node)?,
            "ReferenceWitness" => {
                let row = read_witness(graph, &node, nf)?;
                if witness_id(&row) != id {
                    return Err(E::Name(id));
                }
                let consumer = graph
                    .get(&site(&row.consumer))
                    .ok_or_else(|| E::Dangling(site(&row.consumer)))?;
                let reference = graph
                    .get(&site(&row.reference))
                    .ok_or_else(|| E::Dangling(site(&row.reference)))?;
                if consumer
                    .values(&shape::property("referenceSource"))
                    .next()
                    .is_some()
                    || reference
                        .values(&shape::property("referenceSource"))
                        .next()
                        .is_none()
                {
                    return Err(E::Inconsistent(
                        "reference witness must cross from first-party to a reference".into(),
                    ));
                }
                let key = if matches!(row.fingerprint, Fingerprint::Body(_)) {
                    "body"
                } else {
                    "shim"
                };
                let expected = write::fingerprint(&row.fingerprint, nf)?;
                for endpoint in [consumer, reference] {
                    if shape::one(&endpoint, key)?.to_owned() != expected {
                        return Err(E::Inconsistent(
                            "reference witness fingerprint disagrees with its endpoints".into(),
                        ));
                    }
                }
            }
            "BodyGroup" | "ShimGroup" => {
                for member in node.values(&shape::property("member")) {
                    if let Some(unit) = member.iri().and_then(|id| graph.get(id))
                        && unit
                            .values(&shape::property("referenceSource"))
                            .next()
                            .is_some()
                    {
                        return Err(E::Inconsistent(
                            "reference units cannot enter first-party structural groups".into(),
                        ));
                    }
                }
            }
            "Match"
                if shape::one(&node, "matchClass")?.iri()
                    == Some(format!("{}Copy", super::vocab::CENSUS).as_str()) =>
            {
                let (_, _, unit) = shape::quoted(shape::one(&node, "reifies")?)?;
                if graph.get(unit).is_some_and(|unit| {
                    unit.values(&shape::property("referenceSource"))
                        .next()
                        .is_some()
                }) {
                    return Err(E::Inconsistent(
                        "a reference unit cannot be a job COPY".into(),
                    ));
                }
            }
            _ => {}
        }
    }
    Ok(())
}

pub(super) fn project(
    evidence: &Evidence<'_>,
    graph: &mut Builder,
    selected: &Sites<'_>,
) -> Result<(), E> {
    let mut resident = Resident;
    let mut memory = Memory::new(&mut resident);
    let mut extra = Sites::default();
    for row in evidence.witnesses {
        let endpoints = [member_site(&row.consumer), member_site(&row.reference)];
        if endpoints.iter().any(|site| selected.get(site).is_some()) {
            for site in endpoints {
                if selected.get(&site).is_none() {
                    extra.insert(site, None, &mut memory).map_err(E::Storage)?;
                }
            }
            witness(graph, row, evidence.normal_form)?;
        }
    }
    evidence.locate(&mut extra)?;
    project_units(
        evidence,
        graph,
        selected
            .iter()
            .chain(extra.iter())
            .map(|(site, unit)| required_unit(*site, *unit)),
    )
}

pub(super) fn project_units<'a>(
    evidence: &Evidence<'_>,
    graph: &mut Builder,
    units: impl Iterator<Item = Result<UnitRef<'a>, E>>,
) -> Result<(), E> {
    let mut resident = Resident;
    let mut memory = Memory::new(&mut resident);
    let mut sources = OrderedTable::default();
    for unit in units {
        let unit = unit?;
        write::index_unit(graph, unit, evidence.normal_form)?;
        if let Some(source) = unit.source() {
            sources
                .insert(source, None, &mut memory)
                .map_err(E::Storage)?;
        }
    }
    if sources.is_empty() {
        return Ok(());
    }
    for receipt in evidence.sources {
        let id = receipt.identity()?;
        if let Some(matched) = sources.get_mut_by(|known| id.as_str().cmp(known))
            && matched.replace(receipt).is_some()
        {
            return Err(E::Repeated(id));
        }
    }
    for (id, matched) in sources.ordered() {
        let receipt = matched.ok_or_else(|| E::Dangling((*id).into()))?;
        source_at(graph, id, receipt)?;
    }
    Ok(())
}
