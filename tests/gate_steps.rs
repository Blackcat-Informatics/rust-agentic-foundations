// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! Which changes let the merge gate leave out each of its two long steps, which hosted jobs
//! a change needs, and how both decisions stop when they cannot tell what changed.
//! The age of a dependency record that a release accepts is checked here too.
//!
//! The tests of both run the real `.githooks/gate-steps` or `.githooks/ci-plan` in a fixture
//! repository under the test target directory. One `git fast-import` stream writes
//! every history of a fixture, so there is no checkout, no signature and no user
//! configuration. The scripts only print their decision; no step or job runs.

use std::fmt::Write as _;
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

use Change::{Delete, Move, Write};
use Steps::{Both, Fuzz, Neither, Release};

const SCRIPT: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/.githooks/gate-steps");
const PLAN: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/.githooks/ci-plan");
const DEPENDENCIES: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/.githooks/dependencies");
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
    Delete(&'static str),
    Move(&'static str, &'static str),
}

impl Change {
    fn paths(&self) -> Vec<&'static str> {
        match self {
            Write(path) | Delete(path) => vec![*path],
            Move(from, to) => vec![*from, *to],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Steps {
    Both,
    /// The release tests alone.
    Release,
    /// The fuzz run alone.
    Fuzz,
    Neither,
}

impl Steps {
    fn release(self) -> bool {
        matches!(self, Both | Release)
    }

    fn fuzz(self) -> bool {
        matches!(self, Both | Fuzz)
    }
}

type Commits = &'static [&'static [Change]];

/// The commits of a candidate on top of `origin/main`, and the steps it runs.
///
/// INVARIANT: a step is left out only when the rule names every changed path as one that
/// it does not read. The rows are samples; `the_rule_names_what_each_step_does_not_read`
/// holds the extent of the rule.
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
    (Both, &[&[Write("crates/a/tests/a.rs")]]),
    (Both, &[&[Write("crates/raf-census/tests/fixtures/a.ttl")]]),
    (Both, &[&[Write("crates/raf-source/README.md")]]),
    (Both, &[&[Write("crates/cargo-raf-census-old/src/a.rs")]]),
    // The fuzz targets build and read none of these files.
    (Release, &[&[Write("src/lib.rs")]]),
    (Release, &[&[Delete("src/lib.rs")]]),
    (Release, &[&[Write("tests/a.rs")]]),
    (Release, &[&[Write("examples/a.rs")]]),
    (
        Release,
        &[&[Write("crates/cargo-raf-workplan/src/main.rs")]],
    ),
    (Release, &[&[Write("crates/raf-source/tests/a.rs")]]),
    (Release, &[&[Write("docs/guide.md"), Write("tests/a.rs")]]),
    // The release tests do not read the programs of the harness.
    (Fuzz, &[&[Write("fuzz/fuzz_targets/a.rs")]]),
    (
        Both,
        &[&[Write("fuzz/fuzz_targets/a.rs"), Write("tests/a.rs")]],
    ),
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
    (Neither, &[&[Write("docs/guide.md")]]),
    (Neither, &[&[Write("work/changes/a.md")]]),
    (Neither, &[&[Write("README.md")]]),
    (Neither, &[&[Write("README.md"), Write(WORKFLOW)]]),
    (Both, &[&[Write("LICENSES/MIT.txt")]]),
    (Neither, &[&[Write(".github/dependabot.yml")]]),
    (Neither, &[&[Write(".github/PULL_REQUEST_TEMPLATE.md")]]),
    // Names that resemble the directories, and names that a shell can misread.
    (Both, &[&[Write(".github-old/ci.yaml")]]),
    (Both, &[&[Write("docs-old/guide.md")]]),
    (Both, &[&[Write("a/docs/guide.md")]]),
    (Both, &[&[Write("crates/a/.github/workflows/ci.yaml")]]),
    (Both, &[&[Write("-n")]]),
    (Both, &[&[Write(r#""a\n.github/workflows/b.yml""#)]]),
    // A move counts under both names.
    (
        Release,
        &[&[Move("src/lib.rs", ".github/workflows/lib.yml")]],
    ),
    (Release, &[&[Move("docs/guide.md", "tests/guide.md")]]),
    (
        Neither,
        &[&[Move("docs/guide.md", ".github/workflows/guide.yml")]],
    ),
    (Both, &[&[Move(WORKFLOW, "ci.yaml")]]),
    // A candidate that changes workflow files alone, built on one that does not.
    (Release, &[&[Write("src/lib.rs")], &[Write(WORKFLOW)]]),
    (Both, &[&[Move(WORKFLOW, "ci.yaml")], &[Write(WORKFLOW)]]),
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
fn a_long_step_is_left_out_only_when_it_reads_none_of_the_changed_paths() {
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
        let mut expected = String::new();
        for (step, runs) in [
            ("test-release", steps.release()),
            ("fuzz-run", steps.fuzz()),
        ] {
            let notice = format!("leaving out {step}, which reads none of the changed paths:");
            assert_eq!(log.contains(&notice), !runs, "{paths:?}: {log}");
            if runs {
                expected.push_str(step);
                expected.push('\n');
                continue;
            }
            for path in &paths {
                assert!(
                    log.lines().any(|line| line.trim_start() == *path),
                    "the log names {path}: {log}"
                );
            }
        }
        assert_eq!(printed, expected, "{paths:?}: {log}");
    }
}

/// The patterns of the rule for paths, in order, each with the steps that it starts.
const RULE: [(&str, Steps); 6] = [
    ("docs/* | work/* | .github/*", Neither),
    (
        "tests/* | examples/* | src/* | crates/cargo-raf-census/* | \
         crates/cargo-raf-workplan/* | crates/raf-docs-contract/* | \
         crates/raf-source/tests/* | crates/raf-workplan/tests/*",
        Release,
    ),
    ("fuzz/fuzz_targets/*", Fuzz),
    ("*/*", Both),
    ("*.md", Neither),
    ("*", Both),
];

#[test]
#[expect(
    clippy::expect_used,
    reason = "a rule of another form fails the test with the message"
)]
fn the_rule_names_what_each_step_does_not_read() {
    // INVARIANT: a sample of paths cannot show that no other directory is left out, so a
    // wider rule has to change this list too.
    let script = include_str!("../.githooks/gate-steps").replace("\\\n", " ");
    let (_, body) = script
        .split_once("case ${path#\\\"} in\n")
        .expect("the rule starts");
    let (body, _) = body.split_once("esac").expect("the rule ends");
    let code = body
        .lines()
        .filter(|line| !line.trim_start().starts_with('#'))
        .collect::<Vec<_>>()
        .join(" ");
    let rule: Vec<(String, Steps)> = code
        .split(";;")
        .filter(|arm| !arm.trim().is_empty())
        .map(|arm| {
            let (pattern, action) = arm.split_once(')').expect("an arm has a pattern");
            let steps = match (
                action.contains("release=true"),
                action.contains("fuzz=true"),
            ) {
                (true, true) => Both,
                (true, false) => Release,
                (false, true) => Fuzz,
                (false, false) => Neither,
            };
            let words: Vec<_> = pattern.split_whitespace().collect();
            (words.join(" "), steps)
        })
        .collect();
    assert_eq!(
        rule,
        RULE.map(|(pattern, steps)| (pattern.to_owned(), steps))
    );
}

#[test]
#[expect(
    clippy::expect_used,
    reason = "a manifest that cannot be read fails the test with the message"
)]
fn the_fuzz_harness_builds_no_crate_that_the_rule_leaves_out() {
    // INVARIANT: a crate whose change does not start the fuzz run is none that the
    // harness builds, directly or through another crate.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut waiting = vec![root.join("fuzz/Cargo.toml")];
    let mut built: Vec<String> = Vec::new();
    while let Some(manifest) = waiting.pop() {
        let text = fs::read_to_string(&manifest).expect("the manifest is readable");
        for line in text.lines() {
            let name = line.split([' ', '.', '=']).next().unwrap_or_default();
            if name.contains("raf-")
                && root.join("crates").join(name).is_dir()
                && !built.iter().any(|crate_| crate_ == name)
            {
                built.push(name.to_owned());
                waiting.push(root.join("crates").join(name).join("Cargo.toml"));
            }
        }
    }
    assert!(built.iter().any(|name| name == "raf-source"), "{built:?}");
    let left_out: Vec<_> = RULE[1]
        .0
        .split(" | ")
        .filter_map(|pattern| pattern.strip_prefix("crates/")?.strip_suffix("/*"))
        .filter(|path| !path.contains('/'))
        .collect();
    assert_eq!(left_out.len(), 3, "{left_out:?}");
    for name in left_out {
        assert!(!built.iter().any(|crate_| crate_ == name), "{name}");
    }
}

/// The steps that the rule starts for `path`: those of its first matching pattern.
fn steps_of(path: &str) -> Steps {
    RULE.iter()
        .find(|(patterns, _)| {
            patterns
                .split(" | ")
                .any(|pattern| match pattern.split_once('*') {
                    Some(("", "/*")) => path.contains('/'),
                    Some((start, end)) => path.starts_with(start) && path.ends_with(end),
                    None => path == pattern,
                })
        })
        .map_or(Both, |(_, steps)| *steps)
}

#[test]
#[expect(
    clippy::expect_used,
    reason = "a source file that cannot be read fails the test with the message"
)]
fn a_file_that_a_fuzz_target_compiles_in_starts_the_fuzz_run() {
    // INVARIANT: a fuzz target can compile in a file from anywhere in the repository by a
    // path relative to its own directory, and a change to that file changes the target.
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut read = 0;
    for entry in fs::read_dir(root.join("fuzz/fuzz_targets")).expect("the targets are listed") {
        let target = entry.expect("the entry is readable").path();
        let text = fs::read_to_string(&target).expect("the target is readable");
        for literal in text.split('"').filter(|part| part.starts_with("../")) {
            let path = literal
                .strip_prefix("../../")
                .map_or_else(|| literal.replacen("..", "fuzz", 1), str::to_owned);
            assert!(root.join(&path).is_file(), "{path} is a file");
            assert!(steps_of(&path).fuzz(), "{} reads {path}", target.display());
            read += 1;
        }
    }
    assert!(read > 0, "the targets compile in no file");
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

/// The changes of a pull request, and whether it needs the build jobs.
///
/// INVARIANT: only the documents that the rule names leave the build jobs out. A path
/// of any other kind counts as code, a Markdown file inside a crate too.
const PLANS: &[(bool, &[Change])] = &[
    (
        false,
        &[
            Write("README.md"),
            Write("docs/guide.md"),
            Write("work/assessments/okf.md"),
            Write(".github/PULL_REQUEST_TEMPLATE.md"),
        ],
    ),
    (true, &[Write("docs/guide.md"), Write("src/lib.rs")]),
    (true, &[Write("crates/a/tests/fixtures/review.md")]),
    (true, &[Write("Cargo.lock")]),
    (true, &[Write("LICENSE-MULAN")]),
    (true, &[Write("LICENSES/MulanPSL-2.0.txt")]),
    (true, &[Write("unknown")]),
    (true, &[Write(WORKFLOW)]),
    (true, &[Delete("src/lib.rs")]),
    (true, &[Move("src/lib.rs", "docs/lib.md")]),
    (true, &[Write(r#""docs\n/a.md""#)]),
];

#[test]
fn only_the_named_documents_leave_out_the_code_jobs() {
    let candidates: Vec<_> = PLANS.iter().map(|(_, changes)| vec![*changes]).collect();
    let fixture = Fixture::new("plan", &candidates);

    for ((code, changes), tip) in PLANS.iter().zip(&fixture.tips) {
        let output = fixture.run(PLAN, &[ORIGIN_MAIN], *tip);
        let paths: Vec<_> = changes.iter().flat_map(Change::paths).collect();
        let log = String::from_utf8_lossy(&output.stderr);
        assert!(output.status.success(), "{paths:?}: {log}");
        let plan = String::from_utf8_lossy(&output.stdout).into_owned();
        let sources = plan.strip_prefix(&format!("code={code}\nsources="));
        assert!(sources.is_some(), "{paths:?}: {plan}");

        // The way back names the sources of the base. They have the same name exactly when
        // documents alone differ, so a saved test program is used for no other sources.
        let back = fixture.run(PLAN, &["HEAD", ORIGIN_MAIN], *tip);
        let back = String::from_utf8_lossy(&back.stdout).into_owned();
        let base = back.strip_prefix(&format!("code={code}\nsources="));
        assert!(base.is_some(), "{paths:?}: {back}");
        assert_eq!(sources == base, !code, "{paths:?}");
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
        (
            vec![ORIGIN_MAIN, "missing"],
            fixture.tips[0],
            "missing does not name a tree",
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

/// Write a stand-in for the dependency checker and return its target directory.
///
/// The shell writes the file, so no process of this test inherits it open.
#[expect(
    clippy::expect_used,
    reason = "a stand-in that cannot be written fails the test with the message"
)]
fn stand_in_checker(name: &str, script: &str) -> PathBuf {
    let target = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    let debug = target.join("debug");
    fs::create_dir_all(&debug).expect("create the fixture directory");
    let written = Command::new("bash")
        .args(["-c", r#"printf '%s' "$2" > "$1" && chmod +x "$1""#, "bash"])
        .arg(debug.join("cargo-raf-census"))
        .arg(script)
        .status()
        .expect("write the checker");
    assert!(written.success());
    target
}

#[test]
#[expect(
    clippy::expect_used,
    reason = "a script that cannot start fails the test with the message"
)]
fn a_dependency_record_outside_the_last_seven_days_is_refused() {
    // INVARIANT: a release needs a dependency record of the last seven days. One second
    // more, a time to come or no record stops it.
    const NOW: u64 = 1_000_000_000;
    const WEEK: u64 = 604_800;
    let target = stand_in_checker(
        "dependency-age",
        "#!/usr/bin/env bash\n[[ -n \"$CAPTURED\" ]] && echo \"$CAPTURED\"\n",
    );
    for (captured, accepted) in [
        (NOW.to_string(), true),
        ((NOW - WEEK).to_string(), true),
        ((NOW - WEEK - 1).to_string(), false),
        ((NOW + 1).to_string(), false),
        (String::new(), false),
    ] {
        let output = Command::new("bash")
            .args([DEPENDENCIES, "age"])
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .env("CARGO_TARGET_DIR", &target)
            .env("CAPTURED", &captured)
            .env("BASH_FUNC_date%%", format!("() {{ echo {NOW}; }}"))
            .output()
            .expect("run the age check");
        let log = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.success(), accepted, "{captured:?}: {log}");
    }
}

#[test]
#[expect(
    clippy::expect_used,
    reason = "a script that cannot start fails the test with the message"
)]
fn a_snapshot_row_that_hides_a_held_release_fails_the_dependency_check() {
    // INVARIANT: a `requires Rust` note can hide a newer held release, so the repository
    // check refuses it even though the library reports the note as advisory. A check
    // that fails keeps its report, which names the repair.
    // The stand-in lists the tracked manifests for `inputs` and prints the given
    // report for `check`; no other command is run.
    let checker = concat!(
        "#!/usr/bin/env bash\n",
        "case \"${!#}\" in\n",
        "  inputs) git ls-files -- '*Cargo.toml' '*Cargo.lock' | sed 's/^/file\\t/' ;;\n",
        "  check) printf '%s\\n' \"$CHECK_REPORT\"; exit \"$CHECK_STATUS\" ;;\n",
        "esac\n",
    );
    let target = stand_in_checker("dependency-check", checker);
    for (report, status, accepted) in [
        (
            "[suggested] Unchanged syn v3.0.14 (requires Rust 1.105)\n0 blocking",
            "0",
            false,
        ),
        (
            "[blocking] Unchanged syn v3.0.14 (available: v99.0.0)",
            "1",
            false,
        ),
        ("0 findings, 0 blocking", "0", true),
    ] {
        let output = Command::new("bash")
            .args([DEPENDENCIES, "check"])
            .current_dir(env!("CARGO_MANIFEST_DIR"))
            .env("CARGO_TARGET_DIR", &target)
            .env("CHECK_REPORT", report)
            .env("CHECK_STATUS", status)
            .output()
            .expect("run the dependency check");
        let log = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.success(), accepted, "{report}: {log}");
        let shown = String::from_utf8_lossy(&output.stdout);
        assert!(shown.contains(report), "the report is shown: {shown}");
    }
}

#[test]
#[expect(
    clippy::expect_used,
    reason = "a fixture that cannot be prepared or run fails the test with the message"
)]
fn a_failed_refresh_shows_the_cargo_output_without_url_secrets() {
    // INVARIANT: the output of a failed dry run names each Git source, and it reaches the
    // log of a hosted run. Each URL keeps its host and path, the diagnostic stays and the
    // refresh fails.
    let checker = concat!(
        "#!/usr/bin/env bash\n",
        "case \"${!#}\" in\n",
        "  input-id) echo id ;;\n",
        "  inputs) printf 'file\\tCargo.lock\\n' ;;\n",
        "esac\n",
    );
    let target = stand_in_checker("dependency-refresh", checker);
    let root = target.join("checkout");
    fs::create_dir_all(&root).expect("create the scratch checkout");
    git(&root, &["init", "--quiet"], Stdio::null());
    let output = isolated("bash", &root)
        .arg(Path::new(env!("CARGO_MANIFEST_DIR")).join(DEPENDENCIES))
        .arg("refresh")
        .env("CARGO_TARGET_DIR", &target)
        // A UTF-8 locale counts more characters as space than a word boundary does.
        .env("LC_ALL", "C.UTF-8")
        .env(
            "BASH_FUNC_cargo%%",
            "() { printf '%s\\n' \"$CARGO_SAYS\"; return 101; }",
        )
        .env(
            "CARGO_SAYS",
            "error: unable to update https://user:hunter2@host.test/r?tag=hunter2#hunter2\n\
             fetch https://host.test/q?token=prefix@hunter2\n\
             tab https://a.test/x\thttps://user:hunter2@b.test/y\n\
             wide https://host.test/w?token=prefix\u{2003}hunter2",
        )
        .output()
        .expect("run the refresh");
    let log = String::from_utf8_lossy(&output.stderr);
    assert!(!output.status.success(), "{log}");
    for kept in [
        "error: unable to update https://host.test/r\n",
        "fetch https://host.test/q\n",
        "tab https://a.test/x\thttps://b.test/y",
        "wide https://host.test/w\n",
    ] {
        assert!(log.contains(kept), "{log}");
    }
    assert!(!log.contains("hunter2"), "{log}");
}
