// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! Canonical RDF through the built binary retains structured domain results.

mod support;
use raf_okf::Location;
use raf_workplan::Gate;
use support::{COPYRIGHT, LICENCE, Repo, rdf::Rdf};

#[expect(
    clippy::unwrap_used,
    reason = "a failed fixture operation is a test failure at the point of use"
)]
fn findings_repo(tag: &str) -> Repo {
    let repo = Repo::synced(tag, true);
    let path = "docs/capabilities/alpha.md";
    let text = repo.read(path);
    let (before, rest) = text.split_once("## Usage\n").unwrap();
    let (_, after) = rest.split_once("## Examples\n").unwrap();
    repo.put(path, &format!("{before}## Usage\n\n## Examples\n{after}"));
    repo.put("docs/architecture/notes.md", "# Notes\n");
    repo.edit(
        "docs/capabilities/gamma.md",
        "description: A description of gamma.",
        "description: A description of gamma, reworded.",
    );
    repo.edit(
        "docs/capabilities/alpha.md",
        "Text for Contract of alpha.",
        "Text for Contract of alpha, see [it](docs/capabilities/missing.md).",
    );
    std::fs::remove_file(repo.root().join("docs/capabilities/index.md")).unwrap();
    repo
}

#[test]
#[expect(
    clippy::panic,
    clippy::unwrap_used,
    reason = "a failed prerequisite or unexpected observation must fail this test at the point of use"
)]
fn check_preserves_every_finding_location_in_both_equivalent_formats() {
    let repo = findings_repo("rdf-check");
    let findings = Gate::workspace(repo.root()).check();
    let turtle = repo.both(&["--format", "turtle", "check"]).expect(1);
    let nt = repo.both(&["--format", "ntriples", "check"]).expect(1);
    let rdf = Rdf::of(&turtle);
    assert_eq!(
        rdf.graph().snapshot().unwrap(),
        Rdf::of(&nt).graph().snapshot().unwrap()
    );
    let rows = rdf.rows("Finding");
    assert_eq!(rows.len(), findings.len());
    let mut seen = [false; 4];
    for (row, finding) in rows.iter().zip(&findings) {
        assert_eq!(row.required("kind"), finding.kind);
        assert_eq!(row.required("file"), finding.file.as_str());
        assert_eq!(row.required("message"), finding.message);
        assert_eq!(row.required("fix"), finding.fix);
        let (section, line, key, which) = match &finding.location {
            Location::Section(v) => (Some(v.as_str()), None, None, 0),
            Location::Line(v) => (None, Some(v.to_string()), None, 1),
            Location::Key(v) => (None, None, Some(v.as_str()), 2),
            Location::Document => (None, None, None, 3),
            _ => panic!("unhandled location"),
        };
        seen[which] = true;
        assert_eq!(row.text("section"), section);
        assert_eq!(row.text("line"), line.as_deref());
        assert_eq!(row.text("key"), key);
    }
    assert_eq!(seen, [true; 4]);
    assert_eq!(repo.both(&["check"]).expect(1).lines().len(), rows.len());
}

#[test]
fn quiet_keeps_findings_and_an_empty_result_is_still_a_canonical_graph() {
    let repo = findings_repo("rdf-quiet");
    for format in ["turtle", "ntriples"] {
        let loud = repo.both(&["--format", format, "check"]).expect(1);
        let quiet = repo.both(&["-q", "--format", format, "check"]).expect(1);
        assert_eq!(quiet.stdout, loud.stdout);
        let status = repo.both(&["-q", "--format", format, "status"]).expect(0);
        assert_eq!(Rdf::of(&status).result_count(), 0);
        assert_eq!(status.stderr, "");
    }
    let clean = Repo::synced("rdf-clean", false);
    let result = clean.both(&["--format", "turtle", "check"]).expect(0);
    assert_eq!(Rdf::of(&result).result_count(), 0);
}

#[test]
fn status_preserves_ordered_capabilities_binding_gaps_and_open_changes() {
    let repo = Repo::synced("rdf-status", true);
    let run = repo.both(&["--format", "turtle", "status"]).expect(0);
    let rdf = Rdf::of(&run);
    let states = rdf.rows("State");
    assert_eq!(
        states
            .iter()
            .map(|s| s.required("state"))
            .collect::<Vec<_>>(),
        ["delivered", "implementing", "designed", "considered"]
    );
    let beta = states[1].children("capability")[0];
    assert_eq!(states[1].number("count"), 1);
    assert_eq!(beta.required("id"), "cap:beta");
    assert_eq!(beta.required("path"), "docs/capabilities/beta.md");
    assert_eq!(beta.children("openChange")[0].required("slug"), "grow");
    let gaps = beta.children("gap");
    assert_eq!(
        gaps.iter().map(|g| g.required("list")).collect::<Vec<_>>(),
        ["code", "tests", "examples"]
    );
    assert_eq!(gaps[0].required("binding"), "demo::missing");
    assert_eq!(
        gaps[0].required("message"),
        "bindings.code `demo::missing` does not resolve"
    );
    assert!(gaps[1].text("binding").is_none());
    assert!(gaps[2].text("binding").is_none());
    for other in [0, 2, 3] {
        assert!(
            states[other].children("capability")[0]
                .children("gap")
                .is_empty()
        );
    }
    let open = rdf.rows("OpenChanges")[0];
    assert_eq!(open.number("count"), 1);
    let change = open.children("change")[0];
    assert_eq!(change.required("id"), "change:grow");
    assert_eq!(change.required("path"), "work/changes/grow.md");
    assert_eq!(
        change
            .children("capability")
            .iter()
            .map(|c| c.required("id"))
            .collect::<Vec<_>>(),
        ["cap:beta", "cap:delta", "cap:gamma"]
    );
}

#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "writes through descriptor-relative publication, which only the Linux target provides"
)]
#[expect(
    clippy::unwrap_used,
    reason = "a failed fixture operation is a test failure at the point of use"
)]
fn preview_preserves_reconciled_text_and_sync_reports_only_actual_rewrites() {
    let repo = Repo::synced("rdf-preview", false);
    let run = repo
        .both(&["--format", "turtle", "docs", "preview", "grow"])
        .expect(0);
    let rdf = Rdf::of(&run);
    let previews = rdf.rows("Preview");
    assert_eq!(previews.len(), 3);
    let delta = previews
        .iter()
        .find(|p| p.required("subject") == "cap:delta")
        .unwrap();
    assert_eq!(delta.required("path"), "docs/capabilities/delta.md");
    assert!(
        delta
            .required("text")
            .contains("Delta reads streams as they arrive.")
    );
    assert!(!delta.required("text").contains("PROPOSED"));
    let repo = Repo::roadmap("rdf-sync", false);
    let args = [
        "--format",
        "turtle",
        "docs",
        "sync",
        "--copyright",
        COPYRIGHT,
        "--licence",
        LICENCE,
    ];
    let first = repo.both_writing(&args).expect(0);
    let rdf = Rdf::of(&first);
    assert_eq!(
        rdf.rows("Rewritten")
            .iter()
            .map(|row| row.required("path"))
            .collect::<Vec<_>>(),
        ["docs/capabilities/alpha.md", "docs/capabilities/index.md"]
    );
    assert_eq!(Rdf::of(&repo.both(&args).expect(0)).result_count(), 0);
    exported_authoring_documents(&repo);
    exported_navigation_index(&repo);
}

#[expect(
    clippy::unwrap_used,
    reason = "a failed fixture operation is a test failure at the point of use"
)]
fn exported_navigation_index(repo: &Repo) {
    use purrdf_rdf::{ParseOptions, parse_dataset_with};
    use raf_okf::Index;
    let path = "docs/capabilities/index.md";
    let iri = "https://EXAMPLE.org/索引/%7e#navigation";
    let generated = repo.read(path);
    let decorated = format!(
        "{generated}\r\n<!-- raf:generated:unicode -->\r\n  café 索引  \r\n<!-- raf:generated:end -->\r\n"
    );
    for text in [&generated, &decorated] {
        repo.put(path, text);
        let expected = Index::parse(text).unwrap();
        for (format, media) in [
            ("turtle", "text/turtle"),
            ("ntriples", "application/n-triples"),
        ] {
            let args = ["--format", format, "docs", "export", path, "--iri", iri];
            let before = repo.snapshot();
            let run = repo.both(&args).expect(0);
            assert_eq!(run.stderr, "");
            let parsed =
                parse_dataset_with(run.stdout.as_bytes(), media, None, &ParseOptions::default())
                    .unwrap();
            let restored = Index::from_dataset(&parsed.dataset, iri).unwrap();
            assert_eq!(restored, expected);
            assert_eq!(restored.render(), *text);
            assert_eq!(repo.both(&args).expect(0).stdout, run.stdout);
            assert_eq!(repo.snapshot(), before);
        }
    }
    for identity in [
        "relative",
        "https://example.org/a b",
        "https://blackcatinformatics.ca/raf/okf/document/index",
    ] {
        let before = repo.snapshot();
        let run = repo
            .both(&[
                "--format", "turtle", "docs", "export", path, "--iri", identity,
            ])
            .expect(2);
        assert_eq!(run.stdout, "");
        assert!(run.stderr.contains(path), "{run:#?}");
        assert_eq!(repo.snapshot(), before);
    }
    let before = repo.snapshot();
    let missing = repo
        .both(&["--format", "turtle", "docs", "export", path])
        .expect(2);
    assert_eq!(missing.stdout, "");
    assert!(missing.stderr.contains("requires --iri"));
    let document = repo
        .both(&[
            "--format",
            "turtle",
            "docs",
            "export",
            DOCUMENTS[0].0,
            "--iri",
            iri,
        ])
        .expect(2);
    assert_eq!(document.stdout, "");
    assert!(
        document
            .stderr
            .contains("only supported for the navigation Index")
    );
    assert_eq!(repo.snapshot(), before);
    repo.put(path, &format!("{generated}\nprose\n"));
    let before = repo.snapshot();
    let invalid = repo
        .both(&["--format", "ntriples", "docs", "export", path, "--iri", iri])
        .expect(2);
    assert_eq!(invalid.stdout, "");
    assert!(invalid.stderr.contains(path));
    assert_eq!(repo.snapshot(), before);
    repo.put(path, &generated);
}

const DOCUMENTS: [(&str, &str); raf_okf::DocType::ALL.len()] = [
    (
        "docs/capabilities/ledger-sync.md",
        include_str!("../../raf-okf/tests/fixtures/capability.md"),
    ),
    (
        "work/changes/ledger-rows.md",
        include_str!("../../raf-okf/tests/fixtures/change.md"),
    ),
    (
        "docs/architecture/row-keys.md",
        include_str!("../../raf-okf/tests/fixtures/architecture.md"),
    ),
    (
        "work/evidence/ledger-sync-bound.md",
        include_str!("../../raf-okf/tests/fixtures/evidence.md"),
    ),
    (
        "work/assessments/ledger-sync-explanation.md",
        include_str!("../../raf-okf/tests/fixtures/assessment.md"),
    ),
    (
        "work/coverage/default.md",
        include_str!("../../raf-okf/tests/fixtures/coverage.md"),
    ),
    (
        "work/debt/default.md",
        include_str!("../../raf-okf/tests/fixtures/debt.md"),
    ),
    (
        "work/reviews/ledger-design.md",
        include_str!("../../raf-okf/tests/fixtures/review.md"),
    ),
];

#[expect(
    clippy::unwrap_used,
    reason = "a failed fixture operation is a test failure at the point of use"
)]
fn exported_authoring_documents(repo: &Repo) {
    use purrdf_rdf::{ParseOptions, parse_dataset_with};
    use raf_okf::Document;
    for (path, text) in DOCUMENTS {
        repo.put(path, text);
        let document = Document::parse(text).unwrap();
        for (format, media) in [
            ("turtle", "text/turtle"),
            ("ntriples", "application/n-triples"),
        ] {
            let args = ["--format", format, "docs", "export", path];
            let before = repo.snapshot();
            let run = repo.both(&args).expect(0);
            assert_eq!(run.stderr, "");
            let parsed =
                parse_dataset_with(run.stdout.as_bytes(), media, None, &ParseOptions::default())
                    .unwrap();
            assert_eq!(
                Document::from_dataset(&parsed.dataset, path).unwrap(),
                document
            );
            assert_eq!(repo.both(&args).expect(0).stdout, run.stdout);
            assert_eq!(repo.snapshot(), before, "{path}: export changed inputs");
        }
    }
    let (path, text) = DOCUMENTS[0];
    repo.put(
        path,
        &text.replace(
            "code: [crates/ledger/src/sync.rs]",
            "code: ['same', \"same\", same]",
        ),
    );
    let expected = Document::parse(&repo.read(path)).unwrap();
    let before = repo.snapshot();
    let run = repo
        .both(&["--format", "ntriples", "docs", "export", path])
        .expect(0);
    let parsed = parse_dataset_with(
        run.stdout.as_bytes(),
        "application/n-triples",
        None,
        &ParseOptions::default(),
    )
    .unwrap();
    assert_eq!(
        Document::from_dataset(&parsed.dataset, path).unwrap(),
        expected
    );
    assert_eq!(repo.snapshot(), before);
}

#[test]
#[expect(
    clippy::unwrap_used,
    reason = "a failed fixture operation is a test failure at the point of use"
)]
fn repository_export_round_trips_declared_documents_and_refuses_bad_input() {
    use std::collections::BTreeMap;
    use std::path::Path;

    use purrdf_rdf::{ParseOptions, parse_dataset_with};
    use raf_okf::Document;
    use raf_source::RelPath;
    use raf_workplan::authoring::repository_from_dataset;

    // Missing source bindings, capabilities and artifacts remain declared.
    let fixture_dir = Path::new(env!("CARGO_TARGET_TMPDIR"));
    let repo = Repo::bare_in(fixture_dir, "repository-export");
    let alpha = "docs/capabilities/alpha.md";
    let beta = "docs/capabilities/beta.md";
    let index = "docs/capabilities/index.md";
    let index_text = "<!-- raf:generated:catalogue -->\r\n  Loaded café 索引  \r\n<!-- raf:generated:end -->\r\n";
    repo.put(index, index_text);
    let records = put_repository_export_records(&repo);
    repo.put(
        alpha,
        &support::capability(
            "alpha",
            "implementing",
            ["[demo::real, demo::missing]", "[]", "[]"],
            "[cap:beta, cap:missing]",
            &[(
                "Contract",
                "\nRecorded café text.  \n<!-- raf:claim evidence=ledger-sync-bound,missing-claim -->\n\nRecorded café text.  \n<!-- raf:claim evidence=ledger-sync-bound -->\n",
            )],
        ),
    );
    repo.put(
        beta,
        &support::capability("beta", "considered", ["[]"; 3], "[]", &[]),
    );
    let expected: BTreeMap<_, _> = [alpha, beta, support::COVERAGE]
        .into_iter()
        .chain(records)
        .map(|path| {
            (
                RelPath::new(path).unwrap(),
                Document::parse(&repo.read(path)).unwrap(),
            )
        })
        .collect();
    let before = repo.snapshot();
    for (format, media) in [
        ("turtle", "text/turtle"),
        ("ntriples", "application/n-triples"),
    ] {
        let args = ["--format", format, "docs", "export", "--repository"];
        let run = repo.both(&args).expect(0);
        assert_eq!(run.stderr, "");
        let parsed =
            parse_dataset_with(run.stdout.as_bytes(), media, None, &ParseOptions::default())
                .unwrap();
        let restored = repository_from_dataset(&parsed.dataset).unwrap();
        assert_eq!(restored.documents, expected);
        assert_eq!(restored.index.unwrap().body().text(), index_text);
        assert_exported_evidence_targets(&parsed.dataset);
        assert_exported_record_inputs(&parsed.dataset);
        assert_exported_claims(&parsed.dataset);

        let root = repo.root().to_str().unwrap();
        let explicit: Vec<_> = ["--root", root].into_iter().chain(args).collect();
        assert_eq!(support::run_both(fixture_dir, &explicit).expect(0), run);
    }
    for (selection, expected) in [
        (&[][..], "--repository"),
        (&[alpha, "--repository"][..], "cannot be used with"),
        (
            &["--repository", "--iri", "https://example.org/repository"][..],
            "cannot be used with",
        ),
    ] {
        let args: Vec<_> = ["--format", "turtle", "docs", "export"]
            .into_iter()
            .chain(selection.iter().copied())
            .collect();
        let run = repo.both(&args).expect(2);
        assert_eq!(run.stdout, "");
        assert!(run.stderr.contains(expected), "{run:#?}");
    }
    assert_eq!(repo.snapshot(), before);

    repo.put(index, "hand-written navigation\n");
    refused_repository_export(&repo, index, "text outside a generated block");

    std::fs::remove_file(repo.root().join(index)).unwrap();
    std::fs::create_dir(repo.root().join(index)).unwrap();
    refused_repository_export(&repo, index, "cannot be read");
    std::fs::remove_dir(repo.root().join(index)).unwrap();
    repo.put(index, index_text);

    repo.put(alpha, "---\ntype: Capability\n");
    refused_repository_export(&repo, alpha, "fence");
}

#[expect(
    clippy::unwrap_used,
    reason = "a failed fixture operation is a test failure at the point of use"
)]
fn assert_exported_claims(dataset: &purrdf_rdf::RdfDataset) {
    use raf_okf::DocType;
    use raf_workplan::evidence::CLAIMS_VOCAB;

    let capability = DocType::Capability.document_iri("cap:alpha").unwrap();
    let subject = dataset.term_id_by_iri(&capability).unwrap();
    let predicate = dataset
        .term_id_by_iri(&format!("{CLAIMS_VOCAB}claimedStatement"))
        .unwrap();
    let statement = dataset
        .term_id_by_literal(
            "Recorded café text.  \n",
            "http://www.w3.org/2001/XMLSchema#string",
            None,
            None,
        )
        .unwrap();
    let quoted = dataset
        .term_id_by_triple(subject, predicate, statement)
        .unwrap();
    let reifiers: Vec<_> = dataset.reifiers().collect();
    assert_eq!(reifiers.len(), 2);
    assert_ne!(reifiers[0].0, reifiers[1].0);
    assert!(reifiers.iter().all(|(_, target)| *target == quoted));
    assert!(
        !dataset
            .quads()
            .any(|row| row.s == subject && row.p == predicate && row.o == statement)
    );
    let missing = DocType::Evidence
        .document_iri("evidence:missing-claim")
        .unwrap();
    let missing = dataset.term_id_by_iri(&missing).unwrap();
    let support = dataset
        .term_id_by_iri(&format!("{CLAIMS_VOCAB}supportedBy"))
        .unwrap();
    assert_eq!(
        dataset
            .annotations()
            .filter(|&(_, predicate, object)| predicate == support && object == missing)
            .count(),
        1
    );
}

fn put_repository_export_records(repo: &Repo) -> [&'static str; 3] {
    let evidence = "work/evidence/ledger-sync-bound.md";
    let assessment = "work/assessments/ledger-sync-explanation.md";
    let review = "work/reviews/ledger-design.md";
    repo.put(
        evidence,
        &include_str!("../../raf-okf/tests/fixtures/evidence.md")
            .replace("for: [cap:ledger-sync]", "for: [cap:missing, cap:alpha]")
            .replace(
                "verdict: pass",
                "  - kind: artifact\n    name: results/missing trace.log\n    digest: 0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef\nverdict: pass",
            ),
    );
    repo.put(
        assessment,
        include_str!("../../raf-okf/tests/fixtures/assessment.md"),
    );
    repo.put(
        review,
        include_str!("../../raf-okf/tests/fixtures/review.md"),
    );
    [evidence, assessment, review]
}

#[expect(
    clippy::unwrap_used,
    reason = "a failed fixture operation is a test failure at the point of use"
)]
fn assert_exported_record_inputs(dataset: &purrdf_rdf::RdfDataset) {
    use raf_okf::DocType;

    const STRING: &str = "http://www.w3.org/2001/XMLSchema#string";
    let digest_predicate = dataset
        .term_id_by_iri("https://blackcatinformatics.ca/raf/workplan/authoring/1#digest")
        .unwrap();
    let name_predicate = dataset
        .term_id_by_iri("https://blackcatinformatics.ca/raf/workplan/authoring/1#name")
        .unwrap();
    for (kind, id, ordinal, name, digest) in [
        (
            DocType::Evidence,
            "evidence:ledger-sync-bound",
            2,
            "results/missing trace.log",
            "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
        ),
        (
            DocType::Assessment,
            "assessment:ledger-sync-explanation",
            1,
            "evidence:ledger-sync-bound",
            "fcde2b2edba56bf408601fb721fe9b5c338d10ee429ea04fae5511b68fbf8fb9",
        ),
        (
            DocType::Review,
            "review:ledger-design",
            0,
            "ledger::sync_rows",
            "2c26b46b68ffc68ff99b453c1d30413413422d706483bfa0f98a5e886266e7ae",
        ),
    ] {
        let owner = kind.document_iri(id).unwrap();
        let local = owner.strip_prefix(raf_okf::DOCUMENT_IRI_BASE).unwrap();
        let occurrence = format!(
            "https://blackcatinformatics.ca/raf/workplan/repository/1/document/{local}/input/{ordinal}"
        );
        let subject = dataset.term_id_by_iri(&occurrence).unwrap();
        for (predicate, value) in [(name_predicate, name), (digest_predicate, digest)] {
            let object = dataset
                .term_id_by_literal(value, STRING, None, None)
                .unwrap();
            assert!(
                dataset
                    .quads()
                    .any(|row| row.s == subject && row.p == predicate && row.o == object),
                "{occurrence} must carry {value}"
            );
        }
    }
}

#[expect(
    clippy::unwrap_used,
    reason = "a failed fixture operation is a test failure at the point of use"
)]
fn assert_exported_evidence_targets(dataset: &purrdf_rdf::RdfDataset) {
    use raf_okf::DocType;

    let owner = DocType::Evidence
        .document_iri("evidence:ledger-sync-bound")
        .unwrap();
    let local = owner.strip_prefix(raf_okf::DOCUMENT_IRI_BASE).unwrap();
    let predicate = dataset
        .term_id_by_iri("https://blackcatinformatics.ca/raf/workplan/authoring/1#target")
        .unwrap();
    for (ordinal, capability) in ["cap:missing", "cap:alpha"].into_iter().enumerate() {
        let occurrence = format!(
            "https://blackcatinformatics.ca/raf/workplan/repository/1/document/{local}/evidence-for/{ordinal}"
        );
        let subject = dataset.term_id_by_iri(&occurrence).unwrap();
        let target = DocType::Capability.document_iri(capability).unwrap();
        let object = dataset.term_id_by_iri(&target).unwrap();
        assert!(
            dataset
                .quads()
                .any(|row| row.s == subject && row.p == predicate && row.o == object)
        );
    }
}

fn refused_repository_export(repo: &Repo, path: &str, reason: &str) {
    let before = repo.snapshot();
    let run = repo
        .both(&["--format", "ntriples", "docs", "export", "--repository"])
        .expect(2);
    assert_eq!(run.stdout, "");
    assert!(
        run.stderr.contains(path) && run.stderr.contains(reason),
        "{run:#?}"
    );
    assert_eq!(repo.snapshot(), before);
}

#[test]
fn failures_have_no_machine_output_and_json_is_rejected_before_root_loading() {
    let repo = Repo::bare("rdf-failure");
    for format in ["turtle", "ntriples"] {
        let before = repo.snapshot();
        let quiet = repo
            .both(&["--quiet", "--format", format, "evidence", "claims", "peak"])
            .expect(2);
        assert_eq!(quiet.stdout, "");
        assert!(quiet.stderr.contains("refuses --quiet"), "{quiet:#?}");
        assert!(!quiet.stderr.contains("cannot open"));
        assert_eq!(repo.snapshot(), before);
        let run = repo.rooted(&["--format", format, "check"]).expect(2);
        assert_eq!(run.stdout, "");
        assert!(run.stderr.starts_with("cargo-raf-workplan: "));
        assert_eq!(
            repo.both(&["--format", format, "frobnicate"])
                .expect(2)
                .stdout,
            ""
        );
    }
    for (format, message) in [
        ("json", "JSON output requires the diagram or review command"),
        ("svg", "SVG output requires the diagram command"),
        ("json-pretty", "invalid value"),
        ("JSON", "invalid value"),
    ] {
        let run = repo.both(&["--format", format, "check"]).expect(2);
        assert_eq!(run.stdout, "");
        assert!(run.stderr.contains(message), "{run:#?}");
        assert!(!run.stderr.contains("cannot open"));
    }
    let run = repo.both(&["--format", "svg", "review", "list"]).expect(2);
    assert_eq!(run.stdout, "");
    assert!(
        run.stderr
            .contains("SVG output requires the diagram command"),
        "{run:#?}"
    );
    assert!(!run.stderr.contains("cannot open"));
    refused_authoring_documents(&repo);
    mdbook_protocol_refuses_reports_before_loading(&repo);
}

fn mdbook_protocol_refuses_reports_before_loading(repo: &Repo) {
    // The explicit root does not exist and this runner supplies no stdin.
    // Renderer probes must still return only their protocol status.
    for (renderer, code) in [("html", 0), ("latex", 1)] {
        let run = repo
            .both(&[
                "--root",
                "missing-root",
                "docs",
                "mdbook",
                "supports",
                renderer,
            ])
            .expect(code);
        assert_eq!(run.stdout, "");
        assert_eq!(run.stderr, "");
    }
    for format in ["turtle", "ntriples"] {
        let run = repo
            .both(&[
                "--root",
                "missing-root",
                "--format",
                format,
                "docs",
                "mdbook",
            ])
            .expect(2);
        assert_eq!(run.stdout, "");
        assert!(run.stderr.contains("uses its JSON protocol"), "{run:#?}");
    }
    let quiet = repo
        .both(&["--root", "missing-root", "--quiet", "docs", "mdbook"])
        .expect(2);
    assert_eq!(quiet.stdout, "");
    assert!(quiet.stderr.contains("refuses --quiet"), "{quiet:#?}");
    let empty = repo
        .both(&["--root", "missing-root", "docs", "mdbook"])
        .expect(2);
    assert_eq!(empty.stdout, "");
    assert!(
        empty.stderr.contains("invalid mdBook request"),
        "{empty:#?}"
    );
    mdbook_preserves_the_book_and_uses_the_shared_view();
}

fn diagram_repo(tag: &str) -> Repo {
    let repo = Repo::synced(tag, false);
    let path = "docs/capabilities/alpha.md";
    repo.edit(
        path,
        "bindings:",
        "diagrams:\n  - name: dependencies\n    kind: capability-dependencies\n    scope: workspace\nbindings:",
    );
    repo.put(
        path,
        &format!(
            "{}\n<!-- raf:generated:diagram-dependencies -->\n<!-- raf:generated:end -->\n",
            repo.read(path)
        ),
    );
    repo
}

#[test]
#[expect(
    clippy::unwrap_used,
    reason = "a failed fixture operation is a test failure at the point of use"
)]
fn static_fragments_preserve_aliases_and_all_bindings_without_compiler_authority() {
    let repo = diagram_repo("static-rustdoc-fragment");
    repo.put(
        "src/lib.rs",
        "//! Crate documentation.\n\
         mod internal { /// API.\n pub fn api() {} }\n\
         #[doc = \"Exported API.\"] pub use internal::api as exported;\n\
         #[doc = \"Second public alias.\"] pub use internal::api as alternative;\n\
         /// Another API.\n pub fn extra() {}\n\
         /// Existing capability API.\n pub fn real() {}\n\
         /// Private API.\n fn private() {}\n\
         /// Hidden API.\n #[doc(hidden)] pub fn hidden() {}\n\
         /// Public nested module.\n pub mod nested {}\n",
    );
    let capability = "docs/capabilities/alpha.md";
    repo.edit(capability, "[demo::real]", "[demo::exported, demo::extra]");
    repo.put("artifact-root/keep.txt", "unrelated documentation");
    let target = repo.root().join("artifact-root");
    let metadata = fragment_metadata(&repo, &target);
    repo.put("metadata.json", &metadata);
    let target_text = target.to_str().unwrap();
    let args = [
        "docs",
        "fragment",
        "--package",
        "demo",
        "--metadata",
        "metadata.json",
        "--target-directory",
        target_text,
        "--view",
        "cap:alpha#dependencies",
        "--module",
        "demo",
        "--capability",
        "cap:alpha",
    ];
    let before = repo.snapshot();
    let accepted = repo.both(&args).expect(0);
    assert!(
        accepted
            .stdout
            .starts_with("<figure><img src=\"data:image/svg+xml;base64,")
    );
    assert!(
        accepted.stdout.contains("fn@crate::exported"),
        "{}",
        accepted.stdout
    );
    assert!(accepted.stdout.contains("fn@crate::extra"));
    assert!(
        accepted
            .stdout
            .contains("imported Cargo package <code>demo</code>, version <code>0.1.0</code>")
    );
    assert!(
        accepted
            .stdout
            .contains("Crate root <code>demo</code>, file <code>src/lib.rs</code>")
    );
    let options =
        raf_workplan::diagram::cargo::CargoDocOptions::new(&["demo"], &[], false, Some(&target))
            .unwrap();
    let selection = raf_workplan::diagram::cargo::read_metadata(
        repo.root(),
        &target,
        &options,
        metadata.as_bytes(),
    )
    .unwrap();
    assert!(
        accepted
            .stdout
            .contains(&selection.metadata_sha256().to_string())
    );
    assert!(
        accepted
            .stderr
            .contains("static source index and imported Cargo metadata")
    );
    assert!(accepted.stderr.contains("not verified"));
    assert!(!accepted.stdout.contains("cargo-raf-workplan:"));
    let mut nested = args;
    nested[11] = "demo::nested";
    let nested_fragment = repo.both(&nested).expect(0);
    assert!(
        nested_fragment
            .stdout
            .contains("Source module <code>demo::nested</code>")
    );
    // A successful static operation needs none of the compiler executables.
    for shape in [support::Shape::Direct, support::Shape::Cargo] {
        let output = support::command(repo.root(), shape, &args)
            .env("PATH", repo.root().join("absent-tools"))
            .env("CARGO", repo.root().join("absent-cargo"))
            .env("RUSTC", repo.root().join("absent-rustc"))
            .env("RUSTDOC", repo.root().join("absent-rustdoc"))
            .output()
            .unwrap();
        assert!(output.status.success(), "{output:?}");
        assert_eq!(output.stdout, accepted.stdout.as_bytes());
    }
    fragment_binding_and_metadata_refusals(&repo, &args, &accepted, &metadata);
    assert_eq!(repo.snapshot(), before);
    assert_eq!(repo.both(&args).expect(0), accepted);
    fragment_carriers_refuse_before_inputs(&repo, &args);
}

#[expect(
    clippy::unwrap_used,
    reason = "a failed fixture operation is a test failure at the point of use"
)]
fn fragment_binding_and_metadata_refusals(
    repo: &Repo,
    args: &[&str],
    accepted: &support::Run,
    metadata: &str,
) {
    let capability = "docs/capabilities/alpha.md";
    for binding in [
        "demo::private",
        "demo::hidden",
        "demo::missing",
        "demo::internal::api",
    ] {
        repo.edit(
            capability,
            "[demo::exported, demo::extra]",
            &format!("[demo::exported, {binding}]"),
        );
        let refused = repo.both(args).expect(2);
        assert!(refused.stdout.is_empty(), "{refused:#?}");
        assert!(refused.stderr.starts_with("cargo-raf-workplan:"));
        repo.edit(
            capability,
            &format!("[demo::exported, {binding}]"),
            "[demo::exported, demo::extra]",
        );
        assert_eq!(&repo.both(args).expect(0), accepted);
    }
    repo.put("other.rs", "//! Different root.\n");
    let source = purrdf_lex::json::write_compact(&purrdf_lex::json::Value::from(
        repo.root().join("src/lib.rs").to_str().unwrap(),
    ));
    let other = purrdf_lex::json::write_compact(&purrdf_lex::json::Value::from(
        repo.root().join("other.rs").to_str().unwrap(),
    ));
    repo.put("metadata.json", &metadata.replace(&source, &other));
    let refused = repo.both(args).expect(2);
    assert_eq!(refused.stdout, "");
    assert!(
        refused.stderr.contains("imported Cargo identity disagrees"),
        "{refused:#?}"
    );
    repo.put("metadata.json", "{malformed");
    let malformed = repo.both(args).expect(2);
    assert_eq!(malformed.stdout, "");
    assert!(malformed.stderr.starts_with("cargo-raf-workplan:"));
    repo.put("metadata.json", metadata);
    std::fs::remove_file(repo.root().join("other.rs")).unwrap();
    assert_eq!(&repo.both(args).expect(0), accepted);
}

#[expect(
    clippy::unwrap_used,
    reason = "a failed fixture operation is a test failure at the point of use"
)]
fn fragment_metadata(repo: &Repo, target: &std::path::Path) -> String {
    use purrdf_lex::json::{Value, write_compact};
    let path = |path: &std::path::Path| write_compact(&Value::from(path.to_str().unwrap()));
    format!(
        "{{\"version\":1,\"workspace_root\":{},\"target_directory\":{},\"workspace_members\":[\"opaque-demo\"],\"packages\":[{{\"id\":\"opaque-demo\",\"name\":\"demo\",\"version\":\"0.1.0\",\"manifest_path\":{},\"source\":null,\"targets\":[{{\"name\":\"demo\",\"kind\":[\"lib\"],\"crate_types\":[\"lib\"],\"src_path\":{},\"doc\":true}}]}}],\"resolve\":{{\"nodes\":[{{\"id\":\"opaque-demo\",\"features\":[]}}]}}}}",
        path(repo.root()),
        path(target),
        path(&repo.root().join("Cargo.toml")),
        path(&repo.root().join("src/lib.rs")),
    )
}

fn fragment_carriers_refuse_before_inputs(repo: &Repo, args: &[&str]) {
    for options in [
        vec!["--quiet"],
        vec!["--format", "turtle"],
        vec!["--format", "ntriples"],
        vec!["--format", "svg"],
        vec!["--format", "json"],
    ] {
        let mut request = vec!["--root", "absent-fragment-root"];
        request.extend(options);
        request.extend_from_slice(args);
        let refused = repo.both(&request).expect(2);
        assert_eq!(refused.stdout, "");
        assert!(
            refused
                .stderr
                .contains("docs fragment emits complete Markdown"),
            "{refused:#?}"
        );
    }
}

#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "writes through descriptor-relative publication, which only the Linux target provides"
)]
#[expect(
    clippy::unwrap_used,
    reason = "a failed fixture operation is a test failure at the point of use"
)]
fn standalone_publication_preserves_host_files_and_refuses_changed_owned_bytes() {
    repository_navigation_publication();
    let repo = diagram_repo("standalone-publication");
    repo.put("published-docs/demo/index.html", "unrelated Rustdoc output");
    let args = [
        "--format",
        "ntriples",
        "docs",
        "build",
        "standalone",
        "--view",
        "cap:alpha#dependencies",
        "--output-dir",
        "published-docs",
    ];
    let result = repo.both(&args).expect(0);
    let rdf = Rdf::of(&result);
    let rows = rdf.rows("DocumentationBuilt");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].required("view"), "cap:alpha#dependencies");
    let directory = std::path::Path::new(rows[0].required("directory"));
    assert!(std::path::Path::new(rows[0].required("entry")).is_file());
    assert_eq!(
        repo.read("published-docs/demo/index.html"),
        "unrelated Rustdoc output"
    );
    let svg = directory.join("dependencies.svg");
    let expected = std::fs::read(&svg).unwrap();
    std::fs::write(&svg, "changed owned bytes").unwrap();
    let before = repo.snapshot();
    let refused = repo.both(&args).expect(2);
    assert_eq!(refused.stdout, "");
    assert!(refused.stderr.contains("changed"), "{refused:#?}");
    assert_eq!(repo.snapshot(), before);
    std::fs::write(&svg, &expected).unwrap();
    repo.both(&args).expect(0);
    std::fs::remove_file(&svg).unwrap();
    repo.both(&args).expect(0);
    assert_eq!(std::fs::read(&svg).unwrap(), expected);
    #[cfg(unix)]
    {
        std::fs::remove_file(&svg).unwrap();
        std::os::unix::fs::symlink(repo.root().join("published-docs/demo/index.html"), &svg)
            .unwrap();
        let before = repo.snapshot();
        let refused = repo.both(&args).expect(2);
        assert_eq!(refused.stdout, "");
        assert_eq!(repo.snapshot(), before);
        std::fs::remove_file(&svg).unwrap();
        std::fs::write(&svg, &expected).unwrap();
        repo.both(&args).expect(0);
    }
    std::fs::write(directory.join("unrelated.txt"), "preserve this file").unwrap();
    let before = repo.snapshot();
    let refused = repo.both(&args).expect(2);
    assert_eq!(refused.stdout, "");
    assert_eq!(repo.snapshot(), before);
    repo.edit(
        "docs/capabilities/alpha.md",
        "name: dependencies",
        "name: revised-dependencies",
    );
    repo.edit(
        "docs/capabilities/alpha.md",
        "diagram-dependencies",
        "diagram-revised-dependencies",
    );
    let mut revised = args;
    revised[6] = "cap:alpha#revised-dependencies";
    let result = repo.both(&revised).expect(0);
    let rdf = Rdf::of(&result);
    let rows = rdf.rows("DocumentationBuilt");
    assert_ne!(rows[0].required("directory"), directory.to_str().unwrap());
    assert_eq!(std::fs::read(&svg).unwrap(), expected);
    assert_eq!(
        std::fs::read_to_string(directory.join("unrelated.txt")).unwrap(),
        "preserve this file"
    );
    assert_eq!(
        repo.read("published-docs/demo/index.html"),
        "unrelated Rustdoc output"
    );
}

#[expect(
    clippy::unwrap_used,
    reason = "a failed fixture operation is a test failure at the point of use"
)]
fn repository_navigation_publication() {
    use raf_workplan::diagram::publication;
    let repo = diagram_repo("repository-linked-cli");
    let path = "docs/capabilities/alpha.md";
    repo.edit(path, "kind: capability-dependencies", "kind: components");
    repo.edit(path, "scope: workspace", "scope: cap:alpha");
    let model = "model:\n  components:\n    - id: source\n      label: Source\n      kind: component\n      responsibility: Expose the source identity\n      bindings:\n        code: [demo::real]\n    - id: contract\n      label: Contract\n      kind: component\n      responsibility: Expose a capability contract\n      bindings:\n        capabilities: [cap:gamma]\n";
    repo.edit(path, "bindings:", &format!("{model}bindings:"));
    repo.put("src/escaped # café.rs", "pub fn real() {}\n");
    repo.put(
        "src/lib.rs",
        "#[path = \"escaped # café.rs\"] mod implementation;\npub use implementation::real;\n",
    );
    for output in ["site # café", "published/nested output"] {
        repo.put(&format!("{output}/host.html"), "unrelated host bytes");
        let args = [
            "--format",
            "ntriples",
            "docs",
            "build",
            "standalone",
            "--view",
            "cap:alpha#dependencies",
            "--output-dir",
            output,
            "--repository-links",
        ];
        let result = repo.both(&args).expect(0);
        let rdf = Rdf::of(&result);
        let rows = rdf.rows("DocumentationBuilt");
        let directory = std::path::Path::new(rows[0].required("directory"));
        let opened = Gate::workspace(repo.root()).open().unwrap();
        assert_eq!(
            publication::publish_repository(
                &opened,
                "cap:alpha#dependencies",
                &repo.root().join(output)
            )
            .unwrap(),
            directory
        );
        let prefix = if output.contains('/') {
            "../../../../"
        } else {
            "../../../"
        };
        let svg = std::fs::read_to_string(directory.join("dependencies.svg")).unwrap();
        assert!(
            svg.contains(&format!("{prefix}src/escaped%20%23%20caf%C3%A9.rs")),
            "{svg}"
        );
        assert!(svg.contains(&format!("{prefix}docs/capabilities/gamma.md")));
        assert!(!svg.contains("#L"));
        let before = repo.snapshot();
        assert_eq!(repo.both(&args).expect(0).stdout, result.stdout);
        assert_eq!(repo.snapshot(), before);
        assert_eq!(
            repo.read(&format!("{output}/host.html")),
            "unrelated host bytes"
        );
    }
    for output in ["missing", "../outside"] {
        let before = repo.snapshot();
        let run = repo
            .both(&[
                "docs",
                "build",
                "standalone",
                "--view",
                "cap:alpha#dependencies",
                "--output-dir",
                output,
                "--repository-links",
            ])
            .expect(2);
        assert_eq!(run.stdout, "");
        assert_eq!(repo.snapshot(), before);
    }
}

#[expect(
    clippy::unwrap_used,
    reason = "a failed fixture operation is a test failure at the point of use"
)]
fn mdbook_preserves_the_book_and_uses_the_shared_view() {
    use purrdf_lex::json::{self, Object, Value};
    let repo = diagram_repo("mdbook-shared-view");
    let opened = Gate::workspace(repo.root()).open().unwrap();
    let bundle = opened
        .workplan()
        .named_diagram("cap:alpha#dependencies")
        .unwrap();
    let fragment = raf_workplan::diagram::documentation::static_fragment(&bundle).unwrap();
    let reference = "{{#workplan-diagram cap:alpha#dependencies}}";
    let indented = format!("    {reference}");
    let literal = format!(
        "```text\n{reference}\n```\n\n\
         ~~~text\n{reference}\n~~~\n\n\
         {indented}\n\n\
         `{reference}`\n\n\
         `open\n{reference}\nclose`\n\n\
         <div>\n{reference}\n</div>\n\n\
         literal <span title=\"{reference}\">example</span> text\n\n\
         <!--\n{reference}\n-->\n\n"
    );
    let chapter = Object::new()
        .with("name", "Nested page")
        .with("path", "nested/page.md")
        .with("source_path", "nested/page.md")
        .with("sub_items", Vec::<Value>::new())
        .with(
            "content",
            format!("{literal}[label]: target\n{{{{#workplan-diagram cap:alpha#dependencies}}}}\n\n# After\n"),
        );
    let mut expected = Value::from(
        Object::new()
            .with(
                "items",
                vec![
                    Value::from("Separator"),
                    Value::from(Object::new().with("PartTitle", "General")),
                    Value::from(Object::new().with("Chapter", chapter)),
                ],
            )
            .with("opaque_metadata", "preserve this field"),
    );
    let context = Value::from(
        Object::new()
            .with("renderer", "html")
            .with("root", "not-the-source-authority"),
    );
    let request = json::write_compact(&Value::from(vec![context, expected.clone()]));
    repo.put("book-request.json", &request);
    let input = repo.root().join("book-request.json");
    let before = repo.snapshot();
    let result = support::run_both_with_stdin(repo.root(), &["docs", "mdbook"], &input).expect(0);
    let chapter = expected.get_mut("items").unwrap().as_array_mut().unwrap()[2]
        .get_mut("Chapter")
        .unwrap();
    *chapter.get_mut("content").unwrap() =
        Value::from(format!("{literal}[label]: target\n{fragment}\n# After\n"));
    assert_eq!(json::read(&result.stdout).unwrap(), expected);
    assert_eq!(repo.snapshot(), before);
    for (request, reason) in [
        (format!("{request} null"), "invalid mdBook request"),
        (
            request.replace("cap:alpha#dependencies", "cap:alpha#missing"),
            "no declared diagram",
        ),
        (
            json::write_compact(&book_request(vec![book_chapter(
                "\n".repeat(raf_okf::MAX_TEXT_BYTES),
                Vec::new(),
            )])),
            "auxiliary bytes",
        ),
        (
            json::write_compact(&book_request(vec![book_chapter(
                format!("[label]: target \"{reference}\"\n"),
                Vec::new(),
            )])),
            "top-level prose paragraph",
        ),
    ] {
        repo.put("book-request.json", &request);
        let refused =
            support::run_both_with_stdin(repo.root(), &["docs", "mdbook"], &input).expect(2);
        assert_eq!(refused.stdout, "");
        assert!(refused.stderr.contains(reason), "{refused:#?}");
    }
    mdbook_request_limits(&opened.workplan());
    mdbook_native_limits(&opened.workplan());
    mdbook_output_limit(opened.workspace());
}

/// Native model storage and work refuse atomically while retaining the cause.
#[expect(
    clippy::expect_used,
    clippy::unwrap_used,
    reason = "a failed prerequisite or unexpected observation must fail this test at the point of use"
)]
fn mdbook_native_limits(plan: &raf_workplan::Workplan<'_>) {
    use raf_workplan::diagram::book::preprocess;
    let unmatched_code_runs = |count| {
        let mut source = String::from("prose ");
        for length in 1..=count {
            source.push_str(&"`".repeat(length));
            source.push('x');
        }
        source
    };
    for (resource, valid, invalid) in [
        (
            "auxiliary bytes",
            "\n".repeat(4096),
            "\n".repeat(raf_okf::MAX_TEXT_BYTES),
        ),
        ("work", unmatched_code_runs(128), unmatched_code_runs(1024)),
    ] {
        preprocess(plan, book_request(vec![book_chapter(valid, Vec::new())])).unwrap();
        let error =
            preprocess(plan, book_request(vec![book_chapter(invalid, Vec::new())])).unwrap_err();
        let cause = std::error::Error::source(&error).expect("the native refusal is retained");
        assert!(cause.to_string().contains(resource), "{resource}: {cause}");
    }
    // Inline opener and link-part admission follows the source bound, rather
    // than the body-authoring profile's smaller limits.
    for source in ["[".repeat(65), format!("[link]({})", "x".repeat(4097))] {
        preprocess(plan, book_request(vec![book_chapter(source, Vec::new())])).unwrap();
    }
}

fn book_chapter(
    content: String,
    children: Vec<purrdf_lex::json::Value>,
) -> purrdf_lex::json::Value {
    use purrdf_lex::json::{Object, Value};
    Value::from(
        Object::new().with(
            "Chapter",
            Object::new()
                .with("content", content)
                .with("sub_items", children),
        ),
    )
}

fn book_request(sections: Vec<purrdf_lex::json::Value>) -> purrdf_lex::json::Value {
    use purrdf_lex::json::{Object, Value};
    Value::from(vec![
        Value::from(Object::new().with("renderer", "html")),
        Value::from(Object::new().with("items", sections)),
    ])
}

#[expect(
    clippy::unwrap_used,
    reason = "a failed fixture operation is a test failure at the point of use"
)]
fn book_boundary(
    plan: &raf_workplan::Workplan<'_>,
    valid: purrdf_lex::json::Value,
    invalid: purrdf_lex::json::Value,
    reason: &str,
) {
    use raf_workplan::diagram::book::preprocess;
    preprocess(plan, valid).unwrap();
    let error = preprocess(plan, invalid).unwrap_err().to_string();
    assert!(error.contains(reason), "{reason}: {error}");
}

fn mdbook_request_limits(plan: &raf_workplan::Workplan<'_>) {
    let chapters = |count: usize, text: &str| {
        book_request(
            (0..count)
                .map(|_| book_chapter(text.to_owned(), Vec::new()))
                .collect(),
        )
    };
    let nested = |levels: usize| {
        let mut children = Vec::new();
        for _ in 0..levels {
            children = vec![book_chapter(String::new(), children)];
        }
        book_request(children)
    };
    let mebibyte = "x".repeat(raf_okf::MAX_TEXT_BYTES);
    book_boundary(
        plan,
        chapters(1, &mebibyte),
        chapters(1, &format!("{mebibyte}x")),
        "chapter source exceeds 1 MiB",
    );
    let mut excess_source = (0..16)
        .map(|_| book_chapter(mebibyte.clone(), Vec::new()))
        .collect::<Vec<_>>();
    excess_source.push(book_chapter("x".into(), Vec::new()));
    book_boundary(
        plan,
        chapters(16, &mebibyte),
        book_request(excess_source),
        "book source exceeds 16 MiB",
    );
    book_boundary(
        plan,
        chapters(4096, ""),
        chapters(4097, ""),
        "book exceeds 4096 chapters",
    );
    book_boundary(
        plan,
        nested(64),
        nested(65),
        "chapter nesting exceeds 64 levels",
    );
    book_boundary(
        plan,
        chapters(1, &format!("{}text", "> ".repeat(63))),
        chapters(1, &format!("{}text", "> ".repeat(64))),
        "Markdown nesting exceeds 64 containers",
    );
    let reference = "{{#workplan-diagram cap:alpha#dependencies}}\n\n";
    book_boundary(
        plan,
        chapters(1, &reference.repeat(256)),
        chapters(1, &reference.repeat(257)),
        "book exceeds 256 diagram references",
    );
}

#[expect(
    clippy::unwrap_used,
    reason = "a failed fixture operation is a test failure at the point of use"
)]
fn mdbook_output_limit(source: &raf_source::Workspace) {
    use raf_source::MemoryTree;
    use raf_workplan::{Workplan, diagram::documentation::static_fragment};
    // A real larger semantic view reaches the output bound before the separate
    // source and reference bounds; no private accounting state is constructed.
    let docs = (0..128).map(|index| {
        let slug = format!("node-{index}");
        let mut text = support::capability(&slug, "considered", ["[]"; 3], "[]", &[]);
        if index == 0 {
            text = text.replacen(
                "bindings:",
                "diagrams:\n  - name: dependencies\n    kind: capability-dependencies\n    scope: workspace\nbindings:",
                1,
            );
        }
        (format!("docs/capabilities/{slug}.md"), text)
    });
    let tree = MemoryTree::try_from_iter(docs).unwrap();
    let plan = Workplan::load(&tree, source);
    let bundle = plan.named_diagram("cap:node-0#dependencies").unwrap();
    let fragment = static_fragment(&bundle).unwrap();
    let count = 64 * 1024 * 1024 / (fragment.len() + 1);
    assert!(
        (1..256).contains(&count),
        "fragment bytes: {}",
        fragment.len()
    );
    let reference = "{{#workplan-diagram cap:node-0#dependencies}}\n\n";
    let request = |count| book_request(vec![book_chapter(reference.repeat(count), Vec::new())]);
    book_boundary(
        &plan,
        request(count),
        request(count + 1),
        "transformed book content exceeds 64 MiB",
    );
}

#[expect(
    clippy::unwrap_used,
    reason = "a failed fixture operation is a test failure at the point of use"
)]
fn refused_authoring_documents(repo: &Repo) {
    let (path, valid) = DOCUMENTS[2];
    for (selected, text, expected) in [
        ("docs/architecture/missing.md", None, "missing.md"),
        ("docs/capabilities/index.md", None, "navigation Index"),
        ("../outside.md", None, "outside"),
        ("/outside.md", None, "absolute"),
        (path, Some("not frontmatter".into()), "fence line"),
        (
            path,
            Some(valid.replace("id: arch:row-keys", "id: arch:wrong")),
            "id",
        ),
        (
            path,
            Some("x".repeat(raf_okf::MAX_TEXT_BYTES + 1)),
            "1048576",
        ),
        (
            path,
            Some("x".repeat(raf_okf::MAX_TEXT_BYTES + 2)),
            "1048577",
        ),
    ] {
        if let Some(text) = text {
            repo.put(selected, &text);
        }
        let before = repo.snapshot();
        let run = repo
            .both(&["--format", "ntriples", "docs", "export", selected])
            .expect(2);
        assert_eq!(run.stdout, "");
        assert!(run.stderr.contains(expected), "{selected}: {run:#?}");
        assert_eq!(
            repo.snapshot(),
            before,
            "{selected}: refusal changed inputs"
        );
    }
    let (cap, text) = DOCUMENTS[0];
    let many = format!("code: [{}x]", "x, ".repeat(65_536));
    repo.put(
        cap,
        &text.replace("code: [crates/ledger/src/sync.rs]", &many),
    );
    let before = repo.snapshot();
    let run = repo
        .both(&["--format", "turtle", "docs", "export", cap])
        .expect(2);
    assert_eq!(run.stdout, "");
    assert!(run.stderr.contains("131072 structural nodes"), "{run:#?}");
    assert_eq!(repo.snapshot(), before);
    repo.put(path, valid);
    let before = repo.snapshot();
    repo.both(&["--format", "ntriples", "docs", "export", path])
        .expect(0);
    assert_eq!(repo.snapshot(), before);
    #[cfg(unix)]
    {
        let outside = support::Scratch::new("export-outside");
        let file = outside.path().join("escape.md");
        std::fs::write(&file, valid.replace("arch:row-keys", "arch:escape")).unwrap();
        std::os::unix::fs::symlink(&file, repo.root().join("docs/architecture/escape.md")).unwrap();
        let before = repo.snapshot();
        let outside_before = std::fs::read(&file).unwrap();
        let run = repo
            .both(&[
                "--format",
                "ntriples",
                "docs",
                "export",
                "docs/architecture/escape.md",
            ])
            .expect(2);
        assert_eq!(run.stdout, "");
        assert!(run.stderr.contains("outside"), "{run:#?}");
        assert_eq!(repo.snapshot(), before);
        assert_eq!(std::fs::read(&file).unwrap(), outside_before);
    }
}
