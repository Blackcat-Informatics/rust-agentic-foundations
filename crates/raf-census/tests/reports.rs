// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! Both canonical RDF formats preserve census domain refusals and NF1 identities.

use raf_census::{
    Baseline, Census, CensusOptions, Error, Index, Job, JobFinding, JobForbidden, MatchClass,
    ReportError,
};
use raf_rdf::{Builder, Format, Graph, TermValue, Triple, vocab};
use raf_source::{DiskTree, MemoryTree};
use std::path::Path;
#[path = "support/builtin.rs"]
mod builtin;
use raf_fixtures::files;
use raf_fixtures::layout;
#[path = "support/reference.rs"]
mod reference;
#[path = "support/vocabulary.rs"]
mod vocabulary;
const BUILTIN: &str = include_str!("fixtures/reports/example.txt");
#[expect(
    clippy::unwrap_used,
    reason = "a failed fixture operation is a test failure at the point of use"
)]
fn builtin_census() -> Census {
    Census::load(&builtin::tree(), &["."], &CensusOptions::default()).unwrap()
}
#[expect(
    clippy::unwrap_used,
    reason = "a failed fixture operation is a test failure at the point of use"
)]
fn halves() -> (String, String) {
    let text = builtin::builtin().unwrap();
    let (a, b) = text
        .strip_prefix("baseline\n")
        .unwrap()
        .split_once("index\n")
        .unwrap();
    (a.into(), b.into())
}
fn property(name: &str) -> TermValue {
    TermValue::iri(format!("{}{name}", vocab::REPORT))
}
#[expect(
    clippy::unwrap_used,
    reason = "a failed fixture operation is a test failure at the point of use"
)]
fn rewrite(text: &str, mut edit: impl FnMut(Triple) -> Option<Triple>) -> String {
    let original = Graph::from_text(text, Format::Turtle).unwrap();
    let mut graph = Builder::new();
    for triple in original.assertions() {
        if let Some(value) = edit(triple) {
            graph.insert(value).unwrap();
        }
    }
    let graph = graph.finish().unwrap();
    assert_ne!(
        graph.snapshot().unwrap(),
        original.snapshot().unwrap(),
        "the negative fixture must actually change a fact"
    );
    graph.to_text(Format::Turtle).unwrap()
}
#[expect(
    clippy::panic,
    reason = "the assertion reports the unexpected outcome and terminates the test"
)]
fn refused(result: Result<impl std::fmt::Debug, Error>, needle: &str) {
    match result {
        Err(Error::Report(error)) => assert!(error.to_string().contains(needle), "{error}"),
        other => panic!("expected report refusal {needle}, got {other:?}"),
    }
}
#[test]
#[expect(
    clippy::unwrap_used,
    reason = "a failed fixture operation is a test failure at the point of use"
)]
fn canonical_reports_preserve_golden_output_documentation_and_roundtrip() {
    the_example_output_names_the_expected_group_fingerprints();
    the_capability_examples_hold_the_example_output();
    both_reports_read_back_what_they_write();
    output_is_the_canonical_turtle();
    census_vocabulary_matches_actual_reports();

    assert_eq!(builtin::builtin().unwrap(), BUILTIN);
}

fn census_vocabulary_matches_actual_reports() {
    vocabulary::assert_inventory(
        "| Census class | Properties and object types |",
        census_vocabulary_reports(),
    );
}

#[expect(
    clippy::unwrap_used,
    reason = "a failed fixture operation is a test failure at the point of use"
)]
fn census_vocabulary_reports() -> Vec<String> {
    use raf_census::{DebtGroup, DebtRecord, DebtSite, GroupKind, NORMAL_FORM, SiteKey};
    use std::collections::BTreeMap;
    let [pinned_matches, providers] = pinned_reference_reports();
    let (baseline, _) = halves();
    let census = builtin_census();
    let jobs: Vec<_> = builtin::jobs(&census)
        .into_iter()
        .map(|job| job.variants(["demo::beta"]))
        .collect();
    let index = census.index(&census.match_jobs(&jobs)).unwrap();
    let debt = DebtRecord::new(
        NORMAL_FORM,
        [
            DebtGroup::with_counts(GroupKind::Body, BTreeMap::from([("demo::a".into(), 2)]))
                .unwrap(),
            DebtGroup::new(GroupKind::Shim, ["demo::b".into(), "demo::c".into()]).unwrap(),
        ],
        BTreeMap::from([("copies".into(), 2)]),
    )
    .unwrap()
    .scoped(
        raf_census::GroupingScope::default()
            .exclude_test_items(true)
            .exclude_dir("generated")
            .unwrap(),
    )
    .with_ratchet(
        ["banned".to_owned()],
        BTreeMap::from([(
            DebtSite::new(
                "src/lib.rs",
                "banned",
                SiteKey::digest("demo::a", Some("alpha")),
            )
            .unwrap(),
            2,
        )]),
    )
    .unwrap();
    vec![
        Baseline::from_turtle(&baseline)
            .unwrap()
            .to_ntriples()
            .unwrap(),
        index.to_ntriples().unwrap(),
        index
            .query(raf_census::Query::Job("sum"))
            .unwrap()
            .to_ntriples()
            .unwrap(),
        index
            .query(raf_census::Query::Count("sum"))
            .unwrap()
            .to_ntriples()
            .unwrap(),
        index
            .query(raf_census::Query::Fingerprint(&index.units[0].symbol))
            .unwrap()
            .to_ntriples()
            .unwrap(),
        shared_constant_report(),
        outside_index().to_ntriples().unwrap(),
        outside_index()
            .query(raf_census::Query::Job("zz-outside"))
            .unwrap()
            .to_ntriples()
            .unwrap(),
        reference_report(),
        pinned_matches,
        providers,
        debt.to_ntriples().unwrap(),
    ]
}

#[expect(
    clippy::unwrap_used,
    reason = "a failed fixture operation is a test failure at the point of use"
)]
fn reference_index() -> Index {
    let tree = reference::fixture(
        "pub fn copy(value:u32)->u32 { let doubled=value*2; doubled+65536 }",
        "pub mod api { pub fn first(value:u32)->u32 { let doubled=value*2; doubled+65536 } }",
    );
    let report = raf_census::Gate::workspace(".")
        .without_production_lints()
        .check_tree(&tree)
        .unwrap();
    report.census().index(report.jobs()).unwrap()
}

#[expect(
    clippy::unwrap_used,
    reason = "a failed fixture operation is a test failure at the point of use"
)]
fn reference_report() -> String {
    reference_index().to_ntriples().unwrap()
}

/// A committed reference and a path reference both match the consumer.
/// Only the pinned witness reaches this report, with the consumer's job role.
#[expect(
    clippy::unwrap_used,
    reason = "a failed fixture operation is a test failure at the point of use"
)]
fn pinned_reference_reports() -> [String; 2] {
    let scratch = thin_rust_testkit::TempDir::new_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    let repository = scratch.path().join("pinned");
    raf_fixtures::git_repo::init(&repository);
    let body = "(value:u32)->u32 { let doubled=value*2; doubled+65536 }";
    files::write(
        &repository,
        &[
            (
                "Cargo.toml",
                "[package]\nname='pinned'\nversion='1.0.0'\nedition='2024'\n",
            ),
            ("src/lib.rs", &format!("pub fn committed{body}")),
        ],
    );
    let commit = raf_fixtures::git_repo::commit_all(&repository);
    let tree = reference::fixture(
        &format!("pub fn copy{body}"),
        &format!("pub mod api {{ pub fn first{body} }}"),
    );
    let report = raf_census::Gate::workspace(".")
        .without_production_lints()
        .external_references([raf_census::ExternalReference::commit(&repository, &commit)])
        .check_tree(&tree)
        .unwrap();
    let index = report.census().index(report.jobs()).unwrap();
    assert_eq!(index.reference_witnesses.len(), 2);
    let projection = report.reference_matches().unwrap();
    let text = projection.to_ntriples().unwrap();
    let decoded = Index::from_ntriples(&index.to_ntriples().unwrap()).unwrap();
    assert_eq!(
        decoded.reference_matches().unwrap().to_ntriples().unwrap(),
        text
    );
    assert!(text.contains(&commit) && text.contains("committed-git"));
    assert!(
        text.contains("ReferenceMatchRole")
            && text.contains("arithmetic")
            && text.contains("#Copy>")
    );
    assert!(!text.contains("helper::api::first"));

    let mut orphan = index;
    let mut unused = orphan.reference_sources.first().unwrap().clone();
    unused.package = "unused-source".into();
    orphan.reference_sources.push(unused);
    refused(orphan.to_ntriples(), "orphan");

    let turtle = projection.to_turtle().unwrap();
    let unrooted = rewrite(&turtle, |triple| {
        (triple.predicate != property("witness")).then_some(triple)
    });
    refused(
        raf_census::ReferenceMatchReport::from_turtle(&unrooted),
        "orphan",
    );
    reference_roles_require_valid_jobs(decoded);
    let providers = report.reference_providers().unwrap();
    let turtle = providers.to_turtle().unwrap();
    raf_census::QueryReport::from_turtle(&turtle).unwrap();
    let unrooted = rewrite(&turtle, |triple| {
        (triple.predicate != property("provider")).then_some(triple)
    });
    refused(raf_census::QueryReport::from_turtle(&unrooted), "orphan");
    [text, providers.to_ntriples().unwrap()]
}

/// A pinned endpoint can be a job home. Giving that same physical role
/// a Copy classification violates the reference boundary. Two job declarations
/// with one ID are ambiguous even when their roles refer to different units.
#[expect(
    clippy::unwrap_used,
    reason = "a failed fixture operation is a test failure at the point of use"
)]
fn reference_roles_require_valid_jobs(mut index: Index) {
    let reference = index
        .reference_witnesses
        .iter()
        .find(|row| row.reference.symbol == "pinned::committed")
        .map(|row| &row.reference)
        .unwrap();
    let id = "pinned-home";
    index.jobs.push(raf_census::JobRow {
        id: id.into(),
        home: reference.symbol.clone(),
        matches: vec![raf_census::MatchRow {
            symbol: reference.symbol.clone(),
            class: MatchClass::Home,
            file: reference.file.clone(),
            line: reference.line,
            start_byte: reference.start_byte,
            findings: vec![],
        }],
        copies: 0,
    });
    let report = index.reference_matches().unwrap();
    let job_id = format!("{}jobId", vocab::REPORT);
    let (role, _) = report
        .graph()
        .nodes()
        .find(|(_, node)| {
            node.values(&job_id)
                .any(|value| value.literal() == Some((id, vocab::STRING)))
        })
        .unwrap();
    let role = TermValue::iri(role);
    let text = report.to_turtle().unwrap();
    let invalid = rewrite(&text, |mut triple| {
        if triple.subject == role && triple.predicate == property("matchClass") {
            triple.object = property("Copy");
        }
        Some(triple)
    });
    refused(
        raf_census::ReferenceMatchReport::from_turtle(&invalid),
        "reference unit cannot be a job COPY",
    );
    index.jobs.last_mut().unwrap().id = "arithmetic".into();
    assert!(matches!(
        index.reference_matches(),
        Err(Error::Report(ReportError::DuplicateJob(id))) if id == "arithmetic"
    ));
}

/// The job and fingerprint queries of the reference index, which carry its
/// reference sources and witnesses.
#[expect(
    clippy::unwrap_used,
    reason = "a failed fixture operation is a test failure at the point of use"
)]
fn reference_queries() -> Vec<String> {
    let index = reference_index();
    [
        raf_census::Query::Job("arithmetic"),
        raf_census::Query::Fingerprint("app::copy"),
    ]
    .into_iter()
    .map(|query| index.query(query).unwrap().to_ntriples().unwrap())
    .collect()
}

/// The built-in index with one more job, whose match has no unit.
#[expect(
    clippy::unwrap_used,
    reason = "a failed fixture operation is a test failure at the point of use"
)]
fn outside_index() -> Index {
    let mut index = Index::from_turtle(&halves().1).unwrap();
    index.jobs.push(raf_census::JobRow {
        id: "zz-outside".into(),
        home: "demo::home".into(),
        matches: vec![raf_census::MatchRow {
            symbol: "demo::Shape::draw".into(),
            class: MatchClass::Copy,
            file: "src/lib.rs".into(),
            line: 9,
            start_byte: 900,
            findings: [("banned-path", 8), ("banned-path", 9), ("other", 8)]
                .map(|(rule, line)| JobFinding {
                    rule: rule.into(),
                    line,
                })
                .into(),
        }],
        copies: 1,
    });
    index
}

#[expect(
    clippy::unwrap_used,
    reason = "a failed fixture operation is a test failure at the point of use"
)]
fn shared_constant_report() -> String {
    let tree = MemoryTree::try_from_iter([
        (
            "Cargo.toml",
            "[workspace]\nmembers=['a','b']\nresolver='3'\n",
        ),
        (
            "a/Cargo.toml",
            "[package]\nname='a'\nversion='1.0.0'\nedition='2024'\n",
        ),
        (
            "b/Cargo.toml",
            "[package]\nname='b'\nversion='1.0.0'\nedition='2024'\n",
        ),
        (
            "a/src/lib.rs",
            "pub const ONE:u32=65536;pub const HEX:&str=\"0123456789ABCDEF\";",
        ),
        ("b/src/lib.rs", "pub const TWO:u32=65536;"),
    ])
    .unwrap();
    let report = Census::load(&tree, &["."], &CensusOptions::default())
        .unwrap()
        .baseline();
    assert_eq!(report.shared_constants.len(), 1);
    report.to_ntriples().unwrap()
}

#[expect(
    clippy::unwrap_used,
    reason = "a failed fixture operation is a test failure at the point of use"
)]
fn the_example_output_names_the_expected_group_fingerprints() {
    let census = builtin_census();
    let output = builtin::builtin().unwrap();
    assert_eq!(census.body_groups().count(), 1);
    assert_eq!(census.shim_groups().count(), 1);
    assert!(
        output.contains("body:6bb022e241a79a281e80d6e233c0b8f61a027761c52bd4b0c8b232de92544609")
    );
    assert!(
        output.contains("shim:203616cb54a3e53de4ca5100ce3cf2aad3b59e9421fc50c09bc93deb7c974725")
    );
    assert!(output.contains(&format!("<{}jobId> \"sum\"", vocab::REPORT)));
}
#[expect(
    clippy::unwrap_used,
    reason = "a failed fixture operation is a test failure at the point of use"
)]
fn the_capability_examples_hold_the_example_output() {
    let document = std::fs::read_to_string(
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../../docs/capabilities/census-normal-form.md"),
    )
    .unwrap();
    for text in [halves().0, halves().1] {
        assert!(document.contains(&format!("```turtle\n{text}```")));
    }
}
#[expect(
    clippy::unwrap_used,
    reason = "a failed fixture operation is a test failure at the point of use"
)]
fn both_reports_read_back_what_they_write() {
    let (baseline, index) = halves();
    let b = Baseline::from_turtle(&baseline).unwrap();
    let i = Index::from_turtle(&index).unwrap();
    assert_eq!(b, builtin_census().baseline());
    assert_eq!(b.to_turtle().unwrap(), baseline);
    assert_eq!(i.to_turtle().unwrap(), index);
    assert_eq!(
        Baseline::from_ntriples(&b.to_ntriples().unwrap()).unwrap(),
        b
    );
    assert_eq!(Index::from_ntriples(&i.to_ntriples().unwrap()).unwrap(), i);
    assert_eq!(
        (b.units, i.units.len(), b.normal_form, b.min_tokens),
        (7, 7, 1, 20)
    );
    for (ttl, nt) in [
        (baseline, b.to_ntriples().unwrap()),
        (index, i.to_ntriples().unwrap()),
    ] {
        assert_eq!(
            Graph::from_text(&ttl, Format::Turtle)
                .unwrap()
                .snapshot()
                .unwrap(),
            Graph::from_text(&nt, Format::NTriples)
                .unwrap()
                .snapshot()
                .unwrap()
        );
    }
}
#[expect(
    clippy::unwrap_used,
    reason = "a failed fixture operation is a test failure at the point of use"
)]
fn output_is_the_canonical_turtle() {
    for text in [halves().0, halves().1] {
        let graph = Graph::from_text(&text, Format::Turtle).unwrap();
        assert_eq!(graph.to_text(Format::Turtle).unwrap(), text);
        assert!(text.starts_with("VERSION \"1.2\"\nBASE <"));
        assert!(text.ends_with(" .\n") && !text.ends_with("\n\n"));
        assert!(!text.contains('\r') && !text.contains('\t') && !text.contains("_:"));
    }
}

#[test]
#[expect(
    clippy::expect_used,
    clippy::unwrap_used,
    reason = "a failed prerequisite or unexpected observation must fail this test at the point of use"
)]
fn native_scalar_readers_preserve_canonical_report_refusals_in_both_formats() {
    native_queries_retain_physical_roles_counts_and_optional_fingerprints();
    let (baseline, index) = halves();
    let mut floor = Baseline::from_turtle(&baseline).unwrap();
    floor.min_tokens = 0;
    assert!(floor.to_turtle().is_err());
    floor.min_tokens = 1;
    assert!(Baseline::from_turtle(&floor.to_turtle().unwrap()).is_ok());
    for (text, property_name, datatype, invalid, is_index) in [
        (
            &baseline,
            "minTokens",
            vocab::INTEGER,
            &[
                "0",
                "+20",
                "020",
                "-1",
                "-0",
                "20.0",
                "1000000000000000000000000000000000000000",
            ][..],
            false,
        ),
        (
            &index,
            "shipping",
            vocab::BOOLEAN,
            &["0", "1", "TRUE", "false "][..],
            true,
        ),
    ] {
        let original = Graph::from_text(text, Format::Turtle).expect("valid fixture graph");
        for format in [Format::Turtle, Format::NTriples] {
            let accepts = |text: &str| match (format, is_index) {
                (Format::Turtle, false) => Baseline::from_turtle(text).is_ok(),
                (Format::NTriples, false) => Baseline::from_ntriples(text).is_ok(),
                (Format::Turtle, true) => Index::from_turtle(text).is_ok(),
                (Format::NTriples, true) => Index::from_ntriples(text).is_ok(),
            };
            let valid = original.to_text(format).expect("canonical neighbor");
            assert!(accepts(&valid));
            for lexical in invalid {
                let key = property(property_name);
                let old = original
                    .assertions()
                    .find(|t| t.predicate == key)
                    .expect("actual scalar");
                let mut builder = Builder::from_graph(&original);
                assert!(builder.remove(old.clone()).unwrap());
                builder
                    .insert(Triple {
                        object: TermValue::typed_literal(*lexical, datatype),
                        ..old
                    })
                    .unwrap();
                let graph = builder
                    .finish()
                    .expect("ground graph permits domain lexicals");
                let invalid = graph.to_text(format).expect("canonical ground text");
                assert!(!accepts(&invalid), "{lexical:?} {format:?}");
            }
        }
    }
}

#[expect(
    clippy::unwrap_used,
    reason = "a failed fixture operation is a test failure at the point of use"
)]
fn native_queries_retain_physical_roles_counts_and_optional_fingerprints() {
    use raf_census::{JobRow, Query, ReportKind};
    let (baseline, index) = halves();
    let mut index = Index::from_turtle(&index).unwrap();
    let mut extra = index.units[0].clone();
    extra.line += 100;
    extra.start_byte += 100;
    extra.body = None;
    extra.shim = None;
    let symbol = extra.symbol.clone();
    index.units.push(extra);
    index.jobs.push(JobRow {
        id: "zero".into(),
        home: "unmatched".into(),
        matches: vec![],
        copies: 0,
    });
    let job = index
        .jobs
        .iter()
        .find(|job| !job.matches.is_empty())
        .unwrap()
        .id
        .clone();
    query_roundtrips(&index, &job, &symbol);
    let fingerprints = index.query(Query::Fingerprint(&symbol)).unwrap();
    let members: Vec<_> = fingerprints
        .graph()
        .get("")
        .unwrap()
        .values(&format!("{}member", vocab::REPORT))
        .map(|value| value.iri().unwrap())
        .collect();
    assert_eq!(members.len(), 2);
    assert!(members.iter().any(|id| {
        fingerprints
            .graph()
            .get(id)
            .unwrap()
            .values(&format!("{}body", vocab::REPORT))
            .next()
            .is_none()
    }));
    let zero = index.query(Query::Count("zero")).unwrap();
    assert_eq!(
        zero.graph()
            .get("")
            .unwrap()
            .values(&format!("{}copies", vocab::REPORT))
            .next()
            .unwrap()
            .to_owned(),
        TermValue::integer(0)
    );
    assert!(matches!(
        index.query(Query::Job("absent")),
        Err(Error::Report(ReportError::UnknownJob(_)))
    ));
    assert!(matches!(
        index.query(Query::Fingerprint("absent")),
        Err(Error::Report(ReportError::UnknownSymbol(_)))
    ));
    native_query_refusals(&index, &job, &symbol);
    for format in [Format::Turtle, Format::NTriples] {
        let graph = Graph::from_text(&baseline, Format::Turtle).unwrap();
        layout::assert_upgrade(
            ReportKind::Baseline,
            &graph.to_text(format).unwrap(),
            format,
        );
        let text = match format {
            Format::Turtle => index.to_turtle().unwrap(),
            Format::NTriples => index.to_ntriples().unwrap(),
        };
        layout::assert_upgrade(ReportKind::Index, &text, format);
    }
}

#[expect(
    clippy::unwrap_used,
    reason = "a failed fixture operation is a test failure at the point of use"
)]
fn query_roundtrips(index: &Index, job: &str, symbol: &str) {
    use raf_census::{Query, QueryReport, ReportKind};
    for selector in [
        Query::Job(job),
        Query::Count(job),
        Query::Count("zero"),
        Query::Fingerprint(symbol),
    ] {
        let report = index.query(selector).unwrap();
        for format in [Format::Turtle, Format::NTriples] {
            let text = match format {
                Format::Turtle => report.to_turtle().unwrap(),
                Format::NTriples => report.to_ntriples().unwrap(),
            };
            let read = match format {
                Format::Turtle => QueryReport::from_turtle(&text),
                Format::NTriples => QueryReport::from_ntriples(&text),
            }
            .unwrap();
            assert_eq!(
                read.graph().snapshot().unwrap(),
                report.graph().snapshot().unwrap()
            );
            let old = layout::form3(&text, format);
            assert!(
                match format {
                    Format::Turtle => QueryReport::from_turtle(&old),
                    Format::NTriples => QueryReport::from_ntriples(&old),
                }
                .is_err()
            );
            assert!(
                raf_census::upgrade_report_form(
                    ReportKind::Index,
                    raf_census::MigrationInput {
                        path: "query",
                        text: &old
                    },
                    format
                )
                .is_err()
            );
        }
    }
}

#[expect(
    clippy::unwrap_used,
    reason = "a failed fixture operation is a test failure at the point of use"
)]
fn native_query_refusals(index: &Index, job: &str, symbol: &str) {
    use raf_census::{Query, QueryReport};
    for (query, field, replacement) in [
        (
            Query::Job(job),
            "jobId",
            TermValue::simple_literal("different"),
        ),
        (Query::Job(job), "copies", TermValue::integer(999)),
        (Query::Count(job), "copies", TermValue::integer(-1)),
        (
            Query::Fingerprint(symbol),
            "symbol",
            TermValue::simple_literal("different"),
        ),
    ] {
        let original = index.query(query).unwrap().to_turtle().unwrap();
        let edited = rewrite(&original, |mut triple| {
            if triple.predicate == property(field)
                && (field == "copies" || triple.subject == TermValue::iri(""))
            {
                triple.object = replacement.clone();
            }
            Some(triple)
        });
        assert!(QueryReport::from_turtle(&edited).is_err());
        let graph = Graph::from_text(&edited, Format::Turtle).unwrap();
        assert!(QueryReport::from_ntriples(&graph.to_text(Format::NTriples).unwrap()).is_err());
    }
    let original = index.query(Query::Count(job)).unwrap().to_turtle().unwrap();
    let original = Graph::from_text(&original, Format::Turtle).unwrap();
    let mut builder = Builder::from_graph(&original);
    builder
        .insert(Triple {
            subject: TermValue::iri(""),
            predicate: property("unknown"),
            object: TermValue::integer(0),
        })
        .unwrap();
    assert!(
        QueryReport::from_turtle(&builder.finish().unwrap().to_text(Format::Turtle).unwrap())
            .is_err()
    );
    let mut invalid = index.clone();
    invalid
        .jobs
        .iter_mut()
        .find(|row| row.id == job)
        .unwrap()
        .copies += 1;
    assert!(invalid.query(Query::Count(job)).is_err());
    assert!(invalid.query(Query::Job(job)).is_err());
}
#[expect(
    clippy::unwrap_used,
    reason = "a failed fixture operation is a test failure at the point of use"
)]
fn unknown_terms_are_not_a_report() {
    let (baseline, index) = halves();
    for name in ["extra", "column"] {
        let original = Graph::from_text(&baseline, Format::Turtle).unwrap();
        let mut graph = Builder::from_graph(&original);
        graph
            .insert(Triple {
                subject: TermValue::iri(""),
                predicate: property(name),
                object: TermValue::integer(1),
            })
            .unwrap();
        refused(
            Baseline::from_turtle(&graph.finish().unwrap().to_text(Format::Turtle).unwrap()),
            name,
        );
    }
    let text = rewrite(&baseline, |mut t| {
        if t.object == property("Unit") {
            t.object = property("Widget");
        }
        Some(t)
    });
    refused(Baseline::from_turtle(&text), "Widget");
    let text = rewrite(&index, |mut t| {
        if t.predicate == property("homeSymbol") {
            t.predicate = TermValue::iri("https://foreign.example/owner");
        }
        Some(t)
    });
    refused(Index::from_turtle(&text), "foreign.example/owner");
}
#[test]
#[expect(
    clippy::unwrap_used,
    reason = "a failed fixture operation is a test failure at the point of use"
)]
fn decoded_control_characters_are_escaped_in_report_diagnostics() {
    let (baseline, _) = halves();
    let edited = baseline.replacen("minTokens>", "minTokens\\u001B>", 1);
    let error = Baseline::from_turtle(&edited).unwrap_err().to_string();
    assert!(!error.contains('\u{1b}'));
    assert!(error.contains("\\u{1b}"));
    assert!(Baseline::from_turtle(&baseline).is_ok());
}
#[test]
#[expect(
    clippy::unwrap_used,
    reason = "a failed fixture operation is a test failure at the point of use"
)]
fn closed_report_shapes_refuse_unknown_missing_mistyped_or_misowned_assertions() {
    unknown_terms_are_not_a_report();
    names_that_disagree_with_their_node_are_not_a_report();
    orphan_units_and_matches_without_a_named_reifier_are_not_a_report();
    findings_that_disagree_with_their_match_are_not_a_report();

    let (baseline, index) = halves();
    let missing = rewrite(&baseline, |t| {
        (t.predicate != property("minTokens")).then_some(t)
    });
    refused(Baseline::from_turtle(&missing), "minTokens");
    let mistyped = rewrite(&baseline, |mut t| {
        if t.predicate == property("normalForm") {
            t.object = TermValue::simple_literal("one");
        }
        Some(t)
    });
    refused(Baseline::from_turtle(&mistyped), "normalForm");
    let original = Graph::from_text(&index, Format::Turtle).unwrap();
    let mut graph = Builder::from_graph(&original);
    let mut repeated = original
        .assertions()
        .find(|t| t.predicate == property("body"))
        .unwrap();
    repeated.object = TermValue::iri(format!(
        "{}{}",
        raf_census::report::vocab::fingerprint_namespace(1, raf_census::GroupKind::Body),
        "0".repeat(64)
    ));
    graph.insert(repeated).unwrap();
    refused(
        Index::from_turtle(&graph.finish().unwrap().to_text(Format::Turtle).unwrap()),
        "body",
    );
    for (key, value, needle) in [
        ("matchClass", property("Duplicate"), "matchClass"),
        ("copies", TermValue::integer(3), "copies"),
    ] {
        let text = rewrite(&index, |mut t| {
            if t.predicate == property(key) {
                t.object = value.clone();
            }
            Some(t)
        });
        refused(Index::from_turtle(&text), needle);
    }
}
fn names_that_disagree_with_their_node_are_not_a_report() {
    let (baseline, _) = halves();
    let text = rewrite(&baseline, |mut t| {
        if t.predicate == property("line") {
            t.object = TermValue::integer(99);
        }
        Some(t)
    });
    refused(Baseline::from_turtle(&text), "node name");
    let text = rewrite(&baseline, |mut t| {
        if t.predicate == property("normalForm") {
            t.object = TermValue::integer(2);
        }
        Some(t)
    });
    refused(Baseline::from_turtle(&text), "normalForm");
}
/// A source item without a unit needs its findings, a finding belongs to the job,
/// rule, line and item that name it, and a match of a foreign resource is refused.
#[expect(
    clippy::unwrap_used,
    reason = "a failed fixture operation is a test failure at the point of use"
)]
fn findings_that_disagree_with_their_match_are_not_a_report() {
    let text = outside_index().to_turtle().unwrap();
    assert_eq!(Index::from_turtle(&text).unwrap(), outside_index());
    let unstated = rewrite(&text, |t| {
        let finding = matches!(&t.subject, TermValue::Iri(s) if s.starts_with("#finding/"));
        (!finding && t.predicate != property("finding")).then_some(t)
    });
    refused(Index::from_turtle(&unstated), "states its findings");
    let unlinked = rewrite(&text, |t| {
        let last =
            matches!(&t.object, TermValue::Iri(o) if o.starts_with("#finding/zz-outside/other/"));
        (!last).then_some(t)
    });
    refused(Index::from_turtle(&unlinked), "orphan");
    let renamed = rewrite(&text, |mut t| {
        if t.predicate == property("ruleId") {
            t.object = TermValue::simple_literal("unrelated");
        }
        Some(t)
    });
    refused(Index::from_turtle(&renamed), "node name");
    let mut doubled = outside_index();
    let row = &mut doubled.jobs.last_mut().unwrap().matches[0];
    let unit = &outside_index().units[0];
    row.symbol.clone_from(&unit.symbol);
    row.file.clone_from(&unit.file);
    row.line = unit.line;
    row.start_byte = unit.start_byte;
    assert!(
        doubled
            .to_turtle()
            .unwrap_err()
            .to_string()
            .contains("is also a unit")
    );
    let foreign = rewrite(&text, |mut t| {
        if let TermValue::Triple { o, .. } = &mut t.object {
            *o = raf_rdf::TermBox::new(TermValue::iri("urn:example:foreign"));
        }
        Some(t)
    });
    refused(Index::from_turtle(&foreign), "node name");
}
fn orphan_units_and_matches_without_a_named_reifier_are_not_a_report() {
    let (baseline, index) = halves();
    let text = rewrite(&baseline, |t| {
        (t.predicate != property("holds")).then_some(t)
    });
    refused(Baseline::from_turtle(&text), "orphan");
    let text = rewrite(&baseline, |mut t| {
        if t.object == property("BodyGroup") {
            t.object = property("ShimGroup");
        }
        Some(t)
    });
    refused(Baseline::from_turtle(&text), "fingerprint");
    let text = rewrite(&index, |mut t| {
        if t.predicate == property("copies") {
            t.object = TermValue::integer(0);
        }
        (!matches!(&t.subject, TermValue::Iri(s) if s.starts_with("#match/"))).then_some(t)
    });
    refused(Index::from_turtle(&text), "exactly one named reifier");
}
#[test]
#[expect(
    clippy::unwrap_used,
    reason = "a failed fixture operation is a test failure at the point of use"
)]
fn constructs_outside_the_profile_are_not_a_report() {
    let (baseline, _) = halves();
    for construct in [
        "_:b",
        "[]",
        "()",
        "# comment",
        "\"\"\"x\"\"\"",
        "'x'",
        "<<( <> <urn:p> <> )>>",
        "{| <urn:p> 1 |}",
    ] {
        refused(
            Baseline::from_turtle(&baseline.replacen("<> ", &format!("{construct} "), 1)),
            "",
        );
    }
    for version in ["1.1", "1.2-basic"] {
        refused(
            Baseline::from_turtle(&baseline.replacen("1.2", version, 1)),
            "",
        );
    }
    refused(
        Baseline::from_turtle(baseline.strip_prefix("VERSION \"1.2\"\n").unwrap()),
        "canonical",
    );
    for suffix in ["@en", "^^<http://www.w3.org/2001/XMLSchema#string>"] {
        refused(
            Baseline::from_turtle(&baseline.replacen(
                "\"src/lib.rs\"",
                &format!("\"src/lib.rs\"{suffix}"),
                1,
            )),
            "",
        );
    }
}
#[test]
fn an_edited_or_respaced_text_is_not_a_report() {
    let (baseline, _) = halves();
    refused(
        Baseline::from_turtle(&baseline.replace(" .\n", "  .\n")),
        "canonical",
    );
    refused(
        Baseline::from_turtle(&baseline.replacen("\"20\"", "\"21\"", 1)),
        "digest",
    );
}
#[test]
#[expect(
    clippy::unwrap_used,
    reason = "a failed fixture operation is a test failure at the point of use"
)]
fn canonical_line_diagnostics_preserve_crlf_and_the_final_newline() {
    let (baseline, _) = halves();
    assert!(matches!(
        Baseline::from_turtle(&baseline.replace('\n', "\r\n")),
        Err(Error::Report(ReportError::Ground(
            raf_rdf::Error::NotCanonical { line: 1 }
        )))
    ));
    assert!(
        matches!(Baseline::from_turtle(baseline.strip_suffix('\n').unwrap()), Err(Error::Report(ReportError::Ground(raf_rdf::Error::NotCanonical { line }))) if line == baseline.lines().count())
    );
}
#[test]
fn an_index_is_not_a_baseline() {
    let (b, i) = halves();
    refused(Baseline::from_turtle(&i), "expected Baseline");
    refused(Index::from_turtle(&b), "expected Index");
}
#[test]
fn duplicate_job_ids_are_refused() {
    let census = builtin_census();
    let job = Job::new("same", "demo::alpha");
    assert!(matches!(
        census.index(&census.match_jobs(&[job.clone(), job])),
        Err(Error::Report(ReportError::DuplicateJob(_)))
    ));
}
#[test]
#[expect(
    clippy::unwrap_used,
    reason = "a failed fixture operation is a test failure at the point of use"
)]
fn a_report_of_another_report_form_is_refused_naming_both() {
    let (baseline, _) = halves();
    for version in [1, 2, 3, 4, 5, raf_census::REPORT_FORM + 1] {
        let text = rewrite(&baseline, |mut t| {
            if t.predicate == property("reportForm") {
                t.object = TermValue::integer(version);
            }
            Some(t)
        });
        let nt = Graph::from_text(&text, Format::Turtle)
            .unwrap()
            .to_text(Format::NTriples)
            .unwrap();
        for result in [Baseline::from_turtle(&text), Baseline::from_ntriples(&nt)] {
            assert!(
                matches!(result, Err(Error::Report(ReportError::Form { declared, implemented })) if declared == version && implemented == raf_census::REPORT_FORM)
            );
        }
    }
}

#[test]
#[expect(
    clippy::unwrap_used,
    reason = "a failed fixture operation is a test failure at the point of use"
)]
fn report_form_five_conversion_checks_original_digest_and_literal_bytes() {
    use raf_census::{MigrationInput, ReportKind, upgrade_report_form};

    for (format, original) in [
        (
            Format::Turtle,
            include_str!("fixtures/reports/form-five-purrdf-4.ttl"),
        ),
        (
            Format::NTriples,
            include_str!("fixtures/reports/form-five-purrdf-4.nt"),
        ),
    ] {
        let convert = |text: &str| {
            upgrade_report_form(
                ReportKind::Ledger,
                MigrationInput {
                    path: "ledger",
                    text,
                },
                format,
            )
        };
        // These bytes and their snapshot were emitted by the PurRDF 4 writer.
        assert!(matches!(
            Graph::from_text(original, format),
            Err(raf_rdf::Error::Digest { .. })
        ));
        let before = Graph::from_purrdf4_text(original, format).unwrap();
        let converted = convert(original).unwrap();
        let after = Graph::from_text(&converted, format).unwrap();
        read_ledger(&converted, format).unwrap();
        let header = property("reportForm");
        let retained = |graph: &Graph| {
            graph
                .assertions()
                .filter(|triple| triple.predicate != header)
                .collect::<Vec<_>>()
        };
        assert_eq!(retained(&before), retained(&after));
        assert!(converted.contains(r"a\uFFFE\uFFFFb"));
        assert!(converted.contains(r"quoted \uFFFE and \\uFFFF"));

        let alternate = original.replace("\u{fffe}", r"\uFFFE");
        assert!(matches!(
            Graph::from_purrdf4_text(&alternate, format),
            Err(raf_rdf::Error::NotCanonical { .. })
        ));
        assert!(convert(&alternate).is_err());

        let changed = original.replace("quoted ", "changed ");
        assert!(matches!(
            Graph::from_purrdf4_text(&changed, format),
            Err(raf_rdf::Error::Digest { .. })
        ));
        assert!(convert(&changed).is_err());
    }
}
#[test]
#[expect(
    clippy::expect_used,
    reason = "fixture prerequisites and required observations carry their assertion messages"
)]
fn an_index_of_another_normal_form_reads_and_keeps_its_version() {
    let mut report = builtin_census().index(&[]).expect("index");
    report.normal_form = 7;
    let text = report.to_turtle().expect("renders old version");
    assert!(text.contains("/nf/7/"));
    let read = Index::from_turtle(&text).expect("reader preserves version");
    assert_eq!(read, report);
    assert!(raf_census::check_normal_form(read.normal_form).is_err());
}

#[test]
#[expect(
    clippy::expect_used,
    reason = "fixture prerequisites and required observations carry their assertion messages"
)]
fn awkward_names_round_trip() {
    let mut report = builtin_census().index(&[]).expect("index");
    report.groups.clear();
    report.units.truncate(1);
    let unit = &mut report.units[0];
    unit.symbol = "demo::r#type@x\"q\\é".into();
    unit.file = "a b/#%?:@\\é.rs".into();
    let text = report.to_turtle().expect("awkward terms");
    assert!(text.contains("%C3%A9") && text.contains("\\\"") && text.contains("\\\\"));
    assert_eq!(
        Index::from_turtle(&text).expect("reads escaped terms"),
        report
    );
    assert_eq!(text, include_str!("fixtures/reports/awkward.ttl"));
}

#[test]
#[expect(
    clippy::expect_used,
    reason = "fixture prerequisites and required observations carry their assertion messages"
)]
fn two_cfg_alternatives_on_one_line_have_distinct_unit_nodes() {
    let tree = MemoryTree::from([
        (
            "Cargo.toml",
            "[package]\nname='cfgs'\nversion='0.1.0'\nedition='2024'\n",
        ),
        (
            "src/lib.rs",
            "#[cfg(a)] pub fn f() {} #[cfg(b)] pub fn f() {}",
        ),
    ]);
    let census = Census::load(&tree, &["."], &CensusOptions::default()).expect("cfg alternatives");
    let report = census.index(&[]).expect("index");
    assert_eq!(report.units.len(), 2);
    assert_eq!(report.units[0].symbol, report.units[1].symbol);
    assert_eq!(report.units[0].line, report.units[1].line);
    assert_ne!(report.units[0].start_byte, report.units[1].start_byte);
    assert_eq!(
        Index::from_turtle(&report.to_turtle().expect("renders")).expect("reads"),
        report
    );
}

#[test]
fn the_writer_refuses_a_value_outside_the_shape() {
    let mut baseline = builtin_census().baseline();
    baseline.body_groups[0].members.truncate(1);
    assert!(matches!(
        baseline.to_turtle(),
        Err(Error::Report(ReportError::Missing(_)))
    ));
}

const JOB_SOURCE: &str = "\
pub fn home(a: u32) -> u32 { a + a + a + a + a + a + a + a + a + a + a }
pub fn entry(b: u32) -> u32 { b + b + b + b + b + b + b + b + b + b + b }
pub fn variant(c: u32) -> u32 { c + c + c + c + c + c + c + c + c + c + c }
pub fn copy(d: u32) -> u32 { d + d + d + d + d + d + d + d + d + d + d }
pub const BIG: u32 = 65536;
pub const OTHER: u32 = 7;
";

#[test]
#[expect(
    clippy::expect_used,
    reason = "fixture prerequisites and required observations carry their assertion messages"
)]
fn the_index_renders_the_classified_matches_of_every_job() {
    let tree: MemoryTree = [
        (
            "Cargo.toml",
            "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
        ),
        ("src/lib.rs", JOB_SOURCE),
    ]
    .into_iter()
    .collect();
    let census = Census::load(&tree, &["."], &CensusOptions::default()).expect("loads");
    let fingerprint = census.groups()[0].fingerprint.clone();
    let job = Job::new("sum", "demo::home")
        .entry_points(["demo::entry"])
        .variants(["demo::variant"])
        .forbidding(JobForbidden {
            fingerprints: vec![fingerprint],
            constants: vec![0x1_0000],
        });
    let idle = Job::new("idle", "demo::home");
    let index = census
        .index(&census.match_jobs(&[job, idle]))
        .expect("unique jobs");
    assert_eq!(index.jobs.len(), 2);
    let sum = &index.jobs[1];
    let classes: Vec<(&str, MatchClass)> = sum
        .matches
        .iter()
        .map(|m| (m.symbol.as_str(), m.class))
        .collect();
    assert_eq!(
        classes,
        [
            ("demo::BIG", MatchClass::Copy),
            ("demo::copy", MatchClass::Copy),
            ("demo::entry", MatchClass::Home),
            ("demo::home", MatchClass::Home),
            ("demo::variant", MatchClass::Variant),
        ]
    );
    assert_eq!(sum.copies, 2);
    assert!(index.jobs[0].matches.is_empty() && index.jobs[0].copies == 0);
    let text = index.to_turtle().expect("renders");
    assert_eq!(Index::from_turtle(&text).expect("reads"), index);
    assert!(text.contains(&format!(
        "<{}matchClass> <{}Variant>",
        vocab::REPORT,
        vocab::REPORT
    )));
}

#[test]
#[expect(
    clippy::expect_used,
    reason = "fixture prerequisites and required observations carry their assertion messages"
)]
fn a_shared_constant_is_an_integer() {
    let manifest = |name: &str| {
        format!("[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2021\"\n")
    };
    let signed_max = u128::try_from(i128::MAX).expect("a positive maximum");
    let mut last = None;
    for expected in [
        0x1_0000_0000_0000_0000_0000,
        signed_max,
        signed_max + 1,
        u128::MAX,
    ] {
        let tree: MemoryTree = [
            (
                "Cargo.toml",
                "[workspace]\nmembers = [\"a\", \"b\"]\nresolver = \"2\"\n".to_owned(),
            ),
            ("a/Cargo.toml", manifest("a")),
            ("a/src/lib.rs", format!("pub const X: u128 = {expected};\n")),
            ("b/Cargo.toml", manifest("b")),
            ("b/src/lib.rs", format!("pub const Y: u128 = {expected};\n")),
        ]
        .iter()
        .map(|(path, text)| (*path, text.as_str()))
        .collect();
        let census = Census::load(&tree, &["."], &CensusOptions::default()).expect("loads");
        let baseline = census.baseline();
        assert_eq!(baseline.shared_constants.len(), 1);
        let row = &baseline.shared_constants[0];
        assert_eq!(row.value, expected);
        assert_eq!(row.packages, 2);
        let text = baseline.to_turtle().expect("renders");
        assert_eq!(Baseline::from_turtle(&text).expect("reads"), baseline);
        let nt = baseline.to_ntriples().expect("N-Triples renders");
        assert_eq!(
            Baseline::from_ntriples(&nt).expect("N-Triples reads"),
            baseline
        );
        last = Some(text);
    }
    let overflow = rewrite(&last.expect("four width fixtures"), |mut t| {
        if t.predicate == property("value") {
            t.object =
                TermValue::typed_literal("340282366920938463463374607431768211456", vocab::INTEGER);
        }
        Some(t)
    });
    refused(Baseline::from_turtle(&overflow), "value");
}

#[test]
#[expect(
    clippy::expect_used,
    reason = "fixture prerequisites and required observations carry their assertion messages"
)]
fn two_fresh_loads_of_the_fixtures_give_identical_bytes() {
    assert_eq!(
        builtin::builtin().expect("first"),
        builtin::builtin().expect("second")
    );
    let tree = builtin::tree();
    assert_eq!(
        builtin::of(&tree, ".").expect("first"),
        builtin::of(&tree, ".").expect("second")
    );
}

/// A three-package workspace, with paths relative to its directory `ws`.
///
/// It is large enough that an unstable iteration order would show in a
/// report: one body group has five members across all three packages, a
/// library, a binary, nested module files and an inline nested module; a
/// second body group spans two packages and a private module; a third holds
/// the `cfg(unix)` and `cfg(windows)` alternatives of `native`, one symbol at
/// two positions; `one` and
/// `two` are a shim group; two packages hold the constant 65536 and two the
/// same hexadecimal digit table.
const SPREAD: &[(&str, &str)] = &[
    (
        "Cargo.toml",
        "[workspace]\nmembers = [\"alpha\", \"beta\", \"gamma\"]\nresolver = \"2\"\n",
    ),
    (
        "alpha/Cargo.toml",
        "[package]\nname = \"alpha\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    ),
    (
        "alpha/src/lib.rs",
        "pub mod outer;
pub fn helper(x: u32, y: u32) -> u32 { x + y }
pub fn one(a: u32) -> u32 { helper(a, 1) }
pub fn two(b: u32) -> u32 { helper(b, 1) }
pub fn sum(a: u32) -> u32 { a + a + a + a + a + a + a + a + a + a + a }
#[cfg(unix)]
pub fn native(a: u32) -> u32 { a - a - a - a - a - a - a - a - a - a - a }
#[cfg(windows)]
pub fn native(b: u32) -> u32 { b - b - b - b - b - b - b - b - b - b - b }
pub const LIMIT: u32 = 65536;
",
    ),
    ("alpha/src/outer.rs", "pub mod inner;\n"),
    (
        "alpha/src/outer/inner.rs",
        "pub fn product(c: u32) -> u32 { c * c * c * c * c * c * c * c * c * c * c }
pub fn digits() -> &'static str { \"0123456789abcdef\" }
pub fn total(d: u32) -> u32 { d + d + d + d + d + d + d + d + d + d + d }
",
    ),
    (
        "beta/Cargo.toml",
        "[package]\nname = \"beta\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    ),
    (
        "beta/src/lib.rs",
        "pub mod nested {
    pub mod deeper {
        pub fn sum(b: u32) -> u32 { b + b + b + b + b + b + b + b + b + b + b }
    }
}
pub const LIMIT: u32 = 65536;
",
    ),
    (
        "beta/src/main.rs",
        "fn main() { let _ = beta::nested::deeper::sum(2); }
fn total(e: u32) -> u32 { e + e + e + e + e + e + e + e + e + e + e }
",
    ),
    (
        "gamma/Cargo.toml",
        "[package]\nname = \"gamma\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    ),
    (
        "gamma/src/lib.rs",
        "mod hidden;
pub fn sum(g: u32) -> u32 { g + g + g + g + g + g + g + g + g + g + g }
pub fn digits() -> &'static str { \"0123456789abcdef\" }
",
    ),
    (
        "gamma/src/hidden.rs",
        "pub(crate) fn product(h: u32) -> u32 { h * h * h * h * h * h * h * h * h * h * h }\n",
    ),
];

/// `files` in memory, each under the directory `ws`.
fn spread_tree(files: &[(&str, &str)]) -> MemoryTree {
    files
        .iter()
        .map(|(path, text)| (format!("ws/{path}"), *text))
        .collect()
}

/// The report bytes do not depend on the load: two fresh loads of one
/// workspace, and loads of the same files written to disk in opposite
/// orders, render the same bytes.
///
/// Each load builds its own maps and reads its own directory listings, so a
/// report whose group, member, unit or constant order followed a hash seed or
/// a listing order would differ between them. The two disk copies are written
/// forward and in reverse, so a file system that lists entries in creation
/// order (tmpfs lists the newest first) gives the two loads opposite listings.
/// The fixture is checked for the groups, packages and cfg alternatives that
/// give that order something to vary, and a neighbour with two items swapped
/// renders different bytes, so the comparison observes unit positions.
///
/// Loading this repository's crates proved the same contract over a corpus of
/// real code; that load took over a minute per pair. The repository's own
/// Census gate still loads the repository on every change through the
/// production gate and holds its groups to the ledger and exact debt.
#[test]
#[expect(
    clippy::expect_used,
    reason = "fixture prerequisites and required observations carry their assertion messages"
)]
fn two_fresh_loads_of_a_multi_package_workspace_give_identical_bytes() {
    let census = Census::load(&spread_tree(SPREAD), &["ws"], &CensusOptions::default())
        .expect("the fixture loads");
    let baseline = census.baseline();
    let mut sizes: Vec<usize> = baseline
        .body_groups
        .iter()
        .map(|group| group.members.len())
        .collect();
    sizes.sort_unstable();
    assert_eq!(sizes, [2, 2, 5], "the body groups of the fixture");
    assert_eq!(baseline.shim_groups.len(), 1, "the shim group");
    assert_eq!(baseline.hex_tables.len(), 2, "both digit tables");
    assert_eq!(baseline.shared_constants.len(), 1, "the shared constant");
    assert_eq!(
        census.units_of("alpha::native").count(),
        2,
        "both cfg alternatives are units"
    );

    let first = builtin::of(&spread_tree(SPREAD), "ws").expect("first load");
    identical_report_bytes(
        &first,
        &builtin::of(&spread_tree(SPREAD), "ws").expect("second load"),
    );

    let scratch = thin_rust_testkit::TempDir::new_in(std::env::temp_dir()).expect("scratch");
    for (name, forward) in [("forward", true), ("reverse", false)] {
        let dir = scratch.path().join(name);
        if forward {
            files::write(&dir.join("ws"), SPREAD);
        } else {
            files::write(&dir.join("ws"), SPREAD.iter().rev());
        }
        let tree = DiskTree::new(&dir).expect("the copy opens");
        identical_report_bytes(&first, &builtin::of(&tree, "ws").expect(name));
    }

    let mut swapped = SPREAD.to_vec();
    let lib = swapped
        .iter_mut()
        .find(|(path, _)| *path == "gamma/src/lib.rs")
        .expect("the gamma library");
    let reordered = "mod hidden;
pub fn digits() -> &'static str { \"0123456789abcdef\" }
pub fn sum(g: u32) -> u32 { g + g + g + g + g + g + g + g + g + g + g }
";
    lib.1 = reordered;
    assert_ne!(
        first,
        builtin::of(&spread_tree(&swapped), "ws").expect("the swapped neighbour"),
        "moving two items must change the report"
    );
}

fn identical_report_bytes(first: &str, second: &str) {
    let byte = first
        .bytes()
        .zip(second.bytes())
        .position(|(a, b)| a != b)
        .unwrap_or(first.len().min(second.len()));
    assert!(
        first == second,
        "report bytes differ at byte {byte}; lengths {} and {}",
        first.len(),
        second.len()
    );
}

/// An absolute directory reports the same bytes as the relative spelling of
/// that directory from its parent, and the report does not hold the absolute
/// path.
///
/// The fixture is written to a scratch directory. A copy of it under another
/// directory name renders different bytes, because report file paths begin
/// with the directory's name; the equality therefore compares spellings that
/// reach the report. Running this over this repository's crates added no
/// spelling case beyond one absolute and one relative root, at over a minute
/// per run; the repository's own Census gate still loads the repository on
/// every change.
#[test]
#[expect(
    clippy::expect_used,
    reason = "fixture prerequisites and required observations carry their assertion messages"
)]
fn an_absolute_directory_reports_the_same_as_the_relative_spelling() {
    let scratch = thin_rust_testkit::TempDir::new_in(std::env::temp_dir()).expect("scratch");
    let root = scratch
        .path()
        .canonicalize()
        .expect("the scratch directory exists");
    files::write(&root.join("ws"), SPREAD);
    let spelled = root.join("ws");
    let spelled = spelled.to_str().expect("utf-8 path");
    let absolute = builtin::of_dir(spelled).expect("the absolute spelling reports");
    let tree = DiskTree::new(&root).expect("the scratch directory opens");
    identical_report_bytes(&absolute, &builtin::of(&tree, "ws").expect("relative"));
    assert!(
        !absolute.contains(root.to_str().expect("utf-8 path")),
        "the report holds the absolute path"
    );

    files::write(&root.join("other"), SPREAD);
    let other = root.join("other");
    assert_ne!(
        absolute,
        builtin::of_dir(other.to_str().expect("utf-8 path")).expect("the other name reports"),
        "a different directory name must reach the report"
    );
}

/// Two ledgers cover every engine-owned class. The legacy layout neighbor
/// retains its grouping scope and consumer-owned extension.
fn declared_ledgers() -> [String; 2] {
    let text = TermValue::simple_literal;
    let link = TermValue::iri;
    let consumer = |name: &str| format!("https://consumer.example/{name}");
    let prior = [
        ("", "excludeTestItems", TermValue::boolean(true)),
        ("", "excludeDir", text("generated")),
        ("", "job", link("#job")),
        ("", "distinct", link("#distinct")),
        ("", "pattern", link("#pattern")),
        ("#job", "type", property("LedgerJob")),
        ("#job", "jobId", text("sum")),
        ("#job", "summary", text("One summing helper")),
        ("#job", "homeSymbol", text("demo::alpha")),
        ("#job", "enforced", TermValue::boolean(true)),
        ("#job", "forbiddenPattern", text("approved-call")),
        ("#job", "variant", link("#job/variant")),
        ("#job", "preferredProvider", link("#job/provider")),
        ("#job", "extension", link("#job/extension")),
        ("#job/variant", "type", property("Variant")),
        ("#job/variant", "symbol", text("demo::beta")),
        ("#job/variant", "file", text("src/lib.rs")),
        ("#job/variant", "detector", text("body")),
        ("#job/variant", "criterion", text("A sanctioned copy")),
        ("#job/variant", "reason", text("It differs on purpose")),
        (
            "#job/variant",
            "anchor",
            link("https://example.org/docs#variant"),
        ),
        ("#job/provider", "type", property("PreferredProvider")),
        ("#job/provider", "package", text("demo-provider")),
        ("#job/provider", "entryPoint", text("demo_provider::sum")),
        ("#job/provider", "consumer", text("demo::alpha")),
        ("#job/extension", "type", property("Extension")),
        (
            "#job/extension",
            &consumer("item"),
            link("#job/extension/item"),
        ),
        ("#job/extension/item", &consumer("setting"), text("kept")),
        ("#pattern", "type", property("Pattern")),
        ("#pattern", "patternId", text("approved-call")),
        ("#pattern", "summary", text("The approved operation")),
        ("#pattern", "call", text("demo::alpha")),
        ("#distinct", "type", property("Distinct")),
        ("#distinct", "kind", text("body")),
        ("#distinct", "memberSymbol", text("demo::a")),
        ("#distinct", "memberSymbol", text("demo::b")),
        ("#distinct", "multiplicity", link("#distinct/a")),
        ("#distinct", "criterion", text("layering")),
        (
            "#distinct",
            "reason",
            text("Separate target implementations"),
        ),
        (
            "#distinct",
            "anchor",
            link("https://example.org/docs#distinct"),
        ),
        ("#distinct/a", "type", property("MemberMultiplicity")),
        ("#distinct/a", "symbol", text("demo::a")),
        ("#distinct/a", "copies", TermValue::integer(2)),
    ];
    let numeric = [
        ("", "numericBounds", link("#bounds")),
        ("#bounds", "type", property("NumericBounds")),
        ("#bounds", "mode", text("strict")),
        ("#bounds", "bound", link("#limit")),
        ("#limit", "type", property("NumericBound")),
        ("#limit", "file", text("src/lib.rs")),
        (
            "#limit",
            "siteKey",
            text("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"),
        ),
        ("#limit", "classification", text("structural")),
        ("", "enumUsage", link("#enum")),
        ("#enum", "type", property("EnumUsage")),
        ("#enum", "symbol", text("demo::State")),
        ("#enum", "retainedVariant", link("#retained")),
        ("#retained", "type", property("EnumVariantRetention")),
        ("#retained", "variantName", text("Reserved")),
        ("#retained", "reason", text("Reserved for the decoder")),
    ];
    [ledger_from_facts(prior), ledger_from_facts(numeric)]
}

#[expect(
    clippy::unwrap_used,
    reason = "a failed fixture operation is a test failure at the point of use"
)]
fn ledger_from_facts<'a>(facts: impl IntoIterator<Item = (&'a str, &'a str, TermValue)>) -> String {
    let header = [
        ("", "type", property("Ledger")),
        (
            "",
            "normalForm",
            TermValue::integer(i128::from(raf_census::NORMAL_FORM)),
        ),
        (
            "",
            "reportForm",
            TermValue::integer(i128::from(raf_census::REPORT_FORM)),
        ),
    ];
    let mut graph = Builder::new();
    for (node, key, object) in header.into_iter().chain(facts) {
        let predicate = match key {
            "type" => TermValue::iri(vocab::TYPE),
            _ if key.starts_with("https:") => TermValue::iri(key),
            _ => property(key),
        };
        graph
            .insert(Triple {
                subject: TermValue::iri(node),
                predicate,
                object,
            })
            .unwrap();
    }
    graph.finish().unwrap().to_text(Format::NTriples).unwrap()
}

/// Every node class each reader admits, keyed by the census class of the
/// record root that selects the reader: each row of the report shape table
/// under every reader whose report kind the row applies to, by the rule the
/// readers validate with, and each class of the Ledger field table under the
/// Ledger reader.
fn reader_classes() -> std::collections::BTreeSet<(&'static str, &'static str)> {
    use raf_census::report::vocab::{LEDGER_FIELDS, SHAPES};
    const READERS: [(&str, &str); 8] = [
        ("baseline", "Baseline"),
        ("index", "Index"),
        ("job-query", "JobQuery"),
        ("count-query", "CountQuery"),
        ("fingerprint-query", "FingerprintQuery"),
        ("reference-matches", "ReferenceMatches"),
        ("reference-providers", "ReferenceProviders"),
        ("debt", "DebtRecord"),
    ];
    let mut classes = std::collections::BTreeSet::new();
    for shape in SHAPES {
        assert!(
            shape.report == "both" || READERS.iter().any(|(kind, _)| *kind == shape.report),
            "no reader for the {} shape rows",
            shape.report
        );
        for (kind, reader) in READERS {
            if shape.applies_to(kind) {
                classes.insert((reader, shape.class));
            }
        }
    }
    for (class, _) in LEDGER_FIELDS {
        classes.insert(("Ledger", *class));
    }
    classes
}

/// The census class a node states, if any.
fn census_class(node: &raf_rdf::Node<'_>) -> Option<String> {
    node.values(vocab::TYPE)
        .next()
        .and_then(raf_rdf::Value::iri)
        .and_then(|iri| iri.strip_prefix(vocab::REPORT))
        .map(str::to_owned)
}

/// Read `text` with the Ledger reader, in `format`.
fn read_ledger(text: &str, format: Format) -> Result<raf_census::Ledger, Error> {
    if format == Format::Turtle {
        raf_census::Ledger::from_turtle(text)
    } else {
        raf_census::Ledger::from_ntriples(text)
    }
}

/// Read `text` with the reader of its root class, in `format`.
#[expect(
    clippy::panic,
    reason = "the assertion reports the unexpected outcome and terminates the test"
)]
fn read_record(class: &str, text: &str, format: Format) -> Result<(), Error> {
    use raf_census::{DebtRecord, QueryReport, ReferenceMatchReport};
    let turtle = format == Format::Turtle;
    match class {
        "Baseline" if turtle => Baseline::from_turtle(text).map(drop),
        "Baseline" => Baseline::from_ntriples(text).map(drop),
        "Index" if turtle => Index::from_turtle(text).map(drop),
        "Index" => Index::from_ntriples(text).map(drop),
        "DebtRecord" if turtle => DebtRecord::from_turtle(text).map(drop),
        "DebtRecord" => DebtRecord::from_ntriples(text).map(drop),
        "Ledger" => read_ledger(text, format).map(drop),
        "ReferenceMatches" if turtle => ReferenceMatchReport::from_turtle(text).map(drop),
        "ReferenceMatches" => ReferenceMatchReport::from_ntriples(text).map(drop),
        "JobQuery" | "CountQuery" | "FingerprintQuery" | "ReferenceProviders" if turtle => {
            QueryReport::from_turtle(text).map(drop)
        }
        "JobQuery" | "CountQuery" | "FingerprintQuery" | "ReferenceProviders" => {
            QueryReport::from_ntriples(text).map(drop)
        }
        other => panic!("no reader for census:{other}"),
    }
}

/// The record of `graph` with one more assertion of `predicate` on `subject`.
#[expect(
    clippy::unwrap_used,
    reason = "a failed fixture operation is a test failure at the point of use"
)]
fn with_assertion(graph: &Graph, format: Format, subject: &str, predicate: &str) -> String {
    let mut graph = Builder::from_graph(graph);
    graph
        .insert(Triple {
            subject: TermValue::iri(subject),
            predicate: TermValue::iri(predicate),
            object: TermValue::boolean(true),
        })
        .unwrap();
    graph.finish().unwrap().to_text(format).unwrap()
}

/// A node inside a job's extension belongs to the consumer: the Ledger reader
/// accepts any property on it and hands it unchanged to the consumer's
/// validator through the extension graph.
#[expect(
    clippy::expect_used,
    reason = "fixture prerequisites and required observations carry their assertion messages"
)]
fn consumer_content_passes_unchanged(
    graph: &Graph,
    format: Format,
    subject: &str,
    predicates: &[&str],
) {
    for predicate in predicates {
        let edited = with_assertion(graph, format, subject, predicate);
        let ledger = read_ledger(&edited, format)
            .expect("consumer content is outside the engine vocabulary");
        let node = ledger
            .extension("#job/extension")
            .and_then(|extension| extension.get(subject))
            .expect("the extension owns the consumer subject");
        assert!(
            node.values(predicate).next().is_some(),
            "<{subject}> {predicate} reaches the consumer's validator"
        );
    }
}

/// The layout conversion of `kind` converts the prior layout of `text` and
/// refuses it by name once it states `added`.
#[expect(
    clippy::unwrap_used,
    reason = "a failed fixture operation is a test failure at the point of use"
)]
fn prior_layout_converts_and_refuses(
    kind: raf_census::ReportKind,
    text: &str,
    format: Format,
    added: &str,
) {
    use raf_census::{MigrationInput, upgrade_report_form};
    let convert = |text: &str| {
        upgrade_report_form(
            kind,
            MigrationInput {
                path: "prior",
                text,
            },
            format,
        )
    };
    let prior = layout::form3(text, format);
    assert!(
        convert(&prior).is_ok(),
        "{kind:?}: the prior layout converts"
    );
    let edited = with_assertion(
        &Graph::from_text(&prior, format).unwrap(),
        format,
        "",
        added,
    );
    let error = format!("{:?}", convert(&edited).unwrap_err());
    assert!(error.contains("excludeVendoredItems"), "{kind:?}: {error}");
}

/// An optional property added within one report form, absent at its default,
/// is safe only because a reader that predates it refuses a record stating it
/// rather than ignoring it. Every reader at the current form, the ledger,
/// baseline, index, debt and query readers in both formats and the layout
/// conversion, refuses a census-namespace property and a foreign one outside
/// its vocabulary by name, while the same record without it reads. Every node
/// of a class passes through the same validation, so one node of each class
/// that a reader admits takes the injection, once per format, and the classes
/// injected must equal those each reader admits: the shape table rows under
/// the applicability rule the readers validate with, and the Ledger field
/// table. Nodes inside a job's extension are the consumer's and pass to its
/// validator unchanged.
#[test]
#[expect(
    clippy::expect_used,
    clippy::unwrap_used,
    reason = "a failed prerequisite or unexpected observation must fail this test at the point of use"
)]
fn every_report_reader_refuses_a_property_outside_its_vocabulary_by_name() {
    use raf_census::ReportKind;
    let added = format!("{}excludeVendoredItems", vocab::REPORT);
    let foreign = "https://foreign.example/scope";
    let unknown = [(added.as_str(), "excludeVendoredItems"), (foreign, foreign)];
    let mut records = census_vocabulary_reports();
    records.extend(reference_queries());
    records.extend(declared_ledgers());
    let mut per_format = Vec::new();
    for format in [Format::Turtle, Format::NTriples] {
        // One injection per reader and node class, and one layout conversion
        // per report kind: a record repeating a class adds no parse, so the
        // parses grow with the classes and not with the nodes of a record.
        let mut injected = std::collections::BTreeSet::new();
        let mut consumer_nodes = 0;
        let mut upgraded = Vec::new();
        for record in &records {
            let text = Graph::from_text(record, Format::NTriples)
                .unwrap()
                .to_text(format)
                .unwrap();
            let graph = Graph::from_text(&text, format).unwrap();
            let reader = census_class(&graph.get("").expect("a record has a root"))
                .expect("a root has a census class");
            read_record(&reader, &text, format).expect("the valid neighbour reads");
            for (subject, node) in graph.nodes() {
                let class = census_class(&node);
                let consumer = class.as_deref().is_none_or(|class| class == "Extension");
                if reader == "Ledger" && consumer {
                    consumer_content_passes_unchanged(
                        &graph,
                        format,
                        &subject,
                        &[added.as_str(), foreign],
                    );
                    consumer_nodes += 1;
                    continue;
                }
                let class = class.expect("an engine node states its census class");
                if !injected.insert((reader.clone(), class.clone())) {
                    continue;
                }
                for (predicate, name) in unknown {
                    let edited = with_assertion(&graph, format, &subject, predicate);
                    let error = read_record(&reader, &edited, format)
                        .expect_err("a property outside the vocabulary refuses")
                        .to_string();
                    assert!(
                        error.contains(name),
                        "{reader} {class} <{subject}> {predicate}: {error}"
                    );
                }
            }
            let kind = match reader.as_str() {
                "Baseline" => Some(ReportKind::Baseline),
                // A prior layout cannot carry reference observations.
                "Index" if !text.contains("ReferenceSource") => Some(ReportKind::Index),
                "DebtRecord" => Some(ReportKind::Debt),
                "Ledger" => Some(ReportKind::Ledger),
                _ => None,
            };
            if let Some(kind) = kind.filter(|kind| !upgraded.contains(kind)) {
                upgraded.push(kind);
                prior_layout_converts_and_refuses(kind, &text, format, &added);
            }
        }
        assert_eq!(
            consumer_nodes, 2,
            "the extension root and its consumer node"
        );
        assert_eq!(upgraded.len(), 4, "every convertible report kind");
        let expected: std::collections::BTreeSet<_> = reader_classes()
            .into_iter()
            .map(|(reader, class)| (reader.to_owned(), class.to_owned()))
            .collect();
        assert_eq!(
            injected, expected,
            "{format:?}: the injected classes are exactly the classes each reader admits"
        );
        per_format.push(injected);
    }
    assert_eq!(
        per_format[0], per_format[1],
        "both formats inject the same classes"
    );
}
