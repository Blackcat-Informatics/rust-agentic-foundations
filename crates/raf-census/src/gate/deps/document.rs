// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! Closed string-valued RDF records for provider declarations and observations.

use super::{Result, invalid};
use crate::{Error, ReportError, report::write::text};
use raf_rdf::{Builder, Format, Graph, vocab};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Default, Clone, Debug, Eq, PartialEq)]
pub(super) struct Row(BTreeMap<String, BTreeSet<String>>);

impl Row {
    pub(super) fn suggest(&mut self) {
        self.0.remove("level");
        self.0.remove("site");
        self.put("level", "suggested");
    }

    pub(super) fn put(&mut self, key: &str, value: impl Into<String>) {
        self.0.entry(key.into()).or_default().insert(value.into());
    }

    pub(super) fn closed(&self, allowed: &[&str]) -> Result<()> {
        for key in self.0.keys() {
            if !allowed.contains(&key.as_str()) {
                return Err(invalid(format!("unknown field {key}")));
            }
        }
        Ok(())
    }

    pub(super) fn many(&self, key: &str) -> impl Iterator<Item = &str> {
        self.0.get(key).into_iter().flatten().map(String::as_str)
    }

    pub(super) fn optional(&self, key: &str) -> Result<Option<&str>> {
        let mut values = self.many(key);
        let first = values.next();
        if values.next().is_some() {
            return Err(invalid(format!("expected one {key}")));
        }
        Ok(first)
    }

    pub(super) fn one(&self, key: &str) -> Result<&str> {
        self.optional(key)?
            .ok_or_else(|| invalid(format!("missing {key}")))
    }

    pub(super) fn matches(&self, key: &str, value: &str) -> bool {
        self.0.get(key).is_none_or(|set| set.contains(value))
    }

    pub(super) fn join(&self, key: &str) -> String {
        self.many(key).collect::<Vec<_>>().join(", ")
    }

    fn append(&self, builder: &mut Builder, id: &str) -> Result<()> {
        for (key, values) in &self.0 {
            for value in values {
                text(builder, id, key, value)?;
            }
        }
        Ok(())
    }
}

pub(super) fn graph(root: &Row, rows: &BTreeMap<String, Row>) -> Result<Graph> {
    let mut builder = Builder::new();
    root.append(&mut builder, "")?;
    for (id, row) in rows {
        row.append(&mut builder, id)?;
    }
    Ok(builder.finish().map_err(ReportError::Ground)?)
}

pub(super) fn render(root: &Row, rows: &BTreeMap<String, Row>) -> Result<String> {
    Ok(graph(root, rows)?
        .to_text_bounded(Format::Turtle, crate::MAX_INDEX_BYTES)
        .map_err(ReportError::Ground)?)
}

pub(super) fn root(schema: &str) -> Row {
    let mut row = Row::default();
    row.put("schema", schema);
    row
}

pub(super) fn read(
    input: &str,
    schema: &str,
    authored: bool,
) -> Result<(Row, BTreeMap<String, Row>, Graph)> {
    let sealed;
    let input = if authored {
        let body = input
            .lines()
            .skip_while(|line| line.starts_with('#') || line.trim().is_empty())
            .collect::<Vec<_>>()
            .join("\n");
        let rest = body
            .strip_prefix("VERSION \"1.2\"\n")
            .ok_or_else(|| invalid("start the definition with VERSION \"1.2\""))?;
        let draft = format!(
            "VERSION \"1.2\"\nBASE <{}{}>\n{rest}\n",
            vocab::BASE,
            "0".repeat(64)
        );
        sealed = Graph::reseal_text(&draft, Format::Turtle).map_err(ReportError::Ground)?;
        &sealed
    } else {
        input
    };
    let graph = Graph::from_text(input, Format::Turtle).map_err(ReportError::Ground)?;
    let mut rows = BTreeMap::new();
    for (id, node) in graph.nodes() {
        let mut row = Row::default();
        for property in node.properties() {
            let key = property
                .strip_prefix(vocab::REPORT)
                .ok_or_else(|| invalid(format!("foreign property {property}")))?;
            for object in node.values(property) {
                let Some((value, vocab::STRING)) = object.literal() else {
                    return Err(invalid(format!("{id} {key} requires text")));
                };
                if value.trim().is_empty() || value.chars().any(char::is_control) {
                    return Err(invalid(format!("invalid {id} {key} text")));
                }
                row.put(key, value);
            }
        }
        rows.insert(id, row);
    }
    let root = rows
        .remove("")
        .ok_or_else(|| invalid("missing document root"))?;
    if root.one("schema")? != schema {
        return Err(Error::Options(format!("expected {schema}")));
    }
    Ok((root, rows, graph))
}
