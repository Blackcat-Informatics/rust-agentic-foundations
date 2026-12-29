---
# SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
# SPDX-License-Identifier: CC-BY-4.0
type: Capability
id: cap:repository-contract
title: "Repository contract"
description: "The tracked document inventory, repository policy gates and accepted assessment checks in the private RAF gate packages."
state: delivered
bindings:
  code:
    - rust_agentic_foundations
    - rust_agentic_foundations::gate_files
    - rust_agentic_foundations::gate_root
  tests:
    - rust_agentic_foundations::test_crate::gate_steps::a_long_step_is_left_out_only_when_it_reads_none_of_the_changed_paths
    - rust_agentic_foundations::test_crate::gate_steps::the_rule_names_what_each_step_does_not_read
    - rust_agentic_foundations::test_crate::gate_steps::the_fuzz_harness_builds_no_crate_that_the_rule_leaves_out
    - rust_agentic_foundations::test_crate::gate_steps::a_file_that_a_fuzz_target_compiles_in_starts_the_fuzz_run
    - rust_agentic_foundations::test_crate::gate_steps::a_base_that_is_missing_or_unrelated_stops_the_gate
    - rust_agentic_foundations::test_crate::gate_steps::only_the_named_documents_leave_out_the_code_jobs
    - rust_agentic_foundations::test_crate::pre_push::metadata_and_deletion_destinations_are_skipped
    - rust_agentic_foundations::test_crate::pre_push::branch_tag_and_look_alike_destinations_reach_the_gate
    - rust_agentic_foundations::test_crate::pre_push::a_metadata_local_name_pushed_to_a_branch_is_checked
    - rust_agentic_foundations::test_crate::pre_push::a_mixed_push_checks_only_the_branch_in_either_order
    - rust_agentic_foundations::test_crate::pre_push::an_object_name_that_is_not_hexadecimal_is_refused_before_any_check
    - rust_agentic_foundations::test_crate::pre_push::an_empty_push_checks_nothing
    - rust_agentic_foundations::test_crate::pre_push::a_tree_that_passed_the_merge_gate_is_not_checked_again
    - rust_agentic_foundations::test_crate::pre_push::a_gate_record_that_does_not_show_this_pass_leaves_the_check_in_place
    - rust_agentic_foundations::test_crate::release_files::a_release_is_exactly_one_file_for_each_public_package_at_one_version
    - rust_agentic_foundations::test_crate::release_files::an_upload_continues_with_the_missing_packages_and_stops_at_other_bytes_or_a_yanked_version
    - rust_agentic_foundations::test_crate::release_files::only_the_attested_archive_gets_a_publish_token
    - rust_agentic_foundations::test_crate::repo_gates::runtime::runtime_analysis_libraries_have_no_process_authority
    - rust_agentic_foundations::test_crate::repo_gates::runtime::runtime_refuses_launches_aliases_and_hidden_macro_paths
    - rust_agentic_foundations::test_crate::repo_gates::runtime::no_shipped_crate_depends_on_the_fixture_crate_outside_its_dev_dependencies
    - rust_agentic_foundations::test_crate::repo_gates::runtime::a_fixture_dependency_is_refused_outside_dev_dependencies_beside_the_accepted_forms
    - cargo_raf_workplan::test_crate::verify::verify_prints_static_results_without_git_or_consumer_execution
    - rust_agentic_foundations::test_crate::repo_gates::ci::every_workflow_job_has_an_explicit_execution_budget
    - rust_agentic_foundations::tests::the_absent_gate_root_uses_the_manifest_directory
    - rust_agentic_foundations::tests::an_explicit_gate_root_is_used_without_falling_back
    - raf_workplan::test_crate::history::a_fixture_commit_obeys_an_installed_hook_and_the_successful_neighbor
    - raf_docs_contract::test_crate::docs_contract::a_block_that_differs_by_one_line_is_reported
    - raf_docs_contract::test_crate::docs_contract::a_delivered_capability_holds_a_verification_matrix
    - raf_docs_contract::test_crate::docs_contract::a_tilde_fenced_usage_block_is_accepted_and_an_unclosed_block_is_refused
    - raf_docs_contract::test_crate::docs_contract::an_open_capability_may_be_listed_by_a_record_named_after_another
    - raf_docs_contract::test_crate::docs_contract::doctest_comparison_fixtures
    - raf_docs_contract::test_crate::docs_contract::inventory_accepts_a_matching_tree
    - raf_docs_contract::test_crate::docs_contract::inventory_refuses_a_record_id_of_no_record_type
    - raf_docs_contract::test_crate::docs_contract::inventory_rejects_a_capability_listed_twice_even_when_the_record_lists_it_twice
    - raf_docs_contract::test_crate::docs_contract::inventory_rejects_a_change_record_that_lists_other_capabilities
    - raf_docs_contract::test_crate::docs_contract::inventory_rejects_a_document_the_table_does_not_list
    - raf_docs_contract::test_crate::docs_contract::inventory_rejects_missing_architecture_and_index_documents
    - raf_docs_contract::test_crate::docs_contract::inventory_rejects_missing_capability_and_change_documents
    - raf_docs_contract::test_crate::docs_contract::inventory_rejects_a_missing_or_unlisted_record
    - raf_docs_contract::test_crate::docs_contract::inventory_rejects_a_state_change
    - raf_docs_contract::test_crate::docs_contract::inventory_rejects_an_id_change
    - raf_docs_contract::test_crate::docs_contract::inventory_rejects_an_index_the_table_does_not_list
    - raf_docs_contract::test_crate::docs_contract::inventory_table_has_the_documented_shape
    - raf_docs_contract::test_crate::docs_contract::refuses_a_file_swapped_in_after_inspection
    - raf_docs_contract::test_crate::docs_contract::refuses_non_regular_files_instead_of_reading_them
    - raf_docs_contract::test_crate::docs_contract::rejects_a_tracked_symlink_that_nothing_links_to
    - raf_docs_contract::test_crate::docs_contract::rejects_a_typed_document_outside_the_document_directories
    - raf_docs_contract::test_crate::docs_contract::rejects_non_markdown_file_in_a_document_directory
    - raf_docs_contract::test_crate::docs_contract::repository_documents_satisfy_the_profile
    - raf_docs_contract::test_crate::docs_contract::repository_static_documents
    - raf_docs_contract::test_crate::docs_contract::the_checker_accepts_a_valid_checkout
    - raf_docs_contract::test_crate::docs_contract::the_checker_judges_links_against_the_tracked_paths_and_symlinks
    - raf_docs_contract::test_crate::docs_contract::the_checker_judges_markdown_outside_the_document_directories
    - raf_docs_contract::test_crate::docs_contract::the_checker_judges_the_documents_through_the_model
    - raf_docs_contract::test_crate::docs_contract::usage_and_examples_blocks_are_the_crate_doctests
    - rust_agentic_foundations::test_crate::repo_gates::citation_accepts_matching_versions
    - rust_agentic_foundations::test_crate::repo_gates::citation_rejects_a_manifest_bump_without_a_matching_citation
    - rust_agentic_foundations::test_crate::repo_gates::citation_rejects_a_missing_version
    - rust_agentic_foundations::test_crate::repo_gates::citation_rejects_a_version_bump_without_a_matching_manifest
    - rust_agentic_foundations::test_crate::repo_gates::citation_version_matches_the_workspace
    - rust_agentic_foundations::test_crate::repo_gates::deny_accepts_the_root_configuration_plus_the_one_exception
    - rust_agentic_foundations::test_crate::repo_gates::deny_fuzz_configuration_is_the_root_configuration_plus_one_exception
    - rust_agentic_foundations::test_crate::repo_gates::deny_rejects_a_dropped_root_exception
    - rust_agentic_foundations::test_crate::repo_gates::deny_rejects_a_missing_or_widened_or_repeated_exception
    - rust_agentic_foundations::test_crate::repo_gates::deny_rejects_a_shared_section_that_differs
    - rust_agentic_foundations::test_crate::repo_gates::dependencies::rdf_dependency_refusal_covers_aliases_targets_workspace_and_every_dependency_class
    - rust_agentic_foundations::test_crate::repo_gates::dependencies::rdf_dependency_scan_refuses_malformed_manifests_instead_of_skipping_them
    - rust_agentic_foundations::test_crate::repo_gates::dependencies::rdf_first_party_manifests_have_no_json_result_dependency
    - rust_agentic_foundations::test_crate::repo_gates::issue_refs_flags_a_token_in_a_latin_1_file
    - rust_agentic_foundations::test_crate::repo_gates::issue_refs_rejects_a_change_number
    - rust_agentic_foundations::test_crate::repo_gates::issue_refs_rejects_a_colon_prefixed_number
    - rust_agentic_foundations::test_crate::repo_gates::issue_refs_rejects_a_github_style_number
    - rust_agentic_foundations::test_crate::repo_gates::issue_refs_rejects_a_hash_number_after_a_space
    - rust_agentic_foundations::test_crate::repo_gates::issue_refs_rejects_a_hash_number_after_a_word_character
    - rust_agentic_foundations::test_crate::repo_gates::issue_refs_rejects_a_parenthesised_hash_number
    - rust_agentic_foundations::test_crate::repo_gates::issue_refs_rejects_a_plan_possessive
    - rust_agentic_foundations::test_crate::repo_gates::issue_refs_rejects_a_pull_request_label
    - rust_agentic_foundations::test_crate::repo_gates::issue_refs_rejects_a_pull_url
    - rust_agentic_foundations::test_crate::repo_gates::issue_refs_rejects_a_task_number
    - rust_agentic_foundations::test_crate::repo_gates::issue_refs_rejects_an_acceptance_label
    - rust_agentic_foundations::test_crate::repo_gates::issue_refs_rejects_an_all_digit_css_colour
    - rust_agentic_foundations::test_crate::repo_gates::issue_refs_rejects_an_issue_url
    - rust_agentic_foundations::test_crate::repo_gates::issue_refs_rejects_per_the_plan
    - rust_agentic_foundations::test_crate::repo_gates::issue_refs_rejects_the_word_issue_with_a_number
    - rust_agentic_foundations::test_crate::repo_gates::issue_refs_rejects_the_words_pull_request_with_a_number
    - rust_agentic_foundations::test_crate::repo_gates::issue_refs_rejects_this_branch
    - rust_agentic_foundations::test_crate::repo_gates::issue_refs_rejects_this_issue
    - rust_agentic_foundations::test_crate::repo_gates::issue_refs_reports_every_hit_as_file_and_line
    - rust_agentic_foundations::test_crate::repo_gates::issue_refs_scans_text_files_and_skips_binary_ones
    - rust_agentic_foundations::test_crate::repo_gates::issue_refs_skips_a_nul_containing_file_holding_a_token
    - rust_agentic_foundations::test_crate::repo_gates::issue_refs_spares_a_hex_colour_with_letters
    - rust_agentic_foundations::test_crate::repo_gates::issue_refs_spares_a_quoted_three_digit_colour
    - rust_agentic_foundations::test_crate::repo_gates::issue_refs_spares_a_six_digit_colour
    - rust_agentic_foundations::test_crate::repo_gates::issue_refs_spares_an_xml_character_reference
    - rust_agentic_foundations::test_crate::repo_gates::issue_refs_spares_near_miss_prose
    - rust_agentic_foundations::test_crate::repo_gates::issue_refs_tracked_files_are_clean
    - rust_agentic_foundations::test_crate::repo_gates::issue_refs_treats_only_a_nul_byte_as_binary
    - rust_agentic_foundations::test_crate::repo_gates::licenses_accepts_a_matching_fingerprint
    - rust_agentic_foundations::test_crate::repo_gates::licenses_require_a_canonical_fingerprint_with_non_hex_boundaries
    - rust_agentic_foundations::test_crate::repo_gates::licenses_accepts_bytes_that_hash_to_the_pin
    - rust_agentic_foundations::test_crate::repo_gates::licenses_mulan_texts_match_the_pinned_digest
    - rust_agentic_foundations::test_crate::repo_gates::licenses_rejects_a_fingerprint_mismatch
    - rust_agentic_foundations::test_crate::repo_gates::licenses_rejects_a_record_without_a_fingerprint_line
    - rust_agentic_foundations::test_crate::repo_gates::licenses_rejects_an_altered_mulan_text
    - rust_agentic_foundations::test_crate::repo_gates::licenses_sha256_matches_known_vectors
    - rust_agentic_foundations::test_crate::repo_gates::licenses_zh_hans_matches_the_recorded_fingerprint
    - rust_agentic_foundations::test_crate::repo_gates::lints_accepts_equal_tables_whatever_the_comments
    - rust_agentic_foundations::test_crate::repo_gates::lints_every_workspace_manifest_inherits_the_workspace_lints
    - rust_agentic_foundations::test_crate::repo_gates::lints_fuzz_workspace_tables_equal_the_root_tables
    - rust_agentic_foundations::test_crate::repo_gates::lints_reads_single_and_multi_line_member_lists
    - rust_agentic_foundations::test_crate::repo_gates::lints_reads_the_level_of_a_lint_and_sees_a_weakened_one
    - rust_agentic_foundations::test_crate::repo_gates::lints_rejects_a_member_manifest_that_does_not_inherit
    - rust_agentic_foundations::test_crate::repo_gates::lints_rejects_a_root_without_lint_tables
    - rust_agentic_foundations::test_crate::repo_gates::lints_rejects_a_weakened_level_in_the_fuzz_tables
    - rust_agentic_foundations::test_crate::repo_gates::lints_rejects_an_added_or_removed_lint_in_the_fuzz_tables
    - rust_agentic_foundations::test_crate::repo_gates::lints_the_root_denies_missing_docs_unsafe_code_and_unreachable_pub
    - rust_agentic_foundations::test_crate::repo_gates::time_in_crates_exempts_the_clock_file_but_not_its_neighbour
    - rust_agentic_foundations::test_crate::repo_gates::time_in_crates_exempts_the_gate_file_but_not_its_neighbours
    - rust_agentic_foundations::test_crate::repo_gates::time_in_crates_exempts_the_paths_outside_every_rule
    - rust_agentic_foundations::test_crate::repo_gates::time_in_crates_judges_a_crate_added_under_the_crates_directory
    - rust_agentic_foundations::test_crate::repo_gates::time_in_crates_lets_the_runner_name_durations_and_limits
    - rust_agentic_foundations::test_crate::repo_gates::time_in_crates_passes_the_clean_neighbour
    - rust_agentic_foundations::test_crate::repo_gates::time_in_crates_rejects_a_planted_clock_reading_with_file_and_line
    - rust_agentic_foundations::test_crate::repo_gates::time_in_crates_rejects_a_planted_reading_in_every_ruled_directory
    - rust_agentic_foundations::test_crate::repo_gates::time_in_crates_rejects_each_crate_spelling_in_every_other_directory
    - rust_agentic_foundations::test_crate::repo_gates::time_in_crates_rejects_each_source_spelling_in_the_library_and_the_tests
    - rust_agentic_foundations::test_crate::repo_gates::time_in_crates_tracked_files_name_no_clock
    - rust_agentic_foundations::test_crate::repo_gates::python::python_tracked_files_are_forbidden
    - rust_agentic_foundations::test_crate::repo_gates::python::python_extensions_are_refused_even_for_empty_or_binary_files
    - rust_agentic_foundations::test_crate::repo_gates::python::python_shebangs_are_refused_without_a_python_extension
    - rust_agentic_foundations::test_crate::repo_gates::python::python_mentions_and_similar_names_are_allowed
    - raf_docs_contract::test_crate::docs_contract::repository_workplan_is_clean_and_assessed
    - rust_agentic_foundations::test_crate::self_census::repository_census_is_clean_and_duplicate_growth_is_refused
    - rust_agentic_foundations::test_crate::self_census::a_competing_implementation_of_provider_functionality_fails_the_repository_gate
    - rust_agentic_foundations::test_crate::self_census::a_decorative_provider_call_cannot_stand_in_for_the_delegation
    - raf_census::test_crate::reference_scan::absent_mismatching_and_oversized_registry_archives_refuse
  examples:
    - raf_docs_contract::example_crate::repository_static_documents
    - rust_agentic_foundations::example_crate::msrv_dependency_audit
    - rust_agentic_foundations::example_crate::prepare_census_archives
    - rust_agentic_foundations::example_crate::repository_gate
    - rust_agentic_foundations::example_crate::release_files
depends: [cap:workplan-document-model, cap:workplan-strict, cap:source-index, cap:census-debt-ratchet]
---

# Repository contract

## Purpose

The private root package checks repository policy and runs Self-Census. The
private `raf-docs-contract` package checks tracked documents, capability inventory,
bindings and accepted prose assessments with the production Workplan policy.

## Contract

**Runtime authority.** Analysis-library source rejects process-launch imports,
foreign launch interfaces and macro-hidden launch paths. Static checks never
execute inspected tests, examples or doctests. Explicit documentation trust lives
only in the private CLI operation and cannot be granted by repository content.
Two files of the unpublished `raf-fixtures` crate run Git in scratch repositories for
tests and are the only exemption; a gate parses the manifests and requires that none lists `raf-fixtures`, renamed or as a subtable,
outside `[dev-dependencies]` unless it declares `publish = false`.
<!-- raf:tested-by rust_agentic_foundations::test_crate::repo_gates::runtime::runtime_analysis_libraries_have_no_process_authority,rust_agentic_foundations::test_crate::repo_gates::runtime::runtime_refuses_launches_aliases_and_hidden_macro_paths,rust_agentic_foundations::test_crate::repo_gates::runtime::no_shipped_crate_depends_on_the_fixture_crate_outside_its_dev_dependencies,rust_agentic_foundations::test_crate::repo_gates::runtime::a_fixture_dependency_is_refused_outside_dev_dependencies_beside_the_accepted_forms -->

**Bounded CI.** Every workflow job declares an integer `timeout-minutes` from
one through fifteen. The jobs `test-release`, `packages` and `crates-io` may declare
thirty.
Missing, dynamic, zero and excessive values refuse the native
YAML policy gate.

One planning job runs `.githooks/ci-plan` to select the build and test jobs.
The `deps` job checks dependency policy and snapshot age on every run.
A change to documents alone runs the licence check, the document contract and the
repository gates, which hold the fingerprint of the translated licence page. The
documents are the files below `docs/` and `work/`, and the Markdown files of
`.github/` and of the repository root. Every other path is code, a licence text and
a Markdown file inside a crate too. A base that is missing, or a change that holds
nothing, stops the run.

The plan also names the contents of every path that is not a document. A run on main
that changes code saves the dependency checker and the test programs of the document
contract and repository gates under that name. A change to documents alone runs
these programs without compiling them. Each job requires an exact cache hit.
If a program is missing, rerun CI on the last commit on main that changed code
to restore it, then rerun the failed job.

A change to code selects every package, from Cargo's complete workspace inventory.
Format and all-target Clippy pass before the build and test jobs start. The
document contract has its own job and builds without the Census dependency graph.
The macOS jobs run on main only, so a pull request does not show a macOS failure. The
Apple compile of `raf-source` runs on both. Dependency policy checks both the root and the independent fuzz
dependency graphs. Every job that compiles the workspace restores the Rust build cache,
and only a run on main saves it. The dependency policy job restores its checker from a
cache keyed by its version. The last job succeeds only when every job that the change needs
succeeded.
<!-- raf:tested-by rust_agentic_foundations::test_crate::repo_gates::ci::every_workflow_job_has_an_explicit_execution_budget,rust_agentic_foundations::test_crate::gate_steps::only_the_named_documents_leave_out_the_code_jobs -->

**Release.** The publish workflow starts from the tag `v<version>` on a commit of main
whose push run of CI skipped no job. It packages the public crates together, and one
attestation covers those files. `examples/release_files.rs` accepts exactly one file for
each public package at the one workspace version. It compares each digest with the index
of the registry, names the packages that the registry lacks, and stops at a version that
is yanked or has other bytes. A repeated run therefore uploads only what is missing.
Cargo packages the pending crates again. Before each upload, the credential provider
checks the name, version and SHA-256 digest of Cargo's final archive against the
attested release. Only a match gets a publish token, which Cargo may never cache.
The run succeeds only when the registry states the attested digest for every package.
A run from the tag without the input `publish` attests the files and uploads nothing. A run from
main rehearses: it packages and compares, and it attests and uploads nothing.
<!-- raf:tested-by rust_agentic_foundations::example_crate::release_files,rust_agentic_foundations::test_crate::release_files::a_release_is_exactly_one_file_for_each_public_package_at_one_version,rust_agentic_foundations::test_crate::release_files::an_upload_continues_with_the_missing_packages_and_stops_at_other_bytes_or_a_yanked_version,rust_agentic_foundations::test_crate::release_files::only_the_attested_archive_gets_a_publish_token -->

**Minimum Rust version.** The local merge gate and hosted MSRV job check
all targets of both locked workspaces with Rust 1.101.0. The dependency audit
aggregates unused-dependency diagnostics against the compiler's external crate inputs.
It refuses incomplete inventories and dependencies unused in every target
of their package that receives them. Dead code and other compiler warnings
fail their compilation target.
<!-- raf:tested-by rust_agentic_foundations::example_crate::msrv_dependency_audit -->

**Binding validation.** The production Workplan gate opens the selected repository and indexes its Rust source once. The tracked-document check resolves bindings against that same index while judging its own Markdown, diagram assets, tracked paths and symlink policy. The production check uses the disk tree and the gate's link context. Each check reports its own findings. RAF verifies declarations and static findings without executing consumer tests, examples or doctests. Completion uses a prospective document overlay and owned data writes. Maintainer-controlled RAF checks use explicitly controlled fixtures and never grant inspected source execution authority.
<!-- raf:tested-by raf_docs_contract::test_crate::docs_contract::repository_workplan_is_clean_and_assessed,cargo_raf_workplan::test_crate::verify::verify_prints_static_results_without_git_or_consumer_execution -->
**Self-Census.** The root package runs the production Census gate over the same
selected read root, through `Gate::check_locked`. The canonical `helpers-ledger.ttl`
declares both the first-party workspace and `fuzz` roots, with the standard token
threshold and source limits, and two enforced jobs with no exclusion and no debt:
`thin-rust-blake3` supplies the BLAKE3 digest, and `thin-rust-hex` supplies hexadecimal text. The
locked evaluation takes the lock catalog from `Cargo.lock` (the fuzz harness
row from `fuzz/Cargo.lock`), every first-party manifest with its discovered targets
under a declared Linux configuration, and the registry sources for PurRDF, `thin-rust-blake3` and `thin-rust-hex`
sealed from their original `.crate` archives through `LockedRegistry` of `raf-census`.
`make registry-archives` reads both lock files and downloads those locked
archives from crates.io into a build-owned directory. It prints the absolute
directory for `RAF_GATE_REGISTRY_CACHE`. The Census check, workspace test target
and hosted jobs supply this directory. Preparation authenticates each archive before
publishing it, and Census checks the same lock checksum before unpacking.
A missing archive, one larger than the load's byte budget (refused before it is read in full) or a checksum mismatch is a hard failure. A library is judged in
its ordinary mode, so `cfg(test)` modules inside library sources are outside the
locked census; every integration test, example and binary is judged with `cfg(test)`.
That is a known coverage loss: a competing implementation inside a library `cfg(test)`
module is not found, and 14 debt groups left the adopted record with it. One of them,
the `Handle::metadata` pair, was non-Linux platform code, which the primary-Linux scope
does not judge; the rest were `cfg(test)` modules.
`census-debt.ttl` holds the exact adopted duplication; growth and stale slack both
fail. The census must contain actual units from the root package and fuzz harness.
The read-only test never writes or increases debt; the registered `repository_census`
example publishes it through `Gate::write_debt_locked`. Planted competing code
(a hex table with and without a provider import, and an initial-state constant beside
a discarded provider call) fails this gate on the real repository, a thin adapter
passes, and a delegation replaced by a discarded provider call is refused. No test
shares a source file across packages, because a locked load judges each file under
one package: the fixtures that several packages use live in the unpublished
`raf-fixtures` crate, which states no capability: it is outside the coverage `scope`,
and its modules and items are excluded in `work/coverage/default.md` with a reason.
The exact merge candidate and Linux CI execute the workspace test.
<!-- raf:tested-by rust_agentic_foundations::test_crate::self_census::repository_census_is_clean_and_duplicate_growth_is_refused,rust_agentic_foundations::test_crate::self_census::a_competing_implementation_of_provider_functionality_fails_the_repository_gate,rust_agentic_foundations::test_crate::self_census::a_decorative_provider_call_cannot_stand_in_for_the_delegation,raf_census::test_crate::reference_scan::absent_mismatching_and_oversized_registry_archives_refuse -->

**Shared read root.** The gates and repository-gate example use `gate_root`:
`RAF_GATE_ROOT` selects an explicit checkout snapshot, and its absence selects
the package manifest directory. Both roots receive the same ordinary gate rules.
<!-- raf:tested-by rust_agentic_foundations::tests::the_absent_gate_root_uses_the_manifest_directory,rust_agentic_foundations::tests::an_explicit_gate_root_is_used_without_falling_back -->

**Tracked inventory.** The inventory names every capability with its exact state,
every architecture page, open change, record and generated catalogue. Missing,
extra, repeated or differently identified documents are refusals, including an
open change listing capabilities other than its inventory entry.
The shared `gate_files` module supplies paths from the Git index and reads
tracked documents from the gate's selected checkout snapshot.
<!-- raf:tested-by raf_docs_contract::test_crate::docs_contract::inventory_accepts_a_matching_tree,raf_docs_contract::test_crate::docs_contract::inventory_rejects_a_state_change,raf_docs_contract::test_crate::docs_contract::inventory_rejects_a_change_record_that_lists_other_capabilities,raf_docs_contract::test_crate::docs_contract::inventory_rejects_a_document_the_table_does_not_list -->

**Document contract.** Tracked documents are read through the profile, source
bindings and workplan model. Links use the tracked path and symlink oracle.
Generated blocks must match their renderer, delivered capabilities hold their
verification matrix, and documented Rust examples match their bound doctests.
<!-- raf:tested-by raf_docs_contract::test_crate::docs_contract::repository_documents_satisfy_the_profile,raf_docs_contract::test_crate::docs_contract::the_checker_judges_links_against_the_tracked_paths_and_symlinks,raf_docs_contract::test_crate::docs_contract::a_block_that_differs_by_one_line_is_reported,raf_docs_contract::test_crate::docs_contract::usage_and_examples_blocks_are_the_crate_doctests -->

**Staged document checks.** `make precommit` requires the installed hooks and
reads the file inventory and document bytes of the effective staged tree.
It checks tracked text for forbidden references, refuses tracked symlinks
and invalid document placement, and checks Markdown links against that
same inventory. The generated capability index is checked as plain
Markdown. The full Workplan gate judges source bindings and assessment
currency.
Production Clippy reads no document, so it is left out of a commit that changes documents
alone, by the same rule as the hosted jobs.
<!-- raf:tested-by raf_docs_contract::test_crate::docs_contract::repository_static_documents,raf_docs_contract::example_crate::repository_static_documents -->

**Push gate.** The pre-push hook checks the tip commit of each pushed branch
or tag as an exported tree: the static Workplan check, then all-target Clippy
with warnings denied. The remote ref decides what is checked. A push to a
notes, `ghprsq` or `ghprsq` artifact-tag destination carries metadata and is
skipped, as is a deletion; every other destination is checked whatever its
local name, and look-alike names match only at their own separators. An object
name that is not a full hexadecimal name is refused before any check. A tip
is not checked again when a record of the merge tool names its exact tree, the
command `make merge-gate` and exit status 0. With any other record, or none,
the check runs.
<!-- raf:tested-by rust_agentic_foundations::test_crate::pre_push::metadata_and_deletion_destinations_are_skipped,rust_agentic_foundations::test_crate::pre_push::branch_tag_and_look_alike_destinations_reach_the_gate,rust_agentic_foundations::test_crate::pre_push::a_metadata_local_name_pushed_to_a_branch_is_checked,rust_agentic_foundations::test_crate::pre_push::a_mixed_push_checks_only_the_branch_in_either_order,rust_agentic_foundations::test_crate::pre_push::an_object_name_that_is_not_hexadecimal_is_refused_before_any_check,rust_agentic_foundations::test_crate::pre_push::an_empty_push_checks_nothing,rust_agentic_foundations::test_crate::pre_push::a_tree_that_passed_the_merge_gate_is_not_checked_again,rust_agentic_foundations::test_crate::pre_push::a_gate_record_that_does_not_show_this_pass_leaves_the_check_in_place -->

**Merge gate.** `make merge-gate` runs the steps of `make check` and then
`make test` on the merge candidate. It leaves out the Census, Workplan and licence steps,
because `make test` runs the same checks. It leaves out the release tests or the
fuzz run when that step reads none of the paths that the candidate changes.
Neither step reads documents, change records or the files below `.github/`. A change to the
root sources, tests or examples, to a command crate, to the document-contract crate,
or to the tests of `raf-source` or `raf-workplan` runs the release tests alone,
because the fuzz run builds and reads none of them. A change to the programs of the
fuzz harness runs the fuzz run alone.
The changes are counted from the commit that the candidate shares with
`origin/main`, so the changes of a candidate it is built on count too, and a
moved file counts under both names. A path that the rule does not name, or no
change at all, runs both steps. The gate log names the steps left out and the
paths. A base that is missing, or that shares no commit with the candidate, stops
the gate. `make check` always runs every step.
<!-- raf:tested-by rust_agentic_foundations::test_crate::gate_steps::a_long_step_is_left_out_only_when_it_reads_none_of_the_changed_paths,rust_agentic_foundations::test_crate::gate_steps::the_rule_names_what_each_step_does_not_read,rust_agentic_foundations::test_crate::gate_steps::the_fuzz_harness_builds_no_crate_that_the_rule_leaves_out,rust_agentic_foundations::test_crate::gate_steps::a_file_that_a_fuzz_target_compiles_in_starts_the_fuzz_run,rust_agentic_foundations::test_crate::gate_steps::a_base_that_is_missing_or_unrelated_stops_the_gate -->

**Licence and version integrity.** Pinned licence text must retain its digest,
and the citation version must equal the workspace version. Altered text, missing
fingerprint records and a version changed on only one side are refused.
<!-- raf:tested-by rust_agentic_foundations::test_crate::repo_gates::licenses_accepts_bytes_that_hash_to_the_pin,rust_agentic_foundations::test_crate::repo_gates::licenses_rejects_an_altered_mulan_text,rust_agentic_foundations::test_crate::repo_gates::licenses_rejects_a_record_without_a_fingerprint_line,rust_agentic_foundations::test_crate::repo_gates::citation_accepts_matching_versions,rust_agentic_foundations::test_crate::repo_gates::citation_rejects_a_manifest_bump_without_a_matching_citation -->

**Production lint coverage.** `make clippy` checks locked libraries and
binaries with warnings denied. The commit hooks apply those flags to the
staged source and manifests. The merge and CI Census gates capture a
build-owned compiler receipt for the source they judge.
`make clippy-all` also checks tests, examples and benchmarks in both
workspaces.
<!-- raf:tested-by rust_agentic_foundations::test_crate::self_census::repository_census_is_clean_and_duplicate_growth_is_refused -->

**Manifest policy.** Every first-party manifest inherits the workspace lint
policy. The fuzz workspace mirrors the root lint and deny configuration with its
declared scoped exception. First-party normal, build, development, workspace and
target dependency declarations refuse the removed JSON result dependency,
including renamed packages; malformed manifests are hard errors.
<!-- raf:tested-by rust_agentic_foundations::test_crate::repo_gates::lints_every_workspace_manifest_inherits_the_workspace_lints,rust_agentic_foundations::test_crate::repo_gates::lints_rejects_a_weakened_level_in_the_fuzz_tables,rust_agentic_foundations::test_crate::repo_gates::deny_rejects_a_missing_or_widened_or_repeated_exception,rust_agentic_foundations::test_crate::repo_gates::dependencies::rdf_dependency_refusal_covers_aliases_targets_workspace_and_every_dependency_class,rust_agentic_foundations::test_crate::repo_gates::dependencies::rdf_dependency_scan_refuses_malformed_manifests_instead_of_skipping_them -->

**Source discipline.** Tracked text refuses tracker and development-history
references. The source clock rule checks every owned crate and its tests and
examples, with only its named clock implementation and rule-definition files
exempt. New crates are covered without another path inventory.
<!-- raf:tested-by rust_agentic_foundations::test_crate::repo_gates::issue_refs_reports_every_hit_as_file_and_line,rust_agentic_foundations::test_crate::repo_gates::issue_refs_spares_near_miss_prose,rust_agentic_foundations::test_crate::repo_gates::time_in_crates_rejects_each_source_spelling_in_the_library_and_the_tests,rust_agentic_foundations::test_crate::repo_gates::time_in_crates_passes_the_clean_neighbour,rust_agentic_foundations::test_crate::repo_gates::time_in_crates_judges_a_crate_added_under_the_crates_directory -->

**Current assessments.** The production Workplan test refuses any complete-policy
finding, any stale assessment or any verdict other than accepted. It requires at
least one loaded capability, so an empty or unreadable documentation set cannot
masquerade as a clean repository.
<!-- raf:tested-by raf_docs_contract::test_crate::docs_contract::repository_workplan_is_clean_and_assessed -->

**Python refusal.** Tracked paths refuse `.py`, `.pyw`, `.pyi`, `.pyc`, `.pyo`,
`.pyz` and `.pyzw` extensions case-insensitively, including empty and binary
files. A Python or PyPy interpreter shebang is refused regardless of the file
name, including direct and `env` interpreter forms. Documentation mentions and
shell commands that merely name Python remain valid. The exact merge candidate
and CI run this Rust gate.
<!-- raf:tested-by rust_agentic_foundations::test_crate::repo_gates::python::python_tracked_files_are_forbidden,rust_agentic_foundations::test_crate::repo_gates::python::python_extensions_are_refused_even_for_empty_or_binary_files,rust_agentic_foundations::test_crate::repo_gates::python::python_shebangs_are_refused_without_a_python_extension,rust_agentic_foundations::test_crate::repo_gates::python::python_mentions_and_similar_names_are_allowed -->

## Usage

Install the hooks with `make hooks`. Run `make precommit` to check the staged
tree. `make check` runs that staged check and checks the working tree.
`make test` runs the full workspace suites.

Use `cargo test --locked --package <package>` for one package's ordinary suite.
Use the static verification command to inspect declared example and test bindings. It never initiates the consumer programs named by those declarations.

Run `make test` to prepare the locked archives, capture production lint
evidence and judge the repository ledger and debt. For a standalone Census
check, set `RAF_GATE_REGISTRY_CACHE` to the directory printed by
`make registry-archives`, set `RAF_CENSUS_LINT_EVIDENCE` to a current
build-owned receipt, and run `cargo test --locked --test self_census`.
Set the same archive directory for the native provider fixture and for the
registered repository Census example.
Adopt missing debt or lower resolved debt explicitly with
`cargo run --locked --example repository_census -- --census-debt-write-v1`, then review the complete
`census-debt.ttl` diff. The writer refuses growth into a current record; deleting
that record and adopting again does not prove that debt did not grow.

Run the `rust_agentic_foundations::example_crate::repository_gate` example
from this checkout to apply the ordinary gate to the repository. The root tests
add inventory, licence, dependency and assessment checks that are specific to
this unpublished package; library consumers use their own repository policy.

Run `cargo test --locked --test repo_gates` to apply the repository policy
checks, including the Python refusal. Install the commit and merge hooks with
`make hooks`. `make check` and CI also run the repository gates.

## Examples

A workflow job with `timeout-minutes: 9` passes the budget rule. Omitting the
property, spelling it as an expression, or giving sixteen refuses and names the
job. Adding a workspace member automatically adds it to the test matrix of a code
change. A normal example shared by several capabilities is built in one job
for its package. Workplan checks every declared binding.
<!-- raf:tested-by rust_agentic_foundations::test_crate::repo_gates::ci::every_workflow_job_has_an_explicit_execution_budget,raf_docs_contract::test_crate::docs_contract::repository_workplan_is_clean_and_assessed -->

A clean self-Census accepts the currently adopted groups. Adding another
normal-form-equivalent implementation creates growth and makes the same gate
refuse. Removing duplication also requires explicitly lowering the debt record,
so its allowance never carries unused slack.

The repository-gate example opens the selected read root through the ordinary
Gate API and reports failure through its result. A clean documented checkout
succeeds; editing a contract or breaking a binding makes the same gate refuse.
Its source is the runnable example rather than a second copied implementation.

An empty `tools/check.py` or an extensionless script beginning with
`#!/usr/bin/env python3` fails the repository gates. A Rust tool in
`tools/check.rs` and prose discussing Python pass the Python policy check.

## Constraints

Workflow execution budgets must be literal integers from one through fifteen, and
through thirty for the hosted jobs `test-release`, `packages` and `crates-io`; an absent, dynamic, zero or excessive
value refuses the repository gate.
<!-- raf:tested-by rust_agentic_foundations::test_crate::repo_gates::ci::every_workflow_job_has_an_explicit_execution_budget -->

- Self-Census applies the ordinary native Census normal form and exact debt
  ratchet. It does not claim preferred-provider execution or external consumer
  acceptance. Canonical ledger and debt bytes cannot carry inline comments, so
  their licensing metadata is recorded in `REUSE.toml`.
<!-- raf:tested-by rust_agentic_foundations::test_crate::self_census::repository_census_is_clean_and_duplicate_growth_is_refused -->

- These gates judge tracked repository policy, not arbitrary documents outside
  the tracked-file oracle. Non-regular files and symlinks are refused before
  their bytes can stand for ordinary tracked text.
<!-- raf:tested-by raf_docs_contract::test_crate::docs_contract::refuses_non_regular_files_instead_of_reading_them,raf_docs_contract::test_crate::docs_contract::rejects_a_tracked_symlink_that_nothing_links_to -->
- Text scanning treats a NUL byte as binary and decodes other bytes for the
  repository reference rules. A non-UTF-8 text file therefore cannot hide a
  forbidden reference merely by using a different character encoding.
<!-- raf:tested-by rust_agentic_foundations::test_crate::repo_gates::issue_refs_flags_a_token_in_a_latin_1_file,rust_agentic_foundations::test_crate::repo_gates::issue_refs_treats_only_a_nul_byte_as_binary,rust_agentic_foundations::test_crate::repo_gates::issue_refs_skips_a_nul_containing_file_holding_a_token -->

## Explanation

These maintainer-controlled jobs qualify RAF itself; they do not grant RAF
authority to execute an inspected consumer. The document contract and the repository
gates check most of what a change to documents can break, so hosted CI runs them for
such a change. The commit hook also scans the text and the links. A few other tests
read a document, and the local merge gate runs them for every change.

The dev profile of the root manifest optimizes the PurRDF packages that the document
and report tests use, with debug assertions and overflow checks on. The parser and the
workspace crates stay unoptimized there. The nesting tests of the source index measure
the stack of a debug build, and an optimized parser would use less of it than a
consumer's debug build does.

Workplan has three exhaustive partitions of its enabled Cargo test targets.
Source has two. Each partition uses explicit target
selectors. Library doctests and normal example compilation run on the second
partition. The archive preparation helper runs as an explicit build step for
the Census jobs. Unsupported target kinds
and missing test decisions fail rather than drop a target. Other packages retain
the ordinary package suite. The CLI coverage test checks this repository once
for code and once for tests. Package-name spelling and command-entry parity run
on a small fixture rather than multiplying those full-repository loads.

The required local full gate runs all five optimized Address Sanitizer targets
with their committed corpora, debug assertions, overflow checks and bounded
mutations. Hosted checks establish harness compilation, compiler-floor support,
lint and dependency policy. They do not produce sanitizer execution receipts.
Ordinary Source tests replay the parsing corpus and workspace seeds; other fuzz
paths retain their runtime coverage through the required local gate. These
ordinary regressions are not equivalent to complete fuzz or sanitizer coverage.
Avoiding a second cold instrumented build and mutation campaign bounds the
recurring hosted cost. Instrumented local builds use sixteen code generation units.

Repository-only guarantees have a distinct owner because they concern the
checked-in RAF system rather than the public behavior of a single library.
Keeping their actual tests bound makes their source part of the complete
coverage account without assigning unrelated policy to a feature capability.

## Verification

The self-Census test requires a nonempty actual repository census and checks
both declared root families. A controlled valid fixture passes, while a second
equivalent function creates duplicate growth through the same production gate
and debt rules. Neither fixture writes debt. The missing-document inventory
case preserves distinct capability and change-record refusals.
<!-- raf:tested-by rust_agentic_foundations::test_crate::self_census::repository_census_is_clean_and_duplicate_growth_is_refused,raf_docs_contract::test_crate::docs_contract::inventory_rejects_missing_capability_and_change_documents -->

The bound tests contain accepted neighbors and precise refusals for inventory,
file kinds, profile loading, links, generated blocks, licences, versions,
manifest inheritance, dependency aliases, source rules and current assessments.
The runnable example uses the same Gate API as the repository test; it performs
no separate interpretation of the documents or source index.

<!-- raf:generated:verification-matrix -->
| Item | Kind | Section |
| --- | --- | --- |
| `cargo_raf_workplan::test_crate::verify::verify_prints_static_results_without_git_or_consumer_execution` | test | [Contract](#contract) |
| `raf_census::test_crate::reference_scan::absent_mismatching_and_oversized_registry_archives_refuse` | test | [Contract](#contract) |
| `raf_docs_contract::example_crate::repository_static_documents` | example target | [Contract](#contract) |
| `raf_docs_contract::test_crate::docs_contract::a_block_that_differs_by_one_line_is_reported` | test | [Contract](#contract) |
| `raf_docs_contract::test_crate::docs_contract::a_delivered_capability_holds_a_verification_matrix` | test | [Verification](#verification) |
| `raf_docs_contract::test_crate::docs_contract::a_tilde_fenced_usage_block_is_accepted_and_an_unclosed_block_is_refused` | test | [Verification](#verification) |
| `raf_docs_contract::test_crate::docs_contract::an_open_capability_may_be_listed_by_a_record_named_after_another` | test | [Verification](#verification) |
| `raf_docs_contract::test_crate::docs_contract::doctest_comparison_fixtures` | test | [Verification](#verification) |
| `raf_docs_contract::test_crate::docs_contract::inventory_accepts_a_matching_tree` | test | [Contract](#contract) |
| `raf_docs_contract::test_crate::docs_contract::inventory_refuses_a_record_id_of_no_record_type` | test | [Verification](#verification) |
| `raf_docs_contract::test_crate::docs_contract::inventory_rejects_a_capability_listed_twice_even_when_the_record_lists_it_twice` | test | [Verification](#verification) |
| `raf_docs_contract::test_crate::docs_contract::inventory_rejects_a_change_record_that_lists_other_capabilities` | test | [Contract](#contract) |
| `raf_docs_contract::test_crate::docs_contract::inventory_rejects_a_document_the_table_does_not_list` | test | [Contract](#contract) |
| `raf_docs_contract::test_crate::docs_contract::inventory_rejects_a_missing_or_unlisted_record` | test | [Verification](#verification) |
| `raf_docs_contract::test_crate::docs_contract::inventory_rejects_a_state_change` | test | [Contract](#contract) |
| `raf_docs_contract::test_crate::docs_contract::inventory_rejects_an_id_change` | test | [Verification](#verification) |
| `raf_docs_contract::test_crate::docs_contract::inventory_rejects_an_index_the_table_does_not_list` | test | [Verification](#verification) |
| `raf_docs_contract::test_crate::docs_contract::inventory_rejects_missing_architecture_and_index_documents` | test | [Verification](#verification) |
| `raf_docs_contract::test_crate::docs_contract::inventory_rejects_missing_capability_and_change_documents` | test | [Verification](#verification) |
| `raf_docs_contract::test_crate::docs_contract::inventory_table_has_the_documented_shape` | test | [Verification](#verification) |
| `raf_docs_contract::test_crate::docs_contract::refuses_a_file_swapped_in_after_inspection` | test | [Verification](#verification) |
| `raf_docs_contract::test_crate::docs_contract::refuses_non_regular_files_instead_of_reading_them` | test | [Constraints](#constraints) |
| `raf_docs_contract::test_crate::docs_contract::rejects_a_tracked_symlink_that_nothing_links_to` | test | [Constraints](#constraints) |
| `raf_docs_contract::test_crate::docs_contract::rejects_a_typed_document_outside_the_document_directories` | test | [Verification](#verification) |
| `raf_docs_contract::test_crate::docs_contract::rejects_non_markdown_file_in_a_document_directory` | test | [Verification](#verification) |
| `raf_docs_contract::test_crate::docs_contract::repository_documents_satisfy_the_profile` | test | [Contract](#contract) |
| `raf_docs_contract::test_crate::docs_contract::repository_static_documents` | test | [Contract](#contract) |
| `raf_docs_contract::test_crate::docs_contract::repository_workplan_is_clean_and_assessed` | test | [Contract](#contract), [Examples](#examples) |
| `raf_docs_contract::test_crate::docs_contract::the_checker_accepts_a_valid_checkout` | test | [Verification](#verification) |
| `raf_docs_contract::test_crate::docs_contract::the_checker_judges_links_against_the_tracked_paths_and_symlinks` | test | [Contract](#contract) |
| `raf_docs_contract::test_crate::docs_contract::the_checker_judges_markdown_outside_the_document_directories` | test | [Verification](#verification) |
| `raf_docs_contract::test_crate::docs_contract::the_checker_judges_the_documents_through_the_model` | test | [Verification](#verification) |
| `raf_docs_contract::test_crate::docs_contract::usage_and_examples_blocks_are_the_crate_doctests` | test | [Contract](#contract) |
| `raf_workplan::test_crate::history::a_fixture_commit_obeys_an_installed_hook_and_the_successful_neighbor` | test | [Verification](#verification) |
| `rust_agentic_foundations::example_crate::msrv_dependency_audit` | example target | [Contract](#contract) |
| `rust_agentic_foundations::example_crate::prepare_census_archives` | example target | [Verification](#verification) |
| `rust_agentic_foundations::example_crate::release_files` | example target | [Contract](#contract) |
| `rust_agentic_foundations::example_crate::repository_gate` | example target | [Usage](#usage) |
| `rust_agentic_foundations::test_crate::gate_steps::a_base_that_is_missing_or_unrelated_stops_the_gate` | test | [Contract](#contract) |
| `rust_agentic_foundations::test_crate::gate_steps::a_file_that_a_fuzz_target_compiles_in_starts_the_fuzz_run` | test | [Contract](#contract) |
| `rust_agentic_foundations::test_crate::gate_steps::a_long_step_is_left_out_only_when_it_reads_none_of_the_changed_paths` | test | [Contract](#contract) |
| `rust_agentic_foundations::test_crate::gate_steps::only_the_named_documents_leave_out_the_code_jobs` | test | [Contract](#contract) |
| `rust_agentic_foundations::test_crate::gate_steps::the_fuzz_harness_builds_no_crate_that_the_rule_leaves_out` | test | [Contract](#contract) |
| `rust_agentic_foundations::test_crate::gate_steps::the_rule_names_what_each_step_does_not_read` | test | [Contract](#contract) |
| `rust_agentic_foundations::test_crate::pre_push::a_gate_record_that_does_not_show_this_pass_leaves_the_check_in_place` | test | [Contract](#contract) |
| `rust_agentic_foundations::test_crate::pre_push::a_metadata_local_name_pushed_to_a_branch_is_checked` | test | [Contract](#contract) |
| `rust_agentic_foundations::test_crate::pre_push::a_mixed_push_checks_only_the_branch_in_either_order` | test | [Contract](#contract) |
| `rust_agentic_foundations::test_crate::pre_push::a_tree_that_passed_the_merge_gate_is_not_checked_again` | test | [Contract](#contract) |
| `rust_agentic_foundations::test_crate::pre_push::an_empty_push_checks_nothing` | test | [Contract](#contract) |
| `rust_agentic_foundations::test_crate::pre_push::an_object_name_that_is_not_hexadecimal_is_refused_before_any_check` | test | [Contract](#contract) |
| `rust_agentic_foundations::test_crate::pre_push::branch_tag_and_look_alike_destinations_reach_the_gate` | test | [Contract](#contract) |
| `rust_agentic_foundations::test_crate::pre_push::metadata_and_deletion_destinations_are_skipped` | test | [Contract](#contract) |
| `rust_agentic_foundations::test_crate::release_files::a_release_is_exactly_one_file_for_each_public_package_at_one_version` | test | [Contract](#contract) |
| `rust_agentic_foundations::test_crate::release_files::an_upload_continues_with_the_missing_packages_and_stops_at_other_bytes_or_a_yanked_version` | test | [Contract](#contract) |
| `rust_agentic_foundations::test_crate::release_files::only_the_attested_archive_gets_a_publish_token` | test | [Contract](#contract) |
| `rust_agentic_foundations::test_crate::repo_gates::ci::every_workflow_job_has_an_explicit_execution_budget` | test | [Contract](#contract), [Examples](#examples), [Constraints](#constraints) |
| `rust_agentic_foundations::test_crate::repo_gates::citation_accepts_matching_versions` | test | [Contract](#contract) |
| `rust_agentic_foundations::test_crate::repo_gates::citation_rejects_a_manifest_bump_without_a_matching_citation` | test | [Contract](#contract) |
| `rust_agentic_foundations::test_crate::repo_gates::citation_rejects_a_missing_version` | test | [Verification](#verification) |
| `rust_agentic_foundations::test_crate::repo_gates::citation_rejects_a_version_bump_without_a_matching_manifest` | test | [Verification](#verification) |
| `rust_agentic_foundations::test_crate::repo_gates::citation_version_matches_the_workspace` | test | [Verification](#verification) |
| `rust_agentic_foundations::test_crate::repo_gates::deny_accepts_the_root_configuration_plus_the_one_exception` | test | [Verification](#verification) |
| `rust_agentic_foundations::test_crate::repo_gates::deny_fuzz_configuration_is_the_root_configuration_plus_one_exception` | test | [Verification](#verification) |
| `rust_agentic_foundations::test_crate::repo_gates::deny_rejects_a_dropped_root_exception` | test | [Verification](#verification) |
| `rust_agentic_foundations::test_crate::repo_gates::deny_rejects_a_missing_or_widened_or_repeated_exception` | test | [Contract](#contract) |
| `rust_agentic_foundations::test_crate::repo_gates::deny_rejects_a_shared_section_that_differs` | test | [Verification](#verification) |
| `rust_agentic_foundations::test_crate::repo_gates::dependencies::rdf_dependency_refusal_covers_aliases_targets_workspace_and_every_dependency_class` | test | [Contract](#contract) |
| `rust_agentic_foundations::test_crate::repo_gates::dependencies::rdf_dependency_scan_refuses_malformed_manifests_instead_of_skipping_them` | test | [Contract](#contract) |
| `rust_agentic_foundations::test_crate::repo_gates::dependencies::rdf_first_party_manifests_have_no_json_result_dependency` | test | [Verification](#verification) |
| `rust_agentic_foundations::test_crate::repo_gates::issue_refs_flags_a_token_in_a_latin_1_file` | test | [Constraints](#constraints) |
| `rust_agentic_foundations::test_crate::repo_gates::issue_refs_rejects_a_change_number` | test | [Verification](#verification) |
| `rust_agentic_foundations::test_crate::repo_gates::issue_refs_rejects_a_colon_prefixed_number` | test | [Verification](#verification) |
| `rust_agentic_foundations::test_crate::repo_gates::issue_refs_rejects_a_github_style_number` | test | [Verification](#verification) |
| `rust_agentic_foundations::test_crate::repo_gates::issue_refs_rejects_a_hash_number_after_a_space` | test | [Verification](#verification) |
| `rust_agentic_foundations::test_crate::repo_gates::issue_refs_rejects_a_hash_number_after_a_word_character` | test | [Verification](#verification) |
| `rust_agentic_foundations::test_crate::repo_gates::issue_refs_rejects_a_parenthesised_hash_number` | test | [Verification](#verification) |
| `rust_agentic_foundations::test_crate::repo_gates::issue_refs_rejects_a_plan_possessive` | test | [Verification](#verification) |
| `rust_agentic_foundations::test_crate::repo_gates::issue_refs_rejects_a_pull_request_label` | test | [Verification](#verification) |
| `rust_agentic_foundations::test_crate::repo_gates::issue_refs_rejects_a_pull_url` | test | [Verification](#verification) |
| `rust_agentic_foundations::test_crate::repo_gates::issue_refs_rejects_a_task_number` | test | [Verification](#verification) |
| `rust_agentic_foundations::test_crate::repo_gates::issue_refs_rejects_an_acceptance_label` | test | [Verification](#verification) |
| `rust_agentic_foundations::test_crate::repo_gates::issue_refs_rejects_an_all_digit_css_colour` | test | [Verification](#verification) |
| `rust_agentic_foundations::test_crate::repo_gates::issue_refs_rejects_an_issue_url` | test | [Verification](#verification) |
| `rust_agentic_foundations::test_crate::repo_gates::issue_refs_rejects_per_the_plan` | test | [Verification](#verification) |
| `rust_agentic_foundations::test_crate::repo_gates::issue_refs_rejects_the_word_issue_with_a_number` | test | [Verification](#verification) |
| `rust_agentic_foundations::test_crate::repo_gates::issue_refs_rejects_the_words_pull_request_with_a_number` | test | [Verification](#verification) |
| `rust_agentic_foundations::test_crate::repo_gates::issue_refs_rejects_this_branch` | test | [Verification](#verification) |
| `rust_agentic_foundations::test_crate::repo_gates::issue_refs_rejects_this_issue` | test | [Verification](#verification) |
| `rust_agentic_foundations::test_crate::repo_gates::issue_refs_reports_every_hit_as_file_and_line` | test | [Contract](#contract) |
| `rust_agentic_foundations::test_crate::repo_gates::issue_refs_scans_text_files_and_skips_binary_ones` | test | [Verification](#verification) |
| `rust_agentic_foundations::test_crate::repo_gates::issue_refs_skips_a_nul_containing_file_holding_a_token` | test | [Constraints](#constraints) |
| `rust_agentic_foundations::test_crate::repo_gates::issue_refs_spares_a_hex_colour_with_letters` | test | [Verification](#verification) |
| `rust_agentic_foundations::test_crate::repo_gates::issue_refs_spares_a_quoted_three_digit_colour` | test | [Verification](#verification) |
| `rust_agentic_foundations::test_crate::repo_gates::issue_refs_spares_a_six_digit_colour` | test | [Verification](#verification) |
| `rust_agentic_foundations::test_crate::repo_gates::issue_refs_spares_an_xml_character_reference` | test | [Verification](#verification) |
| `rust_agentic_foundations::test_crate::repo_gates::issue_refs_spares_near_miss_prose` | test | [Contract](#contract) |
| `rust_agentic_foundations::test_crate::repo_gates::issue_refs_tracked_files_are_clean` | test | [Verification](#verification) |
| `rust_agentic_foundations::test_crate::repo_gates::issue_refs_treats_only_a_nul_byte_as_binary` | test | [Constraints](#constraints) |
| `rust_agentic_foundations::test_crate::repo_gates::licenses_accepts_a_matching_fingerprint` | test | [Verification](#verification) |
| `rust_agentic_foundations::test_crate::repo_gates::licenses_accepts_bytes_that_hash_to_the_pin` | test | [Contract](#contract) |
| `rust_agentic_foundations::test_crate::repo_gates::licenses_mulan_texts_match_the_pinned_digest` | test | [Verification](#verification) |
| `rust_agentic_foundations::test_crate::repo_gates::licenses_rejects_a_fingerprint_mismatch` | test | [Verification](#verification) |
| `rust_agentic_foundations::test_crate::repo_gates::licenses_rejects_a_record_without_a_fingerprint_line` | test | [Contract](#contract) |
| `rust_agentic_foundations::test_crate::repo_gates::licenses_rejects_an_altered_mulan_text` | test | [Contract](#contract) |
| `rust_agentic_foundations::test_crate::repo_gates::licenses_require_a_canonical_fingerprint_with_non_hex_boundaries` | test | [Verification](#verification) |
| `rust_agentic_foundations::test_crate::repo_gates::licenses_sha256_matches_known_vectors` | test | [Verification](#verification) |
| `rust_agentic_foundations::test_crate::repo_gates::licenses_zh_hans_matches_the_recorded_fingerprint` | test | [Verification](#verification) |
| `rust_agentic_foundations::test_crate::repo_gates::lints_accepts_equal_tables_whatever_the_comments` | test | [Verification](#verification) |
| `rust_agentic_foundations::test_crate::repo_gates::lints_every_workspace_manifest_inherits_the_workspace_lints` | test | [Contract](#contract) |
| `rust_agentic_foundations::test_crate::repo_gates::lints_fuzz_workspace_tables_equal_the_root_tables` | test | [Verification](#verification) |
| `rust_agentic_foundations::test_crate::repo_gates::lints_reads_single_and_multi_line_member_lists` | test | [Verification](#verification) |
| `rust_agentic_foundations::test_crate::repo_gates::lints_reads_the_level_of_a_lint_and_sees_a_weakened_one` | test | [Verification](#verification) |
| `rust_agentic_foundations::test_crate::repo_gates::lints_rejects_a_member_manifest_that_does_not_inherit` | test | [Verification](#verification) |
| `rust_agentic_foundations::test_crate::repo_gates::lints_rejects_a_root_without_lint_tables` | test | [Verification](#verification) |
| `rust_agentic_foundations::test_crate::repo_gates::lints_rejects_a_weakened_level_in_the_fuzz_tables` | test | [Contract](#contract) |
| `rust_agentic_foundations::test_crate::repo_gates::lints_rejects_an_added_or_removed_lint_in_the_fuzz_tables` | test | [Verification](#verification) |
| `rust_agentic_foundations::test_crate::repo_gates::lints_the_root_denies_missing_docs_unsafe_code_and_unreachable_pub` | test | [Verification](#verification) |
| `rust_agentic_foundations::test_crate::repo_gates::python::python_extensions_are_refused_even_for_empty_or_binary_files` | test | [Contract](#contract) |
| `rust_agentic_foundations::test_crate::repo_gates::python::python_mentions_and_similar_names_are_allowed` | test | [Contract](#contract) |
| `rust_agentic_foundations::test_crate::repo_gates::python::python_shebangs_are_refused_without_a_python_extension` | test | [Contract](#contract) |
| `rust_agentic_foundations::test_crate::repo_gates::python::python_tracked_files_are_forbidden` | test | [Contract](#contract) |
| `rust_agentic_foundations::test_crate::repo_gates::runtime::a_fixture_dependency_is_refused_outside_dev_dependencies_beside_the_accepted_forms` | test | [Contract](#contract) |
| `rust_agentic_foundations::test_crate::repo_gates::runtime::no_shipped_crate_depends_on_the_fixture_crate_outside_its_dev_dependencies` | test | [Contract](#contract) |
| `rust_agentic_foundations::test_crate::repo_gates::runtime::runtime_analysis_libraries_have_no_process_authority` | test | [Contract](#contract) |
| `rust_agentic_foundations::test_crate::repo_gates::runtime::runtime_refuses_launches_aliases_and_hidden_macro_paths` | test | [Contract](#contract) |
| `rust_agentic_foundations::test_crate::repo_gates::time_in_crates_exempts_the_clock_file_but_not_its_neighbour` | test | [Verification](#verification) |
| `rust_agentic_foundations::test_crate::repo_gates::time_in_crates_exempts_the_gate_file_but_not_its_neighbours` | test | [Verification](#verification) |
| `rust_agentic_foundations::test_crate::repo_gates::time_in_crates_exempts_the_paths_outside_every_rule` | test | [Verification](#verification) |
| `rust_agentic_foundations::test_crate::repo_gates::time_in_crates_judges_a_crate_added_under_the_crates_directory` | test | [Contract](#contract) |
| `rust_agentic_foundations::test_crate::repo_gates::time_in_crates_lets_the_runner_name_durations_and_limits` | test | [Verification](#verification) |
| `rust_agentic_foundations::test_crate::repo_gates::time_in_crates_passes_the_clean_neighbour` | test | [Contract](#contract) |
| `rust_agentic_foundations::test_crate::repo_gates::time_in_crates_rejects_a_planted_clock_reading_with_file_and_line` | test | [Verification](#verification) |
| `rust_agentic_foundations::test_crate::repo_gates::time_in_crates_rejects_a_planted_reading_in_every_ruled_directory` | test | [Verification](#verification) |
| `rust_agentic_foundations::test_crate::repo_gates::time_in_crates_rejects_each_crate_spelling_in_every_other_directory` | test | [Verification](#verification) |
| `rust_agentic_foundations::test_crate::repo_gates::time_in_crates_rejects_each_source_spelling_in_the_library_and_the_tests` | test | [Contract](#contract) |
| `rust_agentic_foundations::test_crate::repo_gates::time_in_crates_tracked_files_name_no_clock` | test | [Verification](#verification) |
| `rust_agentic_foundations::test_crate::self_census::a_competing_implementation_of_provider_functionality_fails_the_repository_gate` | test | [Contract](#contract) |
| `rust_agentic_foundations::test_crate::self_census::a_decorative_provider_call_cannot_stand_in_for_the_delegation` | test | [Contract](#contract) |
| `rust_agentic_foundations::test_crate::self_census::repository_census_is_clean_and_duplicate_growth_is_refused` | test | [Contract](#contract), [Constraints](#constraints) |
| `rust_agentic_foundations::tests::an_explicit_gate_root_is_used_without_falling_back` | test | [Contract](#contract) |
| `rust_agentic_foundations::tests::the_absent_gate_root_uses_the_manifest_directory` | test | [Contract](#contract) |
<!-- raf:generated:end -->

<!-- raf:generated:relationships -->
| Relation | Capability |
| --- | --- |
| Depends on | [census-debt-ratchet](./census-debt-ratchet.md) |
| Depends on | [source-index](./source-index.md) |
| Depends on | [workplan-document-model](./workplan-document-model.md) |
| Depends on | [workplan-strict](./workplan-strict.md) |
<!-- raf:generated:end -->
