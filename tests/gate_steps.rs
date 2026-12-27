// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! Which changes let the merge gate leave out its two long steps, which hosted jobs
//! a change needs, and how both decisions stop when they cannot tell what changed.
//!
//! Each test runs the real `.githooks/gate-steps` or `.githooks/ci-plan` in a fixture
//! repository under the test target directory. One `git fast-import` stream writes
//! every history of a fixture, so there is no checkout, no signature and no user
//! configuration. The scripts only print their decision; no step or job runs.

use std::fmt::Write as _;
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use Change::{Delete, Move, Text, Write};
use Steps::{Both, Neither};

const SCRIPT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/.githooks/gate-steps");
const PLAN: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/.githooks/ci-plan");
const ORIGIN_MAIN: &str = "refs/remotes/origin/main";
const WORKFLOW: &str = ".github/workflows/ci.yaml";

/// The files of the commit that `origin/main` names. Each has its own content, so a
/// moved file is recognisable as a rename.
const BASE: &[Change] = &[
    Write(WORKFLOW),
    Write(".github/workflows/publish.yml"),
    Write(".github/dependabot.yml"),
    Write("docs/guide.md"),
    Write("src/lib.rs"),
];

/// One change of a commit. A path that Git quotes is written in its quoted form,
/// which the import stream and the script's log share.
enum Change {
    Write(&'static str),
    /// A file with this one line.
    Text(&'static str, &'static str),
    Delete(&'static str),
    Move(&'static str, &'static str),
}

impl Change {
    fn paths(&self) -> Vec<&'static str> {
        match self {
            Write(path) | Text(path, _) | Delete(path) => vec![*path],
            Move(from, to) => vec![*from, *to],
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Steps {
    Both,
    Neither,
}

type Commits = &'static [&'static [Change]];

/// The commits of a candidate on top of `origin/main`, and the steps it runs.
///
/// INVARIANT: only a change confined to `.github/workflows/` leaves the steps out.
/// The rows are samples. `the_rule_allows_one_directory` holds the extent of the rule.
const TABLE: &[(Steps, Commits)] = &[
    (Neither, &[&[Write(WORKFLOW)]]),
    (Neither, &[&[Write(".github/workflows/nested/new.yml")]]),
    (Neither, &[&[Delete(WORKFLOW)]]),
    (
        Neither,
        &[&[Move(WORKFLOW, ".github/workflows/renamed.yaml")]],
    ),
    (
        Neither,
        &[&[Write(WORKFLOW)], &[Write(".github/workflows/new.yml")]],
    ),
    (Neither, &[&[Write(r#"".github/workflows/a\nsrc/b.yml""#)]]),
    // No change at all, without and with a commit.
    (Both, &[]),
    (Both, &[&[]]),
    (Both, &[&[Write("crates/a/src/lib.rs")]]),
    (Both, &[&[Write("src/lib.rs")]]),
    (Both, &[&[Delete("src/lib.rs")]]),
    (Both, &[&[Write("tests/a.rs")]]),
    (Both, &[&[Write("examples/a.rs")]]),
    (Both, &[&[Write("fuzz/fuzz_targets/a.rs")]]),
    (Both, &[&[Write("fuzz/corpus/parse-source/a")]]),
    (Both, &[&[Write("Cargo.toml")]]),
    (Both, &[&[Write("Cargo.lock")]]),
    (Both, &[&[Write("crates/a/Cargo.toml")]]),
    (Both, &[&[Write("fuzz/Cargo.lock")]]),
    (Both, &[&[Write("rust-toolchain.toml")]]),
    (Both, &[&[Write("clippy.toml")]]),
    (Both, &[&[Write("deny.toml")]]),
    (Both, &[&[Write(".cargo/config.toml")]]),
    (Both, &[&[Write("Makefile")]]),
    (Both, &[&[Write(".githooks/gate-steps")]]),
    (Both, &[&[Write("docs/guide.md")]]),
    (Both, &[&[Write("work/changes/a.md")]]),
    (Both, &[&[Write("README.md")]]),
    (Both, &[&[Write("LICENSES/MIT.txt")]]),
    (Both, &[&[Write(".github/dependabot.yml")]]),
    (Both, &[&[Write(".github/PULL_REQUEST_TEMPLATE.md")]]),
    (Both, &[&[Write(".github/ISSUE_TEMPLATE/bug_report.yml")]]),
    // Names that resemble the directory, and names that a shell can misread.
    (Both, &[&[Write(".github/workflows-old/ci.yaml")]]),
    (Both, &[&[Write("crates/a/.github/workflows/ci.yaml")]]),
    (Both, &[&[Write("-n")]]),
    (Both, &[&[Write(r#""a\n.github/workflows/b.yml""#)]]),
    // A move into the directory, and out of it.
    (Both, &[&[Move("src/lib.rs", ".github/workflows/lib.yml")]]),
    (
        Both,
        &[&[Move("docs/guide.md", ".github/workflows/guide.yml")]],
    ),
    (
        Both,
        &[&[Move(
            ".github/dependabot.yml",
            ".github/workflows/dependabot.yml",
        )]],
    ),
    (Both, &[&[Move(WORKFLOW, "docs/ci.yaml")]]),
    (Both, &[&[Move(WORKFLOW, ".github/ci.yaml")]]),
    // A candidate that changes workflow files alone, built on one that does not.
    (Both, &[&[Write("src/lib.rs")], &[Write(WORKFLOW)]]),
    (
        Both,
        &[&[Move(WORKFLOW, "docs/ci.yaml")], &[Write(WORKFLOW)]],
    ),
];

/// A command in the fixture that reads no Git setting from outside it.
fn isolated(program: &str, root: &Path) -> Command {
    let mut command = Command::new(program);
    command
        .current_dir(root)
        .env("GIT_DIR", root.join(".git"))
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env_remove("GIT_CONFIG_COUNT")
        .env_remove("GIT_CONFIG_PARAMETERS")
        .env_remove("GIT_COMMON_DIR")
        .env_remove("GIT_OBJECT_DIRECTORY");
    command
}

#[expect(
    clippy::expect_used,
    reason = "a git command that cannot start fails the fixture with the message"
)]
fn git(root: &Path, args: &[&str], input: Stdio) {
    let output = isolated("git", root)
        .args(args)
        .stdin(input)
        .output()
        .expect("git starts in the fixture");
    assert!(output.status.success(), "git {args:?}: {output:?}");
}

/// An import stream of commits. A commit is named by its mark, so no history needs a
/// ref of its own.
#[derive(Default)]
struct Stream {
    text: String,
    commits: usize,
}

impl Stream {
    /// Append a commit to `reference`, on `parent` or as a root, and return its mark.
    #[expect(
        clippy::expect_used,
        reason = "formatting into a string fails the fixture with the message"
    )]
    fn commit(&mut self, reference: &str, parent: Option<usize>, changes: &[Change]) -> usize {
        self.commits += 1;
        let mark = self.commits;
        let from = parent.map_or_else(String::new, |parent| format!("from :{parent}\n"));
        write!(
            self.text,
            "commit {reference}\nmark :{mark}\n\
             committer Fixture <fixture@example.invalid> 0 +0000\ndata 0\n{from}"
        )
        .expect("the commit is formatted");
        for change in changes {
            let written = match change {
                Write(path) => self.file(path, &format!("{mark} {path}\n")),
                Text(path, line) => self.file(path, &format!("{line}\n")),
                Delete(path) => writeln!(self.text, "D {path}"),
                Move(from, to) => writeln!(self.text, "R {from} {to}"),
            };
            written.expect("the change is formatted");
        }
        mark
    }

    fn file(&mut self, path: &str, text: &str) -> std::fmt::Result {
        let length = text.len();
        writeln!(self.text, "M 100644 inline {path}\ndata {length}\n{text}")
    }
}

/// A repository whose `origin/main` is the base commit.
struct Fixture {
    root: PathBuf,
    /// The import's `:mark object-name` lines.
    marks: String,
    /// The mark of a commit that shares no history with `origin/main`.
    unrelated: usize,
    /// The mark of the last commit of each candidate.
    tips: Vec<usize>,
}

impl Fixture {
    #[expect(
        clippy::expect_used,
        reason = "a fixture that cannot be written fails the test with the message"
    )]
    fn new(name: &str, candidates: &[Vec<&[Change]>]) -> Self {
        let root = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join("gate-steps")
            .join(name);
        if root.exists() {
            fs::remove_dir_all(&root).expect("the previous fixture is removed");
        }
        fs::create_dir_all(&root).expect("the fixture directory is created");

        let mut stream = Stream::default();
        let base = stream.commit(ORIGIN_MAIN, None, BASE);
        let unrelated = stream.commit("refs/heads/unrelated", None, &[Write(WORKFLOW)]);
        let tips = candidates
            .iter()
            .map(|commits| {
                commits.iter().fold(base, |parent, changes| {
                    stream.commit("refs/heads/candidates", Some(parent), changes)
                })
            })
            .collect();
        let input = root.join("stream");
        fs::write(&input, stream.text).expect("the import stream is written");

        git(&root, &["init", "--quiet", "--template="], Stdio::null());
        // One pack holds every object, so the fixture stays a few files.
        git(
            &root,
            &[
                "-c",
                "fastimport.unpackLimit=1",
                "fast-import",
                "--quiet",
                "--export-marks=marks",
            ],
            File::open(&input)
                .expect("the import stream is readable")
                .into(),
        );
        let marks = fs::read_to_string(root.join("marks")).expect("the marks are readable");
        Self {
            root,
            marks,
            unrelated,
            tips,
        }
    }

    fn gate_steps(&self, mark: usize) -> Output {
        self.run(SCRIPT, &[], mark)
    }

    /// Run `script` with the commit of `mark` as `HEAD`.
    #[expect(
        clippy::expect_used,
        reason = "a script that cannot start fails the test with the message"
    )]
    fn run(&self, script: &str, args: &[&str], mark: usize) -> Output {
        let prefix = format!(":{mark} ");
        let commit = self
            .marks
            .lines()
            .find_map(|line| line.strip_prefix(&prefix))
            .expect("the import names every mark");
        git(
            &self.root,
            &["update-ref", "--no-deref", "HEAD", commit],
            Stdio::null(),
        );
        isolated(script, &self.root)
            .args(args)
            .output()
            .expect("the script starts")
    }
}

#[test]
fn only_a_change_confined_to_workflow_files_leaves_out_the_long_steps() {
    let candidates: Vec<_> = TABLE.iter().map(|(_, commits)| commits.to_vec()).collect();
    let fixture = Fixture::new("table", &candidates);

    for ((steps, commits), tip) in TABLE.iter().zip(&fixture.tips) {
        let output = fixture.gate_steps(*tip);
        let paths: Vec<_> = commits
            .iter()
            .flat_map(|changes| changes.iter().flat_map(Change::paths))
            .collect();
        let log = String::from_utf8_lossy(&output.stderr);
        assert!(output.status.success(), "{paths:?}: {log}");
        let printed = String::from_utf8_lossy(&output.stdout);
        match steps {
            Both => assert_eq!(printed, "test-release\nfuzz-run\n", "{paths:?}: {log}"),
            Neither => {
                assert_eq!(printed, "", "{paths:?}: {log}");
                assert!(
                    log.contains("leaving out test-release and fuzz-run"),
                    "the log names both steps: {log}"
                );
                for path in paths {
                    assert!(
                        log.lines().any(|line| line.trim_start() == path),
                        "the log names {path}: {log}"
                    );
                }
            }
        }
    }
}

#[test]
fn the_rule_allows_one_directory() {
    // INVARIANT: one pattern lets a path leave the steps out: the workflow directory,
    // plain and as Git quotes it. A sample of paths cannot show that no other directory
    // is allowed, so a wider rule has to change this list too.
    let script = include_str!("../.githooks/gate-steps");
    let rule: Vec<_> = script
        .lines()
        .map(str::trim)
        .skip_while(|line| *line != "case $path in")
        .take_while(|line| *line != "esac")
        .collect();
    assert_eq!(
        rule,
        [
            "case $path in",
            r#".github/workflows/* | \".github/workflows/*) workflows_only=true ;;"#,
            "*)",
            "workflows_only=false",
            "break",
            ";;",
        ]
    );
}

#[test]
fn a_base_that_is_missing_or_unrelated_stops_the_gate() {
    // INVARIANT: an unknown base is an error, never a reason to leave a step out, so
    // the script prints no step and fails with a message that names the ref.
    let workflow: &[Change] = &[Write(WORKFLOW)];
    let fixture = Fixture::new("base", &[vec![workflow]]);
    let unrelated = fixture.gate_steps(fixture.unrelated);
    git(
        &fixture.root,
        &["update-ref", "-d", ORIGIN_MAIN],
        Stdio::null(),
    );
    let missing = fixture.gate_steps(fixture.tips[0]);
    for (output, message) in [
        (unrelated, "found no commit that refs/remotes/origin/main"),
        (missing, "refs/remotes/origin/main does not name a commit"),
    ] {
        let log = String::from_utf8_lossy(&output.stderr);
        assert!(!output.status.success(), "the gate stops: {log}");
        assert!(output.stdout.is_empty(), "no step is printed: {log}");
        assert!(log.contains(message), "the message names the ref: {log}");
    }
}

/// The changes of a pull request, and whether it needs the build jobs and the macOS
/// jobs.
///
/// INVARIANT: only the documents that the rule names leave the build jobs out. A path
/// of any other kind counts as code, a Markdown file inside a crate too.
const PLANS: &[(bool, bool, &[Change])] = &[
    (
        false,
        false,
        &[
            Write("README.md"),
            Write("docs/guide.md"),
            Write("work/assessments/okf.md"),
            Write(".github/PULL_REQUEST_TEMPLATE.md"),
        ],
    ),
    (
        false,
        false,
        &[Text("docs/guide.md", "It builds on macOS.")],
    ),
    (true, false, &[Write("docs/guide.md"), Write("src/lib.rs")]),
    (true, false, &[Write("crates/a/tests/fixtures/review.md")]),
    (true, false, &[Write("Cargo.lock")]),
    (true, false, &[Write("LICENSE-MULAN")]),
    (true, false, &[Write("LICENSES/MulanPSL-2.0.txt")]),
    (true, false, &[Write("unknown")]),
    (true, false, &[Write(WORKFLOW)]),
    (true, false, &[Delete("src/lib.rs")]),
    (true, false, &[Move("src/lib.rs", "docs/lib.md")]),
    (true, false, &[Write(r#""docs\n/a.md""#)]),
    (
        true,
        true,
        &[Text("src/lib.rs", r#"#[cfg(not(target_os = "linux"))]"#)],
    ),
    (
        true,
        true,
        &[Text("src/lib.rs", r#"#[cfg(target_arch = "aarch64")]"#)],
    ),
    (true, true, &[Text("src/lib.rs", "#[cfg(unix)]")]),
    (
        true,
        true,
        &[Text("src/lib.rs", "use std::os::unix::fs::MetadataExt;")],
    ),
    (
        true,
        true,
        &[Text("src/lib.rs", "use std::os::linux::fs::MetadataExt;")],
    ),
    (true, true, &[Text("src/lib.rs", "use std::os::unix;")]),
    (true, true, &[Text("src/lib.rs", "use std::os::{")]),
    (true, true, &[Text("src/lib.rs", "        fd::OwnedFd,")]),
    (true, false, &[Text("src/lib.rs", "use std::path::Path;")]),
    (true, true, &[Text(WORKFLOW, "runs-on: macos-26")]),
    (true, true, &[Write("crates/raf-source/src/tree/disk.rs")]),
];

#[test]
fn only_the_named_documents_leave_out_the_code_jobs_and_macos_code_adds_its_jobs() {
    let candidates: Vec<_> = PLANS.iter().map(|(_, _, changes)| vec![*changes]).collect();
    let fixture = Fixture::new("plan", &candidates);

    for ((code, macos, changes), tip) in PLANS.iter().zip(&fixture.tips) {
        let output = fixture.run(PLAN, &[ORIGIN_MAIN], *tip);
        let paths: Vec<_> = changes.iter().flat_map(Change::paths).collect();
        let log = String::from_utf8_lossy(&output.stderr);
        assert!(output.status.success(), "{paths:?}: {log}");
        assert_eq!(
            String::from_utf8_lossy(&output.stdout),
            format!("code={code}\nmacos={macos}\n"),
            "{paths:?}"
        );
    }

    // INVARIANT: a decision that cannot be made fails, so no job is left out by mistake.
    // The first commit is the base, so nothing changes from it to itself.
    for (args, mark, message) in [
        (vec![], fixture.tips[0], "name one base commit"),
        (
            vec!["missing"],
            fixture.tips[0],
            "missing does not name a commit",
        ),
        (vec![ORIGIN_MAIN], 1, "nothing changes from"),
    ] {
        let output = fixture.run(PLAN, &args, mark);
        let log = String::from_utf8_lossy(&output.stderr);
        assert!(!output.status.success(), "the script stops: {log}");
        assert!(output.stdout.is_empty(), "no decision is printed: {log}");
        assert!(log.contains(message), "the message names the cause: {log}");
    }
}
