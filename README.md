<!-- SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca> -->
<!-- SPDX-License-Identifier: CC-BY-4.0 -->

<p align="center">
  <img src="docs/raf-logo.svg" alt="RAF: a black cat biting a toolbox with a wrench" width="240">
</p>

# RAF — Rust Agentic Foundations

[![REUSE status](https://api.reuse.software/badge/github.com/Blackcat-Informatics/rust-agentic-foundations)](https://api.reuse.software/info/github.com/Blackcat-Informatics/rust-agentic-foundations)

RAF provides two tools for Rust repositories. **Workplan** checks that the code, tests and examples named in a capability document resolve, and tracks which sections need review when they change. **Census** finds structurally duplicated helpers and enforces the duplication policy a repository adopts. [Dependency checks](docs/capabilities/census-dependencies.md) apply provider and freshness policy to both workspaces. Both tools offer a Cargo subcommand and a Rust library for use in integration tests.

## Using the commands in another repository

| To adopt | Start here |
| --- | --- |
| Workplan | Bind a guarantee to its implementation and test, generate the catalogue, run the gate in CI, and reconcile a change. [Workplan how-to](WORKPLAN-HOWTO.md) |
| Census | Inspect a baseline, install a canonical ledger, adopt existing duplication, and catch a new copy. [Census how-to](CENSUS-HOWTO.md) |

Run `cargo raf-census discovery-skills` to list dependency skills and
optimization guides. Add `cargo raf-census discovery-skills --sync` to a
trusted setup command to install discovery and reviewed skills. See
[crate guidance](docs/capabilities/census-guidance.md) for installation
policy, a repository instruction and the
[raf-enable skill](crates/raf-census/skills/raf-enable/SKILL.md).

The guides pin the CLI and dev-dependency to the same Git revision. The consumer build needs Rust 1.101.0 or newer. RAF uses PurRDF 5 and exact parser requirements for `syn`, `proc-macro2` and `quote`. Check those requirements when adding RAF to an existing dependency graph. [Workspace manifest](Cargo.toml)

## Crates

| Crate | Responsibility |
| --- | --- |
| `raf-workplan`, `cargo-raf-workplan` | Capability documents, generated blocks, coverage, evidence, assessments, review and change completion. [Workplan commands](docs/capabilities/workplan-cli.md) |
| `raf-census`, `cargo-raf-census` | Structural fingerprints, policy jobs, detectors, reference scans, migration and counted debt. [Census commands](docs/capabilities/census-cli.md) |
| `raf-source` | Shared Rust source index for resolving bindings and ledger homes. [Source index](docs/capabilities/source-index.md) |
| `raf-okf` | Parser, writer and closed profile for the authored documents. [OKF profile](docs/capabilities/okf-profile.md) |
| `raf-rdf` | Canonical ground RDF 1.2 reports over native PurRDF storage. [Report profile](docs/capabilities/rdf-report-profile.md) |

RAF runs Workplan against its own documents and Census against its workspace and fuzz roots. The linked tests show the additional policies RAF enforces on itself. The catalogue records the delivery state of each capability, including embedded-clone matching and Rustdoc assembly. [Workplan gate](crates/raf-docs-contract/tests/docs_contract.rs) · [Census gate](tests/self_census.rs) · [Capability catalogue](docs/capabilities/index.md)

## Development

The supported target through the 0.10 release is the primary native Linux target.
Additional targets are subject to reassessment after that release; see
[supported targets](docs/TARGETS.md). In this version, lint capture
(`cargo raf-census lint-capture`) runs on Linux only. Other targets refuse it
with an error that names the command and the platform. The `parallel_cost`
example also refuses off Linux.

The workspace builds on macOS. Its library, binary, test and documentation
test targets run there, and its examples compile there but are not run.
Publication writes
(descriptor-relative metadata publication, the Census debt and ledger writes,
the Workplan `sync`, `assess` and `new` writes) refuse there with a named error.
A test whose subject is such a write is marked `ignore` with that reason on
macOS, and so is each doctest that performs one; the Linux run executes them.

See [CONTRIBUTING.md](CONTRIBUTING.md). Run `make check` before sending a change
and `make hooks` once to build the checker and install the hooks. On Linux,
`make hooks` also syncs reviewed skills. Set
`RAF_THIN_REPO` to the thin-rust checkout if it is not beside RAF. Run
`make deps` for the dependency gate and `make deps-refresh` to capture
the next snapshot. Agents should also read
[AGENTS.md](AGENTS.md).

## Licensing

Code is licensed `MIT OR Apache-2.0 OR MulanPSL-2.0`, and documentation is
licensed CC-BY-4.0. See [LICENSING.md](LICENSING.md) for the full statement.

## Brand

The name, logo and colour system are described in [docs/BRAND.md](docs/BRAND.md).
