// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! Shared fixtures: a repository written to a scratch directory, the runner
//! of the built binary in both shapes of its argument vector, a snapshot of
//! every byte below a directory, and the documents the cases are made of.

#![allow(
    dead_code,
    reason = "each test binary uses a part of the shared support"
)]

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use raf_workplan::{Gate, SyncOptions};

pub(crate) mod completion;
pub(crate) mod history;
pub(crate) mod rdf;
pub(crate) mod retirement;

pub(crate) use raf_fixtures::{assessed, strict};
#[cfg(unix)]
pub(crate) mod stubs;

/// The built binary.
pub(crate) const BINARY: &str = env!("CARGO_BIN_EXE_cargo-raf-workplan");

/// The copyright text of an index the fixtures create.
pub(crate) const COPYRIGHT: &str = "2026 Example Org <dev@example.org>";
/// The licence identifier of an index the fixtures create.
pub(crate) const LICENCE: &str = "CC-BY-4.0";

/// Where the coverage record lives.
pub(crate) const COVERAGE: &str = "work/coverage/default.md";

/// The coverage record that enforces nothing: `scope: []` and no exclusion.
pub(crate) const OPEN_COVERAGE: &str =
    "---\ntype: Coverage\nid: coverage:default\nscope: []\nexclusions: []\n---\n";

/// A unique directory under the system temporary directory, removed on drop.
pub(crate) struct Scratch(purrdf_testkit::TempDir, purrdf_testkit::TempDir);

impl Scratch {
    #[expect(
        clippy::expect_used,
        reason = "fixture prerequisites and required observations carry their assertion messages"
    )]
    pub(crate) fn new(tag: &str) -> Self {
        let parent = std::env::temp_dir();
        // A Unix temporary directory may be reached through a link (macOS), and
        // root discovery returns the canonical path. On Windows the
        // canonical form is a verbatim path that not every program takes.
        #[cfg(unix)]
        let parent = fs::canonicalize(parent).expect("a canonical temporary parent");
        Self::in_dir(&parent, tag)
    }

    #[expect(
        clippy::panic,
        reason = "the assertion reports the unexpected outcome and terminates the test"
    )]
    fn in_dir(parent: &Path, tag: &str) -> Self {
        let directory = || {
            purrdf_testkit::TempDir::new_in(parent)
                .unwrap_or_else(|error| panic!("create {tag} fixture directory: {error}"))
        };
        Self(directory(), directory())
    }

    pub(crate) fn path(&self) -> &Path {
        self.0.path()
    }

    /// The directory a real `cargo` run in this scratch directory builds into:
    /// a sibling of it, so that the build writes nothing below the tree that is
    /// run against and snapshotted, and removed with it.
    pub(crate) fn target(&self) -> PathBuf {
        self.1.path().to_path_buf()
    }

    /// The text of a `.cargo/config.toml` that gives this scratch directory
    /// its own target and build directories. Two fixtures that name the same
    /// package at the same version and path relative to their root share a
    /// build fingerprint, so a shared directory lets one fixture's `cargo`
    /// rewrite, lock or run an executable another one is using.
    pub(crate) fn cargo_config(&self) -> String {
        let target = self.target();
        format!(
            "[build]\ntarget-dir = '{0}'\nbuild-dir = '{0}'\n",
            target.display()
        )
    }
}

/// A repository on a disk: a Cargo workspace of one package, `demo`, and the
/// documents written into it.
pub(crate) struct Repo {
    scratch: Scratch,
}

impl Repo {
    /// A workspace with the package `demo` and no document.
    pub(crate) fn bare(tag: &str) -> Self {
        Self::bare_with(Scratch::new(tag))
    }

    /// A workspace located under an explicit fixture directory.
    pub(crate) fn bare_in(parent: &Path, tag: &str) -> Self {
        Self::bare_with(Scratch::in_dir(parent, tag))
    }

    fn bare_with(scratch: Scratch) -> Self {
        let repo = Self { scratch };
        repo.put(
            "Cargo.toml",
            "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[workspace]\n",
        );
        repo.put(
            "Cargo.lock",
            "version = 4\n\n[[package]]\nname = \"demo\"\nversion = \"0.1.0\"\n",
        );
        repo.put(
            "src/lib.rs",
            "#[doc = \"A documented function.\\n\\n```\\ndemo::real();\\n```\"]\npub fn real() {}\n",
        );
        repo.put("tests/it.rs", "#[test]\nfn case() {}\n");
        // No explicit scope, exclusions or ceilings: automatic package scope
        // and the default zero orphan-line ceilings remain active.
        repo.put(COVERAGE, OPEN_COVERAGE);
        repo
    }

    /// Keep real Cargo output in this fixture's separately owned directory.
    pub(crate) fn separate_cargo_output(&self) {
        self.put(".cargo/config.toml", &self.scratch.cargo_config());
    }

    /// The roadmap repository, with its index created by the library.
    pub(crate) fn synced(tag: &str, missing_binding: bool) -> Self {
        let repo = Self::roadmap(tag, missing_binding);
        repo.sync();
        repo
    }

    /// One capability in each state and one open change, no index.
    ///
    /// * `alpha` is delivered, bound to code and a test.
    /// * `beta` is implementing; its code list holds `demo::real` and, when
    ///   `missing_binding`, `demo::missing`, which does not resolve; its test
    ///   and example lists are empty.
    /// * `gamma` is designed and `delta` is considered, with a PROPOSED block
    ///   of the change `grow` in its Contract.
    /// * `grow` lists `beta`, `gamma` and `delta`.
    pub(crate) fn roadmap(tag: &str, missing_binding: bool) -> Self {
        let repo = Self::bare(tag);
        let code = if missing_binding {
            "[demo::real, demo::missing]"
        } else {
            "[demo::real]"
        };
        repo.put(
            "docs/capabilities/alpha.md",
            &capability(
                "alpha",
                "delivered",
                [
                    "[demo::real]",
                    "[demo::test_crate::it::case]",
                    "[demo::real]",
                ],
                "[]",
                &[("Verification", BLOCKS)],
            ),
        );
        repo.put(
            "docs/capabilities/beta.md",
            &capability(
                "beta",
                "implementing",
                [code, "[]", "[]"],
                "[cap:alpha]",
                &[],
            ),
        );
        repo.put(
            "docs/capabilities/gamma.md",
            &capability("gamma", "designed", ["[]", "[]", "[]"], "[cap:alpha]", &[]),
        );
        repo.put(
            "docs/capabilities/delta.md",
            &capability(
                "delta",
                "considered",
                ["[]", "[]", "[]"],
                "[]",
                &[(
                    "Contract",
                    "\n> [!PROPOSED change:grow]\n> Delta reads streams as they arrive.\n>\n> It never buffers a whole document.\n",
                )],
            ),
        );
        repo.put(
            "work/changes/grow.md",
            &change(
                "grow",
                "[cap:beta, cap:gamma, cap:delta]",
                &[
                    "cap:beta#contract",
                    "cap:gamma#contract",
                    "cap:delta#contract",
                ],
            ),
        );
        repo
    }

    pub(crate) fn root(&self) -> &Path {
        self.scratch.path()
    }

    /// Read the actual model and require the capability's persistent identity,
    /// authored path and current state at a lifecycle boundary.
    #[expect(
        clippy::expect_used,
        clippy::panic,
        reason = "a failed prerequisite or unexpected observation must fail this test at the point of use"
    )]
    pub(crate) fn assert_capability(&self, slug: &str, state: &str) {
        let opened = Gate::workspace(self.root())
            .open()
            .expect("the fixture opens");
        let plan = opened.workplan();
        let id = format!("cap:{slug}");
        let capability = plan
            .capabilities()
            .iter()
            .find(|capability| capability.value().header.id == id)
            .unwrap_or_else(|| panic!("the model has no {id}"));
        assert_eq!(capability.path(), format!("docs/capabilities/{slug}.md"));
        assert_eq!(capability.value().state.name(), state);
    }

    /// The strict-clean repository of [`strict`] with the capability document
    /// `capability` and the `strictness` line `record` in its coverage record,
    /// synced.
    pub(crate) fn strict(tag: &str, capability: &str, record: &str) -> Self {
        let repo = Self::bare(tag);
        for (path, text) in strict::source_files() {
            repo.put(path, &text);
        }
        repo.put(strict::CAPABILITY, capability);
        repo.put(strict::COVERAGE, &strict::coverage(record));
        repo.sync();
        repo
    }

    /// Give each authored section `change` affects a current accepted
    /// assessment of the documents as they stand, through the library's
    /// `record_assessment`; return the paths written.
    pub(crate) fn assess(&self, change: &str) -> Vec<String> {
        assessed::assess_on_disk(self.root(), change)
    }

    /// Write `text` at `path`, creating the directories.
    #[expect(
        clippy::expect_used,
        clippy::panic,
        reason = "a failed prerequisite or unexpected observation must fail this test at the point of use"
    )]
    pub(crate) fn put(&self, path: &str, text: &str) {
        let target = self.root().join(path);
        fs::create_dir_all(target.parent().expect("a parent"))
            .unwrap_or_else(|e| panic!("cannot create the directory of {path}: {e}"));
        fs::write(&target, text).unwrap_or_else(|e| panic!("cannot write {path}: {e}"));
    }

    /// The text of the file `path`.
    #[expect(
        clippy::panic,
        reason = "the assertion reports the unexpected outcome and terminates the test"
    )]
    pub(crate) fn read(&self, path: &str) -> String {
        fs::read_to_string(self.root().join(path))
            .unwrap_or_else(|e| panic!("cannot read {path}: {e}"))
    }

    /// Replace the first `from` in the file `path` with `to`.
    pub(crate) fn edit(&self, path: &str, from: &str, to: &str) {
        let text = self.read(path);
        assert!(text.contains(from), "{path} has no `{from}`");
        self.put(path, &text.replacen(from, to, 1));
    }

    /// Sync the generated blocks with the library, creating the index.
    ///
    /// The computed edits are written as plain files. Descriptor-relative
    /// publication is Linux-only, and the tests that use this fixture read the
    /// synced state rather than the publication path.
    #[expect(
        clippy::expect_used,
        reason = "fixture prerequisites and required observations carry their assertion messages"
    )]
    pub(crate) fn sync(&self) {
        let opened = Gate::workspace(self.root()).open().expect("a repository");
        let plan = opened.workplan();
        let report = plan
            .sync(&SyncOptions::new(COPYRIGHT, LICENCE))
            .expect("a sync");
        assert!(
            report.diagram_assets.is_none(),
            "the fixture sync writes no diagram assets"
        );
        for (path, text) in &report.edits {
            let target = self.root().join(path.as_str());
            if let Some(parent) = target.parent() {
                fs::create_dir_all(parent).expect("a fixture directory");
            }
            fs::write(&target, text).expect("the synced fixture file");
        }
    }

    /// Every file below the root.
    pub(crate) fn snapshot(&self) -> BTreeMap<String, Vec<u8>> {
        snapshot(self.root())
    }

    /// The findings of the library over the repository, as the binary prints
    /// them in text.
    pub(crate) fn gate_lines(&self) -> Vec<String> {
        Gate::workspace(self.root())
            .check()
            .iter()
            .map(ToString::to_string)
            .collect()
    }

    /// A command that runs the binary in the root.
    pub(crate) fn run(&self, args: &[&str]) -> Run {
        run_in(self.root(), Shape::Direct, args)
    }

    /// Run the binary in the root in both shapes and require equal results.
    pub(crate) fn both(&self, args: &[&str]) -> Run {
        run_both(self.root(), args)
    }

    /// Run the binary in the root in both shapes and require equal results
    /// once the run time of a kill (`in <seconds> s and was killed`), which two
    /// runs of the same command measure apart, is written `<t>` in each.
    pub(crate) fn both_timed(&self, args: &[&str]) -> Run {
        let direct = run_in(self.root(), Shape::Direct, args).without_run_time();
        let cargo = run_in(self.root(), Shape::Cargo, args).without_run_time();
        assert_eq!(direct, cargo, "the two shapes of {args:?} differ");
        direct
    }

    /// Run a command that writes in both shapes, each from the same starting
    /// tree, and require the same result and the same tree afterwards. The
    /// tree is left as the command made it.
    pub(crate) fn both_writing(&self, args: &[&str]) -> Run {
        let before = self.snapshot();
        let direct = run_in(self.root(), Shape::Direct, args);
        let written = self.snapshot();
        self.restore(&before);
        let cargo = run_in(self.root(), Shape::Cargo, args);
        assert_eq!(direct, cargo, "the two shapes of {args:?} differ");
        assert_eq!(
            self.snapshot(),
            written,
            "the two shapes of {args:?} wrote differently"
        );
        direct
    }

    /// Put the tree back as a snapshot recorded it.
    #[expect(
        clippy::expect_used,
        reason = "fixture prerequisites and required observations carry their assertion messages"
    )]
    pub(crate) fn restore(&self, snapshot: &BTreeMap<String, Vec<u8>>) {
        for entry in fs::read_dir(self.root()).expect("list the root") {
            let path = entry.expect("an entry").path();
            if path.is_dir() {
                fs::remove_dir_all(&path).expect("remove a directory");
            } else {
                fs::remove_file(&path).expect("remove a file");
            }
        }
        for (path, bytes) in snapshot {
            if let Some(dir) = path.strip_suffix('/') {
                fs::create_dir_all(self.root().join(dir)).expect("a directory");
            } else {
                self.put_bytes(path, bytes);
            }
        }
    }

    #[expect(
        clippy::expect_used,
        reason = "fixture prerequisites and required observations carry their assertion messages"
    )]
    fn put_bytes(&self, path: &str, bytes: &[u8]) {
        let target = self.root().join(path);
        fs::create_dir_all(target.parent().expect("a parent")).expect("a directory");
        fs::write(target, bytes).expect("a file");
    }

    /// `--root <root>` followed by `args`, in both shapes.
    pub(crate) fn rooted(&self, args: &[&str]) -> Run {
        let root = self.root().to_string_lossy().into_owned();
        let mut all = vec!["--root", root.as_str()];
        all.extend_from_slice(args);
        run_both(&elsewhere(), &all)
    }
}

/// A directory that is not in any Cargo workspace and is not the cargo
/// directory of the test: where a rooted run starts.
pub(crate) fn elsewhere() -> PathBuf {
    std::env::temp_dir()
}

/// A shape of the argument vector.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Shape {
    /// `cargo-raf-workplan <command>`.
    Direct,
    /// `cargo-raf-workplan raf-workplan <command>`, as cargo runs a subcommand.
    Cargo,
}

/// What a run of the binary did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Run {
    pub(crate) code: i32,
    pub(crate) stdout: String,
    pub(crate) stderr: String,
}

impl Run {
    /// The lines of standard output.
    pub(crate) fn lines(&self) -> Vec<&str> {
        self.stdout.lines().collect()
    }

    /// Require the exit code.
    pub(crate) fn expect(self, code: i32) -> Self {
        assert_eq!(self.code, code, "{self:#?}");
        self
    }

    /// The run with the seconds of each `in <seconds> s and was killed` in
    /// its output written `<t>`.
    pub(crate) fn without_run_time(self) -> Self {
        Self {
            code: self.code,
            stdout: without_run_time(&self.stdout),
            stderr: without_run_time(&self.stderr),
        }
    }
}

/// `text` with the seconds before each ` s and was killed` written `<t>`.
#[expect(
    clippy::string_slice,
    reason = "the test requires a valid UTF-8 span from the fixture or checked operation"
)]
fn without_run_time(text: &str) -> String {
    const KILLED: &str = " s and was killed";
    let mut out = String::new();
    let mut rest = text;
    while let Some(at) = rest.find(KILLED) {
        let head = &rest[..at];
        let seconds = head.trim_end_matches(|c: char| c.is_ascii_digit() || c == '.');
        out.push_str(seconds);
        out.push_str("<t>");
        out.push_str(KILLED);
        rest = &rest[at + KILLED.len()..];
    }
    out.push_str(rest);
    out
}

/// The command for the binary: closed standard input, the environment of the
/// test with Cargo output and inherited Git selectors removed for this
/// independently rooted fixture. A case can explicitly supply its own selectors.
pub(crate) fn command(dir: &Path, shape: Shape, args: &[&str]) -> Command {
    let mut command = Command::new(BINARY);
    command
        .current_dir(dir)
        .stdin(Stdio::null())
        .env_remove("CARGO_TARGET_DIR");
    for name in [
        "GIT_DIR",
        "GIT_WORK_TREE",
        "GIT_COMMON_DIR",
        "GIT_INDEX_FILE",
        "GIT_OBJECT_DIRECTORY",
        "GIT_ALTERNATE_OBJECT_DIRECTORIES",
        "GIT_PREFIX",
    ] {
        command.env_remove(name);
    }
    if shape == Shape::Cargo {
        command.arg("raf-workplan");
    }
    command.args(args);
    command
}

/// Run the binary in `dir` in one shape.
pub(crate) fn run_in(dir: &Path, shape: Shape, args: &[&str]) -> Run {
    finish(&mut command(dir, shape, args))
}

/// Run a prepared command to its end.
#[expect(
    clippy::expect_used,
    reason = "fixture prerequisites and required observations carry their assertion messages"
)]
pub(crate) fn finish(command: &mut Command) -> Run {
    let output = command.output().expect("the binary runs");
    Run {
        code: output.status.code().expect("an exit code, not a signal"),
        stdout: purrdf_testkit::text::stdout_utf8(&output),
        stderr: purrdf_testkit::text::stderr_utf8(&output),
    }
}

/// Run the binary in `dir` as `cargo-raf-workplan <args>` and as `cargo-raf-workplan
/// workplan <args>`, require the two to agree in every byte and every code,
/// and return the result.
pub(crate) fn run_both(dir: &Path, args: &[&str]) -> Run {
    let direct = run_in(dir, Shape::Direct, args);
    let cargo = run_in(dir, Shape::Cargo, args);
    assert_eq!(direct, cargo, "the two shapes of {args:?} differ");
    direct
}

/// Supply identical file-backed protocol input to both real invocations.
#[expect(
    clippy::expect_used,
    reason = "fixture prerequisites and required observations carry their assertion messages"
)]
pub(crate) fn run_both_with_stdin(dir: &Path, args: &[&str], input: &Path) -> Run {
    let run = |shape| {
        let mut process = command(dir, shape, args);
        process.stdin(fs::File::open(input).expect("the protocol fixture opens"));
        finish(&mut process)
    };
    let direct = run(Shape::Direct);
    let cargo = run(Shape::Cargo);
    assert_eq!(direct, cargo, "the two protocol invocations differ");
    direct
}

/// Every file below `root`: its path with `/` separators and its bytes. A
/// symbolic link is listed by its target text and is not followed.
pub(crate) fn snapshot(root: &Path) -> BTreeMap<String, Vec<u8>> {
    #[expect(
        clippy::expect_used,
        clippy::panic,
        reason = "a failed prerequisite or unexpected observation must fail this test at the point of use"
    )]
    fn walk(root: &Path, dir: &Path, into: &mut BTreeMap<String, Vec<u8>>) {
        for entry in
            fs::read_dir(dir).unwrap_or_else(|e| panic!("cannot list {}: {e}", dir.display()))
        {
            let entry = entry.expect("an entry");
            let path = entry.path();
            let name = path
                .strip_prefix(root)
                .expect("below the root")
                .to_string_lossy()
                .replace('\\', "/");
            let kind = entry.file_type().expect("a file type");
            if kind.is_symlink() {
                let target = fs::read_link(&path).expect("a link target");
                into.insert(
                    format!("{name} -> link"),
                    target.to_string_lossy().into_owned().into_bytes(),
                );
            } else if kind.is_dir() {
                into.insert(format!("{name}/"), Vec::new());
                walk(root, &path, into);
            } else {
                // A file that Git removed between listing and reading (a lock or a
                // temporary file) is not part of the tree a test compares.
                match fs::read(&path) {
                    Ok(bytes) => {
                        into.insert(name, bytes);
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                    Err(e) => panic!("cannot read {}: {e}", path.display()),
                }
            }
        }
    }
    let mut files = BTreeMap::new();
    walk(root, root, &mut files);
    files
}

/// The seven sections of a capability, in order.
const SECTIONS: [&str; 7] = [
    "Purpose",
    "Contract",
    "Usage",
    "Examples",
    "Constraints",
    "Explanation",
    "Verification",
];

/// A capability document. `bindings` is the text after `code:`, `tests:` and
/// `examples:`; `extra` is added after the text of each section, by name.
pub(crate) fn capability(
    slug: &str,
    state: &str,
    bindings: [&str; 3],
    depends: &str,
    extra: &[(&str, &str)],
) -> String {
    let [code, tests, examples] = bindings;
    let marker = tests
        .trim()
        .trim_start_matches('[')
        .trim_end_matches(']')
        .split(',')
        .map(str::trim)
        .collect::<Vec<_>>()
        .join(",");
    let example = examples
        .trim()
        .trim_start_matches('[')
        .trim_end_matches(']');
    let marker = if state != "delivered" || marker.is_empty() {
        String::new()
    } else {
        format!("<!-- raf:tested-by {marker} -->\n")
    };
    let sections = SECTIONS
        .iter()
        .map(|name| {
            let added: String = extra
                .iter()
                .filter(|(section, _)| section == name)
                .map(|(_, text)| *text)
                .collect();
            let policy = match *name {
                "Contract" => marker.clone(),
                "Constraints" => format!("{marker}\n- The fixture models one documented library function and one integration test; it does not represent code outside this small demonstration package.\n{marker}"),
                "Usage" => format!("Call `{example}` through its documented example.\n"),
                _ => String::new(),
            };
            let lead = if *name == "Contract" { "**Result.** " } else { "" };
            format!("## {name}\n\n{lead}Text for {name} of {slug}. This demonstration describes the same small package and its documented behavior so readers can check the result against its executable fixtures.\n{policy}{added}")
        })
        .collect::<Vec<_>>()
        .join("\n");
    format!(
        "---\n# SPDX-FileCopyrightText: 2026 Example\n# SPDX-License-Identifier: CC-BY-4.0\n\
         type: Capability\nid: cap:{slug}\ntitle: \"Title of {slug}\"\n\
         description: A description of {slug}.\nstate: {state}\n\
         bindings:\n  code: {code}\n  tests: {tests}\n  examples: {examples}\n\
         depends: {depends}\n---\n\n# {slug}\n\n{sections}"
    )
}

/// A change record listing `changes` (the text after `changes:`) and
/// affecting the given sections, with no item.
pub(crate) fn change(slug: &str, changes: &str, affects: &[&str]) -> String {
    let affects = affects.iter().fold(String::new(), |mut text, entry| {
        let _ = writeln!(text, "  - {entry}");
        text
    });
    format!(
        "---\n# SPDX-FileCopyrightText: 2026 Example\n# SPDX-License-Identifier: CC-BY-4.0\n\
         type: Change\nid: change:{slug}\ntitle: Change {slug}\n\
         description: Changes {slug}.\nchanges: {changes}\naffects:\n{affects}\
         contract_effect: changes\nitems: []\n---\n\n## Summary\n\nChanges it.\n"
    )
}

/// The sections of a capability that hold the generated blocks of the
/// verification matrix and the relationships, so a sync has something to
/// rewrite when a change record comes or goes.
pub(crate) const BLOCKS: &str = "\n<!-- raf:generated:verification-matrix -->\n<!-- raf:generated:end -->\n\n<!-- raf:generated:relationships -->\n<!-- raf:generated:end -->\n";

/// Run `git` in `dir` as a fixture step, with the variables of an enclosing git
/// command and the user's configuration out of the way. Returns standard
/// output without its last line ending. Repository-local hooks and signing
/// settings remain in force.
use raf_fixtures::fixture_signing;

pub(crate) fn git(dir: &Path, args: &[&str]) -> String {
    git_with(dir, args, &[])
}

/// [`git`] with these variables set as well, such as the dates of a commit.
#[expect(
    clippy::expect_used,
    reason = "fixture prerequisites and required observations carry their assertion messages"
)]
pub(crate) fn git_with(dir: &Path, args: &[&str], env: &[(&str, &str)]) -> String {
    let mut command = Command::new("git");
    command
        .arg("-C")
        .arg(dir)
        .args([
            "-c",
            "core.excludesFile=",
            // No background maintenance: it can create and remove files under
            // `.git` while a test reads the tree.
            "-c",
            "gc.auto=0",
            "-c",
            "maintenance.auto=false",
        ])
        .args(args)
        .env("GIT_CONFIG_GLOBAL", "/dev/null")
        .env("GIT_CONFIG_NOSYSTEM", "1")
        // The user's own ignore file (under the config home) must not hide fixture files.
        .env("XDG_CONFIG_HOME", dir)
        .env("HOME", dir)
        .env("GIT_AUTHOR_NAME", "Fixture")
        .env("GIT_AUTHOR_EMAIL", "fixture@example.invalid")
        .env("GIT_COMMITTER_NAME", "Fixture")
        .env("GIT_COMMITTER_EMAIL", "fixture@example.invalid");
    command.envs(env.iter().copied());
    for variable in [
        "GIT_DIR",
        "GIT_WORK_TREE",
        "GIT_INDEX_FILE",
        "GIT_OBJECT_DIRECTORY",
        "GIT_ALTERNATE_OBJECT_DIRECTORIES",
        "GIT_COMMON_DIR",
        "GIT_PREFIX",
    ] {
        command.env_remove(variable);
    }
    let output = command.output().expect("git runs");
    assert!(
        output.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    fixture_signing::after_git(args, |args| git(dir, args));
    let text = purrdf_testkit::text::stdout_utf8(&output);
    text.strip_suffix('\n').unwrap_or(&text).to_string()
}

/// A library with a test that passes and one that fails, an example that
/// builds and runs, and one that exits with a failing status: what the
/// fixtures that run the real `cargo` bind.
const LIB: &str = "\
//! Fixture library.

/// Documented.
pub fn real() {}

/// Adds.
pub fn add(a: u32, b: u32) -> u32 {
    a + b
}

#[cfg(test)]
mod tests {
    #[test]
    fn passes() {
        assert_eq!(super::add(1, 2), 3);
    }

    #[test]
    fn fails() {
        panic!(\"this test fails\");
    }
}
";

/// An example that builds and runs.
pub(crate) const GOOD_EXAMPLE: &str = "fn main() {\n    println!(\"fine\");\n}\n";

/// An example that builds and exits with a failing status.
pub(crate) const EXITING_EXAMPLE: &str = "fn main() {\n    std::process::exit(3);\n}\n";

impl Repo {
    /// A workspace that the real `cargo` builds and runs: the package `demo`
    /// with a library of two tests (`demo::tests::passes` and
    /// `demo::tests::fails`) and the examples `good` and `exiting`, building
    /// into a target directory of its own, beside the root.
    pub(crate) fn real(tag: &str) -> Self {
        let repo = Self::bare(tag);
        repo.put("src/lib.rs", LIB);
        repo.put("examples/good.rs", GOOD_EXAMPLE);
        repo.put("examples/exiting.rs", EXITING_EXAMPLE);
        repo.separate_cargo_output();
        repo
    }

    /// Run `git` in the root.
    pub(crate) fn git(&self, args: &[&str]) -> String {
        git(self.root(), args)
    }

    /// Make the root a git checkout on the branch `feature`, forked from
    /// `main` at a commit of the files now there, with `origin/main` at that
    /// commit and `origin/HEAD` naming it, as a clone leaves them.
    pub(crate) fn checkout(&self) {
        self.git(&["init", "-q", "-b", "main"]);
        self.commit("base");
        self.git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
        self.git(&[
            "symbolic-ref",
            "refs/remotes/origin/HEAD",
            "refs/remotes/origin/main",
        ]);
        self.git(&["checkout", "-q", "-b", "feature"]);
    }

    /// Add everything and commit.
    pub(crate) fn commit(&self, message: &str) {
        self.git(&["add", "-A"]);
        self.git(&["commit", "-q", "-m", message]);
    }
}

/// The files that differ between two snapshots: those added, removed or
/// changed, sorted. A directory is not a file and is left out.
pub(crate) fn changed(
    before: &BTreeMap<String, Vec<u8>>,
    after: &BTreeMap<String, Vec<u8>>,
) -> Vec<String> {
    let mut paths: Vec<String> = before
        .keys()
        .chain(after.keys())
        .filter(|path| !path.ends_with('/') && before.get(*path) != after.get(*path))
        .cloned()
        .collect();
    paths.sort();
    paths.dedup();
    paths
}

/// The snapshot of a work tree: every file but those of `.git`, which `git`
/// itself keeps.
pub(crate) fn worktree(root: &Path) -> BTreeMap<String, Vec<u8>> {
    snapshot(root)
        .into_iter()
        .filter(|(path, _)| path != ".git/" && !path.starts_with(".git/"))
        .collect()
}

impl Repo {
    /// The snapshot of the work tree, without `.git`.
    pub(crate) fn worktree(&self) -> BTreeMap<String, Vec<u8>> {
        worktree(self.root())
    }
}
