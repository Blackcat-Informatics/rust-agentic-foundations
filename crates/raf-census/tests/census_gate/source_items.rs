// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! Matches of a job in source items and modules that have no census unit.

use raf_census::{Index, JobFinding, MatchClass, Query, QueryReport};

use super::{fixture_gate, lexical_pattern_tree};

const HOME: &str = "/// The one implementation.\npub fn home() -> u32 { 7 }\npub use home as alias;\npub mod banned { pub trait Sink {} }\n";

/// The index and the job query state a forbidden pattern outside a body with its
/// rule, its own line and the item or module that holds it, and `check` reports
/// the same line. A match in a body keeps the unit row and states no finding.
#[test]
#[expect(
    clippy::unwrap_used,
    reason = "a failed fixture operation is a test failure at the point of use"
)]
fn the_index_and_the_job_state_a_match_outside_a_body_with_its_place() {
    for (source, symbol, item_line, found_line) in [
        (
            "pub trait Shape {\n    fn draw(&self, sink: &mut dyn banned::Sink);\n}",
            "demo::Shape::draw",
            6,
            Some(6),
        ),
        (
            "#[cfg_attr(any(), derive(banned::Sink))]\npub struct Point;",
            "demo::Point",
            6,
            Some(5),
        ),
        ("pub use banned::Sink;", "demo", 1, Some(5)),
        (
            "pub fn width() -> usize {\n    core::mem::size_of::<&dyn banned::Sink>()\n}",
            "demo::width",
            5,
            None,
        ),
    ] {
        let report = fixture_gate(".")
            .check_tree(&lexical_pattern_tree(
                &format!("{HOME}{source}"),
                "tokens",
                "banned ::",
            ))
            .unwrap();
        let line = found_line.unwrap_or(6);
        assert!(
            report
                .findings()
                .iter()
                .any(|finding| finding.starts_with(&format!(
                    "src/lib.rs:{line}: job \"number\", rule approved-call: "
                ))),
            "{symbol}: {:?}",
            report.findings()
        );

        let index = report.census().index(report.jobs()).unwrap();
        let text = index.to_ntriples().unwrap();
        assert_eq!(Index::from_ntriples(&text).unwrap(), index, "{symbol}");
        let copies: Vec<_> = index.jobs[0]
            .matches
            .iter()
            .filter(|found| found.class == MatchClass::Copy)
            .collect();
        let [copy] = copies[..] else {
            unreachable!("{symbol}: {copies:?}");
        };
        assert_eq!(
            (copy.symbol.as_str(), copy.file.as_str(), copy.line),
            (symbol, "src/lib.rs", item_line)
        );
        assert_eq!(
            copy.findings,
            found_line
                .map(|line| JobFinding {
                    rule: "approved-call".into(),
                    line,
                })
                .into_iter()
                .collect::<Vec<_>>()
        );

        let evaluated = report.query(Query::Job("number")).unwrap();
        let query = evaluated.to_ntriples().unwrap();
        assert_eq!(
            index
                .query(Query::Job("number"))
                .unwrap()
                .to_ntriples()
                .unwrap(),
            query
        );
        QueryReport::from_ntriples(&query).unwrap();
        for text in [&text, &query] {
            for class in ["SourceItem", "MatchFinding"] {
                assert_eq!(
                    text.contains(&format!("#{class}>")),
                    found_line.is_some(),
                    "{symbol}: {class}"
                );
            }
        }
    }
}
