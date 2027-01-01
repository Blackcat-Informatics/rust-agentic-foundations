---
# SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
# SPDX-License-Identifier: CC-BY-4.0
type: Capability
id: cap:census-rule-api
title: "Census Rule trait and Gate"
description: "The Rust Rule trait for repository-specific detectors and the Gate that runs the census as a dev-dependency test."
state: delivered
bindings:
  code:
    - raf_census::PRODUCTION_CLIPPY_ARGS
    - raf_census::ProductionInputs
    - raf_source::Workspace::load_shipping_members
    - raf_census::ProductionInputs::read
    - raf_census::ProductionInputs::digest
    - raf_census::ProductionInputs::clippy_args
    - raf_census::ProductionInputs::verify_bindings
    - raf_census::ProductionLintRun
    - raf_census::ProductionLintRun::capture
    - raf_census::ProductionLintRun::from_turtle
    - raf_census::ProductionLintRun::read_external
    - raf_census::ProductionLintRun::to_turtle
    - raf_source::CargoLintManifest
    - raf_source::CargoLintManifest::parse
    - raf_source::CargoLintManifest::parse_config
    - raf_source::CargoLintManifest::inherits
    - raf_source::CargoLintManifest::setting
    - raf_source::CargoLintManifest::production_config_override
    - raf_source::CargoLintManifest::host_tool_setting
    - raf_source::CargoLintManifest::profile_rustflags
    - raf_census::Gate::with_production_lint_run
    - raf_census::MAX_LINT_BYTES
    - raf_census::Gate::without_production_lints
    - raf_census::rule
    - raf_census::gate::rules
    - raf_census::Gate::require_rules
    - raf_census::Gate::require_module_paths_in_package
    - raf_census::gate::module_paths
    - raf_census::Gate::workspace
    - raf_census::Gate::rules
    - raf_census::Gate::extensions
    - raf_census::Gate::assert_clean
    - raf_census::Gate::self_test
  tests:
    - cargo_raf_census::test_crate::delivery::production_lints::default_checks_require_passing_production_evidence_for_the_current_sources_and_policy
    - cargo_raf_census::test_crate::delivery::production_lints::installed_capture_requires_trust_and_writes_only_current_bounded_receipts
    - raf_census::test_crate::census_gate::byte_layout_detectors_execute_with_shipping_and_home_package_boundaries
    - raf_census::test_crate::census_gate::module_paths_outside_their_package_are_required_findings_beside_contained_ones

    - raf_census::test_crate::rules::the_rule_runs_its_positive_and_negative_source_cases
    - raf_census::test_crate::rules::empty_source_sets_are_refused_with_a_passing_neighbour
    - raf_census::test_crate::rules::invalid_rust_is_a_parse_failure_and_does_not_count_as_a_negative_case
    - raf_census::test_crate::rules::positive_misses_and_negative_hits_are_refused
    - raf_census::selftest::tests::a_registered_rule_whose_fixture_fails_is_a_named_failing_case
    - raf_census::selftest::tests::a_registered_rule_whose_fixtures_hold_is_a_passing_case
    - raf_census::test_crate::census_gate::ratchet::ratcheted_rules_record_counted_sites_and_hold_both_directions
    - raf_census::test_crate::census_gate::ratchet::a_required_rule_cannot_also_be_ratcheted
    - raf_census::registered::tests::protocol_version_fields_and_outcomes_are_closed_with_valid_neighbors
    - raf_census::test_crate::census_gate::an_unknown_rule_is_hard_and_registered_hits_cannot_be_adopted_as_debt
    - raf_census::test_crate::census_gate::configured_provider_tracks_native_state_updates_and_refuses_parallel_mutation
    - raf_census::test_crate::census_gate::configured_provider_targets::every_selected_target_proves_native_calls_through_its_ordinary_library
    - raf_census::test_crate::census_gate::extensions_require_one_real_validator_without_loosening_core_fields
    - cargo_raf_census::test_crate::delivery::native_index_never_builds_or_executes_consumer_targets
    - cargo_raf_census::test_crate::delivery::registered_code_is_required_explicitly_without_recording_partial_debt
    - cargo_raf_census::test_crate::delivery::debt_command_adopts_refuses_growth_and_records_shrink_through_the_real_gate
  examples:
    - raf_census::example_crate::registered
    - raf_census::example_crate::debt
depends: [cap:census-detectors, cap:census-ledger, cap:census-patterns, cap:census-debt-ratchet, cap:census-reference-scan]
---

# Census Rule trait and Gate

## Purpose

Some checks need structure that a declarative pattern cannot express, or concern
one repository's own types. The `Rule` trait lets a repository write such a
detector in Rust, and the `Gate` runs the whole census, rules included, from an
ordinary `#[test]`. Together they make the census a dev-dependency of the
repository it protects.

Required-rule selection also protects repository-wide source policies without
inventing a helper home or a ledger job for them.

Configured provider checks apply the same gate to each selected consumer target,
so a dependency available to one target cannot authorize another target's calls.

## Contract

### Production lint evidence

Each check requires the production Cargo lint policy and an external Clippy
verdict. The build passes its receipt to `Gate::with_production_lint_run`.
The gate compares the registered Cargo members, shipping Rust files, target
declarations, directly named literal file inclusions, manifests, lockfile, member and ancestor Clippy configuration, and workspace compiler configuration against
the receipt. Stale evidence, missing evidence, compiler failure and manifest
findings fail the check. `Gate::without_production_lints` opts out of both
the receipt and manifest requirements for structural-only analysis. The
library reads the inspected repository as data. An undeclared first-party build script,
an unproven feature-dependent target, a renamed or unrecognized dynamic inclusion or a Cargo
configuration override that changes the compiler invocation prevents a clean verdict.
The gate refuses file-inclusion names in declarative macro definitions and names
forwarded as macro arguments. Rust can resolve their paths at the expansion call
site. Invoke literal inclusions directly in the consuming source.

The trusted build reads the workspace with `ProductionInputs::read`. It requires
`Cargo.lock` and uses `Workspace::load_shipping_members` to select library, binary
and build-script roots before parsing source. The build
records `ProductionInputs::digest` before running `ProductionInputs::clippy_args`.
These are `PRODUCTION_CLIPPY_ARGS` with Cargo JSON messages requested only
for workspaces with [declared generated bindings](../../CENSUS-HOWTO.md#generated-bindings).
The arguments select Cargo's host target explicitly, which takes
precedence over the Cargo `build.target` setting.
`ProductionLintRun::capture` checks that the arguments and the digest after
the run match. `ProductionLintRun::to_turtle` and `ProductionLintRun::from_turtle`
use one canonical receipt and enforce the same serialized byte limit,
`MAX_LINT_BYTES`, one MiB. The lint commands apply the same limit to the
diagnostics they read. `ProductionLintRun::capture` does not limit its
`diagnostics` argument; a run too large for a receipt is refused when it is
serialized. `ProductionLintRun::read_external` reads that
receipt from a build-owned path outside the inspected workspace.

For each declaration the source digest covers the declaration, the expected
output digest and the package-relative input files. The shipping source must
include the named output directly in the declared target. A successful build
requires `ProductionInputs::verify_bindings` on the post-build inputs and
the exact captured messages. It joins the artifacts and script runs by Cargo
package identity, checks the manifest and target root, and reads each output
under the caller's build directory. Cargo can build a library for the host
beside the selected target, and every build must hold. Each script run must
report the declared file set once through `RAF_LINT_INPUTS`. It may not
override `OUT_DIR` or set a variable that steers the compiler. Those are
`SYSROOT`, `PATH`, `HOME`, `TMPDIR` and each name that starts with `CLIPPY_`,
`CARGO`, `RUST`, `LD_` or `DYLD_`. It may not give the compiler an argument
that starts with `@` or `-`. The compiler replaces the first with the lines of the
file it names, and Clippy reads the second as an option, such as
`--cap-lints=allow`. The rule covers the configuration names, the linked
libraries and search paths, and the expected configurations, which only Cargo's
copy of the script output holds. It covers the values of a dependency's build
script too, because Cargo gives its search paths to the compiler of the package.
A search path of the package must have the kind `native` or `framework`. The
compiler looks for crates in every other kind, and its dependency record does not
name a crate that it finds there. The spelling of an inclusion does not prove which file it
opens, because source can replace `env!` or `concat!`. The dependency record
that the compiler writes beside each artifact must therefore name the
generated output, and every other file in it must be one that the production
inputs record. The two are compared as files on disk, so a path with `..` or a
symlink names the file that it leads to. A Clippy configuration in the directory
of the package or above it is the one exception. The build script itself and every
other library and binary of the package meet the same rule for the files that
the compiler reads for them. None of them may read the generated output.
Nested file inclusions and file-backed modules in the output are refused.
The build is trusted to
declare all inputs and to leave the records of Cargo and the compiler as they
wrote them. A build script can change those files, and no check here shows it. The static gate needs no build directory.

A receipt for a workspace without a declaration does not cover the values that build scripts
give the compiler. The build script of a dependency can then print
`cargo::rustc-link-search=--cap-lints=allow` and turn the lints off, and neither the capture
nor the check reports it. Only the Cargo messages and the build directory show these values,
and the capture reads them only for a declared binding. The trusted build must select
dependencies whose build scripts give plain values.
<!-- raf:tested-by cargo_raf_census::test_crate::delivery::production_lints::installed_capture_requires_trust_and_writes_only_current_bounded_receipts -->

The manifest reader uses `CargoLintManifest::parse`, `CargoLintManifest::inherits`
and `CargoLintManifest::setting` to resolve package or workspace levels and
priorities. A higher-priority Clippy subgroup cannot weaken the required
`all` group. `CargoLintManifest::parse_config` refuses malformed alias, build,
environment and target tables with their source location.
`CargoLintManifest::production_config_override` names the setting that
can change the compiler invocation, and the gate refuses it. This includes a
`target.TRIPLE.LINKS` table, with which Cargo skips the build script of the package that has
that `links` value and gives the compiler the arguments of the table. A linker, a runner and a
table below a `cfg(...)` selector, which Cargo ignores, are accepted. The `host` table, which
configures build scripts and procedural macros, may not set `rustflags` or hold a table.
`host.TRIPLE` and `host.LINKS` have one form, so the gate refuses each. Where such a table
holds only a linker or a runner, `CargoLintManifest::host_tool_setting` names that setting,
and the refusal says to move it to the `host` table, which accepts both.
`CargoLintManifest::profile_rustflags` names the compiler flags of the `dev` profile, which
the run uses, of its build override or of one of its packages. The gate refuses them in the
configuration and in the root manifest. The capture refuses the
environment variables that hold flags for the host or that profile, as it does `RUSTFLAGS`.
These include the variables of one host triple, of the build override and of one package. It
accepts a variable that names a host linker or the flags of another profile. The gate reads the
configuration of the workspace root alone. The trusted build
supplies the configuration of the directories above it and of Cargo's home. With both
configuration filenames present, Cargo and Census select `.cargo/config`.
<!-- raf:tested-by cargo_raf_census::test_crate::delivery::production_lints::default_checks_require_passing_production_evidence_for_the_current_sources_and_policy -->

### Self-test

`Gate::self_test` runs the fixtures of every rule registered with `.rules(...)` through `RuleFixtures::validate` beside the engine and built-in detector cases of [the command line](./census-cli.md), and reports each as `rule/ID/fixtures`. A rule whose fixture no longer holds fails that named case rather than the run silently skipping it.
<!-- raf:tested-by raf_census::selftest::tests::a_registered_rule_whose_fixture_fails_is_a_named_failing_case,raf_census::selftest::tests::a_registered_rule_whose_fixtures_hold_is_a_passing_case -->

### Required rules

`.require_rules(iter)` selects registered or executable built-in rule IDs whose
findings are required independently of ledger jobs. Every eligible hit is a
hard finding, including source subjects without body fingerprints. A home,
variant, unenforced job or debt record cannot exempt it. Detector-specific
source eligibility remains unchanged. Unknown IDs, duplicate required IDs and
home-dependent detectors refuse actionably.
<!-- raf:tested-by raf_census::test_crate::census_gate::byte_layout_detectors_execute_with_shipping_and_home_package_boundaries -->

### Module paths in their package
<!-- raf:tested-by raf_census::test_crate::census_gate::module_paths_outside_their_package_are_required_findings_beside_contained_ones -->

`.require_module_paths_in_package()` requires every module `path` attribute, plain
or inside `cfg_attr`, that a target of a censused package follows to resolve to a
file that package owns, as [the source index](./source-index.md) defines ownership.
Each distinct attribute that does not is one hard finding, after the findings of the
evaluation and before debt changes, in the order of declaring file, line and resolved
file:

```text
module path attribute: one/src/lib.rs:4: module `one::shared` of package `one` resolves to two/src/shared.rs, in package `two`; move the file into the directory of `one` or use it through a dependency
```

A file that no loaded package holds is named `outside every loaded package`. A
ledger job, home, variant or debt record cannot exempt the finding, so a gate that
requires it refuses to write debt while one remains. A path shared on purpose
between packages leaves the requirement unselected or moves the shared module
into a package the others depend on. The structural and locked checks apply it
alike. A module declared inside the body of a function, constant, static, impl block or
trait, at any block depth, is followed by the module walk, so the check sees its
`path`; one inside a type (an array length), a pattern, a generic parameter list, an
enum discriminant or a struct, union, type alias or `extern` block, or inside a macro
invocation, is not followed and the check does not see it. Without the requirement no module path is judged, and nothing of the
ledger, the debt record or the reports changes with it.

### Rule interface
<!-- raf:tested-by raf_census::test_crate::rules::the_rule_runs_its_positive_and_negative_source_cases,raf_census::test_crate::census_gate::an_unknown_rule_is_hard_and_registered_hits_cannot_be_adopted_as_debt -->

`raf_census` exposes the `Rule` trait:

```rust
pub trait Rule: Sync {
    /// The rule id; hits report as `rule:<id>`.
    fn id(&self) -> &'static str;
    /// Inspect one parsed file and push a hit for each finding.
    fn check(&self, ctx: &FileCtx, file: &syn::File, out: &mut Vec<RuleHit>);
    /// Source fixtures that prove what the rule flags and what it leaves alone.
    fn fixtures(&self) -> RuleFixtures;
}
```

- A rule runs on the parse thread, so `Rule: Sync`.
- `RuleFixtures` holds source snippets in two sets, `positive` and `negative`. A
  rule returns at least one of each.
- `FileCtx` describes the file being checked: its package, repository-relative
  path, and whether it is shipping code or a test, bench or example target.
- `RuleHit` carries the line, a message and the symbol the hit belongs to.
- A rule id is unique across the rules registered on a gate and the built-in
  detector ids.
- A rule's hits are `rule:<id>` fingerprints, and a ledger job forbids them like any
  other fingerprint.

### Gate operations
<!-- raf:tested-by raf_census::test_crate::census_gate::an_unknown_rule_is_hard_and_registered_hits_cannot_be_adopted_as_debt -->

`Gate` is a builder:

- `Gate::workspace(manifest_dir)` selects the workspace that contains
  `manifest_dir`. Checks read its canonical RDF ledger, `helpers-ledger.ttl`.
- `.rules(iter)` registers `Rule` implementations as boxed trait objects.
- `.extensions(iter)` registers `LedgerExtension` implementations (see
  [census-ledger](./census-ledger.md)).
  Each receives a borrowed `LedgerExtensionGraph` containing only its job's
  uniquely owned native subjects. The validator checks root and nested fields;
  `None` declines, `Some(Err(...))` refuses and exactly one `Some(Ok(()))` is
  required for nonempty content.
  <!-- raf:tested-by raf_census::test_crate::census_gate::extensions_require_one_real_validator_without_loosening_core_fields -->

- `.assert_clean()` runs the census and panics with every finding in one message
  when there is any, and returns when there is none.
- `.write_debt()` has the signature `fn write_debt(&self) -> Result<DebtWrite, Error>`.
  It rewrites `census-debt.ttl` beside the ledger to the present debt (see
  [census-debt-ratchet](./census-debt-ratchet.md)) and refuses, with an `Error` that
  lists them, while any finding that is not debt exists, the same refusal as
  `cargo raf-census debt --write`. `DebtWrite` reports the path written, the number of
  groups, the number of jobs with copies and the number of distinct recorded
  ratcheted site rows, and prints as the summary line that `cargo raf-census debt --write` prints;
  the line names ratcheted sites only when there are any. Configured provider policy uses
  `write_debt_locked` with complete source associations. The caller supplies
  rules and extensions to that same Gate. The shipped CLI refuses policy
  requiring callbacks it has not installed.
<!-- raf:tested-by raf_census::example_crate::debt,cargo_raf_census::test_crate::delivery::registered_code_is_required_explicitly_without_recording_partial_debt -->

A job may ratchet a registered rule through ratchetedRule (see the
[ledger](./census-ledger.md)): its hits are then counted sites in the debt
record instead of findings, under the same keys and comparisons as a ratcheted
pattern. `Rule` and `RuleHit` do not change. A hit states a line, so the site of a
ratcheted rule's hit is its owning item and the first string literal at or after
the start of the hit's line inside that item; two hits on one line count twice.
A rule that the Gate requires everywhere cannot also be ratcheted.
`RegisteredDebtWrite` carries the number of recorded site rows as an optional
siteCount, present only when positive.
<!-- raf:tested-by raf_census::test_crate::census_gate::ratchet::ratcheted_rules_record_counted_sites_and_hold_both_directions,raf_census::test_crate::census_gate::ratchet::a_required_rule_cannot_also_be_ratcheted,raf_census::registered::tests::protocol_version_fields_and_outcomes_are_closed_with_valid_neighbors -->

- Validating the ledger, the gate resolves every `rule:<id>` that a job forbids
  against the built-in detectors, the patterns and the registered rules. An id that
  matches none is a hard ledger error that names the id and the job.

### Fixture admission
<!-- raf:tested-by raf_census::test_crate::rules::empty_source_sets_are_refused_with_a_passing_neighbour,raf_census::test_crate::rules::invalid_rust_is_a_parse_failure_and_does_not_count_as_a_negative_case,raf_census::test_crate::rules::positive_misses_and_negative_hits_are_refused -->

A rule with no negative fixture is not enforced. Before it runs a registered rule,
the gate runs the rule's `fixtures()` through `check`. It refuses, with a hard
failure that names the rule, when any of these holds:

- the positive set is empty;
- the negative set is empty;
- a negative fixture produces a hit;
- a positive fixture produces no hit.

The built-in detectors and the pattern kinds follow the same rule: the census
crate's own tests run their positive and negative fixtures (see
[census-detectors](./census-detectors.md) and
[census-patterns](./census-patterns.md)).

### Configured providers

Configured provider checks use `check_locked` with exact manifest associations,
sealed provider sources and declared target contexts. Build scripts require an
eligible build dependency; that route cannot supply an ordinary library's
missing provider. The provider proof follows returned native state and values,
including the pinned PurRDF Hasher alias, rather than accepting a provider name
or an unused call. The full policy is stated in
[census-ledger](./census-ledger.md#selected-target-contexts).
<!-- raf:tested-by raf_census::test_crate::census_gate::configured_provider_targets::every_selected_target_proves_native_calls_through_its_ordinary_library,raf_census::test_crate::census_gate::configured_provider_tracks_native_state_updates_and_refuses_parallel_mutation -->

## Usage

Run `cargo run -p raf-census --example registered` for the bound
`raf_census::example_crate::registered` example. It registers a rule and an
extension, accepts its valid source and refuses a planted copy and invalid owner.
<!-- raf:tested-by raf_census::example_crate::registered -->

Register custom implementations with `.rules(iter)` and select their IDs with
`.require_rules(iter)` when they must hold without a ledger job. Fixture
admission still applies. Check and debt-writing operations share this same
required-rule path.
Select `.require_module_paths_in_package()` when a module `path` attribute must
never make one source file part of two packages.
<!-- raf:tested-by raf_census::test_crate::census_gate::byte_layout_detectors_execute_with_shipping_and_home_package_boundaries -->

Use `check_locked` for configured provider checks, supplying exact catalog rows,
sealed Git source and complete target declarations. A build script selects its
`build-script-build` context with an independent host cfg and requests a build
dependency edge. The selected package library keeps its own ordinary context.
<!-- raf:tested-by raf_census::test_crate::census_gate::configured_provider_targets::every_selected_target_proves_native_calls_through_its_ordinary_library -->

Use `LedgerExtensionGraph::root` to inspect the owner declaration and `get` to
resolve its normalized local child ids. Reject missing fields, unknown fields
and invalid evidence in the validator; closure membership alone verifies no
policy meaning. Iteration through `nodes` is deterministic and borrowed.

With a sibling RAF checkout, add its library as a dev-dependency to the consuming package and run the gate from an integration test. Adjust the path relative to the package manifest.

```toml
[dev-dependencies]
raf-census = { path = "../rust-agentic-foundations/crates/raf-census" }
```

```rust
// tests/census.rs
use raf_census::Gate;

#[test]
fn helper_census() {
    let gate = Gate::workspace(env!("CARGO_MANIFEST_DIR"));
    let path = std::env::var_os("RAF_CENSUS_LINT_EVIDENCE").expect("capture production Clippy");
    let run = raf_census::ProductionLintRun::read_external(
        &gate.root().expect("resolve workspace"), std::path::Path::new(&path),
    ).expect("read build-owned receipt");
    gate.with_production_lint_run(run)
        .rules(my_rules())
        .extensions(my_extensions())
        .assert_clean();
}
```

`write_debt` is called from the repository's own binary or xtask, never from a
`#[test]`, because a test does not write tracked files. An xtask that the repository
runs as `cargo xtask census-debt`:

```rust
// xtask/src/main.rs
use raf_census::Gate;

fn census_debt() -> Result<(), raf_census::Error> {
    let written = Gate::workspace(env!("CARGO_MANIFEST_DIR"))
        .rules(my_rules())
        .extensions(my_extensions())
        .write_debt()?;
    println!("{written}");
    Ok(())
}
```

Use a repository-owned binary or xtask for registered policy: construct
`Gate::workspace(root).rules(my_rules()).extensions(my_extensions())` and call
`check`, `assert_clean` or the explicit debt writer. The shipped CLI never builds
or runs that repository target. Its native check is available when the admitted
ledger needs only built-in implementations.
<!-- raf:tested-by raf_census::example_crate::registered,raf_census::example_crate::debt,cargo_raf_census::test_crate::delivery::native_index_never_builds_or_executes_consumer_targets,cargo_raf_census::test_crate::delivery::registered_code_is_required_explicitly_without_recording_partial_debt -->

A repository rule supplies its source fixtures:

```rust
struct NoStdSleep;

impl Rule for NoStdSleep {
    fn id(&self) -> &'static str { "no-std-sleep" }
    fn check(&self, ctx: &FileCtx, file: &syn::File, out: &mut Vec<RuleHit>) {
        // Walk `file` and push a RuleHit for each call to std::thread::sleep.
    }
    fn fixtures(&self) -> RuleFixtures {
        RuleFixtures {
            positive: vec!["fn wait() { std::thread::sleep(D); }"],
            negative: vec!["fn wait(d: Duration) { d.is_zero(); }"],
        }
    }
}
```

## Examples

`Gate::require_rules(["serde-json"])` requires
the selected detector even when the admitted ledger declares no jobs. A
misspelled ID refuses rather than disabling the check. Job-dependent
`home-literal`, `vocabulary-literal`, `sole-name`, `foreign-host-import`, `reifier-default-graph` and `rdf-list-walk` require ledger homes and
cannot be selected as unscoped requirements.
<!-- raf:tested-by raf_census::test_crate::census_gate::byte_layout_detectors_execute_with_shipping_and_home_package_boundaries -->

The registered library example installs its NoLocalCopy rule and owner extension
on one Gate. It accepts the home, reports a planted local_copy, validates the
declared owner and refuses the wrong owner payload. It serializes the clean
native check response when explicitly invoked as a maintainer example.
<!-- raf:tested-by raf_census::example_crate::registered -->

The debt example configures a local provider, custom rule and owner extension
on the explicit library writer. Ordinary writing refuses provider policy; the
configured writer adopts, preserves, shrinks and refuses growth or invalid
policy without replacing prior debt. Native CLI debt uses the ordinary Gate
writer and refuses policy requiring missing repository registrations.
<!-- raf:tested-by raf_census::example_crate::debt,cargo_raf_census::test_crate::delivery::debt_command_adopts_refuses_growth_and_records_shrink_through_the_real_gate,cargo_raf_census::test_crate::delivery::registered_code_is_required_explicitly_without_recording_partial_debt -->


The native hashing example creates `thin_rust_blake3::Hasher`, passes the
input to `Hasher::update(&mut state, input)` and returns
`Hasher::finalize(&state)`. Its typed caller consumes the returned `Hash` bytes
and compares a nonempty message with independently frozen BLAKE3 output. The
Gate judges that same source using the dependency's exact definitions from the registry archive. The
lock file checksum authenticates the archive. Missing or mismatched archive data fails the check.
<!-- raf:tested-by raf_census::test_crate::census_gate::configured_provider_tracks_native_state_updates_and_refuses_parallel_mutation -->

Registering the rule on a gate. The gate runs `NoStdSleep::fixtures()` first and
fails by name if they do not hold:

```rust
fn my_rules() -> Vec<Box<dyn Rule>> {
    vec![Box::new(NoStdSleep)]
}
```

## Constraints

Required-rule selection does not grant provider authority or alter a
detector's declared eligibility. Its findings are not structural debt and
cannot be recorded by debt publication.
<!-- raf:tested-by raf_census::test_crate::census_gate::byte_layout_detectors_execute_with_shipping_and_home_package_boundaries -->

- Each `Rule::check` call receives one parsed file; the Gate supplies no
  whole-workspace callback.
<!-- raf:tested-by raf_census::test_crate::rules::the_rule_runs_its_positive_and_negative_source_cases -->
- `assert_clean` panics on findings, as a test assertion does; it is not a runtime
  API for production binaries. `write_debt` returns a `Result` and is for the
  repository's own binary or xtask only.
<!-- raf:tested-by raf_census::example_crate::debt -->

- Native `cargo raf-census check` reads its built-in Gate directly. It does not
  discover, compile or execute repository examples to acquire custom callbacks.
  A caller needing custom rules or extensions installs them on a library Gate.
<!-- raf:tested-by cargo_raf_census::test_crate::delivery::native_index_never_builds_or_executes_consumer_targets,raf_census::test_crate::census_gate::an_unknown_rule_is_hard_and_registered_hits_cannot_be_adopted_as_debt,raf_census::test_crate::census_gate::extensions_require_one_real_validator_without_loosening_core_fields -->

- Rule ids are `&'static str` and follow lowercase kebab case.
<!-- raf:tested-by raf_census::test_crate::census_gate::an_unknown_rule_is_hard_and_registered_hits_cannot_be_adopted_as_debt -->
- The gate reads workspace source and checks the trusted build's production
  Clippy receipt. The build owns compiler execution. Structural-only analysis
  needs only the repository inputs.
<!-- raf:tested-by raf_census::test_crate::census_gate::an_unknown_rule_is_hard_and_registered_hits_cannot_be_adopted_as_debt -->

- A build dependency cannot supply an ordinary library's provider route. A shared
  body must prove every selected consumer context independently.
<!-- raf:tested-by raf_census::test_crate::census_gate::configured_provider_targets::every_selected_target_proves_native_calls_through_its_ordinary_library -->

## Explanation

The `Rule` trait lets a repository enforce policies for its own RDF vocabulary,
hash domains and types. Consumers can also select the shared representation and
structure rules and declare which entry points their jobs recognize. See
[built-in census detectors](./census-detectors.md).

The negative-fixture requirement comes from the same lesson as the built-in
detectors. A rule is only trusted when its authors showed what it must not flag.
The gate makes that a precondition of running the rule, not a review comment.

## Verification

The production-lint fixture checks that a missing lockfile and an inclusion
emitted by a macro refuse a receipt. Changing a directly included file changes
the input digest. An invalid standalone integration test leaves it unchanged.
It also checks that an environment array and a scalar target entry are refused.
An empty effective configuration is accepted beside those refusals.
The fixture also pairs a table that replaces a build script, target `rustflags` and the
`rustflags` of a profile with settings of the same shape that are accepted.
A table below `host` that holds only a linker or a runner is refused by the name of that setting,
beside the `host` table, which accepts both. The capture fixture refuses each flag variable of
the host and of the `dev` profile, and accepts a host linker and the flags of a release profile.
<!-- raf:tested-by cargo_raf_census::test_crate::delivery::production_lints::default_checks_require_passing_production_evidence_for_the_current_sources_and_policy -->

The existing detector Gate case checks required findings with no jobs, valid
neighboring source, unsupported IDs and home-dependent selection refusals.
The self-Census exercises the same builder path over the actual snapshot.

- A test registers a rule whose fixtures hold and shows the gate runs it, reports the
  hit on a positive source and passes the negative source.
- Four tests register a rule whose positive set is empty, a rule whose negative set
  is empty, a rule whose negative fixture produces a hit, and a rule whose positive
  fixture produces none, and show the gate fails each time, naming the rule.
- The census crate's own tests run the positive and negative fixtures of every
  built-in detector and pattern kind.
- A test registers two rules with one id and shows the gate fails.
- The registered example and Gate integration cases pair accepted source with
  planted rule findings. `assert_clean` returns for a clean Gate report and
  converts findings or an evaluation error into a panic.
- A test shows `.write_debt()` writes `census-debt.ttl` beside the ledger of a
  fixture workspace that registers a rule and an extension, and that two runs give
  byte-identical files.
- A test shows `.write_debt()` returns an `Error` that lists the findings, and writes
  nothing, while a non-debt finding exists.
- A test shows that with `.require_module_paths_in_package()` a plain and a
  `cfg_attr` path into a sibling package are findings naming the file, the line and
  the resolved file through both the structural and the locked check, that a path
  inside its own package is not, and that the same tree is clean without the
  requirement.
- A test shows a job that forbids `rule:nope` fails the gate with a ledger error that
  names the id, and passes once a rule with that id is registered.
- The root integration test consumes `raf-census` as a dev-dependency and calls
  the production Gate directly. Source inspection by that Gate does not start
  another compiler.

<!-- raf:generated:verification-matrix -->
| Item | Kind | Section |
| --- | --- | --- |
| `cargo_raf_census::test_crate::delivery::debt_command_adopts_refuses_growth_and_records_shrink_through_the_real_gate` | test | [Examples](#examples) |
| `cargo_raf_census::test_crate::delivery::native_index_never_builds_or_executes_consumer_targets` | test | [Usage](#usage), [Constraints](#constraints) |
| `cargo_raf_census::test_crate::delivery::production_lints::default_checks_require_passing_production_evidence_for_the_current_sources_and_policy` | test | [Contract](#contract) |
| `cargo_raf_census::test_crate::delivery::production_lints::installed_capture_requires_trust_and_writes_only_current_bounded_receipts` | test | [Contract](#contract) |
| `cargo_raf_census::test_crate::delivery::registered_code_is_required_explicitly_without_recording_partial_debt` | test | [Contract](#contract), [Usage](#usage), [Examples](#examples) |
| `raf_census::example_crate::debt` | example target | [Contract](#contract), [Usage](#usage), [Examples](#examples), [Constraints](#constraints) |
| `raf_census::example_crate::registered` | example target | [Usage](#usage), [Examples](#examples) |
| `raf_census::registered::tests::protocol_version_fields_and_outcomes_are_closed_with_valid_neighbors` | test | [Contract](#contract) |
| `raf_census::selftest::tests::a_registered_rule_whose_fixture_fails_is_a_named_failing_case` | test | [Contract](#contract) |
| `raf_census::selftest::tests::a_registered_rule_whose_fixtures_hold_is_a_passing_case` | test | [Contract](#contract) |
| `raf_census::test_crate::census_gate::an_unknown_rule_is_hard_and_registered_hits_cannot_be_adopted_as_debt` | test | [Contract](#contract), [Constraints](#constraints) |
| `raf_census::test_crate::census_gate::byte_layout_detectors_execute_with_shipping_and_home_package_boundaries` | test | [Contract](#contract), [Usage](#usage), [Examples](#examples), [Constraints](#constraints) |
| `raf_census::test_crate::census_gate::configured_provider_targets::every_selected_target_proves_native_calls_through_its_ordinary_library` | test | [Contract](#contract), [Usage](#usage), [Constraints](#constraints) |
| `raf_census::test_crate::census_gate::configured_provider_tracks_native_state_updates_and_refuses_parallel_mutation` | test | [Contract](#contract), [Examples](#examples) |
| `raf_census::test_crate::census_gate::extensions_require_one_real_validator_without_loosening_core_fields` | test | [Contract](#contract), [Constraints](#constraints) |
| `raf_census::test_crate::census_gate::module_paths_outside_their_package_are_required_findings_beside_contained_ones` | test | [Contract](#contract) |
| `raf_census::test_crate::census_gate::ratchet::a_required_rule_cannot_also_be_ratcheted` | test | [Contract](#contract) |
| `raf_census::test_crate::census_gate::ratchet::ratcheted_rules_record_counted_sites_and_hold_both_directions` | test | [Contract](#contract) |
| `raf_census::test_crate::rules::empty_source_sets_are_refused_with_a_passing_neighbour` | test | [Contract](#contract) |
| `raf_census::test_crate::rules::invalid_rust_is_a_parse_failure_and_does_not_count_as_a_negative_case` | test | [Contract](#contract) |
| `raf_census::test_crate::rules::positive_misses_and_negative_hits_are_refused` | test | [Contract](#contract) |
| `raf_census::test_crate::rules::the_rule_runs_its_positive_and_negative_source_cases` | test | [Contract](#contract), [Constraints](#constraints) |
<!-- raf:generated:end -->

The native CLI case compares actual Index bytes with the library Gate and
checks that consumer build scripts, tests and examples never run. The rule and
extension cases exercise explicit callbacks directly, including unknown rules,
nonempty unclaimed extensions and ambiguous validators.
<!-- raf:tested-by cargo_raf_census::test_crate::delivery::native_index_never_builds_or_executes_consumer_targets,raf_census::test_crate::census_gate::an_unknown_rule_is_hard_and_registered_hits_cannot_be_adopted_as_debt,raf_census::test_crate::census_gate::extensions_require_one_real_validator_without_loosening_core_fields -->
