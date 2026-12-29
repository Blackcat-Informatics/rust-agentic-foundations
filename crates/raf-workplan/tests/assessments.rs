// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! Prose assessment over repositories on a disk: the record and its inputs,
//! what makes it stale and what does not, the context an assessor reads, the
//! replacement of a record, the obligations of `reconcile`, the refusals with
//! their neighbours, and hostile sizes.

mod support;

use std::fmt::Write as _;
use std::path::Path;

use raf_okf::{Actor, AssessmentVerdict, InputKind};
use raf_source::{MemoryTree, RelPath, Tree, Workspace};
use raf_workplan::assessment::{
    AssessError, AssessmentRequest, AssessmentState, Currency, InputChange,
};
use raf_workplan::record::{RecordError, RecordOptions};
use raf_workplan::{Finding, SyncOptions, Workplan};
use support::changes::{DONE, capability, record};
use support::disk::{Scratch, changed, on_disk, put, read, snapshot};
use support::evidence::{Evidence, claim};

const CAP: &str = "docs/capabilities/omega.md";
const RECORD: &str = "work/changes/shape.md";
const CONTRACT: &str = "cap:omega#contract";
const ASSESSMENT: &str = "work/assessments/omega-contract.md";

const LIB: &str = "\
/// Runs.
pub fn run() {}

/// Does something else.
pub fn other() {}
";

/// A repository with the crate `demo`, the capability `omega` bound to
/// `code` with `contract` added to its Contract, and the change `shape` that
/// affects that Contract; synced.
struct Fixture {
    scratch: Scratch,
}

impl Fixture {
    fn new(code: &str, contract: &str) -> Self {
        Self::with_support(&[("src/lib.rs", LIB)], code, contract, "[demo::other]")
    }

    fn with_lib(lib: &str, code: &str, contract: &str) -> Self {
        Self::with_files(&[("src/lib.rs", lib)], code, contract)
    }

    /// The fixture with the source files `files` (`src/lib.rs` among them).
    fn with_files(files: &[(&str, &str)], code: &str, contract: &str) -> Self {
        Self::with_support(files, code, contract, "[]")
    }

    fn with_support(files: &[(&str, &str)], code: &str, contract: &str, support: &str) -> Self {
        let scratch = Scratch::new("assessments");
        let root = scratch.path();
        put(
            root,
            "Cargo.toml",
            "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
        );
        for (path, text) in files {
            put(root, path, text);
        }
        put(root, "tests/it.rs", "#[test]\nfn case() {}\n");
        put(
            root,
            CAP,
            &capability(
                "omega",
                "implementing",
                [code, "[]", "[]"],
                &[("Contract", contract)],
            ),
        );
        // Keep auxiliary fixture definitions and its test owned independently
        // of omega's deliberately narrowed assessment input selection.
        put(
            root,
            "docs/capabilities/fixture-support.md",
            &capability(
                "fixture-support",
                "implementing",
                [support, "[demo::test_crate::it::case]", "[]"],
                &[(
                    "Contract",
                    "The fixture root supplies the definitions and test target used to distinguish selected assessment inputs from unrelated source edits.",
                )],
            ),
        );
        put(
            root,
            RECORD,
            &record(
                "shape",
                "[cap:omega, cap:fixture-support]",
                &[CONTRACT],
                "changes",
                DONE,
            ),
        );
        put(root, support::COVERAGE, &support::open_coverage());
        let fixture = Self { scratch };
        fixture.sync();
        fixture
    }

    fn root(&self) -> &Path {
        self.scratch.path()
    }

    #[expect(
        clippy::panic,
        reason = "a failed prerequisite or unexpected observation must fail this test at the point of use"
    )]
    fn sync(&self) {
        let report = on_disk(self.root(), |plan| {
            plan.sync(&SyncOptions::new(
                "2026 Example Org <dev@example.org>",
                "CC-BY-4.0",
            ))
        })
        .unwrap_or_else(|error| panic!("the fixture syncs: {error}"));
        raf_fixtures::files::write_sync(self.root(), &report);
    }

    fn edit(&self, path: &str, from: &str, to: &str) {
        let text = read(self.root(), path);
        assert!(text.contains(from), "{path} has no `{from}`");
        put(self.root(), path, &text.replacen(from, to, 1));
    }

    /// Record `verdict` by `by` on `subject`.
    fn assess(
        &self,
        subject: &str,
        verdict: AssessmentVerdict,
        by: Actor,
    ) -> Result<raf_workplan::assessment::Assessed, AssessError> {
        let request = AssessmentRequest::new(subject, verdict, by);
        on_disk(self.root(), |plan| {
            plan.record_assessment(self.root(), &request)
        })
    }

    #[expect(
        clippy::panic,
        reason = "the assertion reports the unexpected outcome and terminates the test"
    )]
    fn accept(&self, subject: &str) {
        self.assess(subject, AssessmentVerdict::Accepted, Actor::Agent)
            .unwrap_or_else(|error| panic!("{subject} is assessed: {error}"));
    }

    /// The currency of the one assessment of `subject`.
    fn currency(&self, subject: &str) -> Currency {
        let states = on_disk(self.root(), listed);
        let found: Vec<_> = states.iter().filter(|s| s.subject == subject).collect();
        assert_eq!(found.len(), 1, "{states:?}");
        found[0].currency.clone()
    }

    /// The assessment lines of `reconcile shape`.
    #[expect(
        clippy::expect_used,
        reason = "fixture prerequisites and required observations carry their assertion messages"
    )]
    fn owed(&self) -> Vec<String> {
        on_disk(self.root(), |plan| {
            let list = plan.reconcile("shape").expect("reconciles");
            list.obligations()
                .iter()
                .filter(|o| o.kind.name().starts_with("assessment-"))
                .map(ToString::to_string)
                .collect()
        })
    }
}

/// The assessments of a plan and their currency.
fn listed(plan: &Workplan<'_>) -> Vec<AssessmentState> {
    plan.list_assessments()
}

/// The findings of a plan.
fn findings(plan: &Workplan<'_>) -> Vec<Finding> {
    plan.check()
}

/// The inputs that moved, as kind, name and how.
#[expect(
    clippy::panic,
    reason = "the assertion reports the unexpected outcome and terminates the test"
)]
fn stale(currency: &Currency) -> Vec<(InputKind, String, InputChange)> {
    match currency {
        Currency::Current => Vec::new(),
        Currency::Stale(moved) => moved
            .iter()
            .map(|input| (input.kind, input.name.clone(), input.change.clone()))
            .collect(),
        other => panic!("an unknown currency {other:?}"),
    }
}

fn changed_input(kind: InputKind, name: &str) -> (InputKind, String, InputChange) {
    (kind, name.to_string(), InputChange::Changed)
}

/// The digest of `path` in the crate of `root`.
fn digest_of(root: &Path, path: &str) -> String {
    on_disk(root, |plan| {
        support::evidence::digest_of(plan.source(), path)
    })
}

// --- the record and its currency ---------------------------------------------

#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "writes through descriptor-relative publication, which only the Linux target provides"
)]
fn a_crate_root_assessment_is_published_reloaded_and_invalidated_by_its_source() {
    let fixture = Fixture::with_support(&[("src/lib.rs", LIB)], "[demo]", "", "[]");
    fixture.accept(CONTRACT);
    let text = read(fixture.root(), ASSESSMENT);
    assert!(text.contains("    name: demo\n"), "{text}");
    assert_eq!(fixture.currency(CONTRACT), Currency::Current);
    fixture.edit(
        "src/lib.rs",
        "pub fn run() {}",
        "pub fn run() { let _value = 1; }",
    );
    assert_eq!(
        stale(&fixture.currency(CONTRACT)),
        [changed_input(InputKind::Symbol, "demo")]
    );
    fixture.accept(CONTRACT);
    assert_eq!(fixture.currency(CONTRACT), Currency::Current);
}

#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "writes through descriptor-relative publication, which only the Linux target provides"
)]
#[expect(
    clippy::expect_used,
    clippy::unwrap_used,
    reason = "a failed prerequisite or unexpected observation must fail this test at the point of use"
)]
fn an_unchanged_section_is_current_and_a_second_record_is_byte_identical_and_replaces_the_first() {
    let fixture = Fixture::new("[demo::run]", "");
    let before = snapshot(fixture.root());
    let mut memory = MemoryTree::try_from_iter(
        before
            .iter()
            .map(|(path, bytes)| (path, String::from_utf8(bytes.clone()).unwrap())),
    )
    .unwrap();
    let source = Workspace::load(&memory, &["."]).unwrap();
    let request = AssessmentRequest::new(CONTRACT, AssessmentVerdict::Accepted, Actor::Agent);
    let assessed = Workplan::load(&memory, &source)
        .record_assessment_in(&mut memory, &request)
        .unwrap();
    assert!(!assessed.replaced);
    let first = fixture
        .assess(CONTRACT, AssessmentVerdict::Accepted, Actor::Agent)
        .expect("recorded");
    assert!(!first.replaced);
    assert_eq!(first.path.as_str(), ASSESSMENT);
    assert_eq!(
        first.to_string(),
        format!("recorded: {ASSESSMENT} (accepted by agent)")
    );
    // The record is the one file written, and it loads clean.
    assert_eq!(changed(&before, &snapshot(fixture.root())), [ASSESSMENT]);
    assert_eq!(on_disk(fixture.root(), findings), []);
    let text = read(fixture.root(), ASSESSMENT);
    assert!(text.contains("\nid: assessment:omega-contract\n"), "{text}");
    assert!(text.contains("\nsubject: cap:omega#contract\n"), "{text}");
    assert!(text.contains("\nby: agent\n"), "{text}");
    assert!(text.contains("    name: cap:omega#contract\n"), "{text}");
    assert!(text.contains("    name: demo::run\n"), "{text}");
    assert_eq!(fixture.currency(CONTRACT), Currency::Current);
    let memory_path = RelPath::new(ASSESSMENT).unwrap();
    assert_eq!(memory.read(&memory_path, u64::MAX).unwrap(), text);
    assert_eq!(
        Workplan::load(&memory, &source)
            .list_assessments()
            .iter()
            .find(|state| state.subject == CONTRACT)
            .unwrap()
            .currency,
        Currency::Current
    );
    assert!(fixture.owed().is_empty(), "{:?}", fixture.owed());

    // The same inputs give the same digests, so a second record is the same
    // bytes; it replaces the first, and the two files are the same bytes.
    let again = fixture
        .assess(CONTRACT, AssessmentVerdict::Accepted, Actor::Agent)
        .expect("recorded again");
    assert!(again.replaced);
    assert!(
        Workplan::load(&memory, &source)
            .record_assessment_in(&mut memory, &request)
            .unwrap()
            .replaced
    );
    assert_eq!(memory.read(&memory_path, u64::MAX).unwrap(), text);
    assert_eq!(read(fixture.root(), ASSESSMENT), text);
    let rejected = fixture
        .assess(CONTRACT, AssessmentVerdict::Rejected, Actor::Human)
        .expect("replaced");
    assert!(rejected.replaced);
    let request = AssessmentRequest::new(CONTRACT, AssessmentVerdict::Rejected, Actor::Human);
    assert!(
        Workplan::load(&memory, &source)
            .record_assessment_in(&mut memory, &request)
            .unwrap()
            .replaced
    );
    assert_eq!(
        rejected.to_string(),
        format!("replaced: {ASSESSMENT} (rejected by human)")
    );
    let replaced = read(fixture.root(), ASSESSMENT);
    assert_eq!(
        replaced,
        text.replace("verdict: accepted", "verdict: rejected")
            .replace("by: agent", "by: human")
    );
    assert_eq!(changed(&before, &snapshot(fixture.root())), [ASSESSMENT]);
    assert_eq!(memory.read(&memory_path, u64::MAX).unwrap(), replaced);
    for (path, bytes) in before {
        assert_eq!(
            memory
                .read(&RelPath::new(&path).unwrap(), u64::MAX)
                .unwrap()
                .as_bytes(),
            bytes
        );
    }
}

#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "writes through descriptor-relative publication, which only the Linux target provides"
)]
fn an_edit_of_the_section_makes_it_stale_naming_the_section_and_an_edit_of_another_does_not() {
    declaration_currency_neighbors();
    let fixture = Fixture::new("[demo::run]", "");
    fixture.accept(CONTRACT);
    fixture.edit(
        CAP,
        "Text for Usage of omega.",
        "Text for Usage of omega, revised.",
    );
    assert_eq!(fixture.currency(CONTRACT), Currency::Current);
    fixture.edit(
        CAP,
        "Text for Contract of omega.",
        "Text for Contract of omega, revised.",
    );
    assert_eq!(
        stale(&fixture.currency(CONTRACT)),
        [changed_input(InputKind::Section, CONTRACT)]
    );
    assert_eq!(
        fixture.owed(),
        [
            "cap:omega  contract  assessment-stale  the section assessed again with assess (`assessment:omega-contract`: the section `cap:omega#contract` has changed since)"
        ]
    );
    // Assessing it again makes it current.
    fixture.accept(CONTRACT);
    assert_eq!(fixture.owed(), Vec::<String>::new());
}

#[expect(
    clippy::unwrap_used,
    reason = "a failed fixture operation is a test failure at the point of use"
)]
fn declaration_currency_neighbors() {
    let fixture = Fixture::new("[demo::run]", "");
    let model = "model:\n  components:\n    - id: service\n      label: Service\n      kind: component\n      responsibility: Run operations\n      bindings:\n        code: [demo::other]\n        tests: [demo::test_crate::it::case]\n        capabilities: [cap:omega, cap:fixture-support]\n";
    let model = format!(
        "{model}  relations:\n    - id: invoke\n      from: service\n      to: service\n      label: Invoke operation\n  scenarios:\n    - id: operation\n      label: Operation\n      participants: [service]\n      evidence: [evidence:model]\n      steps:\n        - id: invoke\n          relation: invoke\n          order: 0\n          label: Invoke operation\n"
    );
    let evidence = Evidence::passing("model", "[cap:omega]").inputs(vec![(
        "demo::run".into(),
        digest_of(fixture.root(), "demo::run"),
    )]);
    put(fixture.root(), &evidence.path(), &evidence.text());
    fixture.edit(CAP, "bindings:", &format!("{model}bindings:"));
    fixture.accept(CONTRACT);
    assert_eq!(fixture.currency(CONTRACT), Currency::Current);
    model_input_refusal_neighbors(&fixture);
    capability_anchor_currency_neighbors(&fixture);
    assert!(on_disk(fixture.root(), |plan| plan
        .assess_context(CONTRACT)
        .unwrap()
        .symbols
        .iter()
        .all(|symbol| !symbol.named)));
    fixture.edit(
        CAP,
        "responsibility: Run operations",
        "responsibility: Execute operations",
    );
    assert_eq!(
        stale(&fixture.currency(CONTRACT)),
        [changed_input(InputKind::Declaration, "cap:omega")]
    );
    fixture.accept(CONTRACT);
    fixture.edit(
        "src/lib.rs",
        "pub fn other() {}",
        "pub fn other() { let _changed = 1; }",
    );
    assert_eq!(
        stale(&fixture.currency(CONTRACT)),
        [changed_input(InputKind::Symbol, "demo::other")]
    );
    fixture.accept(CONTRACT);
    fixture.edit(
        "tests/it.rs",
        "fn case() {}",
        "fn case() { assert_eq!(2 + 2, 4); }",
    );
    assert_eq!(
        stale(&fixture.currency(CONTRACT)),
        [changed_input(
            InputKind::Symbol,
            "demo::test_crate::it::case"
        )]
    );
    fixture.accept(CONTRACT);
    fixture.edit(&evidence.path(), "verdict: pass", "verdict: fail");
    assert_eq!(
        stale(&fixture.currency(CONTRACT)),
        [changed_input(InputKind::Record, "evidence:model")]
    );
    fixture.accept(CONTRACT);
    // An artifact row of model-associated evidence is covered by the record
    // digest and never read as a symbol, so the section is assessed beside the
    // record without one above.
    let artifact = ".stage/run/bench.txt";
    put(fixture.root(), artifact, "peak 41\n");
    let cited = evidence.artifact(artifact, b"peak 41\n");
    put(fixture.root(), &cited.path(), &cited.text());
    assert_eq!(
        stale(&fixture.currency(CONTRACT)),
        [changed_input(InputKind::Record, "evidence:model")]
    );
    fixture.accept(CONTRACT);
    assert_eq!(fixture.currency(CONTRACT), Currency::Current);
    let current = read(fixture.root(), CAP);
    let revised = model.replace("Run operations", "Execute operations");
    put(fixture.root(), CAP, &current.replacen(&revised, "", 1));
    let changes = stale(&fixture.currency(CONTRACT));
    assert!(
        changes.contains(&(
            InputKind::Declaration,
            "cap:omega".into(),
            InputChange::NoLongerInput
        )),
        "{changes:?}"
    );
    fixture.accept(CONTRACT);
    assert_eq!(fixture.currency(CONTRACT), Currency::Current);
}

#[expect(
    clippy::expect_used,
    reason = "fixture prerequisites and required observations carry their assertion messages"
)]
fn model_input_refusal_neighbors(fixture: &Fixture) {
    let support = "docs/capabilities/fixture-support.md";
    for (path, from, to, missing) in [
        (CAP, "cap:fixture-support", "cap:ghost", true),
        (support, "state: implementing", "state: invalid", false),
    ] {
        let original = read(fixture.root(), path);
        fixture.edit(path, from, to);
        let before = snapshot(fixture.root());
        let error = fixture
            .assess(CONTRACT, AssessmentVerdict::Accepted, Actor::Agent)
            .expect_err("the model-bound capability does not load");
        if missing {
            assert!(
                matches!(&error, AssessError::UnknownCapability { id } if id == "cap:ghost"),
                "{error:?}"
            );
        } else {
            assert!(
                matches!(&error, AssessError::CapabilityNotLoaded { id, .. } if id == "cap:fixture-support"),
                "{error:?}"
            );
        }
        assert_eq!(snapshot(fixture.root()), before);
        put(fixture.root(), path, &original);
        fixture.accept(CONTRACT);
    }
    fixture.edit(
        CAP,
        "evidence: [evidence:model]",
        "evidence: [evidence:ghost]",
    );
    let before = snapshot(fixture.root());
    let error = fixture
        .assess(CONTRACT, AssessmentVerdict::Accepted, Actor::Agent)
        .expect_err("the model-associated evidence does not load");
    assert!(
        matches!(&error, AssessError::EvidenceNotLoaded { id } if id == "evidence:ghost"),
        "{error:?}"
    );
    assert!(error.to_string().contains("assessment input"), "{error}");
    assert_eq!(snapshot(fixture.root()), before);
    fixture.edit(
        CAP,
        "evidence: [evidence:ghost]",
        "evidence: [evidence:model]",
    );
    fixture.accept(CONTRACT);
}

#[expect(
    clippy::unwrap_used,
    reason = "a failed fixture operation is a test failure at the point of use"
)]
fn capability_anchor_currency_neighbors(fixture: &Fixture) {
    use raf_workplan::diagram::{DiagramKind, DiagramScope, NamedDiagramView};
    let view = NamedDiagramView::new(
        "model",
        DiagramScope::Automatic {
            kind: DiagramKind::Components,
            scope: "cap:omega".into(),
        },
    )
    .unwrap();
    let hash = || {
        on_disk(fixture.root(), |plan| {
            plan.diagram(&view)
                .unwrap()
                .full_model_hash()
                .unwrap()
                .to_owned()
        })
    };
    let original = hash();
    let support = "docs/capabilities/fixture-support.md";
    // Both symbols are already inputs. The declaration must retain association,
    // not merely their union, and self-reference must use the same owner digest.
    fixture.edit(support, "code: [demo::other]", "code: [demo::run]");
    assert_eq!(
        stale(&fixture.currency(CONTRACT)),
        [changed_input(InputKind::Declaration, "cap:fixture-support")]
    );
    assert_ne!(original, hash());
    fixture.accept(CONTRACT);
    assert_eq!(fixture.currency(CONTRACT), Currency::Current);
    fixture.edit(support, "code: [demo::run]", "code: [demo::missing]");
    assert!(on_disk(fixture.root(), |plan| plan.diagram(&view).is_err()));
    fixture.edit(support, "code: [demo::missing]", "code: [demo::run]");
    assert_eq!(fixture.currency(CONTRACT), Currency::Current);
    let original = hash();
    fixture.edit(support, "bindings:", "model:\n  components:\n    - id: support\n      label: Support\n      kind: boundary\n      responsibility: Support the fixture\nbindings:");
    assert_eq!(
        stale(&fixture.currency(CONTRACT)),
        [changed_input(InputKind::Declaration, "cap:fixture-support")]
    );
    assert_ne!(original, hash());
    fixture.accept(CONTRACT);
    assert_eq!(fixture.currency(CONTRACT), Currency::Current);
}

#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "writes through descriptor-relative publication, which only the Linux target provides"
)]
fn a_symbol_the_section_names_is_an_input_and_a_bound_symbol_it_does_not_name_is_not() {
    let fixture = Fixture::new(
        "[demo::run, demo::other]",
        "\nThe contract is kept by `demo::run()`.\n",
    );
    fixture.accept(CONTRACT);
    let text = read(fixture.root(), ASSESSMENT);
    assert!(
        text.contains("name: demo::run\n") && !text.contains("demo::other"),
        "{text}"
    );
    // An edit of the bound symbol the section does not name leaves it current.
    fixture.edit(
        "src/lib.rs",
        "pub fn other() {}",
        "pub fn other() { let _ = 1; }",
    );
    assert_eq!(fixture.currency(CONTRACT), Currency::Current);
    // An edit of the named one moves it, and the obligation names the symbol.
    fixture.edit(
        "src/lib.rs",
        "pub fn run() {}",
        "pub fn run() { let _ = 2; }",
    );
    assert_eq!(
        stale(&fixture.currency(CONTRACT)),
        [changed_input(InputKind::Symbol, "demo::run")]
    );
    assert_eq!(
        fixture.owed(),
        [
            "cap:omega  contract  assessment-stale  the section assessed again with assess (`assessment:omega-contract`: the symbol `demo::run` has changed since)"
        ]
    );
}

#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "writes through descriptor-relative publication, which only the Linux target provides"
)]
fn an_edit_inside_a_bound_module_moves_the_assessment_and_a_sibling_edit_does_not() {
    let fixture = Fixture::with_files(
        &[
            ("src/lib.rs", "pub mod tools;\npub mod other;\n"),
            ("src/tools.rs", "pub mod deep;\npub fn t() {}\n"),
            ("src/tools/deep.rs", "pub fn d() {}\n"),
            ("src/other.rs", "pub fn o() {}\n"),
        ],
        "[demo::tools]",
        "",
    );
    fixture.accept(CONTRACT);
    // A sibling module edited: the assessment stays current.
    fixture.edit("src/other.rs", "pub fn o() {}", "pub fn o() { let _ = 1; }");
    assert_eq!(fixture.currency(CONTRACT), Currency::Current);
    // A function of a child module of the bound one edited: it moves, naming
    // the module.
    fixture.edit(
        "src/tools/deep.rs",
        "pub fn d() {}",
        "pub fn d() { let _ = 2; }",
    );
    assert_eq!(
        stale(&fixture.currency(CONTRACT)),
        [changed_input(InputKind::Symbol, "demo::tools")]
    );
    // Assessed again, a function in the module's own file moves it too.
    fixture.accept(CONTRACT);
    fixture.edit("src/tools.rs", "pub fn t() {}", "pub fn t() { let _ = 3; }");
    assert_eq!(
        stale(&fixture.currency(CONTRACT)),
        [changed_input(InputKind::Symbol, "demo::tools")]
    );
}

/// The crate of the naming fixtures: functions the sections name and one
/// they do not, one named like a common word, a type with two methods, and two
/// functions of one name in two modules.
const NAMING_LIB: &str = "\
pub fn run() {}
pub fn other() {}
pub fn spare() {}
pub fn complete() {}
pub struct Window;
impl Window {
    pub fn record(&self) {}
    pub fn len(&self) -> usize {
        0
    }
}
pub mod left {
    pub mod side {
        pub fn go() {}
    }
}
pub mod right {
    pub mod side {
        pub fn go() {}
    }
}
";

/// The symbol inputs of the record of the Contract.
fn symbol_inputs(fixture: &Fixture) -> Vec<String> {
    let text = read(fixture.root(), ASSESSMENT);
    text.split("- kind: symbol\n    name: ")
        .skip(1)
        .map(|rest| rest.lines().next().unwrap_or_default().to_string())
        .collect()
}

#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "writes through descriptor-relative publication, which only the Linux target provides"
)]
fn a_bound_symbol_named_by_its_last_segment_is_an_input_beside_one_named_in_full() {
    // A section that names one bound symbol by its whole path, which is a
    // strong name, and another by its last segment, a weak one: both are
    // inputs, and the symbol it does not name is not.
    let fixture = Fixture::with_lib(
        NAMING_LIB,
        "[demo::run, demo::other, demo::spare]",
        "\n`demo::run` starts the work and `other` finishes it.\n",
    );
    fixture.accept(CONTRACT);
    assert_eq!(symbol_inputs(&fixture), ["demo::other", "demo::run"]);
    // An edit of the symbol the section does not name leaves it current.
    fixture.edit(
        "src/lib.rs",
        "pub fn spare() {}",
        "pub fn spare() { let _ = 0; }",
    );
    assert_eq!(fixture.currency(CONTRACT), Currency::Current);
    // An edit of the one it names by its last segment makes it stale.
    fixture.edit(
        "src/lib.rs",
        "pub fn other() {}",
        "pub fn other() { panic!(\"finished\") }",
    );
    assert_eq!(
        stale(&fixture.currency(CONTRACT)),
        [changed_input(InputKind::Symbol, "demo::other")]
    );
}

#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "writes through descriptor-relative publication, which only the Linux target provides"
)]
fn a_common_word_that_is_the_last_segment_of_a_binding_does_not_narrow_the_inputs() {
    // `complete` and `demo` in a command line name nothing strongly, so every
    // bound symbol stays an input, and an edit of `run` makes it stale.
    let fixture = Fixture::with_lib(
        NAMING_LIB,
        "[demo::run, demo::complete]",
        "\nType `cargo demo complete`; the runner then passes `--exact` to every test.\n",
    );
    fixture.accept(CONTRACT);
    assert_eq!(symbol_inputs(&fixture), ["demo::complete", "demo::run"]);
    fixture.edit(
        "src/lib.rs",
        "pub fn run() {}",
        "pub fn run() { let _ = 3; }",
    );
    assert_eq!(
        stale(&fixture.currency(CONTRACT)),
        [changed_input(InputKind::Symbol, "demo::run")]
    );
}

#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "writes through descriptor-relative publication, which only the Linux target provides"
)]
fn prose_fenced_names_and_alternate_reexports_do_not_select_an_unnamed_bound_input() {
    let lib = format!("{LIB}\npub use other as alias;\n");
    for mention in [
        "The other function is discussed only in prose.",
        "```rust\ndemo::other();\n```",
        "The same definition can be reached as `demo::alias`.",
    ] {
        let fixture = Fixture::with_lib(
            &lib,
            "[demo::run, demo::other]",
            &format!("\n`demo::run` is the selected definition.\n\n{mention}\n"),
        );
        fixture.accept(CONTRACT);
        assert_eq!(symbol_inputs(&fixture), ["demo::run"], "{mention}");
        fixture.edit(
            "src/lib.rs",
            "pub fn other() {}",
            "pub fn other() { let _ = 1; }",
        );
        assert_eq!(fixture.currency(CONTRACT), Currency::Current, "{mention}");
        fixture.edit(
            "src/lib.rs",
            "pub fn run() {}",
            "pub fn run() { let _ = 2; }",
        );
        assert_eq!(
            stale(&fixture.currency(CONTRACT)),
            [changed_input(InputKind::Symbol, "demo::run")],
            "{mention}"
        );
    }
}

#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "writes through descriptor-relative publication, which only the Linux target provides"
)]
fn a_method_named_by_its_type_and_name_is_an_input_and_its_sibling_is_not() {
    // `Window::record` is a strong name of two segments: the inputs narrow to
    // what the section names.
    let fixture = Fixture::with_lib(
        NAMING_LIB,
        "[demo::Window::record, demo::Window::len]",
        "\n`Window::record()` stores a value.\n",
    );
    fixture.accept(CONTRACT);
    assert_eq!(symbol_inputs(&fixture), ["demo::Window::record"]);
    fixture.edit("src/lib.rs", "        0\n", "        1\n");
    assert_eq!(fixture.currency(CONTRACT), Currency::Current);
    fixture.edit(
        "src/lib.rs",
        "pub fn record(&self) {}",
        "pub fn record(&self) { let _ = self; }",
    );
    assert_eq!(
        stale(&fixture.currency(CONTRACT)),
        [changed_input(InputKind::Symbol, "demo::Window::record")]
    );
}

#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "writes through descriptor-relative publication, which only the Linux target provides"
)]
fn a_suffix_two_bindings_end_in_names_both() {
    let code = "[demo::left::side::go, demo::right::side::go, demo::spare]";
    // `side::go` is a strong name that both bindings end in: both are inputs,
    // and the binding the section does not name is not.
    let fixture = Fixture::with_lib(NAMING_LIB, code, "\nEach side has its own `side::go`.\n");
    fixture.accept(CONTRACT);
    assert_eq!(
        symbol_inputs(&fixture),
        ["demo::left::side::go", "demo::right::side::go"]
    );
    fixture.edit(
        "src/lib.rs",
        "pub mod right {\n    pub mod side {\n        pub fn go() {}",
        "pub mod right {\n    pub mod side {\n        pub fn go() { let _ = 1; }",
    );
    assert_eq!(
        stale(&fixture.currency(CONTRACT)),
        [changed_input(InputKind::Symbol, "demo::right::side::go")]
    );
    // `go` alone is a weak name: it narrows nothing, and every binding stays
    // an input.
    let weak = Fixture::with_lib(NAMING_LIB, code, "\nEach side has its own `go`.\n");
    weak.accept(CONTRACT);
    assert_eq!(
        symbol_inputs(&weak),
        [
            "demo::left::side::go",
            "demo::right::side::go",
            "demo::spare"
        ]
    );
}

#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "writes through descriptor-relative publication, which only the Linux target provides"
)]
fn crlf_line_endings_in_the_document_and_the_source_leave_an_assessment_current() {
    let fixture = Fixture::new(
        "[demo::run]",
        &format!("\nIt is bounded.\n{}", claim("bound")),
    );
    let run = digest_of(fixture.root(), "demo::run");
    let evidence =
        Evidence::passing("bound", "[cap:omega]").inputs(vec![("demo::run".to_string(), run)]);
    put(fixture.root(), &evidence.path(), &evidence.text());
    fixture.accept(CONTRACT);
    let crlf = |path: &str| {
        let text = read(fixture.root(), path).replace("\r\n", "\n");
        put(fixture.root(), path, &text.replace('\n', "\r\n"));
    };
    for path in [CAP, "src/lib.rs", &evidence.path()] {
        crlf(path);
    }
    assert!(read(fixture.root(), CAP).contains("\r\n"));
    assert_eq!(fixture.currency(CONTRACT), Currency::Current);
    // The neighbour: an edit under CRLF still moves it.
    fixture.edit(
        CAP,
        "Text for Contract of omega.\r\n",
        "Text for Contract of omega, revised.\r\n",
    );
    assert_eq!(
        stale(&fixture.currency(CONTRACT)),
        [changed_input(InputKind::Section, CONTRACT)]
    );
}

#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "writes through descriptor-relative publication, which only the Linux target provides"
)]
fn with_no_bound_symbol_named_every_bound_symbol_is_an_input() {
    let fixture = Fixture::new("[demo::run, demo::other]", "");
    fixture.accept(CONTRACT);
    let text = read(fixture.root(), ASSESSMENT);
    assert!(text.contains("name: demo::run\n") && text.contains("name: demo::other\n"));
    fixture.edit(
        "src/lib.rs",
        "/// Does something else.",
        "/// Does another thing.",
    );
    assert_eq!(
        stale(&fixture.currency(CONTRACT)),
        [changed_input(InputKind::Symbol, "demo::other")]
    );
    // A new binding is an input it was not made against, and a binding gone
    // is one it no longer has.
    fixture.accept(CONTRACT);
    fixture.edit(CAP, "code: [demo::run, demo::other]", "code: [demo::run]");
    assert_eq!(
        stale(&fixture.currency(CONTRACT)),
        [(
            InputKind::Symbol,
            "demo::other".to_string(),
            InputChange::NoLongerInput
        )]
    );
    fixture.accept(CONTRACT);
    fixture.edit(CAP, "code: [demo::run]", "code: [demo::run, demo::other]");
    assert_eq!(
        stale(&fixture.currency(CONTRACT)),
        [(
            InputKind::Symbol,
            "demo::other".to_string(),
            InputChange::NewInput
        )]
    );
}

#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "writes through descriptor-relative publication, which only the Linux target provides"
)]
#[expect(
    clippy::expect_used,
    reason = "fixture prerequisites and required observations carry their assertion messages"
)]
fn an_evidence_record_a_claim_of_the_section_names_is_an_input() {
    let fixture = Fixture::new(
        "[demo::run]",
        &format!("\nIt is bounded.\n{}", claim("bound")),
    );
    let run = digest_of(fixture.root(), "demo::run");
    let evidence = Evidence::passing("bound", "[cap:omega]")
        .inputs(vec![("demo::run".to_string(), run)])
        .values(&[("peak", "41")])
        .limits(&[("peak", "64")]);
    put(fixture.root(), &evidence.path(), &evidence.text());
    fixture.accept(CONTRACT);
    let text = read(fixture.root(), ASSESSMENT);
    assert!(
        text.contains("kind: record\n    name: evidence:bound\n"),
        "{text}"
    );
    // A record recorded again with another value moves the assessment.
    let again = evidence.values(&[("peak", "42")]);
    put(fixture.root(), &again.path(), &again.text());
    assert_eq!(
        stale(&fixture.currency(CONTRACT)),
        [changed_input(InputKind::Record, "evidence:bound")]
    );
    assert_eq!(
        fixture.owed(),
        [
            "cap:omega  contract  assessment-stale  the section assessed again with assess (`assessment:omega-contract`: the evidence record `evidence:bound` has changed since)"
        ]
    );
    // A record that no longer loads is an input that does not resolve.
    std::fs::remove_file(fixture.root().join(again.path())).expect("removed");
    assert_eq!(
        stale(&fixture.currency(CONTRACT)),
        [(
            InputKind::Record,
            "evidence:bound".to_string(),
            InputChange::Unresolved("it is not a loaded evidence record".to_string())
        )]
    );
}

#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "writes through descriptor-relative publication, which only the Linux target provides"
)]
fn a_regenerated_block_leaves_the_assessment_of_its_section_current() {
    let fixture = Fixture::new("[demo::run]", "");
    let verification = "cap:omega#verification";
    fixture.accept(verification);
    // A test binding added: the matrix of the section is rewritten by a sync.
    fixture.edit(CAP, "tests: []", "tests: [demo::test_crate::it::case]");
    let before = read(fixture.root(), CAP);
    fixture.sync();
    assert_ne!(
        read(fixture.root(), CAP),
        before,
        "the sync rewrote the matrix"
    );
    assert_eq!(fixture.currency(verification), Currency::Current);
}

#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "writes through descriptor-relative publication, which only the Linux target provides"
)]
#[expect(
    clippy::expect_used,
    reason = "fixture prerequisites and required observations carry their assertion messages"
)]
fn the_context_is_the_same_for_a_human_and_an_agent_and_holds_what_the_assessor_reads() {
    let fixture = Fixture::new(
        "[demo::run, demo::other]",
        &format!("\nThe contract is kept by `demo::run`.\n{}", claim("bound")),
    );
    let run = digest_of(fixture.root(), "demo::run");
    let evidence = Evidence::passing("bound", "[cap:omega]")
        .inputs(vec![("demo::run".to_string(), run)])
        .values(&[("peak", "41")])
        .limits(&[("peak", "64")]);
    put(fixture.root(), &evidence.path(), &evidence.text());
    let context = || {
        on_disk(fixture.root(), |plan| plan.assess_context(CONTRACT))
            .expect("a context")
            .to_string()
    };
    let first = context();
    for line in [
        "assess cap:omega#contract\n",
        &format!("record assessment:omega-contract ({ASSESSMENT})\n"),
        &format!("section {CAP}\n"),
        "    Contract\n",
        "    The contract is kept by `demo::run`.\n",
        "symbol demo::run (named in the section)\n",
        "  in src/lib.rs\n",
        "    /// Runs.\n    pub fn run() {}\n",
        "evidence evidence:bound pass (work/evidence/bound.md)\n",
        "  value peak=41\n",
        "  limit peak=64\n",
        "inputs\n  section cap:omega#contract ",
        "  symbol demo::run ",
        "  record evidence:bound ",
    ] {
        assert!(first.contains(line), "`{line}` in:\n{first}");
    }
    assert!(!first.contains("demo::other"), "{first}");
    let human = fixture
        .assess(CONTRACT, AssessmentVerdict::Accepted, Actor::Human)
        .expect("recorded");
    let after_human = context();
    let human_text = read(fixture.root(), ASSESSMENT);
    let agent = fixture
        .assess(CONTRACT, AssessmentVerdict::Accepted, Actor::Agent)
        .expect("recorded");
    let after_agent = context();
    assert_eq!(after_human, first);
    assert_eq!(after_agent, first);
    // The two records say who assessed and nothing else differs.
    assert_eq!(human.record.inputs, agent.record.inputs);
    assert_eq!(
        read(fixture.root(), ASSESSMENT),
        human_text.replace("\nby: human\n", "\nby: agent\n")
    );
}

#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "writes through descriptor-relative publication, which only the Linux target provides"
)]
#[expect(
    clippy::expect_used,
    reason = "fixture prerequisites and required observations carry their assertion messages"
)]
fn a_rejected_assessment_is_current_and_owes_an_acceptance_whoever_gave_it() {
    let fixture = Fixture::new("[demo::run]", "");
    for by in Actor::ALL {
        fixture
            .assess(CONTRACT, AssessmentVerdict::Rejected, by)
            .expect("recorded");
        assert_eq!(fixture.currency(CONTRACT), Currency::Current);
        assert_eq!(
            fixture.owed(),
            [format!(
                "cap:omega  contract  assessment-rejected  the section revised and assessed again with assess, with the verdict accepted (`assessment:omega-contract` is current and has the verdict rejected, by {})",
                by.name()
            )]
        );
    }
    fixture.accept(CONTRACT);
    assert_eq!(fixture.owed(), Vec::<String>::new());
    let listed = on_disk(fixture.root(), listed);
    assert_eq!(
        listed.iter().map(ToString::to_string).collect::<Vec<_>>(),
        ["cap:omega#contract  assessment:omega-contract  accepted  agent  current"]
    );
}

#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "writes through descriptor-relative publication, which only the Linux target provides"
)]
#[expect(
    clippy::expect_used,
    reason = "fixture prerequisites and required observations carry their assertion messages"
)]
fn a_record_named_otherwise_than_its_subject_is_a_finding_and_not_the_assessment_of_it() {
    let fixture = Fixture::new("[demo::run]", "");
    fixture.accept(CONTRACT);
    let text = read(fixture.root(), ASSESSMENT)
        .replace("id: assessment:omega-contract", "id: assessment:review");
    std::fs::remove_file(fixture.root().join(ASSESSMENT)).expect("removed");
    put(fixture.root(), "work/assessments/review.md", &text);
    let kinds: Vec<&str> = on_disk(fixture.root(), findings)
        .iter()
        .map(|f| f.kind)
        .collect();
    assert_eq!(kinds, ["assessment-id-mismatch"]);
    assert_eq!(
        fixture.owed(),
        [
            "cap:omega  contract  assessment-missing  an assessment of the section recorded with assess (`cap:omega#contract` has no assessment `assessment:omega-contract`)"
        ]
    );
}

// --- refusals and their neighbours ---------------------------------------------

#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "writes through descriptor-relative publication, which only the Linux target provides"
)]
#[expect(
    clippy::expect_used,
    reason = "fixture prerequisites and required observations carry their assertion messages"
)]
fn each_refusal_writes_nothing_and_its_neighbour_records() {
    let fixture = Fixture::new("[demo::run]", "");
    let before = snapshot(fixture.root());
    let refused = |subject: &str| {
        fixture
            .assess(subject, AssessmentVerdict::Accepted, Actor::Agent)
            .expect_err(subject)
    };
    assert!(matches!(
        refused("omega#contract"),
        AssessError::BadSubject { .. }
    ));
    assert!(matches!(
        refused("cap:omega#intro"),
        AssessError::NoSuchSection { .. }
    ));
    assert!(matches!(
        refused("cap:ghost#contract"),
        AssessError::UnknownCapability { .. }
    ));
    assert_eq!(snapshot(fixture.root()), before);
    // The neighbour.
    fixture.accept(CONTRACT);

    // A bound symbol that does not resolve, and a claim on a record that does
    // not load, are each refused; the neighbours above and below record.
    let unresolved = Fixture::new("[demo::missing]", "");
    let before = snapshot(unresolved.root());
    let error = unresolved
        .assess(CONTRACT, AssessmentVerdict::Accepted, Actor::Agent)
        .expect_err("refused");
    assert!(
        matches!(&error, AssessError::SymbolUnresolved { path, .. } if path == "demo::missing"),
        "{error:?}"
    );
    assert!(error.to_string().contains("nothing was written"), "{error}");
    assert_eq!(snapshot(unresolved.root()), before);

    let unsupported = Fixture::new(
        "[demo::run]",
        &format!("\nIt is bounded.\n{}", claim("ghost")),
    );
    let error = unsupported
        .assess(CONTRACT, AssessmentVerdict::Accepted, Actor::Agent)
        .expect_err("refused");
    assert!(
        matches!(&error, AssessError::EvidenceNotLoaded { id } if id == "evidence:ghost"),
        "{error:?}"
    );
    // Its context is still given, with the record named as not loaded.
    let context = on_disk(unsupported.root(), |plan| plan.assess_context(CONTRACT))
        .expect("a context")
        .to_string();
    assert!(
        context.contains("evidence evidence:ghost is not a loaded evidence record"),
        "{context}"
    );
    assert!(
        context.contains("record evidence:ghost does not resolve"),
        "{context}"
    );

    // SPDX lines given together are written; one alone is refused.
    let request = AssessmentRequest::new(CONTRACT, AssessmentVerdict::Accepted, Actor::Agent)
        .options(RecordOptions::new().copyright("2026 Example Org <dev@example.org>"));
    let error = on_disk(fixture.root(), |plan| {
        plan.record_assessment(fixture.root(), &request)
    })
    .expect_err("one SPDX field");
    assert!(matches!(error, AssessError::Record(_)), "{error:?}");
    let request = request.options(
        RecordOptions::new()
            .copyright("2026 Example Org <dev@example.org>")
            .licence("CC-BY-4.0"),
    );
    on_disk(fixture.root(), |plan| {
        plan.record_assessment(fixture.root(), &request)
    })
    .expect("both SPDX fields");
    assert!(read(fixture.root(), ASSESSMENT).starts_with("---\n# SPDX-"));
}

#[test]
#[expect(
    clippy::expect_used,
    reason = "fixture prerequisites and required observations carry their assertion messages"
)]
fn a_capability_that_does_not_load_is_refused_and_a_section_of_generated_blocks_only_does_not_load()
{
    // The profile refuses a section with nothing but generated blocks, so a
    // capability that loads has authored text in every section, and the one
    // that does not is named with its findings.
    let fixture = Fixture::new("[demo::run]", "");
    let document = read(fixture.root(), CAP);
    let (prefix, rest) = document.split_once("## Usage\n").expect("a Usage section");
    let (_, suffix) = rest.split_once("## Examples\n").expect("the next section");
    put(
        fixture.root(),
        CAP,
        &format!("{prefix}## Usage\n\n<!-- a note -->\n\n## Examples\n{suffix}"),
    );
    let error = on_disk(fixture.root(), |plan| {
        plan.assess_context("cap:omega#usage")
    })
    .expect_err("not loaded");
    assert!(
        matches!(&error, AssessError::CapabilityNotLoaded { .. }),
        "{error:?}"
    );
    assert!(error.to_string().contains("okf-section-empty"), "{error}");
    put(fixture.root(), CAP, &document);
    on_disk(fixture.root(), |plan| {
        plan.assess_context("cap:omega#usage")
    })
    .expect("loads again");
}

// --- hostile sizes ---------------------------------------------------------------

#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "writes through descriptor-relative publication, which only the Linux target provides"
)]
#[expect(
    clippy::expect_used,
    reason = "fixture prerequisites and required observations carry their assertion messages"
)]
fn a_huge_section_and_ten_thousand_named_symbols_are_recorded_and_judged() {
    // A Contract near the document bound.
    let line = "The window keeps the values it was given, in order, and no more.\n";
    let huge = format!("\n{}", line.repeat(12_000));
    let fixture = Fixture::new("[demo::run]", &huge);
    fixture.accept(CONTRACT);
    assert_eq!(fixture.currency(CONTRACT), Currency::Current);
    assert_eq!(fixture.owed(), Vec::<String>::new());

    // Ten thousand bound symbols, each named in the section: the context and
    // the obligations are found, and a record of ten thousand
    // inputs is over the document bound, so it is refused and nothing is
    // written.
    let named = |count: usize| {
        let lib = (0..count).fold(String::new(), |mut text, n| {
            let _ = writeln!(text, "pub fn f{n}() {{}}");
            text
        });
        let code = format!(
            "[{}]",
            (0..count)
                .map(|n| format!("demo::f{n}"))
                .collect::<Vec<_>>()
                .join(", ")
        );
        let spans = (0..count).fold(String::new(), |mut text, n| {
            let _ = write!(text, "`demo::f{n}` ");
            text
        });
        Fixture::with_lib(&lib, &code, &format!("\n{spans}\n"))
    };
    let fixture = named(10_000);
    let context = on_disk(fixture.root(), |plan| plan.assess_context(CONTRACT)).expect("a context");
    assert_eq!(context.symbols.len(), 10_000);
    assert!(context.symbols.iter().all(|symbol| symbol.named));
    assert_eq!(fixture.owed().len(), 1);
    let before = snapshot(fixture.root());
    let error = fixture
        .assess(CONTRACT, AssessmentVerdict::Accepted, Actor::Agent)
        .expect_err("over the bound");
    assert!(matches!(error, AssessError::Record(_)), "{error:?}");
    assert_eq!(snapshot(fixture.root()), before);

    // Its neighbour, eight thousand, fits: it is recorded, current, and one
    // edit names the one symbol that moved.
    let count = 8_000;
    let fixture = named(count);
    let assessed = fixture
        .assess(CONTRACT, AssessmentVerdict::Accepted, Actor::Agent)
        .expect("recorded");
    assert_eq!(assessed.record.inputs.len(), count + 1);
    assert_eq!(fixture.currency(CONTRACT), Currency::Current);
    fixture.edit(
        "src/lib.rs",
        "pub fn f7999() {}",
        "pub fn f7999() { let _ = 1; }",
    );
    assert_eq!(
        stale(&fixture.currency(CONTRACT)),
        [changed_input(InputKind::Symbol, "demo::f7999")]
    );
}

/// A directory link inside the root at `work` or `work/assessments`, with the
/// record of the section behind it, and a file where `work/assessments`
/// belongs, are each refused by `record_assessment` with the tree
/// byte-identical; the neighbour with real directories records, replacing the
/// file of the section.
#[cfg(unix)]
#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "writes through descriptor-relative publication, which only the Linux target provides"
)]
#[expect(
    clippy::expect_used,
    clippy::string_slice,
    reason = "a failed prerequisite or unexpected observation must fail this test at the point of use"
)]
fn an_assessment_is_never_written_through_a_linked_directory_and_a_real_one_records() {
    let request = AssessmentRequest::new(CONTRACT, AssessmentVerdict::Accepted, Actor::Agent);
    for link in ["work", "work/assessments"] {
        let fixture = Fixture::new("[demo::run]", "");
        let root = fixture.root();
        fixture
            .assess(CONTRACT, AssessmentVerdict::Rejected, Actor::Human)
            .expect("a valid original assessment");
        let original = read(root, ASSESSMENT);
        let error = on_disk(root, |plan| {
            // The plan is read before the link is made: the default package
            // discovery refuses a linked directory, and a library caller may
            // name other source roots.
            std::fs::rename(root.join(link), root.join("moved")).expect("moves");
            let up = "../".repeat(link.matches('/').count());
            std::os::unix::fs::symlink(format!("{up}moved"), root.join(link)).expect("links");
            let before = snapshot(root);
            let error = plan
                .record_assessment(root, &request)
                .expect_err("refused through the link");
            assert_eq!(snapshot(root), before, "{link}: nothing is written");
            error
        });
        assert!(
            matches!(
                &error,
                AssessError::Record(RecordError::Write { path, .. })
                    if path == link
            ),
            "{link}: {error:?}"
        );
        assert_eq!(
            read(root, &format!("moved{}", &ASSESSMENT[link.len()..])),
            original
        );
        // The neighbour: the directory is real again.
        std::fs::remove_file(root.join(link)).expect("unlinks");
        std::fs::rename(root.join("moved"), root.join(link)).expect("moves back");
        let assessed = fixture
            .assess(CONTRACT, AssessmentVerdict::Accepted, Actor::Agent)
            .expect("recorded");
        assert!(assessed.replaced, "{link}");
        assert_ne!(read(root, ASSESSMENT), original);
    }
    // A file where the directory belongs.
    let fixture = Fixture::new("[demo::run]", "");
    let root = fixture.root();
    put(root, "work/assessments", "a file\n");
    let before = snapshot(root);
    let error = fixture
        .assess(CONTRACT, AssessmentVerdict::Accepted, Actor::Agent)
        .expect_err("refused");
    assert!(
        matches!(
            &error,
            AssessError::Record(RecordError::Write { path, .. })
                if path == "work/assessments"
        ),
        "{error:?}"
    );
    assert_eq!(snapshot(root), before);
}

/// Record an assessment of `CONTRACT` with both SPDX lines, edit its text with
/// `edit`, then renew it with `options`. Returns the fixture, the text the
/// renewal found and the text it wrote.
#[expect(
    clippy::expect_used,
    reason = "a failed prerequisite must fail this test at the point of use"
)]
fn renew_edited_record(
    edit: impl FnOnce(String) -> String,
    options: RecordOptions,
) -> (Fixture, String, String) {
    let fixture = Fixture::new("[demo::run]", "");
    let first = RecordOptions::new()
        .copyright("Example Owner <owner@example.invalid>")
        .licence("MIT");
    let request =
        AssessmentRequest::new(CONTRACT, AssessmentVerdict::Accepted, Actor::Agent).options(first);
    on_disk(fixture.root(), |plan| {
        plan.record_assessment(fixture.root(), &request)
    })
    .expect("the first record is written with its licence lines");
    let edited = edit(read(fixture.root(), ASSESSMENT));
    put(fixture.root(), ASSESSMENT, &edited);
    let before = read(fixture.root(), ASSESSMENT);
    let renewal = AssessmentRequest::new(CONTRACT, AssessmentVerdict::Accepted, Actor::Agent)
        .options(options);
    let renewed = on_disk(fixture.root(), |plan| {
        plan.record_assessment(fixture.root(), &renewal)
    })
    .expect("the record is renewed");
    assert!(renewed.replaced);
    let after = read(fixture.root(), ASSESSMENT);
    (fixture, before, after)
}

#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "writes through descriptor-relative publication, which only the Linux target provides"
)]
fn a_renewal_keeps_the_comments_in_every_position_of_the_record() {
    // The format admits comments inside the inputs block, between its rows,
    // between verdict and by, after by and in the body; a renewal of a current
    // record owns none of them, so the renewed file is the edited file.
    let (fixture, before, after) = renew_edited_record(
        |text| {
            let text = text
                .replacen("inputs:\n", "inputs:\n  # inside the inputs block\n", 1)
                .replacen(
                    "  - kind: symbol\n",
                    "  # between rows\n  - kind: symbol\n",
                    1,
                )
                .replacen("verdict: accepted\n", "verdict: accepted\n# before by\n", 1)
                .replacen("by: agent\n", "by: agent\n# after by\n", 1)
                + "\n<!-- body comment -->\n";
            assert!(
                text.contains("  # between rows\n"),
                "the record has a row boundary to put the comment at"
            );
            text
        },
        RecordOptions::new(),
    );
    assert_eq!(after, before);
    assert_eq!(on_disk(fixture.root(), findings), []);
}

#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "writes through descriptor-relative publication, which only the Linux target provides"
)]
fn a_renewal_of_a_crlf_record_keeps_every_line_ending() {
    // A CRLF record is valid; the renewal writes its owned lines with the
    // ending each line already has, so the renewed file is the edited file
    // and no bare line feed appears in it.
    let (fixture, before, after) =
        renew_edited_record(|text| text.replace('\n', "\r\n"), RecordOptions::new());
    assert_eq!(after, before);
    assert!(!after.replace("\r\n", "").contains('\n'), "{after:?}");
    assert_eq!(on_disk(fixture.root(), findings), []);
}

#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "writes through descriptor-relative publication, which only the Linux target provides"
)]
fn a_renewal_of_a_record_with_verdict_before_inputs_keeps_one_verdict() {
    // The format admits the keys in any order. The renewal replaces the
    // verdict line where it stands, so the record keeps one verdict key.
    let (fixture, before, after) = renew_edited_record(
        |text| {
            text.replacen("verdict: accepted\n", "", 1).replacen(
                "inputs:\n",
                "verdict: accepted\ninputs:\n",
                1,
            )
        },
        RecordOptions::new(),
    );
    assert_eq!(after, before);
    assert_eq!(after.matches("\nverdict:").count(), 1, "{after}");
    assert_eq!(on_disk(fixture.root(), findings), []);
}

#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "writes through descriptor-relative publication, which only the Linux target provides"
)]
fn a_renewal_drops_the_timestamp_and_keeps_the_tags() {
    // The writer sets no timestamp, so the renewal owns the timestamp line and
    // removes it. The tags are not owned and are kept.
    let (fixture, before, after) = renew_edited_record(
        |text| {
            text.replacen(
                "inputs:\n",
                "tags: [kept]\ntimestamp: 2026-01-01T00:00:00Z\ninputs:\n",
                1,
            )
        },
        RecordOptions::new(),
    );
    assert!(
        before.contains("timestamp: 2026-01-01T00:00:00Z\n"),
        "{before}"
    );
    assert_eq!(
        after,
        before.replacen("timestamp: 2026-01-01T00:00:00Z\n", "", 1)
    );
    assert!(after.contains("tags: [kept]\n"), "{after}");
    assert_eq!(on_disk(fixture.root(), findings), []);
}

#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "writes through descriptor-relative publication, which only the Linux target provides"
)]
fn a_renewal_with_spdx_options_replaces_only_the_spdx_lines() {
    // The request's copyright and licence lines replace the first line of
    // their kind. The second copyright line and the hand-written comment are
    // not named by the request, so they stay where they are.
    let (fixture, _, after) = renew_edited_record(
        |text| {
            text.replacen(
                "type: Assessment\n",
                concat!(
                    "# SPDX-",
                    "FileCopyrightText: Second Owner <second@example.invalid>\n",
                    "# Kept by hand.\ntype: Assessment\n"
                ),
                1,
            )
        },
        RecordOptions::new()
            .copyright("Request Owner <request@example.invalid>")
            .licence("MIT"),
    );
    let header: Vec<&str> = after
        .lines()
        .take_while(|line| !line.starts_with("type:"))
        .collect();
    assert_eq!(
        header,
        [
            "---",
            concat!(
                "# SPDX-",
                "FileCopyrightText: Request Owner <request@example.invalid>"
            ),
            concat!("# SPDX-", "License-Identifier: MIT"),
            concat!(
                "# SPDX-",
                "FileCopyrightText: Second Owner <second@example.invalid>"
            ),
            "# Kept by hand.",
        ]
    );
    assert_eq!(on_disk(fixture.root(), findings), []);
}

#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "writes through descriptor-relative publication, which only the Linux target provides"
)]
#[expect(
    clippy::expect_used,
    reason = "a failed prerequisite must fail this test at the point of use"
)]
fn a_renewal_refuses_a_record_that_the_reference_scan_rejects() {
    // A renewal reads its text back through the checks a new record passes,
    // the reference scan included. A tracker reference in a header line that
    // the renewal keeps is refused, and the record is left as it was.
    let fixture = Fixture::new("[demo::run]", "");
    let request = AssessmentRequest::new(CONTRACT, AssessmentVerdict::Accepted, Actor::Agent);
    on_disk(fixture.root(), |plan| {
        plan.record_assessment(fixture.root(), &request)
    })
    .expect("the first record is written");
    let edited = read(fixture.root(), ASSESSMENT).replacen(
        "type: Assessment\n",
        // The banned token is joined at compile time so this committed source
        // carries no tracker reference; the scan sees the joined line at runtime.
        concat!("# Follows ", "#", "12.\ntype: Assessment\n"),
        1,
    );
    put(fixture.root(), ASSESSMENT, &edited);
    let refused = on_disk(fixture.root(), |plan| {
        plan.record_assessment(fixture.root(), &request)
    });
    assert!(
        matches!(
            refused,
            Err(AssessError::Record(RecordError::Invalid { .. }))
        ),
        "{refused:?}"
    );
    assert_eq!(read(fixture.root(), ASSESSMENT), edited);
}

#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "writes through descriptor-relative publication, which only the Linux target provides"
)]
fn a_renewal_replaces_a_licence_line_with_extra_spaces_and_adds_no_second_line() {
    // A licence line written with extra spaces is the header line the option
    // names, so the renewal replaces it and the file keeps exactly one licence line.
    let (_fixture, _before, after) = renew_edited_record(
        |text| {
            text.replacen(
                concat!("# SPDX-", "License-Identifier: MIT\n"),
                concat!("#  SPDX-", "License-Identifier:   MIT\n"),
                1,
            )
        },
        RecordOptions::new()
            .copyright("Example Owner <owner@example.invalid>")
            .licence("MIT"),
    );
    assert_eq!(
        after
            .matches(concat!("SPDX-", "License-Identifier:"))
            .count(),
        1,
        "{after}"
    );
    assert!(after.contains(concat!("\n# SPDX-", "License-Identifier: MIT\n")));
}

#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "writes through descriptor-relative publication, which only the Linux target provides"
)]
#[expect(
    clippy::expect_used,
    reason = "a missing SPDX line fails the test at the point of use"
)]
fn a_licence_line_a_renewal_adds_follows_the_copyright_line() {
    // A header that has its copyright line and lacks the licence line gets the
    // licence line after the copyright line, so the two lines keep their order.
    let (_fixture, _before, after) = renew_edited_record(
        |text| text.replacen(concat!("# SPDX-", "License-Identifier: MIT\n"), "", 1),
        RecordOptions::new()
            .copyright("Example Owner <owner@example.invalid>")
            .licence("MIT"),
    );
    let copyright = after
        .find(concat!("# SPDX-", "FileCopyrightText:"))
        .expect("the copyright line is kept");
    let licence = after
        .find(concat!("# SPDX-", "License-Identifier: MIT"))
        .expect("the licence line is added");
    assert!(copyright < licence, "{after}");
}

#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "writes through descriptor-relative publication, which only the Linux target provides"
)]
fn a_renewal_without_spdx_options_keeps_both_licence_lines_of_a_header() {
    // Only the first licence belongs to a renewal with SPDX options. Without
    // those options both lines stay byte for byte.
    const FIRST: &str = concat!("# SPDX-", "License-Identifier: MIT\n");
    const SECOND: &str = concat!("#  SPDX-", "License-Identifier:  CC-BY-4.0\n");
    let two_lines = |text: String| text.replacen(FIRST, &format!("{FIRST}{SECOND}"), 1);
    let (_, before, after) = renew_edited_record(two_lines, RecordOptions::new());
    assert!(before.contains(&format!("{FIRST}{SECOND}")));
    assert_eq!(after, before);

    let (_, before, after) = renew_edited_record(
        two_lines,
        RecordOptions::new()
            .copyright("Example Owner <owner@example.invalid>")
            .licence("Apache-2.0"),
    );
    assert_eq!(
        after,
        before.replacen(
            FIRST,
            concat!("# SPDX-", "License-Identifier: Apache-2.0\n"),
            1
        )
    );
}

#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "writes through descriptor-relative publication, which only the Linux target provides"
)]
fn a_renewal_without_spdx_options_keeps_a_copyright_only_header() {
    // A header with its copyright line and no licence line is kept as written.
    let (fixture, before, after) = renew_edited_record(
        |text| text.replacen(concat!("# SPDX-", "License-Identifier: MIT\n"), "", 1),
        RecordOptions::new(),
    );
    assert_eq!(after, before);
    assert_eq!(on_disk(fixture.root(), findings), []);
}
