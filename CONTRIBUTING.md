<!-- SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca> -->
<!-- SPDX-License-Identifier: CC-BY-4.0 -->

# Contributing to RAF

Thanks for your interest in RAF (Rust Agentic Foundations). This repository holds
the libraries and cargo subcommands that Blackcat projects use as dev-dependencies:
`raf-okf`, `raf-source`, `raf-census`, `raf-rdf`, `cargo-raf-census`, `raf-workplan` and
`cargo-raf-workplan`, together with the capability documents that specify them. Issues
and pull requests are welcome.

## Ways to contribute

- **Report a bug or request a feature** — open an issue with a minimal reproduction
  (ideally a small Rust source tree, ledger or capability document that the gate
  mishandles).
- **Fix a bug or add a feature** — open a pull request against `main`.
- **Improve the docs** — corrections and clarifications to the capability documents
  in [`docs/`](./docs/) are very welcome.

## Design constraints that PRs must respect

- **Normal-form stability.** A census fingerprint is a promise: the same code
  hashes to the same value across releases, so ledgers and recorded debt stay
  valid. A normal form version is fixed by the content of its first merge to the
  default branch. After that, any change that can move a fingerprint is a new
  version with a migration path: a `normal_form` bump, updated golden tests, and
  `cargo raf-census migrate`.
- **Strict schemas and hard failures.** Every ledger, manifest and document schema
  is closed: unknown keys are errors, not warnings. A stale, malformed or ambiguous
  input fails with a message that says how to fix it. Do not add silent fallbacks,
  best-effort parsing or skip-on-missing-tool behavior.
- **Dogfood gates.** The private `raf-docs-contract` package runs Workplan over
  the capability, change and architecture documents. The private root package
  checks repository rules such as licence digests, issue references and version
  agreement. Its self-Census gate checks the workspace and fuzz roots against the
  canonical ledger and exact adopted debt. A change that makes a gate fail on
  RAF itself does not merge. `make docs-sync` rewrites stale generated documentation
  blocks.
- **The workplan completion gate.** A change is complete only when the capability
  documents state the delivered contract: no proposed block remains, every item has an
  outcome (`implemented`, `dropped`, or `moved` to another tracked change), the
  generated sections are in sync, and source bindings and assessments are valid. The change
  record is then deleted; Git keeps the history.
- **Every rule has a negative fixture.** A detector, schema rule or check without an
  input that makes it fail is not enforced.
- **Rust first.** Checks, generators, gates and tests are written in Rust. The
  Makefile and hooks are thin glue over them.

## Development

The [supported-target policy](docs/TARGETS.md) qualifies the primary native Linux
target. Native Cargo target kinds, the stable minimum Rust version and the
development nightly all fall within that qualification.

```bash
make hooks   # install the commit, merge-commit and pre-push hooks (core.hooksPath = .githooks)
make check   # static checks, all-target lints, compiler, policy and fuzz gates
make test    # run the workspace behavioral suites with fresh Census evidence
make help    # list every target
```

The trusted documentation integration fixtures use Cargo's test target
directory. Run them with an absolute `CARGO_TARGET_DIR` outside Git
worktrees when Cargo defaults to an in-checkout target.

The `self_census` integration test checks the workspace and fuzz roots
against the ledger and exact debt record. It shares the required syntax
rules and locked registry configuration with the `repository_census`
example. The test is read-only. The example can publish debt on an
explicit write request. The consumer guides show how to set up each gate
in another workspace. [Census how-to](CENSUS-HOWTO.md) · [Workplan how-to](WORKPLAN-HOWTO.md)

- **Staged static gate.** Run `make precommit` to check the effective staged
  tree. It requires the installed hooks and checks formatting,
  shipping lints, dependency bans and sources, licence headers (`make reuse`),
  tracked text, and Markdown links. A commit that changes documents alone runs no
  shipping lint.
  Both commit hooks run this target. Repository policy, Workplan and Census
  tests run in the merge gate, and in CI for a change to code. CI runs the repository
  policy tests and the document contract for every change.
- **Push gate.** The `pre-push` hook exports the tip commit of each pushed branch
  or tag, except pushes to notes, ghprsq audit refs and `refs/tags/ghprsq/artifacts/*`
  evidence tags, with `git archive` and runs the static Workplan check (source bindings,
  coverage and assessments) and all-target Clippy with warnings denied, with the
  flags of the hosted lint job. It checks the pushed tree, not the worktree, and
  refuses the push on any finding. A tree that the merge tool's record shows as
  passed by `make merge-gate` is not checked again. A cold Clippy cache takes about two minutes;
  a warm one takes about 100 seconds.
  The commit hook stays under its 60-second budget
  because these checks run here.
- **Merge gate.** `make merge-gate` is the merge gate. It runs the steps of
  `make check` and then `make test` on the exact signed candidate. Supply an
  absolute `CARGO_TARGET_DIR` outside the repository. The merge tool's
  definition of the gate is not in this repository. The tool records the gate's
  exit status and can reuse a pass for the same tree and command.
  Hosted CI checks compilation, policy and the workspace tests. The local
  gate also runs instrumented fuzzing. The gate leaves out `make census`,
  `make workplan` and `make licenses`, which `make test` repeats. It leaves out
  `make test-release` or `make fuzz-run` when the step reads none of the changed
  paths, and says so in its log.
  [Step selection](.githooks/gate-steps)
- **Production lint coverage.** `make clippy` checks the locked workspace
  libraries and binaries. A private helper whose only caller is a test can
  fail this check. `make clippy-all` includes test, example, benchmark and fuzz
  targets. The Census gate and `make test` use `make clippy-production` for
  fresh receipts with the same shipping flags. The production lint helper
  invokes the same trusted `lint-capture` command available to an installed CLI.
  [Production lint helper](.githooks/production-clippy)
- **Hooks follow the checkout.** With `core.hooksPath` set to `.githooks`,
  committing on a checked-out branch runs that branch's copy of the hook, so a
  hook change takes effect on the branch that carries it.
- **Runtime and fixture authority.** Analysis libraries start no processes and
  require no namespace, PID supervision or executable Git helper. Git reads use
  a native read-only adapter. The maintainer-controlled Git fixtures use installed
  Git and OpenSSH ssh-keygen to create and verify ephemeral signatures inside
  their own temporary repositories; they never use a maintainer private key.
  No host policy override or elevated permission is required.
- **Static validation.** Verification and completion validate source bindings,
  document contracts, prospective generated output and current assessments.
  They never initiate consumer tests, examples, doctests or arbitrary commands.
  Maintainer-controlled RAF verification uses fixed fixtures as data and retains
  the mandatory gates below. Private documentation compilation requires explicit
  --trust-docs on each invocation, accepting arbitrary build-script and
  procedural-macro effects without a sandbox guarantee.
- **CI budget.** Every hosted job states a budget of at most fifteen minutes, and
  the jobs `test-release`, `packages` and `crates-io` may state thirty. The native YAML gate rejects an absent
  or excessive budget, including expression-based values whose bound cannot be
  established. [Job selection](.githooks/ci-plan) decides which jobs a change needs. A
  change to documents alone runs the licence check, the document contract and the
  repository gates. Every run checks dependency policy and snapshot age.
  A change to code selects every workspace package, after format
  and lint pass. The macOS jobs run on main only. Only a run on main saves the Rust build cache.
- **MSRV.** `make msrv` binds Cargo to Rust 1.101.0 and checks all targets in
  both locked workspaces. Dead code and other compiler warnings fail their
  compilation target. The audit finds direct dependencies that none of the
  package's eligible targets use. Install `rust-validate`, or point `MSRV_RUN`
  at a command that runs the 1.101.0 toolchain.
  The checks deny compiler warnings. Cargo resolves dependencies for the
  package and supplies them to individual targets. The dependency audit
  collects the compiler's findings across those targets and fails if every
  target that receives a dependency leaves it unused.
- **Fuzz harness.** `make fuzz` checks `fuzz/` (its own cargo-fuzz workspace) with
  fmt, Clippy and `cargo deny`, then runs each of its targets
  (`parse-source`, `parse-document`, `load-workspace`, `census-normalize` and `census-report-read`) over its committed corpus,
  with inputs of up to 400000 bytes and limits on resident memory and on one
  allocation. It needs `cargo-fuzz` (`cargo install --locked
  cargo-fuzz@0.13.2`); a missing tool is a failure. `make msrv` and `make fmt` cover
  the fuzz manifest too. The required local `make check` retains all five
  optimized instrumented targets, their corpora, assertions, overflow checks and
  mutation counts, using sixteen code generation units. Hosted CI checks harness
  Clippy, compiler-floor support and both dependency-policy graphs. It produces
  no sanitizer execution receipts. Ordinary Source tests replay parsing and
  workspace seeds; they do not replace complete fuzz runtime coverage.
- **Native validation.** `make test-release` runs the `raf-source` tests in release
  mode. Standard checks and CI run the tests on Linux only, including only its
  native disk strategy. The gate also compiles `raf-source` for
  `x86_64-apple-darwin` (`make cross-check`), a build check with no execution or
  qualification claim. Other platform adapters remain in source without
  standard validation claims.
- **REUSE.** `make reuse` runs `uvx reuse@6.2.0 lint`, so it needs `uv` (or set
  `REUSE=reuse` with `reuse` installed). A missing tool is a failure, not a skip.
- **Supply chain.** `make deny` and CI check both locked graphs online.
  `make precommit` checks dependency bans and sources in both workspaces.
- **Current dependencies.** Upgrade every crate in both workspaces at every opportunity,
  exact pins included. `make deps-refresh` asks the registry and records the answer in the
  [dependency snapshot](raf-deps-snapshot.ttl). `make deps` then fails while the record
  names a newer release that a requirement or a lock file holds back.
- **Issue references.** `make issue-refs` fails on issue or pull request numbers and
  development-process wording in any tracked text file. Documents describe the
  system, not the history that produced it. It and `make licenses` run the Rust
  gates in `tests/repo_gates.rs`, so they are a subset of `make test`.
- **No clock in tests.** The `time_in_crates_` gate in `tests/repo_gates.rs` fails
  when Rust under the `src`, `tests` or `examples` of any crate in `crates/`, or
  under the root `tests/`, names a clock reading or a wait on one (`Instant`,
  `SystemTime`, `UNIX_EPOCH`, `sleep`, the `*_timeout` waits, and each of these
  with a `_` suffix such as `sleep_ms` or `wait_timeout_while`; `raf-source` also
  refuses `Duration` and `elapsed`). The documentation watchdog and
  `check --timings` read the clock in `crates/cargo-raf-workplan/src/clock.rs`. The gate
  source is exempt so it can name the forbidden calls. Drive time-dependent
  test cases with a scripted clock.

## Versioning & releases

**Semantic versioning.** A breaking API change requires a **major** bump; a
**minor** bump is additive and API-compatible, and a **patch** bump is bugfix-only.
Until 1.0.0 a breaking change bumps the minor version. All crates, the
`[workspace.package]` version, and `CITATION.cff` share **one** version.

**MSRV.** The supported floor is `rust-version` in `Cargo.toml` (currently
**1.101.0**) on the **stable** channel, enforced by `make msrv` and in CI. It is
what you build against as a consumer; it is unaffected by the toolchain
contributors run. Raising the MSRV is a notable, changelog-recorded change that
rides a minor bump and never ships in a patch release.

**Development toolchain.** `rust-toolchain.toml` names a **floating nightly** for
local work and CI gates, because nightly clippy and rustdoc carry lints stable
lacks, so a gate finding is a real finding, not a channel artifact. It floats rather
than naming a date because a date would freeze that surface and turn every later
sharpening into debt nobody sees. The *source* uses no unstable features: there
are no `#![feature(...)]` attributes anywhere and adding one is rejected, which is
exactly what the MSRV build proves.

**Changelog and tags.** Write **conventional-commit messages**
(`type(scope): summary`, for example `feat(census): ...` or `fix(source): ...`).
`git-cliff` turns them into the release notes via [`cliff.toml`](./cliff.toml), so
their wording becomes the changelog. Releases are tagged `v<semver>` (for example
`v0.1.0`), matching the `tag_pattern` of `v[0-9]*` in `cliff.toml`.

### Registry packages

Use a clean release checkout. No release proceeds unless every dependency was current
when its tree was qualified. The change that the release tags includes a new
[dependency snapshot](raf-deps-snapshot.ttl), and the publish workflow runs
`make deps deps-age` on it before it publishes anything. It refuses a tree without a
snapshot, a snapshot of other manifests or lock files, one that records a newer release,
and one older than seven days. The age is checked again in the job that uploads, because
that job can be run again days later. The rule protects consumers from a release built on
dependencies known to be stale. A release that another crate makes after qualification
does not change the result for the commit. Seven days is the interval of the scheduled refresh: it leaves time for
the gates and the rehearsal, and an old tree cannot be published as current. When the
snapshot is too old, merge a new one and tag that commit. Package the five RAF
libraries and both command packages. Check that the archives include their
runtime assets and that their normalized manifests resolve sibling libraries
from crates.io at the release version.

List the exact dependencies that the public RAF packages impose on a consumer in
each release's notes. Read the released manifests for the version requirements.
Explain parser pins alongside the first release that changes
them.

The public RAF packages carry the following requirements into the consumer's lock
graph when the respective RAF packages are selected.

| Dependency | Requirement | Where it enters the graph |
| --- | --- | --- |
| `syn` | `=3.0.14` | Source parsing in Census and Source |
| `proc-macro2` | `=1.0.113` | Parser spans and tokens in Census, Source and Workplan |
| `quote` | `=1.0.47` | Native parser token construction in Source |
| `unicode-ident` | `=1.0.27` | Identifier admission in Source |
| `capnp` | `0.28.8`, a lower bound within 0.28 | Cap'n Proto history and reader evidence in Census |
| `gix` | `=0.91.0` | Native Git access in Source |
| `imara-diff` | `=0.2.0` | Document history comparison in Workplan |

The source parser pins preserve the implementations used to qualify the
resource bounds. `capnp` has no exact requirement. Census reads messages through
the public API of that crate and the schema module inside it, and it has no
generated code of its own. A consumer takes a correction with
`cargo update -p capnp` and needs no RAF release. The lower bound is the release
that the Census tests run with. Raise it with each newer release, and check the
framing, the traversal limits and the descriptor fixtures then.
The PurRDF requirements use the `=5` release series. A consumer's manifest
requirements must resolve jointly with these requirements.

```sh
cargo publish --dry-run --locked --workspace \
  --exclude rust-agentic-foundations --exclude raf-docs-contract --exclude raf-fixtures
```

On the supported native Linux target, exercise both packaged executables directly
and through `cargo raf-census` and `cargo raf-workplan`. Compile a fresh consumer
against the packaged libraries on the declared stable Rust floor. Qualify the
static documentation from the package contents.

Configure a GitHub trusted publisher for each public crate with owner
`Blackcat-Informatics`, repository `rust-agentic-foundations`, workflow
`publish.yml` and environment `release`. The GitHub environment `release` admits
only tags that match `v*` and has no required reviewer, so a publishing run uploads as
soon as its files are attested. A new crate needs an initial upload before you can
configure its trusted publisher, so the `crates-io` job fails for it. Use the guarded
upload below, then run the failed job again.

A release has these steps:

1. Update the workspace version and both lockfiles. On Linux, run
   `make deps-refresh` and `make deps deps-age`. Include the reviewed
   [dependency snapshot](raf-deps-snapshot.ttl) in the version change.
   List the guidance of each workspace with the freshly built checker. The
   root workspace and the fuzz workspace each have their own approval policy
   and their own installed copies. The root listing needs no grants; the fuzz
   listing takes the grants that [fuzz/README.md](fuzz/README.md) gives for its sync.

   ```sh
   "${CARGO_TARGET_DIR:-target}/debug/cargo-raf-census" discovery-skills --dependency raf-census
   "${CARGO_TARGET_DIR:-target}/debug/cargo-raf-census" discovery-skills --workspace fuzz \
     --local raf-okf=. --local raf-source=. --local raf-census=. --local raf-fixtures=. \
     --dependency raf-census
   ```

   The version is part of each approval digest, and the two digests differ.
   Review the new `raf-enable` entry of each listing with the same command and
   `--open DIGEST`, using that workspace's grants. Put the digest of the root
   listing in [raf-skills.ttl](raf-skills.ttl) and the digest of the fuzz listing
   in [fuzz/raf-skills.ttl](fuzz/raf-skills.ttl). Run `make skills` twice, and run
   the fuzz sync from [fuzz/README.md](fuzz/README.md) twice. A second run that
   changes nothing prints no `installed` or `retired` line. Include both policies
   and any changed copies in the version change.
2. Merge the version change, and wait for the push run of CI on that commit of `main`.
   It must succeed without a skipped job. A commit that changes documents alone skips
   the jobs that compile and test, so do not tag one.
3. Rehearse with `gh workflow run publish.yml --ref main`. The run packages the public
   crates, compares them with the registry and runs `make deps deps-age`. It uploads
   nothing.
4. After maintainer approval, push the signed tag `v<version>` on that commit. The tag
   alone starts nothing.
5. Verify the tag and the push run of CI independently as described below. Then publish
   with `gh workflow run publish.yml --ref v<version> -f publish=true`. Nothing stops the
   upload after this command except a failed check in the run.
6. When a job fails, correct the cause and run the failed jobs of the same run again. They
   use the same files and upload only the packages that the registry lacks. Do this soon:
   the workflow uses the current nightly, and a later Cargo can package other bytes, which
   the run refuses. A dependency snapshot older than seven days also stops the upload.
   Stop if the files cannot be reproduced, if the registry holds this version with other
   bytes or if it has yanked the version. For an incomplete release,
   identify the published packages and warn consumers. Keep the tag and attestations
   intact. Obtain approval before yanking any package. Release a new workspace version.

The run ends when the registry states the attested digest for every package.

### Verify a release

The tag selects the workflow that checks the tag. Set `commit` to the full commit ID
from the reviewed merge on `main`, and `tag` to the signed release tag. Fetch the
repository history and require each check to succeed with a trusted signing key.

```sh
git fetch origin main --tags
git verify-tag "$tag"
test "$(git rev-parse "$tag^{commit}")" = "$commit"
git merge-base --is-ancestor "$commit" origin/main
```

Check that the push run of `ci.yaml` on `main` for this commit succeeded without a
skipped job. Make these checks before the publishing run starts.

After the run, confirm that it used this tag and commit and that its jobs
`packages` and `attest` passed. For each downloaded archive, set `file` to its path
and verify its provenance against that same commit.

```sh
gh attestation verify "$file" --repo Blackcat-Informatics/rust-agentic-foundations \
  --signer-workflow Blackcat-Informatics/rust-agentic-foundations/.github/workflows/publish.yml \
  --source-ref "refs/tags/$tag" --source-digest "$commit"
```

### Publish a crate for the first time

From the verified release commit, download the `release` artifact of the run whose
`crates-io` job failed to an empty `.stage/release` directory. Verify each archive as
above and compare every digest with `SHA256SUMS`. Confirm that the registry already holds each required RAF
dependency at the release version. Use the same nightly as the run. Set `name` to
the new crate and `entry` to the vault entry for its scoped crates.io token.
Run the commands in a subshell with tracing off. Stop on any error.

```sh
(
  set -eu
  (cd .stage/release && sha256sum --check --strict SHA256SUMS)
  export RAF_RELEASE_METADATA="$PWD/.stage/release-metadata.json"
  export RAF_RELEASE_SUMS="$PWD/.stage/release/SHA256SUMS"
  cargo metadata --locked --no-deps --format-version 1 > "$RAF_RELEASE_METADATA"
  cargo build --locked --example release_files --target-dir target
  export CARGO_REGISTRY_CREDENTIAL_PROVIDER="$PWD/target/debug/examples/release_files"
  RAF_PUBLISH_TOKEN=$(rbw get "$entry")
  export RAF_PUBLISH_TOKEN
  cargo publish --locked --registry crates-io --package "$name"
)
```

Cargo requests a credential for the final archive. The provider refuses a different
name, version or digest. Configure the trusted publisher after the first upload.
Then run the failed job again. It checks the registry and publishes the remaining
packages.

### Check the published release

Verify fresh registry installs, the static docs.rs builds and a new consumer of the
published libraries on the declared Rust floor before publishing the release notes. This
command builds the consumer:

```sh
make msrv-consumer RAF_VERSION=<version>
```

The command writes a package without a lock file, which depends on the five RAF
libraries at that exact version, and builds it. The locked checks cannot show that Cargo
finds a selection of the other versions that compiles on the floor. The command keeps the
package and its new lock file in `.stage`. State the command, the compiler version and the
result in the release notes.

The result has three limits:

- It holds for the registry at the time of the run, because a dependency can publish a
  newer version at any time.
- The package has edition 2024 and declares the floor as its `rust-version`, so Cargo prefers
  versions that support the floor. By default, a package of an older edition gets
  the newest versions instead.
- It does not cover the two command packages, because their installation instructions use
  `--locked`.

## Before you open a pull request

- Install the hooks with `make hooks`. Run `make check` and `make test`.
- `make clippy-all` must be warning-free. Every crate inherits the workspace
  lint table. Fix lint findings in the code. When a lint exception is necessary, use
  a tightly scoped `#[expect(..., reason = "...")]`.
- Every file must carry an SPDX header: `MIT OR Apache-2.0 OR MulanPSL-2.0` for
  code, configuration and templates, and `CC-BY-4.0` for every Markdown document.
- Reconcile the capability documents with the change, and bump `normal_form` if a
  fingerprint changed.
- Keep changes focused; describe **what** changed and **why** in the PR description.
- Do not put issue or pull request numbers in committed files.

## Licensing of contributions

Contributions to **RAF** are accepted under **MIT OR Apache-2.0 OR
MulanPSL-2.0** and, under the agreement below, under terms that permit separate
proprietary/commercial licensing. Contributed documentation is accepted under
CC-BY-4.0.

By submitting a contribution you agree to license it under the terms above. For the
dual-licensing reservation to extend to your contribution, you agree to license it to
Blackcat Informatics® Inc. under terms that permit relicensing, including under
proprietary terms. See [`LICENSING.md`](./LICENSING.md) for the full licensing scheme.

## Contributor License Agreement

Contributions are accepted under the Blackcat Informatics® Inc. Individual
Contributor License Agreement:
https://gist.github.com/paudley/9dc0e45e79ad668b4c74b6c55a93e710

CLA Assistant asks for your signature on your first pull request. One
signature covers every Blackcat Informatics® repository that refers to it.

Contributors are responsible for the provenance and licensing of everything they submit, regardless of the tools, methods or assistance used in its creation.

## Conduct

Be respectful and constructive — see [`CODE_OF_CONDUCT.md`](./CODE_OF_CONDUCT.md).
