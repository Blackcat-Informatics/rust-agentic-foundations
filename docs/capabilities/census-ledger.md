---
# SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
# SPDX-License-Identifier: CC-BY-4.0
type: Capability
id: cap:census-ledger
title: "Census ledger"
description: "Closed RDF policy declarations, exact sanctions, source classification and staleness."
state: delivered
bindings:
  code:
    - raf_census::report::ledger
    - raf_census::gate::evaluate
    - raf_census::gate::owners
    - raf_census::Gate
    - raf_census::Gate::workspace
    - raf_census::Gate::root
    - raf_census::Gate::check
    - raf_census::Gate::check_tree
    - raf_census::Gate::check_locked
    - raf_census::Gate::write_debt_locked
    - raf_census::gate::Gate::evaluate_locked
    - raf_census::gate::providers
    - raf_census::Gate::assert_clean
    - raf_census::Gate::rules
    - raf_census::Gate::extensions
    - raf_census::GateReport
    - raf_census::LedgerExtension
    - raf_census::LedgerExtensionGraph
    - raf_census::Ledger
    - raf_census::Ledger::compose_jobs
    - raf_census::LedgerJob
    - raf_census::BenchLink
    - raf_census::LedgerVariant
    - raf_census::LedgerDistinct
    - raf_census::LedgerPattern
    - raf_census::PatternMatcher
    - raf_census::PatternScope
    - raf_census::PreferredProvider
    - raf_census::NamePattern
    - raf_census::MAX_LEDGER_BYTES
    - raf_census::LEDGER_FILE
    - raf_census::SYMBOL_ANCHOR_PREFIX
    - raf_census::NumericBound
    - raf_census::BoundClassification
    - raf_census::GateReport::numeric_bounds
  tests:
    - raf_census::test_crate::census_gate::reusable_jobs_compose_into_the_native_ledger_without_overriding_policy
    - cargo_raf_census::test_crate::delivery::registered_code_is_required_explicitly_without_recording_partial_debt

    - raf_census::gate::owners::tests::equal_display_paths_keep_distinct_authorities_and_consumer_scope
    - raf_census::gate::owners::tests::every_pattern_kind_uses_the_selected_consumer_file_set
    - raf_census::test_crate::census_gate::ledger_settings_keep_source_limits_and_version_refusal_ahead_of_job_interpretation
    - raf_census::test_crate::census_gate::ledger_grouping_scope_is_stated_by_the_index_and_the_debt_record
    - raf_census::test_crate::census_gate::ledger_core_nodes_refuse_unknown_missing_and_orphan_assertions_with_valid_neighbours
    - raf_census::report::ledger::tests::a_ledger_is_read_and_composed_at_its_byte_limit_and_refused_one_byte_over
    - raf_census::test_crate::census_gate::ledger_pattern_declarations_are_closed_referenced_and_not_executable_by_presence
    - raf_census::test_crate::census_gate::written_receiver_method_selector_refuses_non_nominal_and_malformed_paths
    - raf_census::test_crate::census_gate::ratchet::ratcheted_patterns_record_counted_sites_and_hold_both_directions
    - raf_census::test_crate::census_gate::ratchet::ratcheted_rules_record_counted_sites_and_hold_both_directions
    - raf_census::test_crate::census_gate::provider_declarations_require_complete_owned_evidence_and_never_make_a_clean_gate
    - raf_census::test_crate::census_gate::locked_gate_uses_complete_ledger_roots_and_the_same_debt_path
    - raf_census::test_crate::census_gate::configured_provider_checks_actual_returned_definitions_and_refuses_dummy_or_shadowed_calls
    - raf_census::test_crate::census_gate::configured_provider_audits_library_attributes_and_generic_computation
    - raf_census::test_crate::census_gate::configured_provider_audits_inherited_inline_and_file_module_attributes
    - raf_census::test_crate::census_gate::configured_provider_tracks_native_state_updates_and_refuses_parallel_mutation
    - raf_census::test_crate::census_gate::configured_provider_audits_selected_nominal_headers_before_method_proof
    - raf_census::test_crate::census_gate::configured_provider_audits_declared_and_actual_call_alias_headers
    - raf_census::test_crate::census_gate::configured_provider_revisits_ancestors_of_aliases_discovered_before_their_headers
    - raf_census::test_crate::census_gate::configured_provider_missing_paths_keep_the_original_typed_source_failure
    - raf_census::test_crate::census_gate::configured_provider_detects_unlisted_competitors_in_the_adapter_package
    - raf_census::test_crate::census_gate::configured_provider_homes_exempt_only_proved_consumers_and_apis
    - raf_census::test_crate::reference_scan::family_selector_matching_nothing_refuses_naming_the_selector
    - raf_census::test_crate::reference_scan::unhomed_reference_bans_shim_and_member_copies_beside_changed_neighbours
    - raf_census::test_crate::census_gate::configured_provider_checks_every_context_of_a_shared_consumer_body
    - raf_census::test_crate::census_gate::configured_provider_api_home_requires_one_identity_across_consumers
    - raf_census::test_crate::census_gate::configured_provider_targets::every_selected_target_proves_native_calls_through_its_ordinary_library
    - raf_census::test_crate::census_gate::configured_provider_targets::development_routes_prove_selected_consumers_but_never_their_ordinary_reach
    - raf_census::test_crate::census_gate::aliases_resolve_and_a_unit_selected_by_two_forbidden_fields_counts_once
    - raf_census::test_crate::census_gate::enforced_copies_and_unenforced_zero_counts_fail_with_clean_neighbours
    - raf_census::test_crate::census_gate::stale_members_fingerprints_and_variants_are_findings_beside_a_clean_policy
    - raf_census::test_crate::ledger_evidence::a_job_naming_an_existing_vector_and_bench_is_clean
    - raf_census::test_crate::ledger_evidence::a_renamed_vector_or_removed_bench_is_a_finding_naming_the_job_and_link
    - raf_census::test_crate::ledger_evidence::a_link_that_escapes_the_workspace_root_is_refused
    - raf_census::test_crate::ledger_evidence::a_vector_symlink_leading_out_of_the_root_is_refused_beside_an_inside_link
    - raf_census::test_crate::ledger_evidence::a_job_homed_in_a_reference_dependency_is_refused_when_it_declares_links
    - raf_census::test_crate::ledger_evidence::a_bench_of_a_sealed_dependency_is_not_a_first_party_bench_beside_a_local_one
    - raf_census::test_crate::census_gate::a_variant_must_match_its_declared_file_and_documented_anchor
    - raf_census::test_crate::census_gate::a_home_reached_through_two_modules_uses_one_physical_owner
    - raf_census::test_crate::census_gate::reexported_module_homes_own_their_units_and_actual_home_package
    - raf_census::test_crate::census_gate::rules_and_variants_share_physical_ownership_without_widening_file_sanctions
    - raf_census::test_crate::census_gate::extensions_require_one_real_validator_without_loosening_core_fields
    - raf_census::test_crate::census_gate::distinct_sanctions_an_exact_set_and_a_new_clone_breaks_it
    - raf_census::test_crate::census_gate::cfg_alternatives_retain_debt_multiplicity_and_require_an_explicit_exact_sanction
    - raf_census::test_crate::census_gate::an_unknown_rule_is_hard_and_registered_hits_cannot_be_adopted_as_debt
    - raf_census::test_crate::census_gate::registered_rule_hits_cannot_claim_the_root_as_a_first_unit_owner
    - raf_census::test_crate::migration_legacy::real_shaped_dialects_share_one_policy_and_one_owned_metadata_extension
    - raf_census::test_crate::census_gate::numeric_bounds::numeric_inventory_classifies_physical_sites_before_jobs
    - raf_census::test_crate::census_gate::numeric_bounds::numeric_registry_refuses_duplicate_sites_and_incomplete_justification
    - raf_census::test_crate::census_gate::enum_arms::designated_enum_requires_shipping_values_and_current_retentions
    - raf_census::test_crate::census_gate::enum_arms::enum_assignees_preserve_real_value_expressions_in_places
  examples:
    - raf_census::example_crate::debt
    - raf_census::example_crate::providers
depends: [cap:census-normal-form, cap:source-index, cap:rdf-report-profile]
---

# Census ledger

## Purpose

The ledger names the home of each functionality, forbidden competing code and
justified distinct implementations. Source resolution and staleness checks keep
those declarations tied to the current workspace rather than remembered counts.

## Contract

### Root-owned locked publication
<!-- raf:tested-by raf_census::example_crate::debt -->

`Gate::write_debt_locked` reads first-party source through its own DiskTree at the
Gate's discovered workspace root. The caller supplies the LockedCatalog, local
LockedManifest associations, declared target configurations and sealed
LockedPackageRoots used by the complete locked evaluation. It runs the same
registered Rules, Extensions and preferred-provider proofs as `Gate::check_locked`
before debt-difference findings are added. The shared writing ratchet refuses
non-debt findings and same-form growth, preserves unchanged records and publishes
exact admissible debt. No caller-built GateReport or structural fallback can
replace that evaluation. The [debt contract](./census-debt-ratchet.md) governs
adoption, shrink, version replacement and atomic publication.
The shared configured evaluator is `raf_census::gate::Gate::evaluate_locked`.

### Grounded provider execution
<!-- raf:tested-by raf_census::test_crate::census_gate::configured_provider_audits_library_attributes_and_generic_computation,raf_census::gate::owners::tests::equal_display_paths_keep_distinct_authorities_and_consumer_scope,raf_census::gate::owners::tests::every_pattern_kind_uses_the_selected_consumer_file_set,raf_census::test_crate::census_gate::locked_gate_uses_complete_ledger_roots_and_the_same_debt_path,raf_census::test_crate::census_gate::configured_provider_checks_actual_returned_definitions_and_refuses_dummy_or_shadowed_calls,raf_census::test_crate::census_gate::configured_provider_tracks_native_state_updates_and_refuses_parallel_mutation,raf_census::test_crate::census_gate::configured_provider_audits_declared_and_actual_call_alias_headers,raf_census::test_crate::census_gate::configured_provider_revisits_ancestors_of_aliases_discovered_before_their_headers,raf_census::test_crate::census_gate::configured_provider_api_home_requires_one_identity_across_consumers,raf_census::test_crate::census_gate::configured_provider_homes_exempt_only_proved_consumers_and_apis,raf_census::test_crate::census_gate::configured_provider_checks_every_context_of_a_shared_consumer_body -->

`Gate::check_locked` evaluates one complete, configured locked Source workspace.
Every declared local association and sealed Git root remains authoritative.
Only first-party packages under the ledger roots supply Census units, rule
subjects and pattern occurrences; external provider source supplies lookup
evidence without becoming consumer debt. Owners retain source authority,
physical file and byte identity.
A preferred-provider selector chooses actual admitted dependency libraries.
Every declared API must resolve to one supported public function definition
in each actual consumer context. Renames and explicit library aliases retain
their original dependency eligibility and ambiguity. Configured declarations,
nominal self types, traversed aliases and module ancestors must be observed;
unmodeled rewriting attributes cannot establish executable evidence. A
supplier can be a `no_std` crate.
Consumers use a finite adapter grammar: admitted input bindings or ordinary
literals, shared references, immutable local forwarding, direct resolved native
calls and explicit native mutable-state operations. The returned value must
come from the native calls. Every required mutation event must reach that
result. Every admitted native call has a required receipt, including constructors
and reads. Its receipt must reach the returned argument/state lineage;
discarded results, unused native calls, stale snapshots, dead state and parallel local
computation refuse. Body expression attributes and opaque computation refuse.
Mutable references must be direct call arguments to admitted state bindings.
Calls with tracked mutable arguments are standalone statements; forwarding their possibly borrowed
results or mutable-reference aliases refuses instead of losing state identity.
Every native `same_source` identity of a physical consumer body receives this
proof in its actual owner context.
A home or entry point may use an exact declared public API path whose native
receipt has already been validated. All consumer contexts must agree on its
actual definition identity. Such a home needs no first-party fingerprint unit.
This does not admit arbitrary missing owners or infer authority from spelling.
Selected functionality detectors still scan all first-party consumers. A
preferred-provider row grants no package exemption, and its home and entry-point
exemptions retain only completely proved physical identities. Violations remain
non-debt failures.

### Selected target contexts
<!-- raf:tested-by raf_census::test_crate::census_gate::configured_provider_targets::every_selected_target_proves_native_calls_through_its_ordinary_library,raf_census::test_crate::census_gate::configured_provider_targets::development_routes_prove_selected_consumers_but_never_their_ordinary_reach -->

Configured binaries, integration tests, benches and examples retain their
ordinary package library, custom library names and renamed dependency routes.
A public reexport through that library must still resolve to the actual native
definition. A development dependency is available only in an eligible selected
context. A physical consumer shared with an ordinary library must also prove
that ordinary reach; the development target cannot supply the library's missing
route. Shared physical syntax must have compatible declared configurations.

A selected build script resolves providers only through eligible build
dependencies. Ordinary and development dependencies cannot authorize its calls,
and it has no implicit route through its package's ordinary library. A body
shared with that library must independently prove the library's eligible route;
the build dependency cannot authorize both contexts.

### Closed native policy
<!-- raf:tested-by raf_census::test_crate::census_gate::ledger_core_nodes_refuse_unknown_missing_and_orphan_assertions_with_valid_neighbours,raf_census::report::ledger::tests::a_ledger_is_read_and_composed_at_its_byte_limit_and_refused_one_byte_over,raf_census::test_crate::census_gate::ledger_settings_keep_source_limits_and_version_refusal_ahead_of_job_interpretation,raf_census::test_crate::census_gate::ledger_grouping_scope_is_stated_by_the_index_and_the_debt_record,raf_census::test_crate::reference_scan::family_selector_matching_nothing_refuses_naming_the_selector,raf_census::test_crate::reference_scan::unhomed_reference_bans_shim_and_member_copies_beside_changed_neighbours -->

The production file helpers-ledger.ttl is canonical RDF 1.2. Ledger::from_turtle
and Ledger::from_ntriples validate equivalent representations through the shared
native profile. Ledger::reseal_turtle returns the canonical text of an edited
ledger with its BASE re-derived, and reads that text back through from_turtle, so
a row that does not verify refuses the whole ledger. Its Ledger root requires normalForm and reportForm; optional
minTokens and maxFileBytes default to 20 and eight MiB. Repeated root, reference,
job, distinct and pattern properties declare sets; the default root is the
workspace. A reference value names one package or a package family: a
package-name prefix followed by `-*`, such as `acme-*`. Any other value holding
`*` refuses. A reference that no job homes is the copy ban: a first-party copy of its bodies or shims is a non-debt REFERENCE-COPY finding that no baseline or debt record can hold, even with an empty job set. The ban applies per reference unit, not per declaration: a job that homes one unit of a reference leaves every other unit of it banned. The structural command acquires contained path dependencies. Use the CLI registry options for sealed archives. A lock-selected Git reference needs the caller-supplied locked source. A job that homes a reference module instead classifies the copies into the job, as recordable debt while the job is not enforced. Optional excludeTestItems, stated only as true, and repeated
excludeDir directory names set the grouping scope of the census normal form;
false, a path or a dot name refuses. Excluded items stay units and leave only
body and shim grouping and the group debt it produces; jobs, sanctions and
detectors still see them, and a job copy inside an excluded file still counts.
A distinct sanction still resolves its members, but its set must equal a group
of the present scope: once an exclusion removes the group, or changes its
members, the sanction is the finding "equals no current group" until it is
removed or restated. The gate evaluates the census under that scope, and its index and debt record
state it. An incompatible normal form
refuses before job interpretation.
Unknown core properties, wrong classes, missing required values, invalid
cardinalities and unowned nodes refuse. A ledger source and its serialized form
are at most 16 MiB, `MAX_LEDGER_BYTES`.

### Numeric bounds classification

The optional Ledger property `numericBounds` links one owned `NumericBounds`
node. Its mode string is required and is either strict or ratcheted. It links
zero or more owned `NumericBound` nodes through `bound`. Each row requires a
canonical workspace-relative file, a siteKey of 64 lowercase hexadecimal
digits and one classification string. The classifications are structural for
a format or protocol requirement, sanctioned for a justified policy choice,
and experimental for an experiment. Only sanctioned requires and admits a
nonblank reason and a documented source anchor IRI. Duplicate physical keys
and unowned or unexpected properties fail ledger validation.

The [detector](./census-detectors.md#numeric-bounds-inventory) counts physical
sites independently of jobs. `GateReport::numeric_bounds` exposes each site's
classification, role evidence and exact locator. In strict mode, each site
without a row is a finding that prints its file, line, byte offset and siteKey.
Use its file and siteKey to author the classification row. The exact key
identifies the token's byte offset and its written declaration, comparison or
call. Editing that evidence or moving the site can require replacing its row.
A row with no surviving site or a sanctioned row whose anchor fails to resolve
is a finding in either mode. In ratcheted mode, the
[debt record](./census-debt-ratchet.md#contract) holds unclassified counts and
the observed comparison and limiting roles. Omit numericBounds to leave the
inventory disabled.
The three numeric guard IDs are reserved for this registry. Job matchers,
variants, patterns and required or registered rules use other IDs.
<!-- raf:tested-by raf_census::test_crate::census_gate::numeric_bounds::numeric_inventory_classifies_physical_sites_before_jobs,raf_census::test_crate::census_gate::numeric_bounds::numeric_registry_refuses_duplicate_sites_and_incomplete_justification -->

### Enum usage
<!-- raf:tested-by raf_census::test_crate::census_gate::enum_arms::designated_enum_requires_shipping_values_and_current_retentions,raf_census::test_crate::census_gate::enum_arms::enum_assignees_preserve_real_value_expressions_in_places -->

Each `enumUsage` link owns one `EnumUsage` node. Its `symbol` names one indexed
first-party shipping enum with an unconditional variant roster. Census refuses
an enum declaration with an attribute that may rewrite that roster. A declaration
may link owned `EnumVariantRetention` nodes through `retainedVariant`. Each
row requires a `variantName` and a nonblank `reason`. Duplicate declarations,
duplicate rows for one member, and unknown members are errors.

Census checks the selected first-party shipping source for an exact value
occurrence of each member. Unit variants, tuple constructor values and
braced expressions count through resolved paths, reexports, supported type
aliases and `Self`. A file-level anonymous constant uses the exact module
reaches of its source file. Pattern positions, destructuring heads, tests, attributes,
unexpanded macro arguments and configuration-dependent reading contexts supply
no evidence. Each unused
variant produces a finding at its enum unless it has a retention row. A
confirmed use makes that row stale and produces a finding. The Gate checks
these obligations independently of ledger jobs and the debt ratchet.

### Source classification and exact sanctions
<!-- raf:tested-by raf_census::test_crate::census_gate::aliases_resolve_and_a_unit_selected_by_two_forbidden_fields_counts_once,raf_census::test_crate::census_gate::reexported_module_homes_own_their_units_and_actual_home_package,raf_census::test_crate::census_gate::distinct_sanctions_an_exact_set_and_a_new_clone_breaks_it,raf_census::test_crate::census_gate::cfg_alternatives_retain_debt_multiplicity_and_require_an_explicit_exact_sanction,raf_census::test_crate::census_gate::a_variant_must_match_its_declared_file_and_documented_anchor -->

Each LedgerJob requires unique jobId, nonempty one-line summary, homeSymbol and
Boolean enforced. Repeated entryPoint, forbiddenName, forbiddenConstant,
forbiddenFingerprint, forbiddenPattern and variant properties express sets.
Name expressions use PurRDF's bounded ECMA-262 Unicode-mode evaluator. Integer
constants compare by value. The Source index resolves aliases; module homes
include descendant implementation units. Each physical selected item counts
once as HOME, VARIANT or COPY, even if several selectors match it.

A job may declare its supporting evidence with core properties: repeated
vectorPath (a workspace-relative file path), repeated benchTarget (`package:target`,
the Cargo package name and bench target name) and one optional specRef text that
is stored and never resolved. The ledger refuses a vectorPath that is absolute,
uses a backslash, or climbs above the workspace root, and a benchTarget that is
not exactly a nonempty package and target joined by one colon.

A Variant requires symbol, file, detector, criterion, anchor and reason. It
sanctions only matching sites in its declared file. A Distinct requires
memberSymbol, kind (body or shim), criterion, anchor and reason. Its counted
member set must equal a current group exactly. Owned MemberMultiplicity nodes
with symbol and copies greater than one retain cfg alternatives; aliases cannot
increase the count. Documentation anchors are absolute urn:raf:code: IRIs
followed by a percent-encoded Source path that resolves to documented items.

### Staleness and registered code
<!-- raf:tested-by raf_census::test_crate::ledger_evidence::a_job_naming_an_existing_vector_and_bench_is_clean,raf_census::test_crate::ledger_evidence::a_renamed_vector_or_removed_bench_is_a_finding_naming_the_job_and_link,raf_census::test_crate::ledger_evidence::a_link_that_escapes_the_workspace_root_is_refused,raf_census::test_crate::ledger_evidence::a_vector_symlink_leading_out_of_the_root_is_refused_beside_an_inside_link,raf_census::test_crate::ledger_evidence::a_job_homed_in_a_reference_dependency_is_refused_when_it_declares_links,raf_census::test_crate::ledger_evidence::a_bench_of_a_sealed_dependency_is_not_a_first_party_bench_beside_a_local_one,raf_census::test_crate::census_gate::stale_members_fingerprints_and_variants_are_findings_beside_a_clean_policy,raf_census::test_crate::census_gate::enforced_copies_and_unenforced_zero_counts_fail_with_clean_neighbours,raf_census::test_crate::census_gate::extensions_require_one_real_validator_without_loosening_core_fields,raf_census::test_crate::census_gate::an_unknown_rule_is_hard_and_registered_hits_cannot_be_adopted_as_debt -->

Missing homes, entries, members or variants, unmatched body/shim fingerprints,
obsolete sanctions and unenforced jobs with zero copies are findings. A declared
vectorPath that names no file in the workspace tree, or a path that is not a
regular file, and a benchTarget that is not a bench target of a first-party
package, are findings naming the job and the link. Evaluation identifies each
vector through the Tree and reads no contents; no vector is interpreted and no
bench is built or run. A vector path whose resolution leads out of the workspace
root refuses, and so does any vectorPath or benchTarget on a job whose home is
in a reference dependency. These checks are core ledger behaviour, available to
every consumer; a registered LedgerExtension still sees only the job's graph. Enforced
copies fail the gate. A job may own one Extension. Exactly one registered
LedgerExtension must claim and validate nonempty content; zero or multiple
claims refuse. Missing custom rules require repository registration. Forbidden
rule and pattern findings cannot become recorded debt; a ratcheted pattern's hits,
and the hits of a rule that a job ratchets, are recorded as counted sites instead
(see the debt ratchet). A job states ratchetedRule, a repeated string naming a
built-in detector or registered rule that the same job forbids with a rule
fingerprint. The ledger refuses a ratchetedRule that the job does not forbid,
that names a pattern (a pattern states ratcheted itself), that belongs to an
unenforced job, or that names a detector judging one job's home and context
(home-literal, vocabulary-literal, sole-name, foreign-host-import,
reifier-default-graph, rdf-list-walk), and refuses a
rule that one job ratchets while another job forbids it outright.

An Extension owns its root and every subject reached by local object references,
including owned subjects and objects of depth-one RDF 1.2 triple terms. All core
subjects and extension roots are identified before traversal. Links to the ledger
root or core subjects, ownership shared between jobs, and remaining orphan
subjects refuse. Cycles and repeated paths within one owner are valid. External
IRIs, vocabulary predicates and literal datatype IRIs do not transfer ownership.
The 16 MiB input limit remains; iterative traversal visits each owned subject
once and stores only ownership membership beside the native assertion graph.

`Ledger::extension` and `LedgerExtension::validate` supply a borrowed
`LedgerExtensionGraph`. Its `root_id` is a normalized local fragment id, `root`
returns that subject, `get` admits only normalized local ids in that closure, and
`nodes` yields all owned subjects in lexical id order. Absolute snapshot aliases
and core, foreign or absent ids do not resolve through this view. The consumer
must validate every accepted field and its evidence meaning. Ownership does not
verify source pins or authorize a sanction. All Gate entry points use this same
view and validator admission.
<!-- raf:tested-by raf_census::test_crate::census_gate::extensions_require_one_real_validator_without_loosening_core_fields -->

### Declared patterns and preferred providers
<!-- raf:tested-by raf_census::test_crate::census_gate::ledger_pattern_declarations_are_closed_referenced_and_not_executable_by_presence,raf_census::test_crate::census_gate::provider_declarations_require_complete_owned_evidence_and_never_make_a_clean_gate,raf_census::test_crate::census_gate::ratchet::ratcheted_patterns_record_counted_sites_and_hold_both_directions,raf_census::test_crate::census_gate::ratchet::ratcheted_rules_record_counted_sites_and_hold_both_directions -->

Each Pattern has a unique RuleId-compatible patternId, one-line summary and exactly one of call,
path, macro, typePath, methodOn, literalRegex or tokens. A methodOn selector
must select one indexed first-party struct, enum or union and name the method.
<!-- raf:tested-by raf_census::test_crate::census_gate::written_receiver_method_selector_refuses_non_nominal_and_malformed_paths -->

Literal expressions compile through the native bounded matcher. Unknown references, unused declarations and
collisions with built-in ids refuse. A Pattern may add an optional target-kind and path scope (targetKind, excludeTargetKind,
shippingOnly, includePath, excludePath), stated in the patterns capability; without one it applies everywhere. A Pattern may also state ratcheted, only as true: its hits are then not findings but counted sites in the debt record, and every job that references it, by a declared pattern or a forbidden rule fingerprint, must be enforced; the ledger refuses a ratcheted pattern stated as false, stated twice, or referenced by an unenforced job. When a job owns a PreferredProvider, the row requires
package, nonempty entryPoint APIs and nonempty consumer paths. When several
suppliers provide a job's functionality, name the preferred package in this
single row. The sealed source and the declared consumer's actual delegation
establish the proof.

Configured preferred-provider evaluation accepts sealed Git or checksum-authenticated
registry archive sources through `LockedPackageRoots`. The same loaded package,
target, configured definition and delegation identities govern both backends.
A registry declaration needs an explicit matching registry index, and absent
authenticated source evidence refuses rather than borrowing an observed tree.
<!-- raf:tested-by raf_census::test_crate::census_gate::configured_provider_tracks_native_state_updates_and_refuses_parallel_mutation -->

**Reusable jobs.** `Ledger::compose_jobs` combines validated current-form
ledgers into one canonical Turtle ledger. Each imported set contributes its
jobs and patterns with all owned declarations. The base supplies scan roots,
limits, references, scope and other workspace policy. Each asserted node
outside the shared Ledger root has one owner. Duplicate node names or job
and pattern identities refuse. The combined graph passes ordinary ledger
validation and the canonical output fits the ledger byte bound.
<!-- raf:tested-by raf_census::test_crate::census_gate::reusable_jobs_compose_into_the_native_ledger_without_overriding_policy,raf_census::test_crate::census_gate::ledger_core_nodes_refuse_unknown_missing_and_orphan_assertions_with_valid_neighbours,raf_census::report::ledger::tests::a_ledger_is_read_and_composed_at_its_byte_limit_and_refused_one_byte_over -->

## Usage

Pass an authenticated `RegistryArchiveTree` as `LockedTree::Registry` within the same `LockedPackageRoots` argument used for committed Git provider sources. Supply explicit registry selection and declared target configuration; ordinary observed reference trees cannot establish this proof.

A foreign-value migration adapter declares source-schema acceptance and
vocabulary through `migrate_legacy_with_extensions`. Its registered
`LedgerExtension` then validates the retained native value graph. Resolve its
field root and forward rdfs:member links through `get`, order members by their
native ordinal, and check every accepted proof field and original source pin.
Import and closure ownership do not establish evidence validity or authorize a
sanction. The caller installs the consumer validator directly with `Gate::extensions`;
nonempty extension content refuses without exactly one accepting validator.
<!-- raf:tested-by raf_census::test_crate::migration_legacy::real_shaped_dialects_share_one_policy_and_one_owned_metadata_extension,raf_census::test_crate::census_gate::extensions_require_one_real_validator_without_loosening_core_fields -->


Supply the complete `LockedCatalog`, local `LockedManifest` associations and
sealed `LockedPackageRoots` to `Gate::check_locked`. Each participating package
needs its complete declared target configuration. Declare the approved package
selector, public API paths and actual consumer paths on the job's
`PreferredProvider`; a selector such as `purrdf.*` selects the admitted project
family. Use an exact declared API path as the home when the canonical provider
implementation belongs to external source. Keep functionality detectors on the
job so unlisted competing helpers remain subject to the same policy.
Pass mutable state directly to standalone native update calls; forward only
the final nonmutating native result through immutable locals.
Keep every native call on the returned value's argument/state path; unused
constructor or observation calls do not establish returned native computation.

For a build script, select `TargetKind::BuildScript` and the Cargo name
`build-script-build`, supply its independent complete host cfg with
`DeclaredConfiguration::with_host`, and request its exact `build-dependencies`
edge. Keep the ordinary library's context and dependencies separate when that
library also participates.
<!-- raf:tested-by raf_census::test_crate::census_gate::configured_provider_targets::every_selected_target_proves_native_calls_through_its_ordinary_library -->

Configure the gate with the rules, extensions and [production lint receipt](./census-rule-api.md#production-lint-evidence). Call `check` for a report or `assert_clean` from a repository test. `check_tree` applies the same
policy to a caller-owned workspace-root Tree. Ledger exposes validated typed
declarations and the native graph. Import foreign TOML through
[migration](./census-migration.md); the production Gate reads only native RDF.
Implement a registered validator over `LedgerExtensionGraph`, read the root's
child ids through `Value::iri`, then resolve them with `get`. Check child schema
and evidence before accepting; `nodes` permits complete field accounting without
copying assertions or exposing another job's subjects.
For explicit debt publication with preferred providers, install the same rules
and extensions on the Gate and call `Gate::write_debt_locked` with the catalog,
local associations and sealed sources from a repository binary or xtask.
Its disk root supplies the actual
first-party files and destination; the supplied associations retain their typed
source authorities. The executable `raf_census::example_crate::debt` includes
ordinary and locked registered Gates on owned disk workspaces.
<!-- raf:tested-by raf_census::example_crate::debt -->

The executable `raf_census::example_crate::providers` evaluates an approved
encoder and its adapter through `check_locked`, then confirms that a competing
table in the adapter package remains a finding.

Structural entry points refuse preferred-provider rows that need grounded
configuration. Evaluate those rows through `check_locked` with the supplied
source and target context, or through `check_registry` with sealed archives.
Use `write_debt_locked` to publish admissible debt. The stock
`cargo raf-census check` requires corresponding locked registry options for
registry provider proof. A Git provider needs the caller-supplied locked
context. [Consumer examples](../../CENSUS-HOWTO.md#prove-a-preferred-provider)

Install custom owner validation through `Gate::extensions` before calling
`check` or `check_tree`. A nonempty extension with no accepting validator is an
error. The shipped CLI cannot provide that repository implementation and names
the library Gate when policy requires one.
<!-- raf:tested-by raf_census::test_crate::census_gate::extensions_require_one_real_validator_without_loosening_core_fields,cargo_raf_census::test_crate::delivery::registered_code_is_required_explicitly_without_recording_partial_debt -->

## Examples

The native hash consumer resolves the published registry provider and matches an independent nonempty digest. Corrupted archive bytes, another catalog checksum and omitted provider sources each refuse beside the valid provider.

The foreign-policy fixture retains two capacity-proof rows and repeated ordered
authority values in one job-owned graph. The original source-pin literal remains
unchanged data. The native migration compares every retained assertion with its
source projection. The Gate's extension cases separately reject absent or
ambiguous validators, wrong owners and changed nested evidence. Consumer schema
and proof validity remain the installed validator's responsibility.
<!-- raf:tested-by raf_census::test_crate::migration_legacy::real_shaped_dialects_share_one_policy_and_one_owned_metadata_extension,raf_census::test_crate::census_gate::extensions_require_one_real_validator_without_loosening_core_fields -->


A job can select package `provider`, API `provider::api::encode`, consumer
`demo::run` and that public API as its home. With the dependency renamed to
`renamed`, `pub fn run(value:u32)->u32 { renamed::api::encode(value) }` supplies
the actual admitted result. Returning `value` after discarding the native call
refuses. Passing an ordinary literal to the native API is valid input; returning
a literal after a native call still fails the returned-result proof.
For stateful hashing, declare the native `Hasher::new`, `Hasher::update` and
`Hasher::finalize` APIs. Create native state, update that exact mutable binding
through explicit associated calls, and return its native finalization result.
Updating another state or finalizing a snapshot made before the update refuses.
Use `Hasher::update(&mut state, input);` as a statement. Binding its borrowed
result or first assigning `&mut state` to a local is outside the proof grammar.
An extra unused `Hasher::new()` or finalization call also refuses because its
receipt does not reach the returned value.

The native Hasher case uses the compiled PurRDF dependency's exact lock row and
its original Cargo registry archive, authenticated by the lock checksum, as the
sealed provider source. The declared `Hasher::new`, `Hasher::update` and
`Hasher::finalize` APIs resolve to their actual definitions in that archive.
The same consumer source is compiled against that dependency and judged by the
Gate; its returned `Hash` supplies the bytes checked against a frozen nonempty
BLAKE3 vector. Unavailable archive bytes refuse instead of substituting a
fixture implementation.
<!-- raf:tested-by raf_census::test_crate::census_gate::configured_provider_tracks_native_state_updates_and_refuses_parallel_mutation -->

A job may name demo_util::encode as its home, demo_util::public_encode as an
entry point and a body fingerprint as forbidden. Reexports resolve to physical
source owners, so those two public names cannot manufacture a second copy.
The registered-rule and extension fixtures demonstrate actual executable
registration and the same operation's refused neighbour.
The nested extension fixture retains two mutually referring subjects and a quoted
evidence edge in both canonical formats. Its validator reads the original values,
refuses changed evidence, and cannot look up a core or foreign subject through
the borrowed view. Shared roots, shared descendants, core references and an
unowned subject each refuse beside the valid cyclic closure.
<!-- raf:tested-by raf_census::test_crate::census_gate::extensions_require_one_real_validator_without_loosening_core_fields -->

The existing debt example keeps a valid configured provider consumer while a
separate unenforced constant job changes from two copies to three or one. The
locked writer adopts the initial record, refuses growth and records shrink.
An enforced registered rule and nonempty owner extension remain active: a
planted local_copy or wrong owner refuses publication, as does an unlisted
competitor selected by the provider job's detector. These are controlled disk
fixtures; their local provider source is not an external native-output witness.
<!-- raf:tested-by raf_census::example_crate::debt -->

## Constraints

The adapter proof supports explicit resolved function paths and identifier
bindings. Receiver inference, async results, arbitrary local validation or
control flow, general type substitution and macro expansion have no inferred
executable meaning. Unsupported forms refuse with the actual source location.
Native receipts follow explicit argument edges and direct mutable-state edges.
Hidden reference identities in inputs, aliases or holders are not inferred;
an update through them cannot refresh a separate result's lineage. Such a flow
refuses unless its actual native result carries every required receipt.
Item configuration comes from the supplied declared context; this operation
does not acquire an observed Cargo invocation or verify its declaration against
a compiler run. Rust type checking remains the caller's build obligation.
The same acquisition boundary applies to locked writing. Owning the DiskTree
and destination root does not authenticate the supplied catalog/configuration
against a compiler run or acquire dependency sources. Registered CLI debt
writing needs its own explicit authorization and operation agreement; the
read-only check response grants no write.
Ordinary module and item home rules remain available, but preferred-provider
exemptions require completely proved identities. A public API home is accepted
only through its already validated receipt; missing arbitrary source owners do
not become acceptable homes. Different definitions under the same public API
spelling across consumer contexts are ambiguous and refuse.
<!-- raf:tested-by raf_census::test_crate::census_gate::configured_provider_checks_actual_returned_definitions_and_refuses_dummy_or_shadowed_calls,raf_census::test_crate::census_gate::configured_provider_audits_library_attributes_and_generic_computation,raf_census::test_crate::census_gate::configured_provider_api_home_requires_one_identity_across_consumers,raf_census::test_crate::census_gate::configured_provider_missing_paths_keep_the_original_typed_source_failure -->

- Reference and preferred-provider declarations do not establish executable
  support. The Gate refuses unavailable execution paths rather than returning
  a partial clean verdict or recording debt. Declared patterns execute through
  their [syntax matcher contract](./census-patterns.md). Homes and
  sanctions require Source definitions; unexpanded macro output supplies no
  definition. TOML dialects are foreign import inputs, not production readers.
<!-- raf:tested-by raf_census::test_crate::census_gate::ledger_pattern_declarations_are_closed_referenced_and_not_executable_by_presence,raf_census::test_crate::census_gate::provider_declarations_require_complete_owned_evidence_and_never_make_a_clean_gate -->

The explicit locked writer belongs in a repository binary or xtask. The existing
debt example exercises it only on owned scratch roots and snapshots first-party
source, manifests, lock and ledger around each write. A refusal leaves prior
debt intact; a preexisting publication temporary is never claimed as owned.
<!-- raf:tested-by raf_census::example_crate::debt -->

## Explanation

One native RDF authority keeps policy parsing, storage and canonicalization in
the same shared implementation as other repository records. It avoids a second
handwritten configuration grammar and makes unknown predicates visible rather
than discarding them during deserialization. The typed view carries declared
intent without claiming that a declaration alone is executable evidence.

Physical source ownership matters because one file may be reached under several
module paths, and several cfg definitions may share one symbol. Alias spelling
cannot create extra debt members, while real alternative implementations must
retain their multiplicity. Exact sanctions bind actual members and their
documentation, so a new clone invalidates an old justification automatically.
Staleness in both directions prevents dead policy accumulating unused exceptions.
Job results classify each selected physical item once. Site-based rules can
report several offending locations within that item. The Gate refuses missing
executors before a result can be mistaken for a complete evaluation.

## Verification

The executable debt example includes configured writing on owned disk roots.
Its assertions pair structural provider refusal
with locked adoption, compare exact unchanged and reduced debt, and retain
registered-rule, owner-extension and unlisted-competitor refusals. Malformed
prior records, version replacement and preexisting-temporary controls preserve
the same source and publication boundaries.
<!-- raf:tested-by raf_census::example_crate::debt -->

Configured Gate fixtures pair actual renamed native delegation with discarded,
replaced, shadowed and parallel results. Native state fixtures cover required
mutation lineage, dead state and stale snapshots. Declaration fixtures cover
active and inactive attributes on functions, aliases, nominal types and module
ancestors, including shared files observed in different module contexts.
Unlisted-function and struct fixtures verify detector coverage in the adapter
package. Home fixtures verify exact public API receipts, unrelated and module
homes, and same-identity versus distinct-root consumers. Missing native paths
retain their typed Source cause.

Actual configured Gate cases cover each selected target, ordinary own-library
reexports and development-route eligibility. Compatible shared Bench and Example
consumers refuse when their ordinary library reach has no provider route; the
same source passes with an ordinary dependency. A package with no eligible
selected target refuses during Source loading before provider execution.

The bound integration cases exercise real MemoryTree workspaces, reexports,
physical aliases, sanctions, staleness, extension ownership, closed declarations
and the grouping scope. A unit case reads and composes a ledger at its byte limit
and refuses one byte over it. Actual CLI cases exercise debt publication.

<!-- raf:generated:verification-matrix -->
| Item | Kind | Section |
| --- | --- | --- |
| `cargo_raf_census::test_crate::delivery::registered_code_is_required_explicitly_without_recording_partial_debt` | test | [Usage](#usage) |
| `raf_census::example_crate::debt` | example target | [Contract](#contract), [Usage](#usage), [Examples](#examples), [Constraints](#constraints) |
| `raf_census::example_crate::providers` | example target | [Usage](#usage) |
| `raf_census::gate::owners::tests::equal_display_paths_keep_distinct_authorities_and_consumer_scope` | test | [Contract](#contract) |
| `raf_census::gate::owners::tests::every_pattern_kind_uses_the_selected_consumer_file_set` | test | [Contract](#contract) |
| `raf_census::report::ledger::tests::a_ledger_is_read_and_composed_at_its_byte_limit_and_refused_one_byte_over` | test | [Contract](#contract) |
| `raf_census::test_crate::census_gate::a_home_reached_through_two_modules_uses_one_physical_owner` | test | [Verification](#verification) |
| `raf_census::test_crate::census_gate::a_variant_must_match_its_declared_file_and_documented_anchor` | test | [Contract](#contract) |
| `raf_census::test_crate::census_gate::aliases_resolve_and_a_unit_selected_by_two_forbidden_fields_counts_once` | test | [Contract](#contract) |
| `raf_census::test_crate::census_gate::an_unknown_rule_is_hard_and_registered_hits_cannot_be_adopted_as_debt` | test | [Contract](#contract) |
| `raf_census::test_crate::census_gate::cfg_alternatives_retain_debt_multiplicity_and_require_an_explicit_exact_sanction` | test | [Contract](#contract) |
| `raf_census::test_crate::census_gate::configured_provider_api_home_requires_one_identity_across_consumers` | test | [Contract](#contract), [Constraints](#constraints) |
| `raf_census::test_crate::census_gate::configured_provider_audits_declared_and_actual_call_alias_headers` | test | [Contract](#contract) |
| `raf_census::test_crate::census_gate::configured_provider_audits_inherited_inline_and_file_module_attributes` | test | [Verification](#verification) |
| `raf_census::test_crate::census_gate::configured_provider_audits_library_attributes_and_generic_computation` | test | [Contract](#contract), [Constraints](#constraints) |
| `raf_census::test_crate::census_gate::configured_provider_audits_selected_nominal_headers_before_method_proof` | test | [Verification](#verification) |
| `raf_census::test_crate::census_gate::configured_provider_checks_actual_returned_definitions_and_refuses_dummy_or_shadowed_calls` | test | [Contract](#contract), [Constraints](#constraints) |
| `raf_census::test_crate::census_gate::configured_provider_checks_every_context_of_a_shared_consumer_body` | test | [Contract](#contract) |
| `raf_census::test_crate::census_gate::configured_provider_detects_unlisted_competitors_in_the_adapter_package` | test | [Verification](#verification) |
| `raf_census::test_crate::census_gate::configured_provider_homes_exempt_only_proved_consumers_and_apis` | test | [Contract](#contract) |
| `raf_census::test_crate::census_gate::configured_provider_missing_paths_keep_the_original_typed_source_failure` | test | [Constraints](#constraints) |
| `raf_census::test_crate::census_gate::configured_provider_revisits_ancestors_of_aliases_discovered_before_their_headers` | test | [Contract](#contract) |
| `raf_census::test_crate::census_gate::configured_provider_targets::development_routes_prove_selected_consumers_but_never_their_ordinary_reach` | test | [Contract](#contract) |
| `raf_census::test_crate::census_gate::configured_provider_targets::every_selected_target_proves_native_calls_through_its_ordinary_library` | test | [Contract](#contract), [Usage](#usage) |
| `raf_census::test_crate::census_gate::configured_provider_tracks_native_state_updates_and_refuses_parallel_mutation` | test | [Contract](#contract), [Examples](#examples) |
| `raf_census::test_crate::census_gate::distinct_sanctions_an_exact_set_and_a_new_clone_breaks_it` | test | [Contract](#contract) |
| `raf_census::test_crate::census_gate::enforced_copies_and_unenforced_zero_counts_fail_with_clean_neighbours` | test | [Contract](#contract) |
| `raf_census::test_crate::census_gate::enum_arms::designated_enum_requires_shipping_values_and_current_retentions` | test | [Contract](#contract) |
| `raf_census::test_crate::census_gate::enum_arms::enum_assignees_preserve_real_value_expressions_in_places` | test | [Contract](#contract) |
| `raf_census::test_crate::census_gate::extensions_require_one_real_validator_without_loosening_core_fields` | test | [Contract](#contract), [Usage](#usage), [Examples](#examples) |
| `raf_census::test_crate::census_gate::ledger_core_nodes_refuse_unknown_missing_and_orphan_assertions_with_valid_neighbours` | test | [Contract](#contract) |
| `raf_census::test_crate::census_gate::ledger_grouping_scope_is_stated_by_the_index_and_the_debt_record` | test | [Contract](#contract) |
| `raf_census::test_crate::census_gate::ledger_pattern_declarations_are_closed_referenced_and_not_executable_by_presence` | test | [Contract](#contract), [Constraints](#constraints) |
| `raf_census::test_crate::census_gate::ledger_settings_keep_source_limits_and_version_refusal_ahead_of_job_interpretation` | test | [Contract](#contract) |
| `raf_census::test_crate::census_gate::locked_gate_uses_complete_ledger_roots_and_the_same_debt_path` | test | [Contract](#contract) |
| `raf_census::test_crate::census_gate::numeric_bounds::numeric_inventory_classifies_physical_sites_before_jobs` | test | [Contract](#contract) |
| `raf_census::test_crate::census_gate::numeric_bounds::numeric_registry_refuses_duplicate_sites_and_incomplete_justification` | test | [Contract](#contract) |
| `raf_census::test_crate::census_gate::provider_declarations_require_complete_owned_evidence_and_never_make_a_clean_gate` | test | [Contract](#contract), [Constraints](#constraints) |
| `raf_census::test_crate::census_gate::ratchet::ratcheted_patterns_record_counted_sites_and_hold_both_directions` | test | [Contract](#contract) |
| `raf_census::test_crate::census_gate::ratchet::ratcheted_rules_record_counted_sites_and_hold_both_directions` | test | [Contract](#contract) |
| `raf_census::test_crate::census_gate::reexported_module_homes_own_their_units_and_actual_home_package` | test | [Contract](#contract) |
| `raf_census::test_crate::census_gate::registered_rule_hits_cannot_claim_the_root_as_a_first_unit_owner` | test | [Verification](#verification) |
| `raf_census::test_crate::census_gate::reusable_jobs_compose_into_the_native_ledger_without_overriding_policy` | test | [Contract](#contract) |
| `raf_census::test_crate::census_gate::rules_and_variants_share_physical_ownership_without_widening_file_sanctions` | test | [Verification](#verification) |
| `raf_census::test_crate::census_gate::stale_members_fingerprints_and_variants_are_findings_beside_a_clean_policy` | test | [Contract](#contract) |
| `raf_census::test_crate::census_gate::written_receiver_method_selector_refuses_non_nominal_and_malformed_paths` | test | [Contract](#contract) |
| `raf_census::test_crate::ledger_evidence::a_bench_of_a_sealed_dependency_is_not_a_first_party_bench_beside_a_local_one` | test | [Contract](#contract) |
| `raf_census::test_crate::ledger_evidence::a_job_homed_in_a_reference_dependency_is_refused_when_it_declares_links` | test | [Contract](#contract) |
| `raf_census::test_crate::ledger_evidence::a_job_naming_an_existing_vector_and_bench_is_clean` | test | [Contract](#contract) |
| `raf_census::test_crate::ledger_evidence::a_link_that_escapes_the_workspace_root_is_refused` | test | [Contract](#contract) |
| `raf_census::test_crate::ledger_evidence::a_renamed_vector_or_removed_bench_is_a_finding_naming_the_job_and_link` | test | [Contract](#contract) |
| `raf_census::test_crate::ledger_evidence::a_vector_symlink_leading_out_of_the_root_is_refused_beside_an_inside_link` | test | [Contract](#contract) |
| `raf_census::test_crate::migration_legacy::real_shaped_dialects_share_one_policy_and_one_owned_metadata_extension` | test | [Usage](#usage), [Examples](#examples) |
| `raf_census::test_crate::reference_scan::family_selector_matching_nothing_refuses_naming_the_selector` | test | [Contract](#contract) |
| `raf_census::test_crate::reference_scan::unhomed_reference_bans_shim_and_member_copies_beside_changed_neighbours` | test | [Contract](#contract) |
<!-- raf:generated:end -->
<!-- raf:generated:relationships -->
| Relation | Capability |
| --- | --- |
| Depends on | [census-normal-form](./census-normal-form.md) |
| Depends on | [rdf-report-profile](./rdf-report-profile.md) |
| Depends on | [source-index](./source-index.md) |
| Depended on by | [census-cli](./census-cli.md) |
| Depended on by | [census-debt-ratchet](./census-debt-ratchet.md) |
| Depended on by | [census-migration](./census-migration.md) |
| Depended on by | [census-patterns](./census-patterns.md) |
| Depended on by | [census-reference-scan](./census-reference-scan.md) |
| Depended on by | [census-rule-api](./census-rule-api.md) |
<!-- raf:generated:end -->
