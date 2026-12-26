// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! The production Census gate over the selected repository snapshot.

#[path = "../examples/support/census.rs"]
mod policy;

use raf_census::{
    CensusOptions, DEBT_FILE, DebtRecord, LEDGER_FILE, Ledger, MAX_DEBT_BYTES, MAX_LEDGER_BYTES,
};
use raf_rdf::{Builder, Format, Graph, TermValue, vocab};
use raf_source::{DiskTree, EntryKind, MemoryTree, RelPath, Tree};

#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "the locked gate requires the production Clippy receipt, and lint capture runs only on Linux"
)]
#[expect(
    clippy::expect_used,
    reason = "fixture prerequisites and required observations carry their assertion messages"
)]
#[expect(
    clippy::unwrap_used,
    reason = "a failed fixture operation is a test failure at the point of use"
)]
fn repository_census_is_clean_and_duplicate_growth_is_refused() {
    let root = rust_agentic_foundations::gate_root();
    let tree = DiskTree::new(&root).expect("open the selected gate snapshot");
    let policy = tree
        .read(
            &RelPath::new(LEDGER_FILE).expect("the native ledger path"),
            u64::try_from(MAX_LEDGER_BYTES).expect("the ledger limit fits a source read"),
        )
        .expect("read the selected snapshot's ledger");
    let ledger = Ledger::from_turtle(&policy).expect("validate the native policy");
    assert_eq!(ledger.roots(), [".", "fuzz"]);
    let defaults = CensusOptions::default();
    assert_eq!(ledger.options().min_tokens, defaults.min_tokens);
    assert_eq!(ledger.options().max_file_bytes, defaults.max_file_bytes);
    let gate =
        policy::checked_gate(&root).expect("make test supplies the build-owned Clippy result");
    let report = policy::locked_report(&gate, &tree)
        .expect("evaluate the real repository through the locked production gate");
    assert!(report.is_clean(), "{}", report.findings().join("\n"));
    assert!(!report.census().units().is_empty(), "the census is empty");
    for package in ["rust-agentic-foundations", "raf-source-fuzz"] {
        assert!(
            report
                .census()
                .units()
                .iter()
                .any(|unit| unit.package == package),
            "the declared roots did not census {package}"
        );
    }

    // Both fixtures use the same policy and the production empty-debt ratchet.
    // Neither test evaluation writes or increases a debt record.
    let structural = structural_policy(&policy);
    let fixture = |source: &str| {
        MemoryTree::from([
            (
                "Cargo.toml",
                "[package]\nname='demo'\nversion='1.0.0'\nedition='2024'\n",
            ),
            ("src/lib.rs", source),
            (
                "fuzz/Cargo.toml",
                "[package]\nname='probe'\nversion='1.0.0'\nedition='2024'\n[workspace]\n",
            ),
            ("fuzz/src/lib.rs", "pub fn separate() {}"),
            (LEDGER_FILE, structural.as_str()),
        ])
    };
    let source = "pub fn original(values: &[u64]) -> u64 { let mut sum = 0; for value in values { sum += value * 3; } sum }";
    let valid = fixture(source);
    let gate = policy::gate(".").without_production_lints();
    let before = gate.check_tree(&valid).expect("evaluate the valid fixture");
    assert!(before.is_clean(), "{:?}", before.findings());
    let duplicate = format!(
        "{source}\npub fn repeated(inputs: &[u64]) -> u64 {{ let mut total = 0; for input in inputs {{ total += input * 3; }} total }}"
    );
    let invalid = fixture(&duplicate);
    let after = gate
        .check_tree(&invalid)
        .expect("evaluate duplicate growth");
    assert!(
        !after.debt().groups().is_empty(),
        "the duplicate was not found"
    );
    assert!(
        after
            .findings()
            .iter()
            .any(|finding| finding.contains("growth cannot be recorded")),
        "{:?}",
        after.findings()
    );
    assert_eq!(
        invalid
            .read(&RelPath::new("src/lib.rs").unwrap(), u64::MAX)
            .unwrap(),
        duplicate
    );
    assert!(
        invalid
            .entry(&RelPath::new(DEBT_FILE).unwrap())
            .unwrap()
            .is_none()
    );
}

/// A record that states no ratcheted rule is written back with the bytes it was
/// read from, so counted sites add nothing to an existing record.
#[test]
#[expect(
    clippy::expect_used,
    reason = "fixture prerequisites and required observations carry their assertion messages"
)]
fn the_repository_debt_record_round_trips_byte_for_byte() {
    let root = rust_agentic_foundations::gate_root();
    let tree = DiskTree::new(&root).expect("open the selected gate snapshot");
    let text = tree
        .read(
            &RelPath::new(DEBT_FILE).expect("the native debt path"),
            u64::try_from(MAX_DEBT_BYTES).expect("the debt limit fits a source read"),
        )
        .expect("read the selected snapshot's debt record");
    let record = DebtRecord::from_turtle(&text).expect("validate the recorded debt");
    assert!(record.ratcheted().is_empty() && record.sites().is_empty());
    assert_eq!(record.to_turtle().expect("render the record"), text);
}

/// The repository policy without its job rows: the roots and limits that a
/// structural check can judge on an in-memory workspace. Rows that name a
/// preferred provider need the locked evaluation of the real repository.
#[expect(
    clippy::expect_used,
    reason = "fixture prerequisites and required observations carry their assertion messages"
)]
fn structural_policy(policy: &str) -> String {
    let graph = Graph::from_text(policy, Format::Turtle).expect("read the native policy");
    let mut rows = Builder::from_graph(&graph);
    let job = TermValue::iri(format!("{}job", vocab::REPORT));
    for triple in graph.assertions() {
        if triple.subject != TermValue::iri("") || triple.predicate == job {
            assert!(rows.remove(triple).expect("remove a job row"));
        }
    }
    rows.finish()
        .expect("finish the structural policy")
        .to_text(Format::Turtle)
        .expect("write the structural policy")
}

/// Every UTF-8 file of the gate snapshot that source loading can reach, so a
/// planted edit changes only an in-memory copy of the real repository.
#[expect(
    clippy::expect_used,
    reason = "fixture prerequisites and required observations carry their assertion messages"
)]
fn snapshot(tree: &DiskTree, directory: &RelPath, files: &mut Vec<(String, String)>) {
    for entry in tree.list(directory).expect("list the gate snapshot") {
        let path = directory.join(&entry.name).expect("join a snapshot path");
        match entry.kind {
            EntryKind::Dir
                if !matches!(
                    entry.name.as_str(),
                    ".git" | ".worktrees" | ".stage" | "target" | "graphify-out"
                ) =>
            {
                snapshot(tree, &path, files);
            }
            EntryKind::File => {
                if let Ok(text) = tree.read(&path, 16 << 20) {
                    files.push((path.to_string(), text));
                }
            }
            _ => {}
        }
    }
}

const DIGEST: &str = "crates/raf-workplan/src/digest.rs";

/// The repository with `edit` applied to the digest module.
#[expect(
    clippy::expect_used,
    reason = "fixture prerequisites and required observations carry their assertion messages"
)]
fn planted(edit: impl FnOnce(String) -> String) -> MemoryTree {
    let disk = DiskTree::new(rust_agentic_foundations::gate_root()).expect("open the snapshot");
    let mut files = Vec::new();
    snapshot(&disk, &RelPath::root(), &mut files);
    let target = files
        .iter_mut()
        .find(|(path, _)| path == DIGEST)
        .expect("the digest module is in the snapshot");
    target.1 = edit(std::mem::take(&mut target.1));
    files.into_iter().collect()
}

#[test]
#[expect(
    clippy::expect_used,
    reason = "fixture prerequisites and required observations carry their assertion messages"
)]
#[expect(
    clippy::unwrap_used,
    reason = "a failed fixture operation is a test failure at the point of use"
)]
fn a_competing_implementation_of_provider_functionality_fails_the_repository_gate() {
    // Three competitors beside an accepted thin adapter. None needs a provider
    // import to be found, and an import or a discarded provider call beside
    // one does not excuse it: the detectors judge what the code computes.
    let competitors = "
pub(crate) fn thin_adapter(bytes: &[u8]) -> String {
    blake3_hex(bytes)
}

pub(crate) fn local_table(value: u8) -> char {
    b\"0123456789abcdef\"[usize::from(value & 15)] as char
}

pub(crate) fn imported_beside_a_table(value: u8) -> char {
    let _ = thin_rust_hex::encode(&[value]);
    b\"0123456789abcdef\"[usize::from(value >> 4)] as char
}

pub(crate) fn decorative_call_beside_an_initial_state() -> u32 {
    let _ = purrdf_hash::blake3::hash(b\"decoration\");
    0x6A09_E667
}
";
    let tree = planted(|text| format!("{text}{competitors}"));
    let source = tree.read(&RelPath::new(DIGEST).unwrap(), u64::MAX).unwrap();
    let line_of = |needle: &str| {
        source
            .lines()
            .position(|line| line.contains(needle))
            .expect("the planted line exists")
            + 1
    };
    let gate = policy::gate(".").without_production_lints();
    let report = policy::locked_report(&gate, &tree).expect("evaluate the planted repository");
    let findings = report.findings().join("\n");
    assert!(!report.is_clean(), "the planted competitors were accepted");
    for (needle, rule) in [
        ("pub(crate) fn local_table", "rule hex-table"),
        ("pub(crate) fn imported_beside_a_table", "rule hex-table"),
    ] {
        let expected = format!(
            "{DIGEST}:{}: job \"hexadecimal-text\", {rule}:",
            line_of(needle)
        );
        assert!(
            findings.contains(&expected),
            "{expected} missing from:\n{findings}"
        );
    }
    let constant = format!(
        "{DIGEST}:{}: job \"purrdf-digest\": raf_workplan::digest::decorative_call_beside_an_initial_state is a COPY",
        line_of("pub(crate) fn decorative_call_beside_an_initial_state")
    );
    assert!(
        findings.contains(&constant),
        "{constant} missing from:\n{findings}"
    );
    let thin = format!("{DIGEST}:{}", line_of("pub(crate) fn thin_adapter"));
    assert!(
        !findings.contains(&thin),
        "the thin adapter was refused:\n{findings}"
    );
    // The recorded debt is part of this tree and holds none of it: the planted
    // symbols are failures of the gate and appear in no adoptable debt group.
    let debt = format!("{:?}", report.debt());
    for symbol in [
        "local_table",
        "imported_beside_a_table",
        "decorative_call_beside_an_initial_state",
        "thin_adapter",
    ] {
        assert!(!debt.contains(symbol), "{symbol} entered the debt: {debt}");
    }
}

#[test]
#[expect(
    clippy::expect_used,
    reason = "fixture prerequisites and required observations carry their assertion messages"
)]
fn a_decorative_provider_call_cannot_stand_in_for_the_delegation() {
    let gate = policy::gate(".").without_production_lints();
    for (job, call, returned) in [
        (
            "purrdf-digest",
            "purrdf_hash::blake3::hash(bytes)",
            "purrdf_hash::blake3::Hash::from([0; 32])",
        ),
        (
            "hexadecimal-text",
            "thin_rust_hex::encode(bytes)",
            "String::new()",
        ),
    ] {
        let tree = planted(|text| {
            let edited = text.replace(
                &format!("    {call}\n"),
                &format!("    let _ = {call};\n    {returned}\n"),
            );
            assert_ne!(edited, text, "the delegation of {job} is not in {DIGEST}");
            edited
        });
        let refusal = policy::locked_report(&gate, &tree)
            .expect_err("a call whose result is discarded is not delegation")
            .to_string();
        assert!(
            refusal.contains(&format!("job {job:?}, preferred provider")),
            "{refusal}"
        );
    }
}
