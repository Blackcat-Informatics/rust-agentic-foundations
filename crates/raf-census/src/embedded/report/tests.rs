// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! Inert source and RDF evidence fixtures. Neither imports nor reports grant execution.

use super::*;
mod fixture;
use crate::embedded::{analysis::Origin, pairing, policy, workspace};
use fixture::{
    accepts, assertion, boolean, class, count, digest, number, one, owner_key, property, put,
    reference, region_key, roundtrip, text, witness_key,
};
pub(in crate::embedded) use fixture::{graph, key};
use raf_rdf::{Builder, Graph, TermValue as Term};
use raf_source::{MemoryTree, Workspace};

const CORE: &str = "let x = input + 1; let y = x * 3; sink(y, x, input, 7);";
const WORK_BUDGET: usize = 100_000_000;
const RENAMED: &str =
    "let renamed = other + 1; let result = renamed * 3; sink(result, renamed, other, 7);";

#[cfg_attr(
    test,
    expect(
        clippy::unwrap_used,
        reason = "a failed fixture operation is a test failure at the point of use"
    )
)]
fn load(reverse: bool) -> Workspace {
    let small = format!("fn small(input:i32) {{ {CORE} }}");
    let large = format!("fn large(other:i32) {{ prefix(); {RENAMED} tail(); }}");
    let mut files = [
        (
            "Cargo.toml",
            "[package]\nname=\"fixture\"\nversion=\"0.1.0\"\nedition=\"2024\"\n",
        ),
        (
            "src/lib.rs",
            "#![no_implicit_prelude]\nmod small; mod large;",
        ),
        (
            "src/main.rs",
            "#![no_implicit_prelude]\nmod small; mod large; fn main() {}",
        ),
        ("src/small.rs", small.as_str()),
        ("src/large.rs", large.as_str()),
    ];
    if reverse {
        files.reverse();
    }
    let tree: MemoryTree = files.into_iter().collect();
    Workspace::load(&tree, &["."]).unwrap()
}

#[cfg_attr(
    test,
    expect(
        clippy::unwrap_used,
        reason = "a failed fixture operation is a test failure at the point of use"
    )
)]
fn analyze(workspace: &Workspace, reverse: bool) -> pairing::Matches<'_> {
    let mut analysis = workspace::collect(workspace, WORK_BUDGET, 10_000_000).unwrap();
    if reverse {
        analysis.functions.reverse();
        for function in &mut analysis.functions {
            if let Origin::Source { owners, .. } = &mut function.origin {
                owners.reverse();
            }
        }
    }
    pairing::find(analysis, policy::Limits::default()).unwrap()
}

#[test]
#[cfg_attr(
    test,
    expect(
        clippy::string_slice,
        clippy::unwrap_used,
        reason = "a failed prerequisite or unexpected observation must fail this test at the point of use"
    )
)]
fn canonical_reports_keep_actual_spans_and_all_owners_under_source_and_collection_reordering() {
    let mut expected = None;
    for reverse in [false, true] {
        let workspace = load(reverse);
        let matches = analyze(&workspace, reverse);
        assert!(!matches.witnesses.is_empty());
        let graph = graph(&matches);
        let root = graph.get("").unwrap();
        assert!(
            root.values(&property("candidate")).count()
                >= root.values(&property("witness")).count()
        );
        let mut checked = false;
        for value in root.values(&property("witness")) {
            let witness = graph.get(value.iri().unwrap()).unwrap();
            let mut fragments = Vec::new();
            for endpoint in ["left", "right"] {
                let region = graph.get(reference(witness, endpoint).unwrap()).unwrap();
                let function = graph.get(reference(region, "function").unwrap()).unwrap();
                assert_eq!(function.values(&property("owner")).count(), 2);
                assert_eq!(count(function, "edition").unwrap(), 2024);
                assert!(boolean(function, "noImplicitPrelude").unwrap());
                let source = graph.get(reference(function, "source").unwrap()).unwrap();
                assert_eq!(count(source, "sourceAuthority").unwrap(), 0);
                let path = raf_source::RelPath::new(text(source, "file").unwrap()).unwrap();
                let original = workspace.file(&path).unwrap();
                assert_eq!(
                    digest(source, "sourceDigest").unwrap(),
                    purrdf_hash::hex::Lower(
                        purrdf_hash::blake3::hash(original.text.as_bytes()).as_bytes()
                    )
                    .to_string()
                );
                fragments.push(
                    &original.text
                        [count(region, "startByte").unwrap()..count(region, "endByte").unwrap()],
                );
            }
            checked |= fragments.contains(&CORE) && fragments.contains(&RENAMED);
        }
        assert!(
            checked,
            "report endpoints must resolve to the actual helper regions"
        );
        let texts = [raf_rdf::Format::Turtle, raf_rdf::Format::NTriples].map(|format| {
            let text = graph.to_text(format).unwrap();
            assert_eq!(roundtrip(&text, format).unwrap(), text);
            text
        });
        if let Some(expected) = &expected {
            assert_eq!(&texts, expected);
        } else {
            expected = Some(texts);
        }
    }
    for source in ["", "fn empty() {}"] {
        let tree = MemoryTree::from([
            (
                "Cargo.toml",
                "[package]\nname=\"fixture\"\nversion=\"0.1.0\"\nedition=\"2024\"\n",
            ),
            ("src/lib.rs", source),
        ]);
        let workspace = Workspace::load(&tree, &["."]).unwrap();
        let matches = analyze(&workspace, false);
        let graph = graph(&matches);
        let root = graph.get("").unwrap();
        assert_eq!(root.values(&property("candidate")).count(), 0);
        assert_eq!(root.values(&property("witness")).count(), 0);
        assert!(accepts(&graph));
    }
    let workspace = load(false);
    fixture::exhausted_report(&analyze(&workspace, false), WORK_BUDGET);
}

#[cfg_attr(
    test,
    expect(
        clippy::unwrap_used,
        reason = "a failed fixture operation is a test failure at the point of use"
    )
)]
fn replace(builder: &mut Builder, graph: &Graph, id: &str, field: &str, value: Term) {
    let before = one(graph.get(id).unwrap(), field).unwrap().to_owned();
    assert!(builder.remove(assertion(id, field, before)).unwrap());
    put(builder, id, field, value).unwrap();
}

#[test]
#[cfg_attr(
    test,
    expect(
        clippy::panic,
        clippy::unwrap_used,
        reason = "a failed prerequisite or unexpected observation must fail this test at the point of use"
    )
)]
fn imported_claims_refuse_unknown_profiles_impossible_ranges_and_invalid_support_beside_valid_evidence()
 {
    let workspace = load(false);
    let matches = analyze(&workspace, false);
    let graph = graph(&matches);
    // The account of the run is the only bound on the size of an import.
    let canonical = graph.to_text(raf_rdf::Format::Turtle).unwrap();
    let meter = Meter::new(canonical.len(), 10_000_000);
    Claims::from_text(
        &canonical,
        raf_rdf::Format::Turtle,
        &meter,
        &crate::embedded::derives::NONE,
        |outcome| {
            let Err(cause) = outcome else {
                panic!("an import must refuse beyond its account")
            };
            assert!(cause.refusal().is_some(), "{cause}");
        },
    );
    let witness = reference(graph.get("").unwrap(), "witness").unwrap();
    let left = reference(graph.get(witness).unwrap(), "left").unwrap();
    let candidate = reference(graph.get(witness).unwrap(), "candidate").unwrap();
    for refusal in [
        "unknown-property",
        "profile",
        "line",
        "reversed-atoms",
        "partial-alignment",
        "seed-range",
        "candidate-only",
        "authority",
    ] {
        let mut builder = Builder::from_graph(&graph);
        match refusal {
            "unknown-property" => {
                put(&mut builder, "", "runConsumer", Term::boolean(true)).unwrap();
            }
            "profile" => replace(
                &mut builder,
                &graph,
                "",
                "matchingProfile",
                Term::simple_literal("unknown"),
            ),
            "line" => replace(&mut builder, &graph, left, "firstLine", number(0)),
            "reversed-atoms" => replace(&mut builder, &graph, left, "atomEnd", number(0)),
            "partial-alignment" => {
                let before = one(graph.get(candidate).unwrap(), "alignmentRight")
                    .unwrap()
                    .to_owned();
                assert!(
                    builder
                        .remove(assertion(candidate, "alignmentRight", before))
                        .unwrap()
                );
            }
            "seed-range" => replace(
                &mut builder,
                &graph,
                candidate,
                "leftAtom",
                number(usize::MAX),
            ),
            "candidate-only" => {
                for field in ["alignmentLeft", "alignmentRight", "alignmentLength"] {
                    let before = one(graph.get(candidate).unwrap(), field)
                        .unwrap()
                        .to_owned();
                    assert!(builder.remove(assertion(candidate, field, before)).unwrap());
                }
            }
            "authority" => {
                let function = reference(graph.get(left).unwrap(), "function").unwrap();
                let source = reference(graph.get(function).unwrap(), "source").unwrap();
                replace(&mut builder, &graph, source, "sourceAuthority", number(7));
            }
            _ => unreachable!(),
        }
        assert!(!accepts(&builder.finish().unwrap()), "{refusal}");
        assert!(accepts(&graph));
    }
}

/// INVARIANT: two aligned claims about one run would both support its witness, so an import
/// refuses them, beside a second claim without an alignment.
#[test]
#[cfg_attr(
    test,
    expect(
        clippy::unwrap_used,
        reason = "a failed prerequisite must fail this test at the point of use"
    )
)]
fn alignments_that_share_atoms_at_one_offset_refuse_beside_an_unaligned_candidate() {
    let workspace = load(false);
    let matches = analyze(&workspace, false);
    let graph = graph(&matches);
    let witness = reference(graph.get("").unwrap(), "witness").unwrap();
    let candidate = reference(graph.get(witness).unwrap(), "candidate").unwrap();
    for (aligned, accepted) in [(true, false), (false, true)] {
        let node = graph.get(candidate).unwrap();
        let functions =
            ["leftFunction", "rightFunction"].map(|field| reference(node, field).unwrap());
        let start = count(node, "alignmentLeft").unwrap();
        let step = usize::from(count(node, "leftAtom").unwrap() == start);
        let atoms = [start, count(node, "alignmentRight").unwrap()].map(|atom| atom + step);
        let digest = text(node, "seedDigest").unwrap();
        let id = key(
            "candidate",
            &[
                functions[0].to_owned(),
                functions[1].to_owned(),
                atoms[0].to_string(),
                atoms[1].to_string(),
                digest.to_owned(),
            ],
        );
        let mut builder = Builder::from_graph(&graph);
        for triple in graph.assertions() {
            if triple.subject.as_iri() != Some(candidate) {
                continue;
            }
            let predicate = triple.predicate.as_iri().unwrap();
            let object = match predicate.rsplit('#').next().unwrap() {
                "leftAtom" => number(atoms[0]),
                "rightAtom" => number(atoms[1]),
                field if field.starts_with("alignment") && !aligned => continue,
                _ => triple.object,
            };
            builder
                .insert(raf_rdf::Triple {
                    subject: Term::iri(&id),
                    predicate: triple.predicate,
                    object,
                })
                .unwrap();
        }
        put(&mut builder, "", "candidate", Term::iri(&id)).unwrap();
        assert_eq!(accepts(&builder.finish().unwrap()), accepted, "{aligned}");
    }
}

/// INVARIANT: a report states each function's unproved places and the total of each reason,
/// and an import refuses totals that differ. A report without such names has neither.
#[test]
#[cfg_attr(
    test,
    expect(
        clippy::unwrap_used,
        reason = "a failed fixture operation is a test failure at the point of use"
    )
)]
fn unproved_places_are_stated_for_each_function_and_reason_and_differing_totals_refuse() {
    let clean = load(false);
    let report = graph(&analyze(&clean, false));
    let root = report.get("").unwrap();
    assert_eq!(root.values(&property("unprovedReason")).count(), 0);
    assert_eq!(root.values(&property("leftOut")).count(), 0);

    // The glob leaves `sink` and `n` open in `open`, and the macro leaves `n` open in `made`.
    let tree = MemoryTree::from([
        (
            "Cargo.toml",
            "[package]\nname=\"fixture\"\nversion=\"0.1.0\"\nedition=\"2024\"\n",
        ),
        (
            "src/lib.rs",
            "use a::*; fn open(n: u8) { sink(n) } mod inner { fn made(n: u8) { make!(); n; } fn proved(n: u8) { n; } }",
        ),
    ]);
    let workspace = Workspace::load(&tree, &["."]).unwrap();
    let report = graph(&analyze(&workspace, false));
    let root = report.get("").unwrap();
    let mut functions = root
        .values(&property("function"))
        .map(|function| {
            let function = report.get(function.iri().unwrap()).unwrap();
            count(function, "unprovedPlaces").unwrap_or(0)
        })
        .collect::<Vec<_>>();
    functions.sort_unstable();
    assert_eq!(functions, [0, 1, 2]);
    let mut reasons = root
        .values(&property("unprovedReason"))
        .map(|reason| {
            let reason = report.get(reason.iri().unwrap()).unwrap();
            (
                count(reason, "placeCount").unwrap(),
                text(reason, "reason").unwrap(),
            )
        })
        .collect::<Vec<_>>();
    reasons.sort_unstable();
    assert_eq!(
        reasons,
        [
            (1, "an unexpanded block macro may introduce lexical values"),
            (2, "an unresolved glob may introduce values"),
        ]
    );
    assert!(accepts(&report));
    let reason = root
        .values(&property("unprovedReason"))
        .next()
        .and_then(raf_rdf::Value::iri)
        .unwrap();
    for changed in [0, 9] {
        let mut builder = Builder::from_graph(&report);
        replace(&mut builder, &report, reason, "placeCount", number(changed));
        assert!(!accepts(&builder.finish().unwrap()), "{changed}");
    }
}

/// INVARIANT: a report states its configuration, what it supposes about the dependencies that
/// are not loaded, and each file, item and part of a function that the configuration leaves out.
/// An import refuses another configuration or assumption, and a range that differs from the name
/// of its node.
#[test]
#[expect(
    clippy::unwrap_used,
    reason = "fixture loading and collection must succeed"
)]
fn a_report_states_the_configuration_and_the_places_that_it_leaves_out() {
    let root_text = "#[cfg(any())] mod gone; fn kept() { #[cfg(windows)] let n = 1; }";
    let tree = MemoryTree::from([
        (
            "Cargo.toml",
            "[package]\nname=\"fixture\"\nversion=\"0.1.0\"\nedition=\"2024\"\n",
        ),
        ("src/lib.rs", root_text),
        ("src/gone.rs", "fn gone() {}"),
    ]);
    let workspace = Workspace::load(&tree, &["."]).unwrap();
    let report = graph(&analyze(&workspace, false));
    let root = report.get("").unwrap();
    assert_eq!(
        text(root, "configuration").unwrap(),
        "x86_64-unknown-linux-gnu: test, unix, target_os = \"linux\", target_family = \"unix\", \
         target_arch = \"x86_64\", target_endian = \"little\", target_pointer_width = \"64\""
    );
    assert_eq!(
        text(root, "assumption").unwrap(),
        "no dependency outside the loaded source has a library named core, std or rustfmt"
    );
    let removed = root
        .values(&property("leftOut"))
        .map(|place| place.iri().unwrap())
        .collect::<Vec<_>>();
    let mut ranges = removed
        .iter()
        .map(|place| {
            let place = report.get(place).unwrap();
            (
                count(place, "startByte").unwrap(),
                count(place, "endByte").unwrap(),
            )
        })
        .collect::<Vec<_>>();
    ranges.sort_unstable();
    let statement = root_text.find("#[cfg(windows)]").unwrap();
    assert_eq!(ranges, [(0, 12), (0, 23), (statement, root_text.len() - 2)]);
    assert!(accepts(&report));
    let mut builder = Builder::from_graph(&report);
    replace(&mut builder, &report, removed[0], "endByte", number(1));
    assert!(!accepts(&builder.finish().unwrap()));
    for (field, other) in [
        ("configuration", "x86_64-unknown-linux-gnu: unix"),
        ("assumption", "none"),
    ] {
        let mut builder = Builder::from_graph(&report);
        replace(
            &mut builder,
            &report,
            "",
            field,
            Term::simple_literal(other),
        );
        assert!(!accepts(&builder.finish().unwrap()), "{field}");
    }
}

#[cfg_attr(
    test,
    expect(
        clippy::unwrap_used,
        reason = "a failed fixture operation is a test failure at the point of use"
    )
)]
fn rename_nodes(graph: &Graph, names: &std::collections::BTreeMap<String, String>) -> Graph {
    let mut builder = Builder::new();
    for mut triple in graph.assertions() {
        if let Some(name) = triple.subject.as_iri().and_then(|id| names.get(id)) {
            triple.subject = Term::iri(name);
        }
        if let Some(name) = triple.object.as_iri().and_then(|id| names.get(id)) {
            triple.object = Term::iri(name);
        }
        builder.insert(triple).unwrap();
    }
    builder.finish().unwrap()
}

// Consistently re-name fixture records after changing their claimed facts.
// These cases must reach semantic refusal, rather than fail on stale node IDs.
#[cfg_attr(
    test,
    expect(
        clippy::unwrap_used,
        reason = "a failed fixture operation is a test failure at the point of use"
    )
)]
fn remint(graph: &Graph, kind: &str) -> Graph {
    let names = graph
        .nodes()
        .filter_map(|(id, node)| {
            if class(node).unwrap() != kind {
                return None;
            }
            let name = match kind {
                "Owner" => owner_key(reference(node, "function").unwrap(), node).unwrap(),
                "Region" => region_key(
                    reference(node, "function").unwrap(),
                    count(node, "startByte").unwrap(),
                    count(node, "endByte").unwrap(),
                    count(node, "atomStart").unwrap(),
                    count(node, "atomEnd").unwrap(),
                ),
                "Witness" => witness_key(
                    reference(node, "left").unwrap(),
                    reference(node, "right").unwrap(),
                    digest(node, "digest").unwrap(),
                ),
                _ => unreachable!(),
            };
            Some((id, name))
        })
        .collect();
    rename_nodes(graph, &names)
}

#[test]
#[cfg_attr(
    test,
    expect(
        clippy::unwrap_used,
        reason = "a failed fixture operation is a test failure at the point of use"
    )
)]
fn reminted_claims_cannot_alias_native_paths_exceed_the_source_or_bypass_the_match_floor() {
    let workspace = load(false);
    let matches = analyze(&workspace, false);
    let graph = graph(&matches);
    let witness = reference(graph.get("").unwrap(), "witness").unwrap();
    let left = reference(graph.get(witness).unwrap(), "left").unwrap();
    let right = reference(graph.get(witness).unwrap(), "right").unwrap();
    let function = graph
        .get(reference(graph.get(left).unwrap(), "function").unwrap())
        .unwrap();
    let owner = function
        .values(&property("owner"))
        .next()
        .unwrap()
        .iri()
        .unwrap();
    let mut accepted = Vec::new();
    for refusal in [
        "manifest-path",
        "target-root-path",
        "owner-range",
        "short-witness",
    ] {
        let mut builder = Builder::from_graph(&graph);
        match refusal {
            "manifest-path" => replace(
                &mut builder,
                &graph,
                owner,
                "manifest",
                Term::simple_literal("./Cargo.toml"),
            ),
            "target-root-path" => replace(
                &mut builder,
                &graph,
                owner,
                "targetRoot",
                Term::simple_literal("src//lib.rs"),
            ),
            "owner-range" => replace(
                &mut builder,
                &graph,
                owner,
                "itemEndByte",
                number(usize::MAX),
            ),
            "short-witness" => {
                for endpoint in [left, right] {
                    let start = count(graph.get(endpoint).unwrap(), "atomStart").unwrap();
                    replace(&mut builder, &graph, endpoint, "atomEnd", number(start + 1));
                }
            }
            _ => unreachable!(),
        }
        let changed = builder.finish().unwrap();
        let changed = if refusal == "short-witness" {
            remint(&remint(&changed, "Region"), "Witness")
        } else {
            remint(&changed, "Owner")
        };
        if accepts(&changed) {
            accepted.push(refusal);
        }
        assert!(accepts(&graph));
    }
    assert!(
        accepted.is_empty(),
        "impossible claims were accepted: {accepted:?}"
    );
}

/// INVARIANT: a report reaches its destination in pieces, so that no buffer holds its text,
/// and the refusal of a destination is the caller's own error.
#[test]
#[cfg_attr(
    test,
    expect(
        clippy::unwrap_used,
        reason = "a failed fixture operation is a test failure at the point of use"
    )
)]
fn a_report_is_written_in_pieces_and_a_refusing_destination_returns_its_own_error() {
    struct Pieces {
        largest: usize,
        room: usize,
    }
    impl std::io::Write for Pieces {
        fn write(&mut self, bytes: &[u8]) -> std::io::Result<usize> {
            self.largest = self.largest.max(bytes.len());
            self.room = self
                .room
                .checked_sub(bytes.len())
                .ok_or(std::io::ErrorKind::StorageFull)?;
            Ok(bytes.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    let workspace = load(false);
    let matches = analyze(&workspace, false);
    let meter = matches.analysis.meter();
    let format = raf_rdf::Format::Turtle;
    let length = graph(&matches).to_text(format).unwrap().len();
    Claims::produce(&matches, |outcome| {
        let claims = outcome.unwrap();
        for (room, complete) in [(length, true), (length - 1, false)] {
            let mut pieces = Pieces { largest: 0, room };
            let written = claims.write(format, meter, &mut pieces, |outcome| outcome.unwrap());
            assert_eq!(written.is_ok(), complete, "{room}");
            if let Err(cause) = written {
                assert_eq!(cause.kind(), std::io::ErrorKind::StorageFull);
            }
            assert!(pieces.largest <= 256);
        }
    });
}
