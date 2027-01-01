---
# SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
# SPDX-License-Identifier: CC-BY-4.0
type: Capability
id: cap:census-dependencies
title: Dependency replacements and freshness
description: Check declarations and local implementations against provider definitions and recorded Cargo and Git observations.
state: delivered
bindings:
  code:
    - raf_census::DependencyGate
    - raf_census::DependencyGate::load
    - raf_census::DependencyGate::check
    - raf_census::DependencyGate::snapshot
    - raf_census::DependencyGate::providers
    - raf_census::DependencyReport
    - raf_source::Workspace::member_packages
    - cargo_raf_census::deps::run
  tests:
    - raf_census::test_crate::dependency_gate::declarations_and_independent_source_hits_obey_consumer_levels
    - raf_census::test_crate::dependency_gate::provider_authority_is_bounded_by_the_package
    - raf_census::test_crate::dependency_gate::resolution_evidence_is_complete_and_bound_to_inputs
    - raf_census::test_crate::dependency_gate::cargo_wrapper_notices_pass_and_unknown_lines_are_named
    - raf_census::test_crate::dependency_gate::a_url_keeps_only_its_host_and_path_in_the_snapshot_and_the_report
    - cargo_raf_census::deps::tests::a_repeated_input_is_refused_without_its_key
    - raf_census::gate::deps::freshness::tests::a_sealed_snapshot_with_an_unmasked_url_is_refused_beside_a_masked_one
    - raf_census::test_crate::dependency_gate::pins_use_observed_heads_or_reviewed_revisions
    - raf_census::test_crate::dependency_gate::patches_are_explicit_and_cargo_includes_are_refused
    - raf_census::test_crate::dependency_gate::removing_a_sibling_preserves_the_surviving_site
    - raf_census::test_crate::dependency_gate::adopted_sites_only_shrink
    - rust_agentic_foundations::test_crate::gate_steps::a_failed_refresh_shows_the_cargo_output_without_url_secrets
    - rust_agentic_foundations::test_crate::gate_steps::a_dependency_record_outside_the_last_seven_days_is_refused
    - rust_agentic_foundations::test_crate::gate_steps::a_snapshot_row_that_hides_a_held_release_fails_the_dependency_check
  examples:
    - raf_census::DependencyGate::scan
depends: [cap:census-patterns, cap:census-detectors, cap:source-index]
---

## Purpose

Identify dependencies and local implementations that a smaller crate can
replace. Keep the choice of enforcement with the consuming repository.

## Contract

**Enforcement.** Provider definitions describe possible replacements. The consumer selects
`suggested`, `required` or `ratchet` for each rule. Suggestions never fail a
check. A requirement rejects the old declaration or implementation. Removing
the operation satisfies that requirement. For proof that a surviving operation
delegates to the provider, also run a [Census job](census-ledger.md).
<!-- raf:tested-by raf_census::test_crate::dependency_gate::declarations_and_independent_source_hits_obey_consumer_levels -->

**Adoption.** A ratchet records counts by rule, workspace, package and site. A new site or
a larger count fails. After a decrease, run `cargo raf-census deps debt --write`
and commit the smaller `raf-deps-debt.ttl`. The writer admits existing counts
only when a rule first enters the ratchet. It remembers rules with zero sites.
Retiring a rule removes its allowances on the next write. Reusing its
identifier cannot reopen adoption. Publication refuses changes to policy
inputs since loading.
<!-- raf:tested-by raf_census::test_crate::dependency_gate::adopted_sites_only_shrink -->

**Shared sources.** Shared source sites use the item path for each owner.
Removing another owner leaves the surviving site unchanged.
<!-- raf:tested-by raf_census::test_crate::dependency_gate::removing_a_sibling_preserves_the_surviving_site -->

**Provider authority.** Census reads configured sources on every check. Packages can ship a
`raf.ttl` beside their manifest. A packaged definition identifies its crate
and indexed public entry points. A local catalog can describe several
providers without loading their implementations. A provider cannot prescribe
enforcement. Private rules require both `raf:internal "true"` on the consumer
and the host option `--internal`.
<!-- raf:tested-by raf_census::test_crate::dependency_gate::provider_authority_is_bounded_by_the_package -->

**Resolution evidence.** The committed `raf-deps-snapshot.ttl` binds external observations to the
policy, member and workspace manifests, locks, local Cargo configuration
and toolchain files. A missing or stale input fails. Cargo changes and
held releases block by default, including an update with a newer release
still held back. The consumer can set `raf:updates`, `raf:held` or `raf:pins`
to `"suggested"` independently. The capture skips the wrapper's `cargo wrapper:` and
`cargo seed:` notices. Any other unrecognised line fails and is named in the refusal.
An error never echoes a line that holds a URL.
<!-- raf:tested-by raf_census::test_crate::dependency_gate::resolution_evidence_is_complete_and_bound_to_inputs,raf_census::test_crate::dependency_gate::cargo_wrapper_notices_pass_and_unknown_lines_are_named -->

**Stored URLs.** The snapshot and the report keep only the scheme, host and path of a URL from
Cargo's output or from a Git source. They never hold its user information, query or fragment. A
snapshot that holds one is refused until a refresh replaces it. One observation serves one Git
source: two locked sources that differ only in user information and both need an observation are
refused. A supplied observation names its source exactly as `deps inputs` lists it.
A repeated `KEY=VALUE` input is refused by its position, without its key. RAF's refresh
script cuts each URL the same way in the output of a dry run that fails.
<!-- raf:tested-by raf_census::test_crate::dependency_gate::a_url_keeps_only_its_host_and_path_in_the_snapshot_and_the_report,raf_census::gate::deps::freshness::tests::a_sealed_snapshot_with_an_unmasked_url_is_refused_beside_a_masked_one,cargo_raf_census::deps::tests::a_repeated_input_is_refused_without_its_key,rust_agentic_foundations::test_crate::gate_steps::a_failed_refresh_shows_the_cargo_output_without_url_secrets -->

**Record age.** RAF's pull requests and releases accept a snapshot captured in the
last seven days. An older capture or one with a future time fails.
<!-- raf:tested-by rust_agentic_foundations::test_crate::gate_steps::a_dependency_record_outside_the_last_seven_days_is_refused -->

**Cargo sources.** Match direct declarations against outgoing lock rows.
Use root manifest `[patch.crates-io]` path and Git overrides with the
original version constraint. Inline Cargo configuration includes before
capture. A Rust version note alone is advisory. RAF's own dependency check
refuses a snapshot row with that note, because the note can hide a held release.
<!-- raf:tested-by raf_census::test_crate::dependency_gate::patches_are_explicit_and_cargo_includes_are_refused,rust_agentic_foundations::test_crate::gate_steps::a_snapshot_row_that_hides_a_held_release_fails_the_dependency_check -->

**Git pins.** Every locked Git source must agree with the recorded default branch tip,
a configured branch tip or a reviewed exact revision. Compare full hashes
at each locked package, including transitive packages.
<!-- raf:tested-by raf_census::test_crate::dependency_gate::pins_use_observed_heads_or_reviewed_revisions -->

## Usage

Use `raf_census::DependencyGate::scan` for a library survey.
Run `cargo raf-census deps scan --catalog FILE --format json-ld` for a
standalone review. Repeat `--catalog` and `--provider-repo PATH@COMMIT` to
combine lists and local Git repositories. With no standalone sources, scan
the configured workspaces. Run `deps validate-provider` at a provider root
and confirm that `cargo package --list -p PACKAGE` includes `raf.ttl`.

Run `cargo raf-census deps --source thin=PATH check` against the repository
policy. Use `check --commit HEAD` for a committed tree. Formats are `text`,
`turtle` and `json-ld`. A nonzero exit reports a policy violation or an error.

In RAF, set `RAF_THIN_REPO` to a checkout holding the pinned commit. The
default is the sibling of the main checkout. Run `make deps-refresh` on
a trusted host, review the snapshot and run `make deps deps-age`. Commit
the refresh with resolution changes and at least weekly. The scheduled
workflow checks drift and puts a fresh snapshot in the run summary.
The post-commit hook reports findings on HEAD. It cannot undo the commit.
The publish workflow runs `make deps deps-age` on the release commit and checks
the age again before the upload. It asks no registry for newer releases, so
a release that a dependency makes after the capture does not change the result.

## Examples

Use RDF 1.2 Turtle with the following header for both documents. A provider
describes a declaration and a local detector independently.

```turtle
VERSION "1.2"
PREFIX raf: <https://blackcatinformatics.ca/raf/report/1#>
<> raf:schema "raf-providers-1" .
<#codec> raf:provider "small" ; raf:summary "Use a codec" ;
    raf:guide "https://example.org/codec" ; raf:caveat "Check case" ;
    raf:entryPoint "small::encode" ; raf:package "hex" ;
    raf:detector "hex-digit-radix" .
```

In `raf-deps.ttl`, load that catalog and require the replacement.

```turtle
VERSION "1.2"
PREFIX raf: <https://blackcatinformatics.ca/raf/report/1#>
<> raf:schema "raf-deps-1" ; raf:root "." ; raf:catalog "local.ttl" .
<#codec> raf:level "required" .
<#tracking> raf:repository "https://example.org/repo" ; raf:branch "stable" .
```

For Git providers, use a separate subject with `raf:location` naming a
host grant, `raf:commit` giving the full commit and an optional `raf:root`.
For a registry archive, supply a directory grant and use `raf:providerLock`,
`raf:package` and `raf:version` in place of the commit. The archive
`NAME-VERSION.crate` must match the lock checksum and contain one matching
package. For a reviewed consumer pin, replace `raf:branch` with
`raf:revision` and a full lowercase hash.

## Constraints

- Match the effective Cargo package across renames and workspace inheritance.
Declaration filters include `kind` (normal, dev or build), written `target`,
`version` requirement, requested `feature` and `source` (registry, path or git).
  <!-- raf:tested-by raf_census::test_crate::dependency_gate::declarations_and_independent_source_hits_obey_consumer_levels -->
- Consumer selectors narrow declarations by package, kind and target.
An owner selector applies to declarations and source alike. Candidate lines
identify written paths for review. They do not prove execution or resolution.
  <!-- raf:tested-by raf_census::test_crate::dependency_gate::declarations_and_independent_source_hits_obey_consumer_levels -->
- Standalone source matches use Census detectors, body or shim fingerprints
or one [pattern](census-patterns.md). They need no dependency declaration.
Use distinct rule identifiers when the two forms need different enforcement.
An `adopt` offer retains the original dependency and is advisory.
<!-- raf:tested-by raf_census::test_crate::dependency_gate::declarations_and_independent_source_hits_obey_consumer_levels -->

## Explanation

The static check starts no process and reads no clock. A trusted refresh host
records `deps input-id`, reads `deps inputs` and captures a successful
`cargo update --dry-run --verbose` for each root without color. Supply the
outputs to `deps snapshot --input-id HASH --captured UTC_SECONDS` with one
`--cargo ROOT=FILE` per root and one `--git URL=BRANCH@HASH` per requested
observation. Use `HEAD` for the default branch. RAF's refresh script queries
public GitHub repositories. Other hosts supply observations directly.
Publish stdout only on success. The host compares `deps captured` to its
clock. The digest binds the inputs and report bytes. Trust in the
observations comes from review of the capture.

## Verification

Run `cargo test --locked -p raf-census --test dependency_gate` for replacement
scope, provider authority, ratchet shrinkage, snapshot binding and Git pins.
Run `make deps` for the pinned repository check across the main workspace
and the separate fuzz harness. Verify that both locks appear in the report inputs.

<!-- raf:generated:verification-matrix -->
| Item | Kind | Section |
| --- | --- | --- |
| `cargo_raf_census::deps::tests::a_repeated_input_is_refused_without_its_key` | test | [Contract](#contract) |
| `raf_census::DependencyGate::scan` | doctest | [Usage](#usage) |
| `raf_census::gate::deps::freshness::tests::a_sealed_snapshot_with_an_unmasked_url_is_refused_beside_a_masked_one` | test | [Contract](#contract) |
| `raf_census::test_crate::dependency_gate::a_url_keeps_only_its_host_and_path_in_the_snapshot_and_the_report` | test | [Contract](#contract) |
| `raf_census::test_crate::dependency_gate::adopted_sites_only_shrink` | test | [Contract](#contract) |
| `raf_census::test_crate::dependency_gate::cargo_wrapper_notices_pass_and_unknown_lines_are_named` | test | [Contract](#contract) |
| `raf_census::test_crate::dependency_gate::declarations_and_independent_source_hits_obey_consumer_levels` | test | [Contract](#contract), [Constraints](#constraints) |
| `raf_census::test_crate::dependency_gate::patches_are_explicit_and_cargo_includes_are_refused` | test | [Contract](#contract) |
| `raf_census::test_crate::dependency_gate::pins_use_observed_heads_or_reviewed_revisions` | test | [Contract](#contract) |
| `raf_census::test_crate::dependency_gate::provider_authority_is_bounded_by_the_package` | test | [Contract](#contract) |
| `raf_census::test_crate::dependency_gate::removing_a_sibling_preserves_the_surviving_site` | test | [Contract](#contract) |
| `raf_census::test_crate::dependency_gate::resolution_evidence_is_complete_and_bound_to_inputs` | test | [Contract](#contract) |
| `rust_agentic_foundations::test_crate::gate_steps::a_dependency_record_outside_the_last_seven_days_is_refused` | test | [Contract](#contract) |
| `rust_agentic_foundations::test_crate::gate_steps::a_failed_refresh_shows_the_cargo_output_without_url_secrets` | test | [Contract](#contract) |
| `rust_agentic_foundations::test_crate::gate_steps::a_snapshot_row_that_hides_a_held_release_fails_the_dependency_check` | test | [Contract](#contract) |
<!-- raf:generated:end -->

<!-- raf:generated:relationships -->
| Relation | Capability |
| --- | --- |
| Depends on | [census-detectors](./census-detectors.md) |
| Depends on | [census-patterns](./census-patterns.md) |
| Depends on | [source-index](./source-index.md) |
| Depended on by | [census-guidance](./census-guidance.md) |
<!-- raf:generated:end -->
