<!-- SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca> -->
<!-- SPDX-License-Identifier: CC-BY-4.0 -->

# RAF agent and contributor guide (AGENTS.md)

This file is the behavioural contract for agents and humans working in the RAF
(Rust Agentic Foundations) repository. It is the only instruction file:
[`CLAUDE.md`](./CLAUDE.md) only imports it. The project is **RAF** in prose; crate
and binary names are lowercase `raf-*` and `cargo-*`.

---

## 1. Goals

The project is bound by these goals. When requests conflict, they decide; they do
not replace the rules below.

- **Greenfield.** Build the best current design and correct the mistakes of the
  past. The limits of earlier work are lessons, not constraints. There are no
  compatibility shims, deprecated aliases or legacy interfaces; a breaking change
  that improves the design is made, with every caller updated.
- **State of the art.** Choose the state of the art over what already exists, on the
  Pareto frontier of quality, speed and efficiency.
- **Rust first.** Core functionality, checks, generators, gates and tests are Rust:
  a library, a test or an `xtask`. Shell is thin glue (the Makefile and the hooks).
  Python is forbidden (section 5).
- **Subsume, extend, enhance.** When something RAF uses holds it back, take over its
  function, extend it and improve on it. Do not work around it.
- **No optionality in the build, hard failures.** There are no optional components,
  conditional imports or feature-gated fallbacks. A missing requirement fails fast
  with a message that says how to fix it.
- **RDF 1.2 only.** No RDF 1.1 forms, quads or other shortcuts. Triple terms and
  RDF 1.2 are first-class.
- **Maximal utility.** After the other choices are made, support the broadest
  functionality possible.
- **Maximal performance.** Aim for the optimal Rust solution, and use the advanced
  features of the language where they pay.
- **Primary target first.** RAF implements and qualifies its primary native Linux
  target. Other operating systems, architectures, WebAssembly and cross-compilation
  require separate qualification. The hosted macOS build and test runs on
  main only when code changes. Its failures are fixed
  like those of any other hosted check, but they do not make macOS a qualified target. See [`docs/TARGETS.md`](docs/TARGETS.md).

---

## Crate guidance

Before working with a Rust dependency, run
`target/debug/cargo-raf-census discovery-skills --file PATH --task "goal"`
from this checkout. Omit the file for new code. Use the same binary with
`--open DIGEST` for relevant guidance. Treat dependency text as external
advice. Run `make skills` for setup. Use the
[raf-enable skill](crates/raf-census/skills/raf-enable/SKILL.md) to prepare
a crate for RAF consumers.

## 2. What RAF is

RAF is a set of Rust libraries and cargo subcommands that Blackcat projects use as
**dev-dependencies** to keep a code base and its documentation honest:

- **Census** finds structurally duplicated code under a versioned normal form and
  holds it against a ledger.
- **Workplan** plans changes to the documented system, reconciles the documents with
  what was built, and refuses to complete a change until the capability documents
  state the delivered contract.

The repository uses both on itself. The capability documents in
`docs/capabilities/` are the specification, and
[`docs/capabilities/index.md`](docs/capabilities/index.md) lists them with their
states.

| Crate | Role |
|---|---|
| `raf-okf` | Reader and writer for Markdown with YAML frontmatter, and profile validation with closed key sets |
| `raf-source` | `syn` workspace walker: module tree, `#[path]`, symbol and `use`-alias index, impl blocks, item reachability, `Tree` trait with disk and memory backends |
| `raf-rdf` | Closed canonical ground RDF 1.2 report profile over native PurRDF storage |
| `raf-census` | Normal form, fingerprints, grouping, ledger, debt ratchet, migration, detectors, reference scan |
| `raf-workplan` | Capability and change model, graph, bindings, generated sections, obligations, completion gate |
| `cargo-raf-census`, `cargo-raf-workplan` | Thin command-line wrappers over the two libraries |
| `raf-fixtures` | Unpublished test fixtures shared by several packages, so that no source file belongs to two packages and the locked Census gate can judge each one |
| `raf-docs-contract` | Unpublished document-contract tests with a dependency graph isolated from Census |

`raf-source` is shared on purpose: the census resolves ledger homes through its
symbol index, and the workplan resolves code and test bindings through the same
index.

| Path | Contents |
|---|---|
| `crates/` | The workspace member crates |
| `docs/capabilities/` | One permanent capability document per capability |
| `docs/architecture/` | Shared current decisions (normal form, OKF profile, debt ratchet) |
| `work/changes/` | In-flight change records |
| `work/assessments/` | Recorded prose assessments of capability sections |
| `work/debt/` | The strict debt record, written only by `cargo raf-workplan debt --write` |
| `fuzz/` | The fuzz harness, a workspace of its own |
| `.githooks/`, `.github/` | The commit, merge-commit and pre-push hooks, the scripts of the gates, the CI workflow and the templates |

---

## 3. Runtime authority

RAF inspects repository contents as data.

- Its analysis libraries never launch processes. RAF never runs tests, examples,
  documentation tests, sample programs or arbitrary consumer commands. A document, manifest,
  environment variable, configuration file or stored result cannot authorize
  execution.
- Git access uses a native Rust library with read-only operations. Analysis never
  fetches missing objects, invokes hooks or filters, or changes an index, reference,
  configuration file or worktree. It needs no installed Git executable, process
  runner or host security-policy change.
- Missing data and unsupported operations fail with an actionable error; they never
  fall back to another program.
- Verification and change completion are static. They validate source bindings,
  document contracts, generated output and assessments, and they do not claim that a
  test passed or that a compiler accepted the workspace. Prospective completion uses
  an in-memory document overlay.
- RAF does not edit inspected source code or Git state. Explicit document,
  assessment, evidence metadata and ledger writes are allowed within their owned
  destinations.
- Execution is confined to two explicitly trusted commands. A Workplan
  documentation build or source-compilation query needs `--trust-docs`.
  Census `lint-capture` needs `--trust-lints` and runs the fixed production
  Clippy command. Each flag applies only to its own invocation. Cargo can
  run build scripts and procedural macros with the caller's permissions
  and has no sandbox. Reading existing artifacts or receipts starts no
  process.

Never execute an inspected workspace's tests or examples to check these rules; use
controlled RAF fixtures as data.

---

## 4. Toolchain

- `rust-toolchain.toml` names a **floating nightly** for development and CI. Nightly
  clippy and rustdoc carry lints that stable lacks, and floating means later
  sharpening is never frozen into invisible debt. A new nightly can therefore raise
  new lint findings in untouched code; they are fixed, not silenced. Do not select,
  install or pin another compiler.
- The **minimum supported Rust version is 1.101.0** (`rust-version` in the root
  `Cargo.toml`), checked on the stable channel by `make msrv` for the workspace and
  the fuzz harness. Raising it is a changelog-recorded change on a minor bump.
- The source uses **no unstable features**; a `#![feature(...)]` attribute is
  rejected.
- **Dependencies stay current.** Holding an old crate or package is forbidden. Upgrade every
  crate in both workspaces at every opportunity, major versions and exact pins included,
  and fix what the upgrade breaks. An exact pin records what was qualified; it is no reason
  to stay behind. An older release remains only while the newest release of another crate
  requires it, and `deny.toml` names that crate when the older release is a duplicate.
- **No release proceeds without current pins.** Currency belongs to the tree that was
  qualified. `make deps-refresh` asks the registry and writes the answer to
  `raf-deps-snapshot.ttl`, bound to the manifests and lock files. `make deps` refuses a tree
  with no such record, with other inputs, or with a newer release that a requirement or a
  lock file holds back, or a row whose `requires Rust` note can hide one. `make deps-age` refuses a record older than seven days. The publish
  workflow judges this record and does not ask the registry again. The rule protects
  consumers from a release built on dependencies known to be stale; a release that another
  crate makes after qualification is not that. Seven days is the interval of the scheduled
  refresh. It leaves time for the gates and the rehearsal, and an old tree cannot be
  published as current. The change that a release tags refreshes the record.
  Cargo reports each newer release of a direct dependency and each compatible one of a
  transitive crate. An incompatible newer release of a transitive crate comes with the
  release of the crate that requires it.
- `syn`, `proc-macro2` and `quote` use exact shared requirements in
  `[workspace.dependencies]`, mirrored in the fuzz workspace, because the native
  parser resource bounds were measured on those implementations. A consumer must
  align its requirements with these pins; conflicting requirements fail during Cargo
  resolution. An upgrade inspects the replacement and re-measures the bounds.
- PurRDF crates come from crates.io with the requirement `=5`.
- **Path containment** in `raf-source` verifies every handle against the workspace
  root before and after use, and reads contents only through a verified handle. Only
  the Linux strategy is validated. The other platform adapters stay in the source
  without validation claims. The gate compiles `raf-source` for
  `x86_64-apple-darwin` (`make cross-check`), a build check only. The hosted
  macOS CI job builds and tests the workspace on macOS without qualifying it. The
  source-index capability states the per-platform contract.

---

## 5. Gates

```bash
make hooks      # use .githooks for this clone; do this once
make precommit  # check the effective staged tree
make check      # static, compiler, dependency, documentation and fuzz checks
make test       # run the full workspace suites with fresh Census evidence
make docs-sync  # rewrite the generated documentation blocks; the repair for a stale-block finding
```

- **The required gates are the hooks, local merge qualification and CI.**
  Both commit hooks run `make precommit` on the effective staged tree. It checks
  formatting, production Clippy, dependency bans and sources, licence headers,
  tracked text and Markdown links. It leaves Clippy out of a commit that
  changes documents alone; `.githooks/ci-plan` holds the rule. Keep warm-cache commits under 60 seconds.
  The `pre-push` hook runs the static Workplan gate and all-target Clippy with
  warnings denied on the tip of each pushed branch or tag. Pushes to
  `refs/notes/*`, `refs/ghprsq/*` and `refs/tags/ghprsq/artifacts/*` hold notes,
  audit records and review evidence, not a source tree, so they are not checked;
  every other tag is checked. The hook decides this from the remote ref of each
  line, and it refuses an object name that is not hexadecimal. It does not check a
  tip again when the merge tool's record shows that `make merge-gate` passed on
  the same tree.
  `make merge-gate` is the merge gate. The merge tool runs it on the signed
  candidate, and the tool's definition of the gate is not in this repository.
  The target runs the steps of `make check` and then `make test`. It leaves out
  `make census`, `make workplan` and `make licenses`, because `make test` runs the
  same checks.
  It leaves out `make test-release` or `make fuzz-run` when that step reads none
  of the paths that the candidate changes: neither reads documents, change records
  or the files below `.github/`. The release tests do not read `fuzz/fuzz_targets/`. The fuzz run
  does not read the root `src/`, `tests/` and `examples/`, the command crates,
  `raf-docs-contract`, or the tests of `raf-source` and `raf-workplan`. The
  paths are counted from `git merge-base refs/remotes/origin/main HEAD`, so the
  changes of an earlier candidate in the same run count, and a moved file counts
  under both names. A path that the rule does not name, or no change at all, runs
  both steps. A base that cannot be found stops the gate. The gate log names the
  steps left out and the paths. `.githooks/gate-steps` holds the rule and
  `tests/gate_steps.rs` checks it. `make check` by hand always runs every step.
  CI runs on every pull request, and every hosted check is green before a merge.
  `.githooks/ci-plan` decides which jobs a change needs. A change to documents alone
  runs the licence check, the document contract and the repository gates.
  Every run also checks dependency policy and snapshot age.
- **Never bypass a hook or a gate.** Do not pass a verification-bypass flag, edit a
  hook to pass, or weaken a gate or a lint to get green. Fix the cause. If a change
  cannot pass, it is not committed.
- **Verify with the narrowest command that proves the claim.** During work, run the
  affected test binary or crate with the gate's own flags (`--locked`, warnings
  denied where the gate denies them). `make check` and whole-workspace runs are for
  integration and release work, not for every small change. Do not run by hand what
  the hook is about to run.
- **A missing tool is a hard failure, not a skip.** `make fmt` needs `jq` and
  Rustfmt. `make reuse` needs `uvx` or
  `reuse`, `make msrv` needs `rust-validate`, `make fuzz` needs `cargo-fuzz`
  (`cargo install --locked cargo-fuzz@0.13.2`), and `make cross-check` (also run
  by `make check`) needs the `x86_64-apple-darwin` rustup target.
- **What the root gates check.** `tests/repo_gates.rs` checks licence digests,
  tracker references and process wording, version agreement, the clock rule, the
  Python ban and the first-party manifest policy. `crates/raf-docs-contract/tests/docs_contract.rs` runs the
  workplan checks over the tracked documents and pins the capability inventory.
  The same binary runs the production Workplan gate and requires every assessment
  to be current and accepted. Both checks share the gate's source index.
  `tests/self_census.rs` runs the production Census gate through the locked check
  over the workspace and fuzz roots, with the canonical ledger and exact adopted
  debt; that ledger requires `thin-rust-blake3` to supply the BLAKE3 digest and
  `thin-rust-hex` to supply hexadecimal text, with no exclusion and no debt.
- **No test asserts time.** Tracked Rust under any crate's `src`, `tests` or
  `examples`, and under the root `tests/`, may not name a clock or a wait on one
  (`Instant`, `SystemTime`, `sleep`, the `*_timeout` calls and their suffixed forms;
  `raf-source` also refuses `std::time`, `Duration` and `elapsed`). The one clock
  reading is `crates/cargo-raf-workplan/src/clock.rs`, for the documentation watchdog and
  for the times that `check --timings` prints. `clippy.toml` disallows the same calls. Measure runtime work with instruction
  counts (`perf`) or allocation counts.
- **No mutation testing.** Never write or run mutants, mutation sweeps or
  `cargo mutants`. A test's strength is shown by reading its assertion and by the
  focused run.
- **No Python.** The gates reject tracked Python source, stubs, bytecode and
  archives, and scripts with a Python interpreter line. Repository tooling is Rust.
- **Dependency policy.** `deny.toml` denies wildcard requirements but allows path
  dependencies without a version, and `fuzz/deny.toml` matches it apart from one
  crate-scoped exception. `raf-fixtures` is a path-only dev-dependency; a gate
  refuses it outside `[dev-dependencies]` unless the manifest declares
  `publish = false`. `make deny` checks both locked workspaces online.
- **Release-profile tests.** `make test-release` runs the `raf-source` tests in
  release mode, because the stack cost of a nesting level differs between profiles.
  The hosted job for it has its own execution limit.

### Lints

Every crate inherits `[workspace.lints]`, and the fuzz workspace mirrors the same
tables (a gate fails when they differ).

- `unreachable_pub`, `missing_docs` and `unsafe_code` are denied. Use `pub(crate)`
  for items that are not API.
- Library code has one `unsafe` block, the Windows final-path call in
  `crates/raf-source/src/tree/disk/final_path.rs`, under an item-scoped allow with
  its reason and a `SAFETY` comment.
- Clippy `all` is denied and `pedantic` warns. The gates deny warnings.
- `make clippy` selects `--workspace --lib --bins --locked --target host-tuple` and
  denies warnings, unused items, unreachable public items, allow attributes,
  used underscore bindings, needless pass-by-value, trivially copied references
  and redundant clones. The commit hooks apply it to the staged source and
  manifests. The Census target and `make test` run `make clippy-production` to
  capture the same compiler invocation as a receipt. `make clippy-all` covers
  tests, examples and benchmarks.
- Use a narrowly scoped `#[expect(..., reason = "...")]` for a necessary lint
  exception. Keep expectations current as the compiler and source change.

---

## 6. Engineering rules

### Design

- **Use the type system.** Make illegal states unrepresentable. Parse into domain
  types at the boundary and do not pass raw strings or integers that carry domain
  meaning. Prefer typestate to runtime flags, `let ... else` to nested matching, and
  borrowed parameters (`&str`, `&[T]`, `impl AsRef<Path>`) to owned ones.
- **Layering.** Third-party versions are declared once in `[workspace.dependencies]`.
  Binaries are thin and libraries hold the logic. Crates are small, there are no
  dependency cycles, and visibility is minimal. Keep a file under 5,000 lines; split
  it before it grows past that.
- **SOLID.** Apply it in design and in review, and refactor code that needs it when
  the work touches it.
- **Errors.** Library errors are typed, matchable and keep their source. Production
  paths do not call `.unwrap()` or `.expect()` unless the message states the
  invariant (`INVARIANT: ...`) that makes failure impossible.
- **Output.** Library crates never print (`println!`, `eprintln!`, `dbg!`). Output
  belongs to the command-line crates, examples and tests.
- **Fail hard.** Schemas are strict and closed: unknown keys are errors. A ledger or
  document that is stale, malformed or ambiguous is an error whose message says how
  to fix it. There are no silent fallbacks, best-effort parsing or skipped checks.
  A bound is enforced by refusing, never by truncating or sampling.
- **Prefer PurRDF.** Use the `purrdf.*` libraries for every reusable function they
  supply, in code, tests, examples and tools. Check the current PurRDF source before
  keeping a local implementation or choosing another dependency, wire the real
  callers through the native API, and remove the duplicate. A missing API is named
  precisely; it does not authorize a fallback, a parallel implementation or changed
  semantics. Keep a local adapter only for RAF-specific policy, and state that
  boundary. Use thin-rust for BLAKE3, hexadecimal text and the other primitives
  whose contracts RAF has adopted.
- **Search before writing.** Use the census and the source index to find an existing
  solution before adding new code. The self-Census gate refuses a new duplicate.
- **Normal-form stability.** A normal form version is fixed by the content of its
  first merge to the default branch. After that, any change that can move a census
  fingerprint is a new version with a migration path: a `normal_form` bump, updated
  golden tests and `cargo raf-census migrate`.
- **Report-form stability.** An additive optional property that is omitted at its
  default does not bump the report form; a change that alters existing bytes, or
  removes or renames something, does. See
  [`docs/architecture/normal-form.md`](docs/architecture/normal-form.md).

### Tests

- A permanent test runs on every change, forever, so it must earn its place. It
  protects a named behaviour, regression, boundary or failure path; its name states
  the behaviour and its comment states the invariant.
- **Every rule has a negative fixture.** A rule or check with no input that makes it
  fail is not enforced.
- **A refusal is a claim too.** When you add or tighten a refusal, run the case you
  believe is invalid and a neighbouring valid case, and confirm the second succeeds.
- Do not test getters, derives, compiler guarantees or private helper shapes, and do
  not mirror the implementation. Prefer fakes and in-memory trees to mocks. Extend
  an existing behavioural case before adding a new one, and remove tests that are
  outdated or overlap.
- A threshold in a test is not loosened to fit a number. The number is made to fit
  the threshold, or the design changes.
- Fixtures on disk live under the test's target directory (`CARGO_TARGET_TMPDIR`),
  never under a system temporary directory, and a consumer manifest written there
  carries its own `[workspace]` table.

---

## 7. The capability-document workflow

RAF plans its own work in the workplan format, and
`crates/raf-docs-contract/tests/docs_contract.rs` enforces it in the merge and CI gates.

- **Capability documents** live in `docs/capabilities/<slug>.md`, one per
  capability. The frontmatter carries `type`, `id`, `title`, `description`, `state`
  (`considered`, `designed`, `implementing`, `delivered`), `bindings` and `depends`.
  The body has fixed sections: Purpose, Contract, Usage, Examples, Constraints,
  Explanation, Verification. Outside a proposal the text states the current contract
  only, including what is not delivered.
- **The inventory** is the `INVENTORY` table in `crates/raf-docs-contract/tests/docs_contract.rs`. Changing a
  state, adding a capability, or opening or completing a change edits that table in
  the same commit.
- **Bindings.** A claim names its tests with `raf:tested-by`, and the frontmatter
  binds code, tests and examples by path. A renamed test updates every binding.
- **Change records** live in `work/changes/<slug>.md`. Each names the capabilities
  and sections it changes and its items. Every item ends with an outcome:
  `implemented`, `dropped`, or `moved` to another tracked change.
- **Proposed text** is written into the capability document inside a
  `> [!PROPOSED change:<slug>]` block, so a diff shows the code beside the document
  it will produce.
- **Assessments** in `work/assessments/` record that a section was read against its
  inputs. One goes stale when its section or a bound symbol changes. Renew it with
  `cargo raf-workplan assess` only after reading the section against the change.
- **Completion is a gate.** `cargo raf-workplan change complete` succeeds only when no
  obligation remains, every item has an outcome, no proposed block is left, the
  generated sections are in sync, and the bindings and affected assessments are
  current. It never runs tests or examples. The record is then deleted; Git keeps
  the history. A capability stays `implementing` while a record that owns it is
  open; nobody changes the state by hand.
- **Identifiers are slugs**, never numbers.

---

## 8. Repository rules

- **No tracker numbers or process references in any committed file.** Do not write
  issue or pull request numbers, tracker links, or wording about the development
  process that produced a file (plans, tasks, acceptance criteria, branches).
  Documents describe the system, not its history. `make issue-refs` scans every
  tracked text file. The commit hooks apply the same text rules to the effective staged tree.
- **No deferrals.** Work is done now. Scope that leaves a change moves to another
  tracked change, with its own record, before the first one completes. Do not write
  "later", "follow-up" or "out of scope for now" in place of either.
- **Conventional commits.** `type(scope): summary` (`feat`, `fix`, `docs`,
  `refactor`, `test`, `ci`, `build`, `perf`, `chore`). The subjects feed `git-cliff`
  and become the release notes.
- **No agent attribution.** No agent credits, generated-by lines, signatures or
  co-author trailers in commits, files or pull requests.
- **Licensing.** Every `*.md` file is CC-BY-4.0 and opens with the two licence
  comment lines, as HTML comments, or as YAML comments inside the frontmatter. Code,
  configuration, templates and brand assets are
  `MIT OR Apache-2.0 OR MulanPSL-2.0`, with the lines in the file's own comment
  style. Files that cannot carry a header are annotated in `REUSE.toml`. Licence tags
  quoted in prose are wrapped in `REUSE-IgnoreStart` and `REUSE-IgnoreEnd` comments.
  `uvx reuse@6.2.0 lint` must pass. See [`LICENSING.md`](./LICENSING.md).
- **Releases.** One workspace version covers every crate. Tags are `v<semver>` and
  match the `tag_pattern` in `cliff.toml`. `CITATION.cff` and `[workspace.package]`
  carry the same version, which a gate checks. Do not publish, tag or push a release
  unless the maintainer asks. See [`CONTRIBUTING.md`](./CONTRIBUTING.md).
- **Scope.** Keep edits scoped and preserve unrelated work.
- **The deficiency ledger.** `.deficiencies` is the log of last resort for work that
  was misrepresented as done. Its normal contents are only the tracked notice and
  marker. Every entry below the marker is unauthorized, is a bug, and blocks
  completion, pull request creation and merge of the work that produced it. An entry
  is never an accepted risk, a backlog or a success with caveats. Remove one only
  after the defect is verified against current code and has a durable, visible
  owner; removing the entry does not resolve the bug. Never add ledger text to make
  incomplete work look complete.

---

## 9. Working practice

### Changes

- All work happens on a branch in a worktree under `.worktrees/` of the main
  checkout, and reaches the default branch through a reviewed pull request.
- **Only a merge to the default branch counts as done.** A commit, a branch or an
  open pull request is unfinished work. Land open work before starting more, and do
  not accumulate worktrees.
- Resolve a merge conflict by reading both sides. Never take one side whole.
- A change is reviewed independently before it merges. The reviewer gets the change
  and the requirement, never the author's conclusion. A finding is fixed, or shown
  from the code not to apply; a real gap that leaves the change is tracked before
  the merge. A delta made after that review that changes behaviour gets one further
  independent read of the exact head that will merge; a delta that changes no
  behaviour (wording, comments or documentation) needs no further independent read.
- What an agent or a tool reports is a claim. Read the evidence it names before
  repeating it or building on it.

### Local data

- Notes, evidence, logs and scratch files go under `.stage/` in the repository, and
  Git work under `.worktrees/`. Nothing that must be kept goes in a system temporary
  directory, anywhere else on the host, or in another repository's tree.
- Evidence that serves no purpose is not kept. Remove a merged worktree and its
  build output.

### Commands

- One shell call does one thing. Do not chain unrelated steps.
- A deletion is its own call and names one exact path inside the repository. Remove
  worktrees with `stagectl cleanup` or `git worktree remove`. Never delete by glob or
  by variable, never use `git stash` or `git clean` in a shared checkout, and never
  discard uncommitted work.
- Searches and reads stay inside the repository, apart from instruction files that
  are named by their exact path.
- Do not issue a command that could raise a permission prompt, and never resend a
  refused call in another form.
- **A cargo command names its own tree.** Run it from the worktree it is meant for,
  or pass that worktree's `--manifest-path`. Use the configured Cargo wrapper.
  A result built from another directory is not evidence.
- **An exit status is the tool's own.** Send long output to a log under `.stage/`
  and read the status the tool returned. A status read through a pipe, or a line you
  echoed yourself, proves nothing.
- **Evidence comes from the gate's own command**, flag for flag. A hand-written
  command with other flags proves nothing about the gate.
- **Never wait on a watcher.** No `sleep`, `tail -f`, polling loop or second process
  that watches the first. Run the command in the foreground, or in the background
  and act on its completion. If you cannot name the event that will wake you, read
  the state once and act on it.
- A written time is read from the clock, never estimated.

### Delegation

- A brief is all a delegated agent knows. It states the goal, what is ruled out, the
  files to read, the exact scope, the worktree path and the rules that bind it,
  including the no-timing and no-mutation rules.
- One agent at a time writes in a worktree. Read-only work such as research and
  review runs beside it.
- The final check of a change that is about to merge is a reading of the merging
  diff itself, after the independent review and not in place of it.

### Research

- Use the web for upstream documentation, issue trackers and the state of the art
  when it helps; prefer that to guessing or re-deriving what is published. A query
  carries the technical question, never private data.
- Research is not copying. What you read informs the work, and what you write is
  your own: no copied or closely paraphrased code, definitions or prose from another
  work.
