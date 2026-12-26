---
# SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
# SPDX-License-Identifier: CC-BY-4.0
type: Capability
id: cap:census-normal-form
title: "Census normal form, fingerprints and grouping"
description: "How the RAF census normalises function bodies, fingerprints them with BLAKE3 and groups the duplicates."
state: delivered
bindings:
  code:
    - raf_census::report::vocab
    - raf_census::REPORT_FORM
    - raf_census::ReportError
    - raf_census::Baseline
    - raf_census::Baseline::from_turtle
    - raf_census::Baseline::to_turtle
    - raf_census::Baseline::from_ntriples
    - raf_census::Baseline::to_ntriples
    - raf_census::BaselineGroup
    - raf_census::Census
    - raf_census::Census::baseline
    - raf_census::Census::body_groups
    - raf_census::Census::file
    - raf_census::Census::files
    - raf_census::Census::groups
    - raf_census::Census::hex_tables
    - raf_census::Census::index
    - raf_census::Census::load
    - raf_census::Census::unexpanded
    - raf_census::Census::unexpanded_target
    - raf_census::Census::unexpanded_package
    - raf_census::Census::match_jobs
    - raf_census::Census::options
    - raf_census::Census::shared_constants
    - raf_census::Census::shim_groups
    - raf_census::Census::unit
    - raf_census::Census::units
    - raf_census::Census::units_of
    - raf_census::CensusOptions
    - raf_census::CensusOptions::max_file_bytes
    - raf_census::CensusOptions::min_tokens
    - raf_census::GroupingScope
    - raf_census::GroupingScope::exclude_test_items
    - raf_census::GroupingScope::exclude_dir
    - raf_census::GroupingScope::excludes_test_items
    - raf_census::GroupingScope::excluded_dirs
    - raf_census::GroupingScope::is_complete
    - raf_census::ConstantRow
    - raf_census::DEFAULT_MAX_FILE_BYTES
    - raf_census::DEFAULT_MIN_TOKENS
    - raf_census::Divergence
    - raf_census::ENCODING
    - raf_census::Error
    - raf_census::FileCtx
    - raf_census::Fingerprint
    - raf_census::Fingerprint::abbreviated
    - raf_census::Fingerprint::body
    - raf_census::Fingerprint::kind
    - raf_census::Fingerprint::shim
    - raf_census::Form
    - raf_census::Form::is_empty
    - raf_census::Form::len
    - raf_census::Form::texts
    - raf_census::Form::tokens
    - raf_census::Group
    - raf_census::Group::member_symbols
    - raf_census::GroupKind
    - raf_census::HexTable
    - raf_census::Index
    - raf_census::Index::query
    - raf_census::Query
    - raf_census::QueryReport
    - raf_census::QueryReport::graph
    - raf_census::QueryReport::to_turtle
    - raf_census::QueryReport::from_turtle
    - raf_census::QueryReport::to_ntriples
    - raf_census::QueryReport::from_ntriples
    - raf_census::Index::from_turtle
    - raf_census::Index::to_turtle
    - raf_census::Index::from_ntriples
    - raf_census::Index::to_ntriples
    - raf_census::IndexGroup
    - raf_census::IndexUnit
    - raf_census::Job
    - raf_census::Job::entry_points
    - raf_census::Job::forbidding
    - raf_census::Job::new
    - raf_census::Job::variants
    - raf_census::JobForbidden
    - raf_census::JobFinding
    - raf_census::JobMatch
    - raf_census::JobReport
    - raf_census::JobRow
    - raf_census::LITERAL_TIER
    - raf_census::Level
    - raf_census::Level::ALL
    - raf_census::Level::id
    - raf_census::MAX_NESTING
    - raf_census::MIN_SHIM_TOKENS
    - raf_census::MatchClass
    - raf_census::MatchRow
    - raf_census::Member
    - raf_census::MemberRow
    - raf_census::NORMAL_FORM
    - raf_census::Normalizer
    - raf_census::Normalizer::explain
    - raf_census::Normalizer::new
    - raf_census::Normalizer::print
    - raf_census::Normalizer::tower
    - raf_census::PASSES
    - raf_census::ParseFingerprintError
    - raf_census::Print
    - raf_census::RuleId
    - raf_census::RuleId::as_str
    - raf_census::RuleId::new
    - raf_census::SHIM_MAX_TOKENS
    - raf_census::SharedConstant
    - raf_census::Slice
    - raf_census::Slice::new
    - raf_census::Slice::params
    - raf_census::StringKind
    - raf_census::StringLiteral
    - raf_census::TableKind
    - raf_census::TableKind::name
    - raf_census::TableRow
    - raf_census::Token
    - raf_census::TokenDiff
    - raf_census::Tower
    - raf_census::Tower::calls_through_self
    - raf_census::Tower::literal_values
    - raf_census::Tower::form
    - raf_census::Tower::new
    - raf_census::Tower::print
    - raf_census::Tower::shim_candidate
    - raf_census::Tower::value_tokens
    - raf_census::Unit
    - raf_census::UnitKind
    - raf_census::VALUE_ADAPTERS
    - raf_census::WEAK_KEYWORDS
    - raf_census::check_normal_form
    - raf_census::manifest
    - raf_census::report
    - raf_source_fuzz::bin_crate::census_normalize::exercise
    - raf_source_fuzz::bin_crate::census_report_read::exercise
  tests:
    - raf_census::test_crate::ledger_evidence::resealing_an_unedited_ledger_returns_its_own_canonical_text
    - raf_census::test_crate::ledger_evidence::a_corrected_row_is_stale_until_resealed_and_then_reads_back
    - raf_census::test_crate::ledger_evidence::an_added_row_is_sealed_into_the_ledger
    - raf_census::test_crate::ledger_evidence::a_removed_row_is_sealed_out_of_the_ledger
    - raf_census::test_crate::ledger_evidence::a_refused_row_refuses_the_reseal_and_names_its_predicate_and_row
    - cargo_raf_census::test_crate::delivery::reseal::in_place_replaces_an_edited_ledger_with_one_the_ledger_reader_accepts
    - cargo_raf_census::test_crate::delivery::reseal::in_place_refuses_an_emptied_required_field_and_leaves_the_ledger_byte_identical
    - cargo_raf_census::test_crate::delivery::reseal::in_place_refuses_a_leftover_temporary_file_and_names_its_remedy
    - cargo_raf_census::test_crate::delivery::reseal::in_place_keeps_the_ledger_permissions
    - cargo_raf_census::test_crate::delivery::reseal::in_place_refuses_a_symbolic_link_and_leaves_its_target_unchanged
    - cargo_raf_census::test_crate::delivery::reseal::out_refuses_an_n_triples_destination_and_an_existing_file_and_writes_a_new_turtle_one
    - cargo_raf_census::command::tests::replace_ledger_refuses_a_ledger_changed_after_reseal_read_it_and_removes_its_staged_file
    - cargo_raf_census::command::tests::replace_ledger_refuses_a_ledger_it_cannot_read_again_and_removes_its_staged_file
    - cargo_raf_census::command::tests::a_refusal_whose_staged_file_stays_behind_reports_both
    - raf_census::census::tests::unexpanded_inventory_retains_only_selected_packages_and_stays_separate_from_units
    - raf_census::test_crate::migration_legacy::ambiguous_aliases_bad_layouts_and_wrong_report_inputs_refuse_without_partial_success
    - raf_census::error::tests::each_variant_renders_its_facts
    - raf_census::error::tests::an_options_error_has_no_nested_source
    - raf_census::group::tests::digest_suffixes_are_distinct_group_keys
    - raf_census::group::tests::members_order_by_symbol_then_file_then_line
    - raf_census::normalize::literal::tests::an_integer_beyond_u128_is_still_an_int
    - raf_census::normalize::literal::tests::binary_and_octal_native_values_keep_exact_width_and_syntax_neighbors
    - raf_census::normalize::literal::tests::each_literal_kind_has_its_name
    - raf_census::normalize::literal::tests::floats_and_strings_are_not_integers
    - raf_census::normalize::literal::tests::spellings_of_one_value_respell_alike
    - raf_census::options::tests::defaults_are_twenty_tokens_and_eight_mebibytes
    - raf_census::options::tests::excluded_directories_are_plain_names_matched_only_above_the_file
    - raf_census::test_crate::grouping_scope::the_complete_scope_groups_every_copy_and_keeps_its_reports_unchanged
    - raf_census::test_crate::grouping_scope::excluding_test_items_drops_library_test_code_and_keeps_test_targets
    - raf_census::test_crate::grouping_scope::excluding_a_directory_drops_only_library_files_under_it
    - raf_census::test_crate::grouping_scope::a_unit_with_any_kept_reach_still_groups_and_test_only_forwarders_leave_shim_groups
    - raf_census::options::tests::max_file_bytes_is_set
    - raf_census::options::tests::zero_min_tokens_is_refused_and_one_is_accepted
    - raf_census::report::mint::tests::fragments_are_ascii_and_percent_encode_reserved_bytes
    - raf_census::report::read::tests::the_graph_of_each_example_is_its_pinned_triple_set
    - raf_census::report::shape::tests::every_required_shape_property_has_a_missing_and_unknown_neighbor
    - raf_census::report::mint::tests::fragments_are_injective_over_their_separators
    - raf_census::test_crate::forms::a_fingerprint_displays_and_parses_back
    - raf_census::test_crate::forms::a_fingerprint_refuses_every_malformed_spelling
    - raf_census::test_crate::forms::a_fixture_named_for_a_size_has_that_many_value_tokens
    - raf_census::test_crate::forms::a_shim_candidate_keeps_its_body_print_and_the_shim_print_differs_by_callee
    - raf_census::test_crate::forms::an_unlexable_slice_is_a_source_error_with_a_valid_neighbour
    - raf_census::test_crate::forms::copies_with_reordered_parameters_share_a_body_print_and_forwarders_keep_their_order
    - raf_census::test_crate::forms::every_threshold_counts_the_value_form
    - raf_census::test_crate::forms::below_the_tier_the_final_sequence_keeps_literals_and_above_it_abstracts_them
    - raf_census::test_crate::forms::every_registered_pair_compares_as_registered
    - raf_census::test_crate::forms::explain_reports_reordered_parameters_as_equal_from_the_literal_tier
    - raf_census::test_crate::forms::explain_names_the_levels_and_the_first_differing_token_with_its_line
    - raf_census::test_crate::forms::fingerprints_sort_by_kind_then_value
    - raf_census::test_crate::forms::nesting_at_the_budget_lexes_and_one_deeper_is_refused
    - raf_census::test_crate::forms::parameters_and_locals_are_numbered_together_by_first_appearance
    - raf_census::test_crate::forms::self_is_not_a_parameter_and_a_field_named_like_one_is_kept
    - raf_census::test_crate::forms::shim_forms_exist_for_six_to_twenty_nine_tokens
    - raf_census::test_crate::forms::the_body_print_needs_min_tokens
    - raf_census::test_crate::forms::human_abbreviations_do_not_replace_complete_identity
    - raf_census::test_crate::forms::fingerprint_refusals_escape_untrusted_controls_beside_valid_names
    - raf_census::test_crate::forms::self_callee_query_distinguishes_generic_types_from_calls
    - raf_census::test_crate::forms::literal_value_introspection_selects_the_production_default
    - raf_census::test_crate::forms::the_digest_is_blake3_of_length_prefixed_tokens
    - raf_census::test_crate::forms::the_literal_tier_boundary_is_thirty_value_tokens
    - raf_census::test_crate::forms::the_tower_is_monotone_over_every_registry_pair
    - raf_census::test_crate::forms::the_value_adapters_are_the_eleven_of_the_page
    - raf_census::test_crate::forms::the_value_form_keeps_binary_operators_and_drops_borrows
    - raf_census::test_crate::golden::every_fixture_fingerprint_is_pinned
    - raf_census::test_crate::golden::the_manifest_is_pinned
    - raf_census::test_crate::golden::the_pin_check_names_an_unpinned_orphan_moved_and_duplicated_entry
    - raf_census::test_crate::golden::the_pinned_version_is_the_implemented_one
    - raf_census::test_crate::groups::a_constant_in_one_package_is_not_shared
    - raf_census::test_crate::groups::a_block_after_a_constant_in_a_head_is_a_block_and_its_locals_are_renamed
    - raf_census::test_crate::groups::a_forwarder_at_min_tokens_joins_a_shim_group_and_never_a_body_group
    - raf_census::test_crate::groups::a_function_holding_a_table_is_reported_by_its_symbol
    - raf_census::test_crate::groups::a_job_classifies_home_entry_point_variant_and_copies
    - raf_census::test_crate::groups::a_job_that_matches_nothing_has_an_empty_list
    - raf_census::test_crate::groups::a_real_struct_literal_keeps_its_field_names
    - raf_census::test_crate::groups::a_shim_id_matches_the_units_that_group_under_it_and_not_the_excluded_ones
    - raf_census::test_crate::groups::bodies_that_apply_different_functions_share_no_group_but_renamed_locals_do
    - raf_census::test_crate::groups::bodies_that_read_different_lowercase_statics_share_no_group
    - raf_census::test_crate::groups::bodies_under_min_tokens_never_group
    - raf_census::test_crate::groups::constants_above_ffff_in_two_packages_are_shared
    - raf_census::test_crate::groups::copies_that_differ_by_erased_noise_group_across_the_literal_tier
    - raf_census::test_crate::groups::copies_that_reorder_their_parameters_share_a_body_group
    - raf_census::test_crate::groups::every_form_of_a_hex_table_is_reported_in_both_cases
    - raf_census::test_crate::groups::forwarders_keep_their_argument_order_in_the_shim_key
    - raf_census::test_crate::groups::groups_of_one_are_dropped_and_members_follow_symbol_order
    - raf_census::test_crate::groups::groups_order_by_count_then_tokens_then_fingerprint
    - raf_census::test_crate::groups::jobs_match_shim_and_table_fingerprints
    - raf_census::test_crate::groups::near_misses_of_a_hex_table_are_not_reported
    - raf_census::test_crate::groups::shared_constants_run_by_value_ascending
    - raf_census::test_crate::groups::shim_groups_use_the_shim_key_and_skip_trait_impls_and_self_forwarders
    - raf_census::test_crate::page::the_shape_table_is_the_reader_shape
    - raf_census::test_crate::page::the_page_names_every_pass_level_and_the_encoding
    - raf_census::test_crate::page::the_page_states_the_closed_shape_of_every_report
    - raf_census::test_crate::page::the_page_names_every_threshold_with_its_value
    - raf_census::test_crate::page::the_page_names_every_value_adapter_and_weak_keyword
    - raf_census::test_crate::page::the_page_states_that_every_threshold_counts_the_value_form
    - raf_census::test_crate::page::the_page_states_the_renaming_and_numbering_rules
    - raf_census::test_crate::reports::a_shared_constant_is_an_integer
    - raf_census::test_crate::reports::an_absolute_directory_reports_the_same_as_the_relative_spelling
    - raf_census::test_crate::reports::closed_report_shapes_refuse_unknown_missing_mistyped_or_misowned_assertions
    - raf_census::test_crate::reports::decoded_control_characters_are_escaped_in_report_diagnostics
    - raf_census::test_crate::reports::canonical_reports_preserve_golden_output_documentation_and_roundtrip
    - raf_census::test_crate::reports::native_scalar_readers_preserve_canonical_report_refusals_in_both_formats
    - raf_census::test_crate::reports::the_index_renders_the_classified_matches_of_every_job
    - raf_census::test_crate::census_gate::source_items::the_index_and_the_job_state_a_match_outside_a_body_with_its_place
    - raf_census::test_crate::reports::two_fresh_loads_of_the_fixtures_give_identical_bytes
    - raf_census::test_crate::reports::two_fresh_loads_of_a_multi_package_workspace_give_identical_bytes
    - raf_census::test_crate::units::a_constant_whose_type_names_a_number_does_not_hold_it
    - raf_census::test_crate::units::a_deep_constant_type_loads_on_a_small_stack
    - raf_census::test_crate::units::a_deep_signature_loads_on_a_small_stack_and_beyond_the_budget_is_refused
    - raf_census::test_crate::units::a_module_declared_by_a_library_and_a_binary_is_one_unit
    - raf_census::test_crate::units::a_self_call_at_any_depth_removes_the_shim_key
    - raf_census::test_crate::units::a_support_module_shared_by_two_test_binaries_is_one_unit_that_does_not_ship
    - raf_census::test_crate::units::a_turbofish_call_is_a_forwarder_and_keeps_its_key_beside_a_twin
    - raf_census::test_crate::units::a_unit_is_found_by_symbol
    - raf_census::test_crate::units::a_workspace_without_roots_does_not_load
    - raf_census::test_crate::units::byte_strings_and_c_strings_are_strings
    - raf_census::test_crate::units::self_type_arguments_keep_shim_keys_beside_generic_self_callees
    - raf_census::test_crate::units::each_kind_yields_one_unit_with_every_field
    - raf_census::test_crate::units::written_units_exclude_generated_items_and_initializer_metadata_excludes_attributes
    - raf_census::test_crate::units::every_spelling_of_an_integer_is_one_constant
    - raf_census::test_crate::units::file_context_names_package_path_and_shipping
    - raf_census::test_crate::units::file_context_names_the_target_kinds_that_reach_the_file
    - raf_census::test_crate::units::hex_tables_are_read_from_strings_and_arrays
    - raf_census::test_crate::units::loading_one_tree_twice_preserves_the_callers_span_storage_and_unit_results
    - raf_census::test_crate::units::caller_spans_survive_a_successful_census_load
    - raf_census::test_crate::units::caller_spans_survive_a_refused_census_load
    - raf_census::test_crate::units::loading_a_tree_with_caller_local_state_needs_no_sync_bound
    - raf_census::test_crate::units::a_held_standalone_tower_keeps_its_forms_and_print_across_census_loads
    - raf_census::units::tests::collection_worker_tears_down_on_normalization_success_and_error_beside_a_preserved_caller_span
    - raf_census::units::tests::collection_worker_panic_keeps_its_payload_and_tears_down_without_invalidating_caller_spans
    - raf_census::test_crate::units::max_file_bytes_caps_a_file_and_the_cap_itself_loads
    - raf_census::test_crate::units::min_tokens_counts_the_value_form_so_erased_noise_never_straddles_it
    - raf_census::test_crate::units::min_tokens_decides_the_body_fingerprint_at_the_default_and_at_ten
    - raf_census::test_crate::units::parameters_of_every_pattern_are_renamed
    - raf_census::test_crate::units::shim_keys_are_absent_for_trait_impl_methods_and_self_forwarders
    - raf_census::test_crate::units::shipping_is_true_when_any_reach_ships_and_the_shipping_path_is_the_symbol
    - raf_census::test_crate::units::strings_carry_their_absolute_lines
    - raf_census::test_crate::units::test_code_of_a_shipping_target_does_not_ship
    - raf_census::test_crate::units::this_repositorys_own_crates_load_into_distinct_units
    - raf_census::version::tests::other_versions_are_refused_naming_both_and_the_migration
    - raf_census::version::tests::the_implemented_version_is_one
    - raf_census::version::tests::the_implemented_version_passes
    - raf_census::test_crate::forms::the_names_of_an_attribute_are_kept_beside_a_local_of_the_same_name
    - raf_census::test_crate::forms::doc_comments_are_attribute_tokens_while_ordinary_comments_are_erased
    - raf_census::test_crate::forms::local_binding_names_apply_to_the_whole_body_beside_preserved_unbound_items
    - raf_census::test_crate::groups::renamed_locals_inside_macro_arguments_land_in_one_body_group
    - raf_census::test_crate::reports::constructs_outside_the_profile_are_not_a_report
    - raf_census::test_crate::reports::an_edited_or_respaced_text_is_not_a_report
    - raf_census::test_crate::reports::canonical_line_diagnostics_preserve_crlf_and_the_final_newline
    - raf_census::test_crate::reports::an_index_is_not_a_baseline
    - raf_census::test_crate::reports::duplicate_job_ids_are_refused
    - raf_census::test_crate::reports::a_report_of_another_report_form_is_refused_naming_both
    - raf_census::test_crate::reports::an_index_of_another_normal_form_reads_and_keeps_its_version
    - raf_census::test_crate::reports::awkward_names_round_trip
    - raf_census::test_crate::reports::two_cfg_alternatives_on_one_line_have_distinct_unit_nodes
    - raf_census::test_crate::reports::the_writer_refuses_a_value_outside_the_shape
    - raf_census::test_crate::selection::fixture_counts_are_pinned_and_default_selection_matches_production
  examples:
    - raf_census::example_crate::baseline
    - raf_census::example_crate::goldens
    - raf_census::example_crate::selection
depends: [cap:source-index, cap:rdf-report-profile]
---

# Census normal form, fingerprints and grouping

## Purpose

The census finds helpers that a workspace implements more than once. Textual
comparison misses most duplicates, because two copies of one algorithm differ in
local names, borrows and clones. The normal form rewrites a function body into a
canonical token sequence, and the fingerprint names that sequence, so bodies
with the same selected form get the same fingerprint. This capability is the
foundation every other census capability stands on.

The input boundary is a supplied `Tree`; normalization, fingerprinting, grouping
and report conversion are deterministic functions of its admitted source and owned
values. This core opens no filesystem paths and starts no processes itself.

The census is a library: a caller loads a workspace through `raf-source`, and the
census reports which units share a fingerprint and which of them a ledger job
forbids outside its home. The fingerprint is only comparable inside one normal-form
version, so the library exposes the version and an explicit gate callers apply
before comparing fingerprints. Reading a report preserves its declared version.

The normative definition is [the normal-form architecture](../architecture/normal-form.md).

## Contract

### Normalization pipeline
<!-- raf:tested-by raf_census::test_crate::forms::every_registered_pair_compares_as_registered,raf_census::test_crate::golden::every_fixture_fingerprint_is_pinned,raf_census::test_crate::golden::the_manifest_is_pinned -->

The census implements `normal_form = 1`. A body is lexed with `proc_macro2`,
including the arguments of macro invocations, and rewritten by four passes
(`rename_params`, `rename_locals`, `kind_literals`, `erase_held`) into its shim
form, its structural form and its value form. Integer literals are respelled to
decimal at lex time, so every spelling of one value is one token.

### Value erasures
<!-- raf:tested-by raf_census::test_crate::forms::the_value_form_keeps_binary_operators_and_drops_borrows,raf_census::test_crate::forms::the_value_adapters_are_the_eleven_of_the_page,raf_census::test_crate::forms::every_registered_pair_compares_as_registered -->

The value form drops borrows, derefs, `ref` and `ref mut` bindings, the value adapters listed
in `VALUE_ADAPTERS` (`as_str`, `as_ref`, `as_slice`, `as_mut`, `as_deref`,
`borrow`, `borrow_mut`, `clone`, `cloned`, `copied`, `to_owned`), full-range
reindexing, `let` type annotations and type-only turbofish.

### Bound names and item names
<!-- raf:tested-by raf_census::test_crate::forms::parameters_and_locals_are_numbered_together_by_first_appearance,raf_census::test_crate::forms::self_is_not_a_parameter_and_a_field_named_like_one_is_kept,raf_census::test_crate::forms::every_registered_pair_compares_as_registered -->

`rename_locals` renames only the names that the body or its signature binds
(the patterns of `let`, `if let`, `while let`, `for` and `match` arms, closure
parameters, local functions and types, labels, lifetimes, macro metavariables and
named macro arguments) and every use of them, and numbers them together with the
parameters by order of first appearance. Every other identifier is the name of an
item and is kept: `map(double)` and `map(triple)` are different bodies, as are two
reads of different statics. A name in field position is kept, `S { x }` included.
The block after the head of an `if`, `while`, `match` or `for` is never a struct
literal. The shim level keeps the signature order of the parameters.

### Literal selection
<!-- raf:tested-by raf_census::test_crate::forms::the_literal_tier_boundary_is_thirty_value_tokens,raf_census::test_crate::forms::below_the_tier_the_final_sequence_keeps_literals_and_above_it_abstracts_them,raf_census::test_crate::forms::every_threshold_counts_the_value_form -->

A body whose value form has fewer than 30 tokens keeps its literals verbatim (the
literal tier). A longer body has its literals abstracted. Every threshold counts
the tokens of the value form, delimiters included, and the count is taken before
the literals are abstracted, so noise the value form erases never moves a body
across a threshold.

### Shim eligibility and grouping
<!-- raf:tested-by raf_census::test_crate::forms::shim_forms_exist_for_six_to_twenty_nine_tokens,raf_census::test_crate::forms::self_callee_query_distinguishes_generic_types_from_calls,raf_census::test_crate::groups::a_forwarder_at_min_tokens_joins_a_shim_group_and_never_a_body_group,raf_census::test_crate::units::shim_keys_are_absent_for_trait_impl_methods_and_self_forwarders,raf_census::test_crate::units::self_type_arguments_keep_shim_keys_beside_generic_self_callees -->

A body is a shim candidate when it is one expression, judged at the top level of
the body only (no `let`, no `;` before its tail; a closure inside an argument may
hold both), contains a call, does not mention `self` and has 6 to 29 value
tokens; its shim form renames its own parameters in signature order.
`MIN_SHIM_TOKENS` is 6 and `SHIM_MAX_TOKENS` is 30. A shim candidate keeps its `body` fingerprint when it
reaches `min_tokens`, which the index lists, but it never joins a body group:
only its `shim` fingerprint groups, and only when its `shim_key` is present. The
`shim_key` is absent for a method of a trait implementation and for a forwarder
that calls through `Self::`, a call at any depth whose callee path starts with
`Self::`. An associated type inside generic arguments is not a callee; generic
Self calls still count when their arguments include lifetimes or function types.

### Minimum body size
<!-- raf:tested-by raf_census::test_crate::forms::the_body_print_needs_min_tokens,raf_census::test_crate::units::min_tokens_decides_the_body_fingerprint_at_the_default_and_at_ten,raf_census::test_crate::groups::bodies_under_min_tokens_never_group -->

A body with fewer than `min_tokens` value tokens has no body fingerprint.
`min_tokens` defaults to 20 and `CensusOptions::min_tokens` sets it; the ledger key
that carries it is the ledger capability's.

### Complete fingerprint identities
<!-- raf:tested-by raf_census::test_crate::forms::the_digest_is_blake3_of_length_prefixed_tokens,raf_census::test_crate::forms::a_fingerprint_displays_and_parses_back,raf_census::test_crate::forms::human_abbreviations_do_not_replace_complete_identity,raf_census::group::tests::digest_suffixes_are_distinct_group_keys -->

A fingerprint is `<kind>:` followed by an identifier. For `body` and `shim` the
identifier is the 64 lowercase hexadecimal digits of the complete 32-byte BLAKE3
digest under `tokens-len-u32le-utf8/blake3/hex64`. Canonical display, parsing,
equality, grouping and report IRIs all use the complete digest.
`Fingerprint::abbreviated` supplies a human-only sixteen-digit prefix with an
ellipsis; it cannot be parsed as an identity. For
`table` and `rule` it is a fixed name. The kinds are `body`, `shim`, `table` and
`rule`.

### Portable token encoding
<!-- raf:tested-by raf_census::test_crate::forms::the_digest_is_blake3_of_length_prefixed_tokens -->

Hashing uses `purrdf-hash`'s native Rust BLAKE3 implementation. The hash crate has
no runtime dependencies and needs no external C or assembly build. Its token encoding is
independent of pointer width and endianness: each UTF-8 token has a little-endian
`u32` byte length before its bytes. `cargo metadata` discovery for reference
packages belongs to the host reference-scan layer; this core never invokes it.

### Explicit normal-form gate
<!-- raf:tested-by raf_census::version::tests::the_implemented_version_is_one,raf_census::version::tests::the_implemented_version_passes,raf_census::version::tests::other_versions_are_refused_naming_both_and_the_migration -->

`raf_census::NORMAL_FORM` is 1. `raf_census::check_normal_form(declared)`
accepts 1 and refuses every other version with `Error::Version`, whose message
names the declared version, the implemented version and `cargo raf-census migrate`.
Reading a version out of a ledger file is the ledger's.

### Load options
<!-- raf:tested-by raf_census::options::tests::defaults_are_twenty_tokens_and_eight_mebibytes,raf_census::options::tests::zero_min_tokens_is_refused_and_one_is_accepted,raf_census::test_crate::units::max_file_bytes_caps_a_file_and_the_cap_itself_loads -->

`raf_census::CensusOptions` is `#[non_exhaustive]` and has `Default`, two
setters and a `scope`. `min_tokens` defaults to 20, and the setter refuses 0 with
`Error::Options`. `max_file_bytes` defaults to 8 MiB and is the per-file read cap
of the workspace load; a file above it is a load error that names the file.

### Actionable errors and panic ownership
<!-- raf:tested-by raf_census::test_crate::forms::an_unlexable_slice_is_a_source_error_with_a_valid_neighbour,raf_census::error::tests::each_variant_renders_its_facts,raf_census::units::tests::collection_worker_panic_keeps_its_payload_and_tears_down_without_invalidating_caller_spans -->

`raf_census::Error` carries normalization, collection and report failures.
A `Source` error names the file, line and reason when a slice cannot be lexed
or the source index lacks the text, definition or reach needed for a unit.
Options, version, report and Source load failures keep their typed variants.
`CollectionSpawn` retains the I/O source when a collection worker cannot start.
A collection-worker panic resumes on the caller with the original payload after
worker teardown. Nothing falls back to a partial result.
Foreign TOML import failures retain the original `purrdf_toml::TomlError` in
`Error::ImportToml`, including native grammar locations and resource refusals.
The import operation adds its input path through the same error chain.
<!-- raf:tested-by raf_census::test_crate::migration_legacy::ambiguous_aliases_bad_layouts_and_wrong_report_inputs_refuse_without_partial_success -->

### File contexts
<!-- raf:tested-by raf_census::test_crate::units::file_context_names_package_path_and_shipping,raf_census::test_crate::units::file_context_names_the_target_kinds_that_reach_the_file,raf_census::test_crate::units::shipping_is_true_when_any_reach_ships_and_the_shipping_path_is_the_symbol -->

`raf_census::FileCtx` describes one file of the workspace: its `package` (of
the first target that reaches it), its `path`, `shipping`, and `target_kinds`, the
set of raf-source `TargetKind` values (library, binary, test, bench, example,
build script) of every target whose module tree reaches the file, test code
included. A file of a library has `{Lib}`, a file under `tests/` has `{Test}`
and a file under `examples/` has `{Example}`; a module that two targets declare
has both kinds. `shipping` stays the question of whether shipped code reaches it.

### Source units
<!-- raf:tested-by raf_census::test_crate::units::each_kind_yields_one_unit_with_every_field,raf_census::test_crate::units::a_module_declared_by_a_library_and_a_binary_is_one_unit,raf_census::test_crate::units::a_support_module_shared_by_two_test_binaries_is_one_unit_that_does_not_ship,raf_census::test_crate::units::shipping_is_true_when_any_reach_ships_and_the_shipping_path_is_the_symbol,raf_census::test_crate::units::byte_strings_and_c_strings_are_strings -->

Units are collected once per source item, whatever number of targets reach it,
so a module declared by both a library and a binary yields one unit. A unit is
a function, a method (inherent, trait implementation or trait default), a
constant or a static; its identity is its file, line, start byte and symbol, its symbol is
chosen deterministically (a shipping reach over a test reach, then the smallest
path), and it is shipping when some target that reaches it ships and the item is
not test code in that reach. A function or method unit holds its print; a constant
or static has no print and no fingerprint. A unit holds its integer constants by
value, its string literals with their lines (string, byte string and C string)
and the tables it holds.

### Unexpanded item syntax
<!-- raf:tested-by raf_census::census::tests::unexpanded_inventory_retains_only_selected_packages_and_stays_separate_from_units -->

`Census::unexpanded()` retains the source index's module, trait, impl and foreign
macro occurrences for
the selected packages, separately from fingerprinted units. Each occurrence
keeps its exact syntax location, module, target and argument observations.
`unexpanded_target` and `unexpanded_package` resolve its original load-local
identities through metadata retained by this Census after source loading ends.
Those tables contain occurrence owners only. A target or package without a
selected occurrence has no entry; another load's identities are not substitutes.
Missing owning metadata is a source error and native storage refusal is returned.
These observations do not expand macros, create units, change fingerprint bytes
or add records to the canonical RDF unit index.

### Deterministic groups
<!-- raf:tested-by raf_census::test_crate::groups::groups_of_one_are_dropped_and_members_follow_symbol_order,raf_census::test_crate::groups::groups_order_by_count_then_tokens_then_fingerprint,raf_census::group::tests::members_order_by_symbol_then_file_then_line,raf_census::group::tests::digest_suffixes_are_distinct_group_keys -->

The census groups units by fingerprint in a `BTreeMap` from fingerprint to
members. A group has two or more members. Groups sort by member count descending,
then tokens descending, then fingerprint ascending, and their members by symbol,
file, line and start byte, so the same source always produces the same output. Body and shim prints each hold a single complete fingerprint,
without a redundant truncated identity or separate digest.

### Grouping scope
<!-- raf:tested-by raf_census::test_crate::grouping_scope::the_complete_scope_groups_every_copy_and_keeps_its_reports_unchanged,raf_census::test_crate::grouping_scope::excluding_test_items_drops_library_test_code_and_keeps_test_targets,raf_census::test_crate::grouping_scope::excluding_a_directory_drops_only_library_files_under_it,raf_census::test_crate::grouping_scope::a_unit_with_any_kept_reach_still_groups_and_test_only_forwarders_leave_shim_groups,raf_census::options::tests::excluded_directories_are_plain_names_matched_only_above_the_file -->

`CensusOptions::scope` is a `GroupingScope`. Its default excludes nothing, so
every group, report and record keeps its complete-scope form.
Each exclusion leaves units out of body and shim grouping only.
`exclude_test_items(true)` leaves out every test-only item: an item whose own
`cfg`, or an enclosing module's, holds only in a test build (`test`,
`all(.., test, ..)`, or an `any(..)` whose every arm does) and every `#[test]`
function. `exclude_dir(name)` leaves out the units of every file with a
directory segment equal to `name`, at any depth below the workspace root; the
name of the file itself never matches. Those files still contribute units. It
refuses an empty name, `.`, `..` and a name holding `/` or `\` with
`Error::Options`.

Both exclusions apply only to a reach from a library, a binary or a build
script. A reach from an integration test, a bench or an example always stays in
scope, so copies between test files, their `#[test]` functions included, still
group. A unit stays in scope while any one of its reaches does. An excluded unit
is still a unit: detectors, jobs, patterns, homes, sanctions, hexadecimal
tables, shared constants and the unit index see it unchanged. Only body and
shim groups, and the group debt they carry, omit it. A job copy inside an
excluded file still counts toward that job's copies and its job debt. Its
fingerprints are unchanged.
The baseline and the index state a scope that excludes something with
`excludeTestItems` and one `excludeDir` per name; a complete scope adds no
assertion, so their bytes are those of the complete scope.

### Tables and shared constants
<!-- raf:tested-by raf_census::test_crate::groups::every_form_of_a_hex_table_is_reported_in_both_cases,raf_census::test_crate::groups::near_misses_of_a_hex_table_are_not_reported,raf_census::test_crate::groups::constants_above_ffff_in_two_packages_are_shared,raf_census::test_crate::groups::a_constant_in_one_package_is_not_shared,raf_census::test_crate::groups::shared_constants_run_by_value_ascending -->

Integer constants are compared by value in any spelling. The census recognises
hex-digit tables (a string, a byte string or an array of 16 `char` or `u8`
literals that is exactly the sixteen digits in one case) and reports them as
`table:hex-lower` and `table:hex-upper`. A value above `0xffff` that units of two
or more packages hold is a shared constant.

### Job classification
<!-- raf:tested-by raf_census::test_crate::groups::a_job_classifies_home_entry_point_variant_and_copies,raf_census::test_crate::groups::jobs_match_shim_and_table_fingerprints,raf_census::test_crate::groups::a_job_that_matches_nothing_has_an_empty_list -->

A job (`raf_census::Job`) has an id, a home symbol, entry-point symbols, variant
symbols and a forbidden set of fingerprints and integer constants.
`Census::match_jobs` returns one report per job. A unit matches when its `body`
fingerprint, its `shim_key` or its `table:` id is a forbidden fingerprint, or when
one of its integer constants equals a forbidden constant by value. A match is
`Home` when the unit's symbol is the home or an entry point, `Variant` when it is a
listed variant, and `Copy` otherwise, and the job counts its copies. A `rule:`
fingerprint matches no unit here.

### Closed canonical reports
<!-- raf:tested-by raf_census::test_crate::reports::canonical_reports_preserve_golden_output_documentation_and_roundtrip,raf_census::test_crate::reports::two_cfg_alternatives_on_one_line_have_distinct_unit_nodes,raf_census::test_crate::reports::the_index_renders_the_classified_matches_of_every_job,raf_census::test_crate::census_gate::source_items::the_index_and_the_job_state_a_match_outside_a_body_with_its_place,raf_census::test_crate::reports::a_report_of_another_report_form_is_refused_naming_both,raf_census::test_crate::reports::an_index_of_another_normal_form_reads_and_keeps_its_version,raf_census::test_crate::reports::closed_report_shapes_refuse_unknown_missing_mistyped_or_misowned_assertions,raf_census::test_crate::reports::an_edited_or_respaced_text_is_not_a_report,raf_census::test_crate::reports::the_writer_refuses_a_value_outside_the_shape,raf_census::test_crate::reports::native_scalar_readers_preserve_canonical_report_refusals_in_both_formats -->

The baseline and index are ground RDF 1.2 graphs with canonical Turtle and
N-Triples spellings under the [shared report profile](./rdf-report-profile.md).
Their closed domain shapes are in the architecture page's Reports section.
Readers retain the shared native dataset and validate through borrowed subject
and value views; writers build directly through the shared native `Builder`.
Census retains no second generic graph or parser beside that authoritative store.
The shared content-addressed BASE uses one normalized graph spelling for both
formats. Each unit's identity includes
symbol, file, line and start byte. Job matches have named, typed RDF 1.2 reifiers
carrying Home, Variant or Copy. A job can also match a source item that is no unit, such as
a trait method without a body or a module with a `use`, through a rule. The match then names a `SourceItem` with its
symbol, file, line and start byte, and one `MatchFinding` for each rule and line that found it.
A match of a unit has no findings. Constants are decimal xsd:integer values.
Readers return the declared normal form without gating it, while enforcing
reportForm 6 and matching fingerprint namespaces. Unknown terms, missing,
repeated and mistyped properties, dangling references, orphan units and node
names that disagree with properties are errors. Alternate spellings and an
incorrect BASE digest are errors. Writers validate the same closed shape.

### Version stability
<!-- raf:tested-by raf_census::test_crate::golden::every_fixture_fingerprint_is_pinned,raf_census::test_crate::golden::the_manifest_is_pinned -->

A normal form version is fixed by the content of its first merge to the default
branch. After that, any change that can alter a fingerprint is a new version with
a migration path.

## Usage

Inspect `Census::unexpanded()` beside `Census::units()`. Resolve an occurrence's
target with `unexpanded_target`, then its package with `unexpanded_package` on
the same Census to read the captured source context after loading has returned.
This includes item-producing invocations in traits, impls and foreign blocks;
the recorded module is their enclosing source module, not an invented member path.

For foreign import failures, inspect the input path and the native TOML cause
through the error's source chain. A refused import produces no successful report.

Canonical Census reports use report form 6. Regenerate baseline and index reports
from source when replacing an earlier report layout; their normal-form-1
fingerprints remain stable. Ordinary readers refuse older report layouts.

A ledger whose rows were added, corrected or removed is re-sealed with
`cargo raf-census reseal`. It reads the workspace `helpers-ledger.ttl`, reads the
edited rows back through the ledger reader, and writes the canonical Turtle text
whose snapshot BASE names the digest of that content, to stdout or to `--out`.
The input file is never modified unless `--in-place` is given. Every refused row
names its predicate and its row, and the command names the ledger it read on stderr
before it reads it, because a directory without its own manifest uses the ledger of
the enclosing Cargo workspace. The command is stated in
[the CLI capability](census-cli.md).

`--out` writes a new file and refuses an existing one; its destination must end in
`.ttl`, because the sealed text is Turtle. A shell redirect onto the ledger truncates
it before it is read, so it is not the way to replace it.
`--in-place` writes the sealed text to a sibling file with the ledger's permissions,
syncs it, renames it over the ledger and syncs the directory. A failure before the
rename leaves the original intact. An error from writing, syncing or renaming the
sibling file names that file, which stays behind. A failure of the directory
sync after the rename is reported as a replaced ledger whose durability is unconfirmed.
Before the rename the command reads the ledger again, under the size limit of the first
read, and compares it with the text it read. A ledger that changed in between, is over the
limit or is not UTF-8 is left unchanged, the command refuses and the sibling file is
removed. When that removal fails too, the error states the refusal and then the sibling
file that stays behind. The comparison is not a
lock: an edit made between it and the rename is still replaced. A leftover sibling file refuses the
command until a person removes it. A ledger that is a symbolic link is refused, so the
link is never replaced by a file.
<!-- raf:tested-by raf_census::test_crate::ledger_evidence::resealing_an_unedited_ledger_returns_its_own_canonical_text,raf_census::test_crate::ledger_evidence::a_corrected_row_is_stale_until_resealed_and_then_reads_back,raf_census::test_crate::ledger_evidence::an_added_row_is_sealed_into_the_ledger,raf_census::test_crate::ledger_evidence::a_removed_row_is_sealed_out_of_the_ledger,raf_census::test_crate::ledger_evidence::a_refused_row_refuses_the_reseal_and_names_its_predicate_and_row,cargo_raf_census::test_crate::delivery::reseal::in_place_replaces_an_edited_ledger_with_one_the_ledger_reader_accepts,cargo_raf_census::test_crate::delivery::reseal::in_place_refuses_an_emptied_required_field_and_leaves_the_ledger_byte_identical,cargo_raf_census::test_crate::delivery::reseal::in_place_refuses_a_leftover_temporary_file_and_names_its_remedy,cargo_raf_census::test_crate::delivery::reseal::in_place_keeps_the_ledger_permissions,cargo_raf_census::test_crate::delivery::reseal::in_place_refuses_a_symbolic_link_and_leaves_its_target_unchanged,cargo_raf_census::test_crate::delivery::reseal::out_refuses_an_n_triples_destination_and_an_existing_file_and_writes_a_new_turtle_one,cargo_raf_census::command::tests::replace_ledger_refuses_a_ledger_changed_after_reseal_read_it_and_removes_its_staged_file,cargo_raf_census::command::tests::replace_ledger_refuses_a_ledger_it_cannot_read_again_and_removes_its_staged_file,cargo_raf_census::command::tests::a_refusal_whose_staged_file_stays_behind_reports_both -->


Use `GateReport::query` on the live evaluation or `Index::query` on a decoded
index with `Query::Job`, `Query::Count` or `Query::Fingerprint`. Both produce
the same native `QueryReport` in either canonical carrier. Selection retains
classified physical matches, exact copies and every source occurrence,
including known symbols with no optional fingerprint.
Convert an existing form-3 or form-4 carrier explicitly with upgrade_report_form before
reading it under the current layout. This conversion preserves normal forms
and fingerprint values and never reevaluates source.

Run `raf_census::example_crate::baseline` to collect a workspace and emit its canonical baseline report.

A caller can keep its own proc-macro spans and standalone normalizer forms while
loading a census. The supplied Tree may hold caller-local state; collection shares
only the already loaded workspace.

A caller loads the workspace with `raf_census::Census::load(&tree, roots,
&options)`, normalises single sources with `raf_census::Normalizer`, and asks
`Census::match_jobs` which units a set of `Job` values forbids. `Census::baseline`
and `Census::index` build the two reports. `Census::index` refuses duplicate job
ids; its jobs sort by id. `to_turtle` and `to_ntriples` write a report; `from_turtle`
and `from_ntriples` read its canonical bytes, preserving its normal-form version
for the caller to judge. `check_normal_form` is the gate a ledger
reader applies to the version it finds. `cargo raf-census` ([census-cli](./census-cli.md))
and the rule API ([census-rule-api](./census-rule-api.md)) are the designed
consumers of this library.

A fingerprint is used in two places. A ledger job lists it under
`forbidden.fingerprints` so that a copy outside the job's home fails the gate (see
[census-ledger](./census-ledger.md)). A reader compares fingerprints in a baseline
to see which functions the census considers the same.

`Normalizer::explain` compares two sources level by level and names the coarsest
level at which they still differ and the first differing token with its line, which
is how a reader learns why two bodies that look alike are reported as distinct.

`Tower::literal_values` computes retained and abstracted literal-value forms on
demand from the existing literal-tier form, with the production kind-literal and
held-value passes. The ordinary load computes only its selected form. The
`selection` example counts alternative selection policies over these forms; it
does not mint fingerprints for candidate policies or change production defaults.

## Examples

A source containing `make_one!(Generated);` and invocations in a trait, an impl
and a foreign block retains all four observations even though no generated unit
exists. Selecting another package excludes those occurrences and their owner
metadata. Canonical baseline and index output continue
to describe their existing units and fingerprints.
<!-- raf:tested-by raf_census::census::tests::unexpanded_inventory_retains_only_selected_packages_and_stays_separate_from_units -->

A job query carries its home, variants and copies with their physical source
identities. Its copy total agrees with Copy roles. A count query for a known
job with no copies still emits a complete CountQuery with copies zero. A
fingerprint query retains two distinct source sites sharing a symbol, including
a site with neither optional hash. All have dedicated query root classes;
none claims to be the complete Index.

A malformed foreign ledger refuses with its named input and original native TOML
cause; its valid neighbor follows the same importer into native RDF policy.
<!-- raf:tested-by raf_census::test_crate::migration_legacy::ambiguous_aliases_bad_layouts_and_wrong_report_inputs_refuse_without_partial_success -->

`fingerprint.to_string()` produces a complete machine identity;
`fingerprint.abbreviated()` produces human text such as `body:6bb022e241a79a28…`.
The latter is intentionally refused by the canonical parser.

These two functions are one algorithm in the value form, and the census puts them
in one `body` group:

```rust
fn total(items: &[u64]) -> u64 {
    let mut sum = 0;
    for item in items.iter() {
        sum += *item;
        if sum > 1_000_000 { sum = 1_000_000; }
    }
    sum
}

fn add_up(values: &[u64]) -> u64 {
    let mut acc: u64 = 0;
    for v in values.iter() {
        acc += *v;
        if acc > 1_000_000 { acc = 1_000_000; }
    }
    acc
}
```

The `baseline` example of the crate prints both reports of a built-in workspace
(`cargo run -p raf-census --example baseline`); given a directory it prints the
reports of that directory, with no jobs. The workspace has one body group (`alpha`
and `beta`), one shim group (`one` and `two`, forwarders to `helper`), a
hexadecimal digit table, the constant 65536 and one job `sum` whose home is
`alpha` and which forbids the body group's fingerprint and the constant 65536. The
baseline report:

```turtle
VERSION "1.2"
BASE <https://blackcatinformatics.ca/.well-known/genid/raf-report/4eef31a55298f2b388d61d49803d14822d8992516601fe1469a639c0553c6375>
<> <http://www.w3.org/1999/02/22-rdf-syntax-ns#type> <https://blackcatinformatics.ca/raf/report/1#Baseline> .
<> <https://blackcatinformatics.ca/raf/report/1#minTokens> "20"^^<http://www.w3.org/2001/XMLSchema#integer> .
<> <https://blackcatinformatics.ca/raf/report/1#normalForm> "1"^^<http://www.w3.org/2001/XMLSchema#integer> .
<> <https://blackcatinformatics.ca/raf/report/1#reportForm> "6"^^<http://www.w3.org/2001/XMLSchema#integer> .
<> <https://blackcatinformatics.ca/raf/report/1#unitCount> "7"^^<http://www.w3.org/2001/XMLSchema#integer> .
<#group/body:6bb022e241a79a281e80d6e233c0b8f61a027761c52bd4b0c8b232de92544609> <http://www.w3.org/1999/02/22-rdf-syntax-ns#type> <https://blackcatinformatics.ca/raf/report/1#BodyGroup> .
<#group/body:6bb022e241a79a281e80d6e233c0b8f61a027761c52bd4b0c8b232de92544609> <https://blackcatinformatics.ca/raf/report/1#fingerprint> <https://blackcatinformatics.ca/raf/census/nf/1/body/6bb022e241a79a281e80d6e233c0b8f61a027761c52bd4b0c8b232de92544609> .
<#group/body:6bb022e241a79a281e80d6e233c0b8f61a027761c52bd4b0c8b232de92544609> <https://blackcatinformatics.ca/raf/report/1#member> <#unit/demo::alpha@src/lib.rs:1:0> .
<#group/body:6bb022e241a79a281e80d6e233c0b8f61a027761c52bd4b0c8b232de92544609> <https://blackcatinformatics.ca/raf/report/1#member> <#unit/demo::beta@src/lib.rs:2:74> .
<#group/body:6bb022e241a79a281e80d6e233c0b8f61a027761c52bd4b0c8b232de92544609> <https://blackcatinformatics.ca/raf/report/1#tokens> "21"^^<http://www.w3.org/2001/XMLSchema#integer> .
<#group/shim:203616cb54a3e53de4ca5100ce3cf2aad3b59e9421fc50c09bc93deb7c974725> <http://www.w3.org/1999/02/22-rdf-syntax-ns#type> <https://blackcatinformatics.ca/raf/report/1#ShimGroup> .
<#group/shim:203616cb54a3e53de4ca5100ce3cf2aad3b59e9421fc50c09bc93deb7c974725> <https://blackcatinformatics.ca/raf/report/1#fingerprint> <https://blackcatinformatics.ca/raf/census/nf/1/shim/203616cb54a3e53de4ca5100ce3cf2aad3b59e9421fc50c09bc93deb7c974725> .
<#group/shim:203616cb54a3e53de4ca5100ce3cf2aad3b59e9421fc50c09bc93deb7c974725> <https://blackcatinformatics.ca/raf/report/1#member> <#unit/demo::one@src/lib.rs:4:194> .
<#group/shim:203616cb54a3e53de4ca5100ce3cf2aad3b59e9421fc50c09bc93deb7c974725> <https://blackcatinformatics.ca/raf/report/1#member> <#unit/demo::two@src/lib.rs:5:237> .
<#group/shim:203616cb54a3e53de4ca5100ce3cf2aad3b59e9421fc50c09bc93deb7c974725> <https://blackcatinformatics.ca/raf/report/1#tokens> "6"^^<http://www.w3.org/2001/XMLSchema#integer> .
<#unit/demo::alpha@src/lib.rs:1:0> <http://www.w3.org/1999/02/22-rdf-syntax-ns#type> <https://blackcatinformatics.ca/raf/report/1#Unit> .
<#unit/demo::alpha@src/lib.rs:1:0> <https://blackcatinformatics.ca/raf/report/1#file> "src/lib.rs" .
<#unit/demo::alpha@src/lib.rs:1:0> <https://blackcatinformatics.ca/raf/report/1#line> "1"^^<http://www.w3.org/2001/XMLSchema#integer> .
<#unit/demo::alpha@src/lib.rs:1:0> <https://blackcatinformatics.ca/raf/report/1#startByte> "0"^^<http://www.w3.org/2001/XMLSchema#integer> .
<#unit/demo::alpha@src/lib.rs:1:0> <https://blackcatinformatics.ca/raf/report/1#symbol> "demo::alpha" .
<#unit/demo::beta@src/lib.rs:2:74> <http://www.w3.org/1999/02/22-rdf-syntax-ns#type> <https://blackcatinformatics.ca/raf/report/1#Unit> .
<#unit/demo::beta@src/lib.rs:2:74> <https://blackcatinformatics.ca/raf/report/1#file> "src/lib.rs" .
<#unit/demo::beta@src/lib.rs:2:74> <https://blackcatinformatics.ca/raf/report/1#line> "2"^^<http://www.w3.org/2001/XMLSchema#integer> .
<#unit/demo::beta@src/lib.rs:2:74> <https://blackcatinformatics.ca/raf/report/1#startByte> "74"^^<http://www.w3.org/2001/XMLSchema#integer> .
<#unit/demo::beta@src/lib.rs:2:74> <https://blackcatinformatics.ca/raf/report/1#symbol> "demo::beta" .
<#unit/demo::digits@src/lib.rs:6:280> <http://www.w3.org/1999/02/22-rdf-syntax-ns#type> <https://blackcatinformatics.ca/raf/report/1#Unit> .
<#unit/demo::digits@src/lib.rs:6:280> <https://blackcatinformatics.ca/raf/report/1#file> "src/lib.rs" .
<#unit/demo::digits@src/lib.rs:6:280> <https://blackcatinformatics.ca/raf/report/1#holds> <https://blackcatinformatics.ca/raf/census/table/hex-lower> .
<#unit/demo::digits@src/lib.rs:6:280> <https://blackcatinformatics.ca/raf/report/1#line> "6"^^<http://www.w3.org/2001/XMLSchema#integer> .
<#unit/demo::digits@src/lib.rs:6:280> <https://blackcatinformatics.ca/raf/report/1#startByte> "280"^^<http://www.w3.org/2001/XMLSchema#integer> .
<#unit/demo::digits@src/lib.rs:6:280> <https://blackcatinformatics.ca/raf/report/1#symbol> "demo::digits" .
<#unit/demo::one@src/lib.rs:4:194> <http://www.w3.org/1999/02/22-rdf-syntax-ns#type> <https://blackcatinformatics.ca/raf/report/1#Unit> .
<#unit/demo::one@src/lib.rs:4:194> <https://blackcatinformatics.ca/raf/report/1#file> "src/lib.rs" .
<#unit/demo::one@src/lib.rs:4:194> <https://blackcatinformatics.ca/raf/report/1#line> "4"^^<http://www.w3.org/2001/XMLSchema#integer> .
<#unit/demo::one@src/lib.rs:4:194> <https://blackcatinformatics.ca/raf/report/1#startByte> "194"^^<http://www.w3.org/2001/XMLSchema#integer> .
<#unit/demo::one@src/lib.rs:4:194> <https://blackcatinformatics.ca/raf/report/1#symbol> "demo::one" .
<#unit/demo::two@src/lib.rs:5:237> <http://www.w3.org/1999/02/22-rdf-syntax-ns#type> <https://blackcatinformatics.ca/raf/report/1#Unit> .
<#unit/demo::two@src/lib.rs:5:237> <https://blackcatinformatics.ca/raf/report/1#file> "src/lib.rs" .
<#unit/demo::two@src/lib.rs:5:237> <https://blackcatinformatics.ca/raf/report/1#line> "5"^^<http://www.w3.org/2001/XMLSchema#integer> .
<#unit/demo::two@src/lib.rs:5:237> <https://blackcatinformatics.ca/raf/report/1#startByte> "237"^^<http://www.w3.org/2001/XMLSchema#integer> .
<#unit/demo::two@src/lib.rs:5:237> <https://blackcatinformatics.ca/raf/report/1#symbol> "demo::two" .
```

The index report of the same workspace lists each unit with its `body` and `shim`
fingerprints, each group with its members, and the job with its classified matches:

```turtle
VERSION "1.2"
BASE <https://blackcatinformatics.ca/.well-known/genid/raf-report/ef098c7258a8af9e8c21286790a880bcc5e37e15b7b21bc76f50e86c01e4d2c3>
<> <http://www.w3.org/1999/02/22-rdf-syntax-ns#type> <https://blackcatinformatics.ca/raf/report/1#Index> .
<> <https://blackcatinformatics.ca/raf/report/1#normalForm> "1"^^<http://www.w3.org/2001/XMLSchema#integer> .
<> <https://blackcatinformatics.ca/raf/report/1#reportForm> "6"^^<http://www.w3.org/2001/XMLSchema#integer> .
<#group/body:6bb022e241a79a281e80d6e233c0b8f61a027761c52bd4b0c8b232de92544609> <http://www.w3.org/1999/02/22-rdf-syntax-ns#type> <https://blackcatinformatics.ca/raf/report/1#BodyGroup> .
<#group/body:6bb022e241a79a281e80d6e233c0b8f61a027761c52bd4b0c8b232de92544609> <https://blackcatinformatics.ca/raf/report/1#fingerprint> <https://blackcatinformatics.ca/raf/census/nf/1/body/6bb022e241a79a281e80d6e233c0b8f61a027761c52bd4b0c8b232de92544609> .
<#group/body:6bb022e241a79a281e80d6e233c0b8f61a027761c52bd4b0c8b232de92544609> <https://blackcatinformatics.ca/raf/report/1#member> <#unit/demo::alpha@src/lib.rs:1:0> .
<#group/body:6bb022e241a79a281e80d6e233c0b8f61a027761c52bd4b0c8b232de92544609> <https://blackcatinformatics.ca/raf/report/1#member> <#unit/demo::beta@src/lib.rs:2:74> .
<#group/body:6bb022e241a79a281e80d6e233c0b8f61a027761c52bd4b0c8b232de92544609> <https://blackcatinformatics.ca/raf/report/1#tokens> "21"^^<http://www.w3.org/2001/XMLSchema#integer> .
<#group/shim:203616cb54a3e53de4ca5100ce3cf2aad3b59e9421fc50c09bc93deb7c974725> <http://www.w3.org/1999/02/22-rdf-syntax-ns#type> <https://blackcatinformatics.ca/raf/report/1#ShimGroup> .
<#group/shim:203616cb54a3e53de4ca5100ce3cf2aad3b59e9421fc50c09bc93deb7c974725> <https://blackcatinformatics.ca/raf/report/1#fingerprint> <https://blackcatinformatics.ca/raf/census/nf/1/shim/203616cb54a3e53de4ca5100ce3cf2aad3b59e9421fc50c09bc93deb7c974725> .
<#group/shim:203616cb54a3e53de4ca5100ce3cf2aad3b59e9421fc50c09bc93deb7c974725> <https://blackcatinformatics.ca/raf/report/1#member> <#unit/demo::one@src/lib.rs:4:194> .
<#group/shim:203616cb54a3e53de4ca5100ce3cf2aad3b59e9421fc50c09bc93deb7c974725> <https://blackcatinformatics.ca/raf/report/1#member> <#unit/demo::two@src/lib.rs:5:237> .
<#group/shim:203616cb54a3e53de4ca5100ce3cf2aad3b59e9421fc50c09bc93deb7c974725> <https://blackcatinformatics.ca/raf/report/1#tokens> "6"^^<http://www.w3.org/2001/XMLSchema#integer> .
<#job/sum> <http://www.w3.org/1999/02/22-rdf-syntax-ns#type> <https://blackcatinformatics.ca/raf/report/1#Job> .
<#job/sum> <https://blackcatinformatics.ca/raf/report/1#copies> "2"^^<http://www.w3.org/2001/XMLSchema#integer> .
<#job/sum> <https://blackcatinformatics.ca/raf/report/1#homeSymbol> "demo::alpha" .
<#job/sum> <https://blackcatinformatics.ca/raf/report/1#jobId> "sum" .
<#job/sum> <https://blackcatinformatics.ca/raf/report/1#match> <#unit/demo::BIG@src/lib.rs:7:335> .
<#job/sum> <https://blackcatinformatics.ca/raf/report/1#match> <#unit/demo::alpha@src/lib.rs:1:0> .
<#job/sum> <https://blackcatinformatics.ca/raf/report/1#match> <#unit/demo::beta@src/lib.rs:2:74> .
<#match/sum/demo::BIG@src/lib.rs:7:335> <http://www.w3.org/1999/02/22-rdf-syntax-ns#reifies> <<( <#job/sum> <https://blackcatinformatics.ca/raf/report/1#match> <#unit/demo::BIG@src/lib.rs:7:335> )>> .
<#match/sum/demo::BIG@src/lib.rs:7:335> <http://www.w3.org/1999/02/22-rdf-syntax-ns#type> <https://blackcatinformatics.ca/raf/report/1#Match> .
<#match/sum/demo::BIG@src/lib.rs:7:335> <https://blackcatinformatics.ca/raf/report/1#matchClass> <https://blackcatinformatics.ca/raf/report/1#Copy> .
<#match/sum/demo::alpha@src/lib.rs:1:0> <http://www.w3.org/1999/02/22-rdf-syntax-ns#reifies> <<( <#job/sum> <https://blackcatinformatics.ca/raf/report/1#match> <#unit/demo::alpha@src/lib.rs:1:0> )>> .
<#match/sum/demo::alpha@src/lib.rs:1:0> <http://www.w3.org/1999/02/22-rdf-syntax-ns#type> <https://blackcatinformatics.ca/raf/report/1#Match> .
<#match/sum/demo::alpha@src/lib.rs:1:0> <https://blackcatinformatics.ca/raf/report/1#matchClass> <https://blackcatinformatics.ca/raf/report/1#Home> .
<#match/sum/demo::beta@src/lib.rs:2:74> <http://www.w3.org/1999/02/22-rdf-syntax-ns#reifies> <<( <#job/sum> <https://blackcatinformatics.ca/raf/report/1#match> <#unit/demo::beta@src/lib.rs:2:74> )>> .
<#match/sum/demo::beta@src/lib.rs:2:74> <http://www.w3.org/1999/02/22-rdf-syntax-ns#type> <https://blackcatinformatics.ca/raf/report/1#Match> .
<#match/sum/demo::beta@src/lib.rs:2:74> <https://blackcatinformatics.ca/raf/report/1#matchClass> <https://blackcatinformatics.ca/raf/report/1#Copy> .
<#unit/demo::BIG@src/lib.rs:7:335> <http://www.w3.org/1999/02/22-rdf-syntax-ns#type> <https://blackcatinformatics.ca/raf/report/1#Unit> .
<#unit/demo::BIG@src/lib.rs:7:335> <https://blackcatinformatics.ca/raf/report/1#file> "src/lib.rs" .
<#unit/demo::BIG@src/lib.rs:7:335> <https://blackcatinformatics.ca/raf/report/1#line> "7"^^<http://www.w3.org/2001/XMLSchema#integer> .
<#unit/demo::BIG@src/lib.rs:7:335> <https://blackcatinformatics.ca/raf/report/1#package> "demo" .
<#unit/demo::BIG@src/lib.rs:7:335> <https://blackcatinformatics.ca/raf/report/1#shipping> "true"^^<http://www.w3.org/2001/XMLSchema#boolean> .
<#unit/demo::BIG@src/lib.rs:7:335> <https://blackcatinformatics.ca/raf/report/1#startByte> "335"^^<http://www.w3.org/2001/XMLSchema#integer> .
<#unit/demo::BIG@src/lib.rs:7:335> <https://blackcatinformatics.ca/raf/report/1#symbol> "demo::BIG" .
<#unit/demo::BIG@src/lib.rs:7:335> <https://blackcatinformatics.ca/raf/report/1#tokens> "0"^^<http://www.w3.org/2001/XMLSchema#integer> .
<#unit/demo::alpha@src/lib.rs:1:0> <http://www.w3.org/1999/02/22-rdf-syntax-ns#type> <https://blackcatinformatics.ca/raf/report/1#Unit> .
<#unit/demo::alpha@src/lib.rs:1:0> <https://blackcatinformatics.ca/raf/report/1#body> <https://blackcatinformatics.ca/raf/census/nf/1/body/6bb022e241a79a281e80d6e233c0b8f61a027761c52bd4b0c8b232de92544609> .
<#unit/demo::alpha@src/lib.rs:1:0> <https://blackcatinformatics.ca/raf/report/1#file> "src/lib.rs" .
<#unit/demo::alpha@src/lib.rs:1:0> <https://blackcatinformatics.ca/raf/report/1#line> "1"^^<http://www.w3.org/2001/XMLSchema#integer> .
<#unit/demo::alpha@src/lib.rs:1:0> <https://blackcatinformatics.ca/raf/report/1#package> "demo" .
<#unit/demo::alpha@src/lib.rs:1:0> <https://blackcatinformatics.ca/raf/report/1#shipping> "true"^^<http://www.w3.org/2001/XMLSchema#boolean> .
<#unit/demo::alpha@src/lib.rs:1:0> <https://blackcatinformatics.ca/raf/report/1#startByte> "0"^^<http://www.w3.org/2001/XMLSchema#integer> .
<#unit/demo::alpha@src/lib.rs:1:0> <https://blackcatinformatics.ca/raf/report/1#symbol> "demo::alpha" .
<#unit/demo::alpha@src/lib.rs:1:0> <https://blackcatinformatics.ca/raf/report/1#tokens> "21"^^<http://www.w3.org/2001/XMLSchema#integer> .
<#unit/demo::beta@src/lib.rs:2:74> <http://www.w3.org/1999/02/22-rdf-syntax-ns#type> <https://blackcatinformatics.ca/raf/report/1#Unit> .
<#unit/demo::beta@src/lib.rs:2:74> <https://blackcatinformatics.ca/raf/report/1#body> <https://blackcatinformatics.ca/raf/census/nf/1/body/6bb022e241a79a281e80d6e233c0b8f61a027761c52bd4b0c8b232de92544609> .
<#unit/demo::beta@src/lib.rs:2:74> <https://blackcatinformatics.ca/raf/report/1#file> "src/lib.rs" .
<#unit/demo::beta@src/lib.rs:2:74> <https://blackcatinformatics.ca/raf/report/1#line> "2"^^<http://www.w3.org/2001/XMLSchema#integer> .
<#unit/demo::beta@src/lib.rs:2:74> <https://blackcatinformatics.ca/raf/report/1#package> "demo" .
<#unit/demo::beta@src/lib.rs:2:74> <https://blackcatinformatics.ca/raf/report/1#shipping> "true"^^<http://www.w3.org/2001/XMLSchema#boolean> .
<#unit/demo::beta@src/lib.rs:2:74> <https://blackcatinformatics.ca/raf/report/1#startByte> "74"^^<http://www.w3.org/2001/XMLSchema#integer> .
<#unit/demo::beta@src/lib.rs:2:74> <https://blackcatinformatics.ca/raf/report/1#symbol> "demo::beta" .
<#unit/demo::beta@src/lib.rs:2:74> <https://blackcatinformatics.ca/raf/report/1#tokens> "21"^^<http://www.w3.org/2001/XMLSchema#integer> .
<#unit/demo::digits@src/lib.rs:6:280> <http://www.w3.org/1999/02/22-rdf-syntax-ns#type> <https://blackcatinformatics.ca/raf/report/1#Unit> .
<#unit/demo::digits@src/lib.rs:6:280> <https://blackcatinformatics.ca/raf/report/1#file> "src/lib.rs" .
<#unit/demo::digits@src/lib.rs:6:280> <https://blackcatinformatics.ca/raf/report/1#line> "6"^^<http://www.w3.org/2001/XMLSchema#integer> .
<#unit/demo::digits@src/lib.rs:6:280> <https://blackcatinformatics.ca/raf/report/1#package> "demo" .
<#unit/demo::digits@src/lib.rs:6:280> <https://blackcatinformatics.ca/raf/report/1#shipping> "true"^^<http://www.w3.org/2001/XMLSchema#boolean> .
<#unit/demo::digits@src/lib.rs:6:280> <https://blackcatinformatics.ca/raf/report/1#startByte> "280"^^<http://www.w3.org/2001/XMLSchema#integer> .
<#unit/demo::digits@src/lib.rs:6:280> <https://blackcatinformatics.ca/raf/report/1#symbol> "demo::digits" .
<#unit/demo::digits@src/lib.rs:6:280> <https://blackcatinformatics.ca/raf/report/1#tokens> "1"^^<http://www.w3.org/2001/XMLSchema#integer> .
<#unit/demo::helper@src/lib.rs:3:147> <http://www.w3.org/1999/02/22-rdf-syntax-ns#type> <https://blackcatinformatics.ca/raf/report/1#Unit> .
<#unit/demo::helper@src/lib.rs:3:147> <https://blackcatinformatics.ca/raf/report/1#file> "src/lib.rs" .
<#unit/demo::helper@src/lib.rs:3:147> <https://blackcatinformatics.ca/raf/report/1#line> "3"^^<http://www.w3.org/2001/XMLSchema#integer> .
<#unit/demo::helper@src/lib.rs:3:147> <https://blackcatinformatics.ca/raf/report/1#package> "demo" .
<#unit/demo::helper@src/lib.rs:3:147> <https://blackcatinformatics.ca/raf/report/1#shipping> "true"^^<http://www.w3.org/2001/XMLSchema#boolean> .
<#unit/demo::helper@src/lib.rs:3:147> <https://blackcatinformatics.ca/raf/report/1#startByte> "147"^^<http://www.w3.org/2001/XMLSchema#integer> .
<#unit/demo::helper@src/lib.rs:3:147> <https://blackcatinformatics.ca/raf/report/1#symbol> "demo::helper" .
<#unit/demo::helper@src/lib.rs:3:147> <https://blackcatinformatics.ca/raf/report/1#tokens> "3"^^<http://www.w3.org/2001/XMLSchema#integer> .
<#unit/demo::one@src/lib.rs:4:194> <http://www.w3.org/1999/02/22-rdf-syntax-ns#type> <https://blackcatinformatics.ca/raf/report/1#Unit> .
<#unit/demo::one@src/lib.rs:4:194> <https://blackcatinformatics.ca/raf/report/1#file> "src/lib.rs" .
<#unit/demo::one@src/lib.rs:4:194> <https://blackcatinformatics.ca/raf/report/1#line> "4"^^<http://www.w3.org/2001/XMLSchema#integer> .
<#unit/demo::one@src/lib.rs:4:194> <https://blackcatinformatics.ca/raf/report/1#package> "demo" .
<#unit/demo::one@src/lib.rs:4:194> <https://blackcatinformatics.ca/raf/report/1#shim> <https://blackcatinformatics.ca/raf/census/nf/1/shim/203616cb54a3e53de4ca5100ce3cf2aad3b59e9421fc50c09bc93deb7c974725> .
<#unit/demo::one@src/lib.rs:4:194> <https://blackcatinformatics.ca/raf/report/1#shipping> "true"^^<http://www.w3.org/2001/XMLSchema#boolean> .
<#unit/demo::one@src/lib.rs:4:194> <https://blackcatinformatics.ca/raf/report/1#startByte> "194"^^<http://www.w3.org/2001/XMLSchema#integer> .
<#unit/demo::one@src/lib.rs:4:194> <https://blackcatinformatics.ca/raf/report/1#symbol> "demo::one" .
<#unit/demo::one@src/lib.rs:4:194> <https://blackcatinformatics.ca/raf/report/1#tokens> "6"^^<http://www.w3.org/2001/XMLSchema#integer> .
<#unit/demo::two@src/lib.rs:5:237> <http://www.w3.org/1999/02/22-rdf-syntax-ns#type> <https://blackcatinformatics.ca/raf/report/1#Unit> .
<#unit/demo::two@src/lib.rs:5:237> <https://blackcatinformatics.ca/raf/report/1#file> "src/lib.rs" .
<#unit/demo::two@src/lib.rs:5:237> <https://blackcatinformatics.ca/raf/report/1#line> "5"^^<http://www.w3.org/2001/XMLSchema#integer> .
<#unit/demo::two@src/lib.rs:5:237> <https://blackcatinformatics.ca/raf/report/1#package> "demo" .
<#unit/demo::two@src/lib.rs:5:237> <https://blackcatinformatics.ca/raf/report/1#shim> <https://blackcatinformatics.ca/raf/census/nf/1/shim/203616cb54a3e53de4ca5100ce3cf2aad3b59e9421fc50c09bc93deb7c974725> .
<#unit/demo::two@src/lib.rs:5:237> <https://blackcatinformatics.ca/raf/report/1#shipping> "true"^^<http://www.w3.org/2001/XMLSchema#boolean> .
<#unit/demo::two@src/lib.rs:5:237> <https://blackcatinformatics.ca/raf/report/1#startByte> "237"^^<http://www.w3.org/2001/XMLSchema#integer> .
<#unit/demo::two@src/lib.rs:5:237> <https://blackcatinformatics.ca/raf/report/1#symbol> "demo::two" .
<#unit/demo::two@src/lib.rs:5:237> <https://blackcatinformatics.ca/raf/report/1#tokens> "6"^^<http://www.w3.org/2001/XMLSchema#integer> .
```

A directory is read as a root of the tree at the current directory when it is
relative; an absolute directory is read as its parent's tree, and the file paths of
the report then begin with the directory's name, as they do for `crates`.

## Constraints

- Ordinary report readers require form 6. Selected query results have closed
  roots and admit only their selected units, matches and jobs; they are not
  complete Index carriers. Explicit layout conversion is separate from reading.
  <!-- raf:tested-by raf_census::test_crate::reports::native_scalar_readers_preserve_canonical_report_refusals_in_both_formats -->

- **Written source boundary.** The census reads Rust source only. Generated code and code behind macros that
  expand to items are compared as written, not as expanded.
  <!-- raf:tested-by raf_census::test_crate::units::written_units_exclude_generated_items_and_initializer_metadata_excludes_attributes -->

- **Macro token comparison.** Macro arguments are re-lexed as token streams and compared as tokens. A file
  whose macro arguments do not lex cannot reach the census, because `raf-source`
  must parse the file; a slice that does not lex is an error that names the file and
  line.
  <!-- raf:tested-by raf_census::test_crate::groups::renamed_locals_inside_macro_arguments_land_in_one_body_group,raf_census::test_crate::forms::an_unlexable_slice_is_a_source_error_with_a_valid_neighbour -->

- **Comment tokens.** A doc comment inside a body is the attribute tokens `# [ doc = "text" ]`, so its
  text counts; an ordinary comment is not a token.
  <!-- raf:tested-by raf_census::test_crate::forms::doc_comments_are_attribute_tokens_while_ordinary_comments_are_erased,raf_census::test_crate::forms::the_names_of_an_attribute_are_kept_beside_a_local_of_the_same_name -->

- **Minimum body and shim sizes.** A body shorter than `min_tokens` is never a `body` group, however many copies
  exist. Forwarders of 6 to 29 tokens are caught by the shim form instead.
  <!-- raf:tested-by raf_census::test_crate::units::min_tokens_decides_the_body_fingerprint_at_the_default_and_at_ten,raf_census::test_crate::forms::shim_forms_exist_for_six_to_twenty_nine_tokens -->

- **Fingerprint equality assumptions.** Body and shim fingerprints carry all 256 BLAKE3 bits. Identity assumes the
  collision resistance of BLAKE3; this is not a proof that two token sequences
  are equal. A ledger also records member symbols. Human abbreviated
  prefixes provide no collision-resistance guarantee.
  <!-- raf:tested-by raf_census::test_crate::forms::the_digest_is_blake3_of_length_prefixed_tokens,raf_census::test_crate::forms::human_abbreviations_do_not_replace_complete_identity -->

- **Named fingerprint kinds.** The `table` and `rule` kinds carry names, not hashes.
  <!-- raf:tested-by raf_census::test_crate::forms::a_fingerprint_displays_and_parses_back -->

- **Native collection ownership.** Census unit collection uses a fresh native thread. The completed workspace is
  borrowed there, while Tree access stays on the caller's thread without a Send or Sync
  requirement. This ownership boundary is not a thread-free or complete portable-core
  guarantee. Standalone Normalizer and Tower calls still register lexer source on
  their caller thread; their returned forms contain owned text and ranges, not spans.
  <!-- raf:tested-by raf_census::test_crate::units::loading_a_tree_with_caller_local_state_needs_no_sync_bound,raf_census::test_crate::units::a_held_standalone_tower_keeps_its_forms_and_print_across_census_loads -->

- **Shared-target unit identity.** A unit that several targets reach is one unit; the census never counts a shared
  module once per target.
  <!-- raf:tested-by raf_census::test_crate::units::a_module_declared_by_a_library_and_a_binary_is_one_unit,raf_census::test_crate::units::a_support_module_shared_by_two_test_binaries_is_one_unit_that_does_not_ship -->

- **Shim grouping boundary.** A shim candidate never joins a body group, so a 20-token forwarder is judged by
  its shim form alone.
  <!-- raf:tested-by raf_census::test_crate::groups::a_forwarder_at_min_tokens_joins_a_shim_group_and_never_a_body_group -->

- **Lexical failure.** A slice that does not lex is an error that names the file and line; the census does
  not skip it. A signature or an item that does not parse never reaches the census:
  `raf-source` refuses the file when it loads.
  <!-- raf:tested-by raf_census::test_crate::forms::an_unlexable_slice_is_a_source_error_with_a_valid_neighbour -->

- **Initializer-only metadata.** A constant or a static has no print and no fingerprint. Its integer constants,
  strings and tables come from its initialiser expression only, never from its type
  or attributes.
  <!-- raf:tested-by raf_census::test_crate::units::written_units_exclude_generated_items_and_initializer_metadata_excludes_attributes,raf_census::test_crate::units::a_constant_whose_type_names_a_number_does_not_hold_it,raf_census::test_crate::units::each_kind_yields_one_unit_with_every_field -->

- **Lossy byte-string metadata.** A string literal that is not valid UTF-8 is read lossily and never names a table.
  <!-- raf:tested-by raf_census::test_crate::units::byte_strings_and_c_strings_are_strings -->

- **Whole-body name binding.** A name that no pattern, closure, local declaration, label, lifetime, metavariable
  or named macro argument binds is an item name and is kept, so a body that uses an
  item the census cannot see bound is compared by that item's name. A name is bound
  for the whole body, not for one scope: two uses of one name are one name.
  <!-- raf:tested-by raf_census::test_crate::forms::local_binding_names_apply_to_the_whole_body_beside_preserved_unbound_items,raf_census::test_crate::forms::every_registered_pair_compares_as_registered -->

- **Source-owned signature facts.** The census parses no signature and no item. The names a function's parameters bind
  and the range of a constant's initialiser are facts of the one parse of
  `raf-source` (`Item::parameter_bindings`, `Item::initializer`), which runs on its
  own 64 MiB stack under its recursion budget; a signature that exceeds the budget
  is an `Error::Load` that names the budget, and no signature of any depth can
  overflow the stack of the caller of `Census::load`, a 2 MiB test thread included.
  <!-- raf:tested-by raf_census::test_crate::units::a_deep_signature_loads_on_a_small_stack_and_beyond_the_budget_is_refused,raf_census::test_crate::units::a_deep_constant_type_loads_on_a_small_stack -->

- **Bounded body lexing.** What the census itself lexes is a body or an initialiser, whose nesting is
  bounded by `MAX_NESTING` (128) and by the delimiter budget of `raf-source`, which
  the file has already passed.
  <!-- raf:tested-by raf_census::test_crate::forms::nesting_at_the_budget_lexes_and_one_deeper_is_refused -->

- **Collection worker teardown.** Collection owns a fresh thread with a 2 MiB stack.
  Worker teardown releases its thread-local span table on success, collection error
  and unwinding; caller-owned spans remain valid. No global span invalidation is
  performed by Census::load.
  <!-- raf:tested-by raf_census::units::tests::collection_worker_tears_down_on_normalization_success_and_error_beside_a_preserved_caller_span,raf_census::units::tests::collection_worker_panic_keeps_its_payload_and_tears_down_without_invalidating_caller_spans,raf_census::test_crate::units::loading_one_tree_twice_preserves_the_callers_span_storage_and_unit_results -->


## Explanation

The [closed report shape](../architecture/normal-form.md#reports) uses a layout
version independently of fingerprint identity. Counted debt distinguishes several
physical cfg sites sharing one canonical symbol, so it needs explicit owned
multiplicity rows. Report form 3 states that shape change. Baseline/index snapshot
IRIs include their report layout, while the source fingerprints retain normal
form 1. Strict layout refusal prevents older readers from interpreting a changed
closed schema as their original contract.


The lexer owns thread-local source storage, while its input Tree may own
caller-local state. Loading that Tree before borrowing the completed workspace in
a collection worker keeps both ownership boundaries explicit. Ending the worker
releases the census's lexical storage without resetting unrelated caller spans.
Only owned text, ranges and fingerprints leave it. This native lifetime decision
does not provide a thread-free execution model.

Seven copies of one helper census had diverged across the Blackcat repositories,
each with its own normal form. A fingerprint recorded in one repository meant
nothing in another, and a change to a normaliser silently moved every ledger row.
Version 1 unifies them from the strongest parts of each: the structural form,
value form and literal tier of the largest copy, and the `shim_key` refinement that
stops trait-implementation methods and `Self::` forwarders from forming false
groups.

Versioning the form is what makes the ledger trustworthy. A fingerprint is only
comparable inside one version, so the version is written in the ledger and the
census refuses a mismatch instead of reporting spurious drift. Golden tests turn
the version-bump rule from a convention into a check: a normaliser change that
moves a fingerprint fails until the version moves with it.

The fixed selection policy is justified by [counted corpus evidence](../census-selection.md),
with machine-readable [RDF counts](../data/census-selection.ttl). A 20-token body
floor removes large small-overload groups before the marginal reduction flattens.
Literal tier 30 is the lowest sampled tier without a labelled distinct merge;
raising it loses labelled equal pairs. Shim bounds 6–29 avoid trivial result
constructors and preserve short fixed-argument forwarding. These are conservative
tradeoffs over written bodies, with no claim of measured real-source precision.
`Tower::literal_values` exposes the production candidate forms on demand; normal
loads retain the single fixed policy.

## Verification

The existing scalar-report case round-trips all three query kinds in both
carriers, including zero copies, repeated physical symbols and absent hashes.
It refuses unknown selectors, unrelated fields and contradictory roles/counts.
The report-reader fuzz target exercises the current valid and invalid seeds
alongside query result parsing.
<!-- raf:tested-by raf_census::test_crate::reports::native_scalar_readers_preserve_canonical_report_refusals_in_both_formats -->

Report fixtures pin layout 6. Ordinary report readers refuse layouts 1 through
5 and a newer layout beside successful round trips of the current layout.
The layout 5 conversion checks the original digest and literal bytes.
Normal-form golden tests continue to pin the fingerprint bytes.

Native hash adoption retains the complete normal-form fingerprints, human
abbreviations, report body digests and selection identities. The hand-framed
digest, immutable normal-form goldens, report fixtures and selection counts
exercise those actual callers without changing the encoding or normal-form
version.

Public loading preserves a live caller span after successful loading and a
workspace-load refusal, and held standalone forms keep their bytes and prints. A
Cell-backed Tree loads without a Sync bound. Repeated loads preserve unit results
and add no caller lexer registrations: the locked lexer's parsed-file ordinals
advance only for the caller probes. File-relative byte offsets are not a measure
of retained storage. The collection-worker adapter runs the real normalizer at its
nesting limit and refuses the next depth, with worker-local TLS destruction
observed on both paths. A panic retains its typed payload and destroys worker TLS
before it resumes on the caller. These are lifetime observations, not RSS or
allocation-byte measurements. Spawn-error formatting retains an I/O error source
and escapes controls beside a plain diagnostic neighbor.

- A count-tool test pins the labelled fixture corpus and relates its default
  selection directly to production prints. Full-suffix identity tests show two
  hashes sharing a human prefix remain distinct; parser refusals escape controls
  beside valid names.
- Golden tests pin the fingerprint of every fixture under `normal_form = 1`, beside
  a manifest of the encoding, the passes, the levels, the thresholds and the word
  lists. They fail when a fixture has no pinned value, when a pinned value has no
  fixture and when a pinned value moves. Every form has fixtures: structural,
  value, literal tier, shim and macro arguments.
- Fixture pairs differing only in bound names, parameter names, parameter order,
  borrows, clones and a `let` type annotation fingerprint equal, with the level at
  which they first become equal registered; there is one pair for each form of
  binder (`let`, a tuple or struct pattern, a closure parameter, `for`, a `match`
  arm, `if let`, `while let`, a `name @ pattern` binding, a label, a lifetime, a local function and a local
  type, a call to a bound closure, a bound name that shadows an item). Pairs
  differing in a method name, a field name, a called function, a function passed by
  name, a lowercase static or a struct field (`S { x }` and `S { y }`) fingerprint
  different. A property test checks that
  equality at a finer level implies equality at every coarser one for slices with
  the same parameter list. `explain` gives the finest level from which every coarser
  level is equal, so the same text under reordered parameters is equal from the
  literal tier and differs through the shim level.
- Pairs whose two sides straddle a threshold only through erased noise fingerprint
  equal: one across the literal tier and one across `min_tokens`, at the default and
  at 10, and the shim bounds count the value form too.
- Loaded workspaces show that bodies applying different functions, or reading
  different lowercase statics, are in no common group beside a renamed-local
  neighbour that does group, that two clamps whose block follows a constant in the
  head are in one group, that copies with reordered parameters are in one group,
  and that forwarders with a different argument order have different shim keys.
- A fixture of two 25-token bodies that differ only in a string literal
  fingerprints different, and the same pair at 35 tokens fingerprints equal.
- Shim fixtures cover the 5, 6, 29 and 30 token boundaries, a two-statement and a
  `let` body without a shim form, a trait-implementation method and a `Self::`
  forwarder each beside a neighbour that does group, a closure body with a `let`
  inside an argument that is still a candidate, and a module reached by two targets
  as one unit.
- Doc comment fixtures show two bodies that differ only in a renamed local, each
  with an inner doc comment, fingerprinting equal, and bodies whose doc comment text
  differs fingerprinting different. A test over a loaded workspace shows two
  functions that differ only in locals renamed inside `format!`, `vec!` and
  `assert_eq!` arguments in one body group, beside a neighbour that calls another
  method and is not in it.
- A fixture with a `0x`-spelled and a decimal-spelled constant yields one constant
  value.
- `check_normal_form` is tested with 0 and 2 (refused, the message naming both
  versions and `cargo raf-census migrate`) and with 1 (accepted). `CensusOptions` is
  tested with `min_tokens` 0 (refused) and 1 (accepted), with the defaults, and with
  a file above and a file at `max_file_bytes`.
- Grouping-scope tests over one two-package workspace show that the complete
  scope groups every copy and writes the pinned report bytes; that excluding test
  items drops each test-only form a library reaches, keeps `any(test, unix)` and
  keeps integration-test and example copies, `#[test]` functions included; and
  that excluding a directory drops only the library copy under it while a job
  still counts that copy. Excluded items remain units. A file that the library
  reaches under `cfg(test)` and an integration test reaches through `#[path]`
  keeps its group, and test-only forwarders leave their shim group while library
  forwarders keep theirs. Empty, dot and path directory names refuse beside a
  plain name.
- Grouping tests show groups of one are dropped, the order of groups and members,
  the hex tables of each form and case beside the near misses that are not tables,
  and the shared constants across packages.
- A job fixture over one workspace yields a `Home` for the home, a `Home` for an
  entry point, a `Variant`, a `Copy`, and a `Copy` for a unit holding the forbidden
  constant by value, with a copy count of 2, and a job that matches nothing has no
  matches.
- The reports are tested for byte-identical output over two fresh loads, including
  a three-package workspace with nested modules, a binary, cfg alternatives and
  groups across packages, loaded from memory and from disk copies written in
  opposite orders; an absolute directory and its relative spelling give the same
  bytes, and a moved item or another directory name gives different bytes. The
  reports are tested for both canonical RDF 1.2 formats. Negative
  fixtures refuse unknown predicates/classes, missing, repeated and mistyped
  properties, inconsistent matches, node names, unsupported constructs, respacing
  and edits without a fresh digest; the canonical neighbours read. Retained
  registry purrdf-rdf N-Triples pins preserve term spellings, including awkward
  escaped names, under explicit report-version and snapshot-IRI projection.
  The original pins came from a distinct revision of the same parser family;
  the layout projection does not claim another parser execution.
  The Examples above are the exact output of the `baseline` example.
- A page test reads the architecture page and fails when it does not name every
  pass, level, threshold with its value, value adapter, closed report shape and
  encoding id. Every required baseline or index shape property has a missing-property fixture and
  an unknown-property neighbour against the same production shape validator.

<!-- raf:generated:verification-matrix -->
| Item | Kind | Section |
| --- | --- | --- |
| `cargo_raf_census::command::tests::a_refusal_whose_staged_file_stays_behind_reports_both` | test | [Usage](#usage) |
| `cargo_raf_census::command::tests::replace_ledger_refuses_a_ledger_changed_after_reseal_read_it_and_removes_its_staged_file` | test | [Usage](#usage) |
| `cargo_raf_census::command::tests::replace_ledger_refuses_a_ledger_it_cannot_read_again_and_removes_its_staged_file` | test | [Usage](#usage) |
| `cargo_raf_census::test_crate::delivery::reseal::in_place_keeps_the_ledger_permissions` | test | [Usage](#usage) |
| `cargo_raf_census::test_crate::delivery::reseal::in_place_refuses_a_leftover_temporary_file_and_names_its_remedy` | test | [Usage](#usage) |
| `cargo_raf_census::test_crate::delivery::reseal::in_place_refuses_a_symbolic_link_and_leaves_its_target_unchanged` | test | [Usage](#usage) |
| `cargo_raf_census::test_crate::delivery::reseal::in_place_refuses_an_emptied_required_field_and_leaves_the_ledger_byte_identical` | test | [Usage](#usage) |
| `cargo_raf_census::test_crate::delivery::reseal::in_place_replaces_an_edited_ledger_with_one_the_ledger_reader_accepts` | test | [Usage](#usage) |
| `cargo_raf_census::test_crate::delivery::reseal::out_refuses_an_n_triples_destination_and_an_existing_file_and_writes_a_new_turtle_one` | test | [Usage](#usage) |
| `raf_census::census::tests::unexpanded_inventory_retains_only_selected_packages_and_stays_separate_from_units` | test | [Contract](#contract), [Examples](#examples) |
| `raf_census::error::tests::an_options_error_has_no_nested_source` | test | [Verification](#verification) |
| `raf_census::error::tests::each_variant_renders_its_facts` | test | [Contract](#contract) |
| `raf_census::example_crate::baseline` | example target | [Usage](#usage) |
| `raf_census::example_crate::goldens` | example target | [Verification](#verification) |
| `raf_census::example_crate::selection` | example target | [Verification](#verification) |
| `raf_census::group::tests::digest_suffixes_are_distinct_group_keys` | test | [Contract](#contract) |
| `raf_census::group::tests::members_order_by_symbol_then_file_then_line` | test | [Contract](#contract) |
| `raf_census::normalize::literal::tests::an_integer_beyond_u128_is_still_an_int` | test | [Verification](#verification) |
| `raf_census::normalize::literal::tests::binary_and_octal_native_values_keep_exact_width_and_syntax_neighbors` | test | [Verification](#verification) |
| `raf_census::normalize::literal::tests::each_literal_kind_has_its_name` | test | [Verification](#verification) |
| `raf_census::normalize::literal::tests::floats_and_strings_are_not_integers` | test | [Verification](#verification) |
| `raf_census::normalize::literal::tests::spellings_of_one_value_respell_alike` | test | [Verification](#verification) |
| `raf_census::options::tests::defaults_are_twenty_tokens_and_eight_mebibytes` | test | [Contract](#contract) |
| `raf_census::options::tests::excluded_directories_are_plain_names_matched_only_above_the_file` | test | [Contract](#contract) |
| `raf_census::options::tests::max_file_bytes_is_set` | test | [Verification](#verification) |
| `raf_census::options::tests::zero_min_tokens_is_refused_and_one_is_accepted` | test | [Contract](#contract) |
| `raf_census::report::mint::tests::fragments_are_ascii_and_percent_encode_reserved_bytes` | test | [Verification](#verification) |
| `raf_census::report::mint::tests::fragments_are_injective_over_their_separators` | test | [Verification](#verification) |
| `raf_census::report::read::tests::the_graph_of_each_example_is_its_pinned_triple_set` | test | [Verification](#verification) |
| `raf_census::report::shape::tests::every_required_shape_property_has_a_missing_and_unknown_neighbor` | test | [Verification](#verification) |
| `raf_census::test_crate::census_gate::source_items::the_index_and_the_job_state_a_match_outside_a_body_with_its_place` | test | [Contract](#contract) |
| `raf_census::test_crate::forms::a_fingerprint_displays_and_parses_back` | test | [Contract](#contract), [Constraints](#constraints) |
| `raf_census::test_crate::forms::a_fingerprint_refuses_every_malformed_spelling` | test | [Verification](#verification) |
| `raf_census::test_crate::forms::a_fixture_named_for_a_size_has_that_many_value_tokens` | test | [Verification](#verification) |
| `raf_census::test_crate::forms::a_shim_candidate_keeps_its_body_print_and_the_shim_print_differs_by_callee` | test | [Verification](#verification) |
| `raf_census::test_crate::forms::an_unlexable_slice_is_a_source_error_with_a_valid_neighbour` | test | [Contract](#contract), [Constraints](#constraints) |
| `raf_census::test_crate::forms::below_the_tier_the_final_sequence_keeps_literals_and_above_it_abstracts_them` | test | [Contract](#contract) |
| `raf_census::test_crate::forms::copies_with_reordered_parameters_share_a_body_print_and_forwarders_keep_their_order` | test | [Verification](#verification) |
| `raf_census::test_crate::forms::doc_comments_are_attribute_tokens_while_ordinary_comments_are_erased` | test | [Constraints](#constraints) |
| `raf_census::test_crate::forms::every_registered_pair_compares_as_registered` | test | [Contract](#contract), [Constraints](#constraints) |
| `raf_census::test_crate::forms::every_threshold_counts_the_value_form` | test | [Contract](#contract) |
| `raf_census::test_crate::forms::explain_names_the_levels_and_the_first_differing_token_with_its_line` | test | [Verification](#verification) |
| `raf_census::test_crate::forms::explain_reports_reordered_parameters_as_equal_from_the_literal_tier` | test | [Verification](#verification) |
| `raf_census::test_crate::forms::fingerprint_refusals_escape_untrusted_controls_beside_valid_names` | test | [Verification](#verification) |
| `raf_census::test_crate::forms::fingerprints_sort_by_kind_then_value` | test | [Verification](#verification) |
| `raf_census::test_crate::forms::human_abbreviations_do_not_replace_complete_identity` | test | [Contract](#contract), [Constraints](#constraints) |
| `raf_census::test_crate::forms::literal_value_introspection_selects_the_production_default` | test | [Verification](#verification) |
| `raf_census::test_crate::forms::local_binding_names_apply_to_the_whole_body_beside_preserved_unbound_items` | test | [Constraints](#constraints) |
| `raf_census::test_crate::forms::nesting_at_the_budget_lexes_and_one_deeper_is_refused` | test | [Constraints](#constraints) |
| `raf_census::test_crate::forms::parameters_and_locals_are_numbered_together_by_first_appearance` | test | [Contract](#contract) |
| `raf_census::test_crate::forms::self_callee_query_distinguishes_generic_types_from_calls` | test | [Contract](#contract) |
| `raf_census::test_crate::forms::self_is_not_a_parameter_and_a_field_named_like_one_is_kept` | test | [Contract](#contract) |
| `raf_census::test_crate::forms::shim_forms_exist_for_six_to_twenty_nine_tokens` | test | [Contract](#contract), [Constraints](#constraints) |
| `raf_census::test_crate::forms::the_body_print_needs_min_tokens` | test | [Contract](#contract) |
| `raf_census::test_crate::forms::the_digest_is_blake3_of_length_prefixed_tokens` | test | [Contract](#contract), [Constraints](#constraints) |
| `raf_census::test_crate::forms::the_literal_tier_boundary_is_thirty_value_tokens` | test | [Contract](#contract) |
| `raf_census::test_crate::forms::the_names_of_an_attribute_are_kept_beside_a_local_of_the_same_name` | test | [Constraints](#constraints) |
| `raf_census::test_crate::forms::the_tower_is_monotone_over_every_registry_pair` | test | [Verification](#verification) |
| `raf_census::test_crate::forms::the_value_adapters_are_the_eleven_of_the_page` | test | [Contract](#contract) |
| `raf_census::test_crate::forms::the_value_form_keeps_binary_operators_and_drops_borrows` | test | [Contract](#contract) |
| `raf_census::test_crate::golden::every_fixture_fingerprint_is_pinned` | test | [Contract](#contract) |
| `raf_census::test_crate::golden::the_manifest_is_pinned` | test | [Contract](#contract) |
| `raf_census::test_crate::golden::the_pin_check_names_an_unpinned_orphan_moved_and_duplicated_entry` | test | [Verification](#verification) |
| `raf_census::test_crate::golden::the_pinned_version_is_the_implemented_one` | test | [Verification](#verification) |
| `raf_census::test_crate::grouping_scope::a_unit_with_any_kept_reach_still_groups_and_test_only_forwarders_leave_shim_groups` | test | [Contract](#contract) |
| `raf_census::test_crate::grouping_scope::excluding_a_directory_drops_only_library_files_under_it` | test | [Contract](#contract) |
| `raf_census::test_crate::grouping_scope::excluding_test_items_drops_library_test_code_and_keeps_test_targets` | test | [Contract](#contract) |
| `raf_census::test_crate::grouping_scope::the_complete_scope_groups_every_copy_and_keeps_its_reports_unchanged` | test | [Contract](#contract) |
| `raf_census::test_crate::groups::a_block_after_a_constant_in_a_head_is_a_block_and_its_locals_are_renamed` | test | [Verification](#verification) |
| `raf_census::test_crate::groups::a_constant_in_one_package_is_not_shared` | test | [Contract](#contract) |
| `raf_census::test_crate::groups::a_forwarder_at_min_tokens_joins_a_shim_group_and_never_a_body_group` | test | [Contract](#contract), [Constraints](#constraints) |
| `raf_census::test_crate::groups::a_function_holding_a_table_is_reported_by_its_symbol` | test | [Verification](#verification) |
| `raf_census::test_crate::groups::a_job_classifies_home_entry_point_variant_and_copies` | test | [Contract](#contract) |
| `raf_census::test_crate::groups::a_job_that_matches_nothing_has_an_empty_list` | test | [Contract](#contract) |
| `raf_census::test_crate::groups::a_real_struct_literal_keeps_its_field_names` | test | [Verification](#verification) |
| `raf_census::test_crate::groups::a_shim_id_matches_the_units_that_group_under_it_and_not_the_excluded_ones` | test | [Verification](#verification) |
| `raf_census::test_crate::groups::bodies_that_apply_different_functions_share_no_group_but_renamed_locals_do` | test | [Verification](#verification) |
| `raf_census::test_crate::groups::bodies_that_read_different_lowercase_statics_share_no_group` | test | [Verification](#verification) |
| `raf_census::test_crate::groups::bodies_under_min_tokens_never_group` | test | [Contract](#contract) |
| `raf_census::test_crate::groups::constants_above_ffff_in_two_packages_are_shared` | test | [Contract](#contract) |
| `raf_census::test_crate::groups::copies_that_differ_by_erased_noise_group_across_the_literal_tier` | test | [Verification](#verification) |
| `raf_census::test_crate::groups::copies_that_reorder_their_parameters_share_a_body_group` | test | [Verification](#verification) |
| `raf_census::test_crate::groups::every_form_of_a_hex_table_is_reported_in_both_cases` | test | [Contract](#contract) |
| `raf_census::test_crate::groups::forwarders_keep_their_argument_order_in_the_shim_key` | test | [Verification](#verification) |
| `raf_census::test_crate::groups::groups_of_one_are_dropped_and_members_follow_symbol_order` | test | [Contract](#contract) |
| `raf_census::test_crate::groups::groups_order_by_count_then_tokens_then_fingerprint` | test | [Contract](#contract) |
| `raf_census::test_crate::groups::jobs_match_shim_and_table_fingerprints` | test | [Contract](#contract) |
| `raf_census::test_crate::groups::near_misses_of_a_hex_table_are_not_reported` | test | [Contract](#contract) |
| `raf_census::test_crate::groups::renamed_locals_inside_macro_arguments_land_in_one_body_group` | test | [Constraints](#constraints) |
| `raf_census::test_crate::groups::shared_constants_run_by_value_ascending` | test | [Contract](#contract) |
| `raf_census::test_crate::groups::shim_groups_use_the_shim_key_and_skip_trait_impls_and_self_forwarders` | test | [Verification](#verification) |
| `raf_census::test_crate::ledger_evidence::a_corrected_row_is_stale_until_resealed_and_then_reads_back` | test | [Usage](#usage) |
| `raf_census::test_crate::ledger_evidence::a_refused_row_refuses_the_reseal_and_names_its_predicate_and_row` | test | [Usage](#usage) |
| `raf_census::test_crate::ledger_evidence::a_removed_row_is_sealed_out_of_the_ledger` | test | [Usage](#usage) |
| `raf_census::test_crate::ledger_evidence::an_added_row_is_sealed_into_the_ledger` | test | [Usage](#usage) |
| `raf_census::test_crate::ledger_evidence::resealing_an_unedited_ledger_returns_its_own_canonical_text` | test | [Usage](#usage) |
| `raf_census::test_crate::migration_legacy::ambiguous_aliases_bad_layouts_and_wrong_report_inputs_refuse_without_partial_success` | test | [Contract](#contract), [Examples](#examples) |
| `raf_census::test_crate::page::the_page_names_every_pass_level_and_the_encoding` | test | [Verification](#verification) |
| `raf_census::test_crate::page::the_page_names_every_threshold_with_its_value` | test | [Verification](#verification) |
| `raf_census::test_crate::page::the_page_names_every_value_adapter_and_weak_keyword` | test | [Verification](#verification) |
| `raf_census::test_crate::page::the_page_states_that_every_threshold_counts_the_value_form` | test | [Verification](#verification) |
| `raf_census::test_crate::page::the_page_states_the_closed_shape_of_every_report` | test | [Verification](#verification) |
| `raf_census::test_crate::page::the_page_states_the_renaming_and_numbering_rules` | test | [Verification](#verification) |
| `raf_census::test_crate::page::the_shape_table_is_the_reader_shape` | test | [Verification](#verification) |
| `raf_census::test_crate::reports::a_report_of_another_report_form_is_refused_naming_both` | test | [Contract](#contract) |
| `raf_census::test_crate::reports::a_shared_constant_is_an_integer` | test | [Verification](#verification) |
| `raf_census::test_crate::reports::an_absolute_directory_reports_the_same_as_the_relative_spelling` | test | [Verification](#verification) |
| `raf_census::test_crate::reports::an_edited_or_respaced_text_is_not_a_report` | test | [Contract](#contract) |
| `raf_census::test_crate::reports::an_index_is_not_a_baseline` | test | [Verification](#verification) |
| `raf_census::test_crate::reports::an_index_of_another_normal_form_reads_and_keeps_its_version` | test | [Contract](#contract) |
| `raf_census::test_crate::reports::awkward_names_round_trip` | test | [Verification](#verification) |
| `raf_census::test_crate::reports::canonical_line_diagnostics_preserve_crlf_and_the_final_newline` | test | [Verification](#verification) |
| `raf_census::test_crate::reports::canonical_reports_preserve_golden_output_documentation_and_roundtrip` | test | [Contract](#contract) |
| `raf_census::test_crate::reports::closed_report_shapes_refuse_unknown_missing_mistyped_or_misowned_assertions` | test | [Contract](#contract) |
| `raf_census::test_crate::reports::constructs_outside_the_profile_are_not_a_report` | test | [Verification](#verification) |
| `raf_census::test_crate::reports::decoded_control_characters_are_escaped_in_report_diagnostics` | test | [Verification](#verification) |
| `raf_census::test_crate::reports::duplicate_job_ids_are_refused` | test | [Verification](#verification) |
| `raf_census::test_crate::reports::native_scalar_readers_preserve_canonical_report_refusals_in_both_formats` | test | [Contract](#contract), [Constraints](#constraints) |
| `raf_census::test_crate::reports::the_index_renders_the_classified_matches_of_every_job` | test | [Contract](#contract) |
| `raf_census::test_crate::reports::the_writer_refuses_a_value_outside_the_shape` | test | [Contract](#contract) |
| `raf_census::test_crate::reports::two_cfg_alternatives_on_one_line_have_distinct_unit_nodes` | test | [Contract](#contract) |
| `raf_census::test_crate::reports::two_fresh_loads_of_a_multi_package_workspace_give_identical_bytes` | test | [Verification](#verification) |
| `raf_census::test_crate::reports::two_fresh_loads_of_the_fixtures_give_identical_bytes` | test | [Verification](#verification) |
| `raf_census::test_crate::selection::fixture_counts_are_pinned_and_default_selection_matches_production` | test | [Verification](#verification) |
| `raf_census::test_crate::units::a_constant_whose_type_names_a_number_does_not_hold_it` | test | [Constraints](#constraints) |
| `raf_census::test_crate::units::a_deep_constant_type_loads_on_a_small_stack` | test | [Constraints](#constraints) |
| `raf_census::test_crate::units::a_deep_signature_loads_on_a_small_stack_and_beyond_the_budget_is_refused` | test | [Constraints](#constraints) |
| `raf_census::test_crate::units::a_held_standalone_tower_keeps_its_forms_and_print_across_census_loads` | test | [Constraints](#constraints) |
| `raf_census::test_crate::units::a_module_declared_by_a_library_and_a_binary_is_one_unit` | test | [Contract](#contract), [Constraints](#constraints) |
| `raf_census::test_crate::units::a_self_call_at_any_depth_removes_the_shim_key` | test | [Verification](#verification) |
| `raf_census::test_crate::units::a_support_module_shared_by_two_test_binaries_is_one_unit_that_does_not_ship` | test | [Contract](#contract), [Constraints](#constraints) |
| `raf_census::test_crate::units::a_turbofish_call_is_a_forwarder_and_keeps_its_key_beside_a_twin` | test | [Verification](#verification) |
| `raf_census::test_crate::units::a_unit_is_found_by_symbol` | test | [Verification](#verification) |
| `raf_census::test_crate::units::a_workspace_without_roots_does_not_load` | test | [Verification](#verification) |
| `raf_census::test_crate::units::byte_strings_and_c_strings_are_strings` | test | [Contract](#contract), [Constraints](#constraints) |
| `raf_census::test_crate::units::caller_spans_survive_a_refused_census_load` | test | [Verification](#verification) |
| `raf_census::test_crate::units::caller_spans_survive_a_successful_census_load` | test | [Verification](#verification) |
| `raf_census::test_crate::units::each_kind_yields_one_unit_with_every_field` | test | [Contract](#contract), [Constraints](#constraints) |
| `raf_census::test_crate::units::every_spelling_of_an_integer_is_one_constant` | test | [Verification](#verification) |
| `raf_census::test_crate::units::file_context_names_package_path_and_shipping` | test | [Contract](#contract) |
| `raf_census::test_crate::units::file_context_names_the_target_kinds_that_reach_the_file` | test | [Contract](#contract) |
| `raf_census::test_crate::units::hex_tables_are_read_from_strings_and_arrays` | test | [Verification](#verification) |
| `raf_census::test_crate::units::loading_a_tree_with_caller_local_state_needs_no_sync_bound` | test | [Constraints](#constraints) |
| `raf_census::test_crate::units::loading_one_tree_twice_preserves_the_callers_span_storage_and_unit_results` | test | [Constraints](#constraints) |
| `raf_census::test_crate::units::max_file_bytes_caps_a_file_and_the_cap_itself_loads` | test | [Contract](#contract) |
| `raf_census::test_crate::units::min_tokens_counts_the_value_form_so_erased_noise_never_straddles_it` | test | [Verification](#verification) |
| `raf_census::test_crate::units::min_tokens_decides_the_body_fingerprint_at_the_default_and_at_ten` | test | [Contract](#contract), [Constraints](#constraints) |
| `raf_census::test_crate::units::parameters_of_every_pattern_are_renamed` | test | [Verification](#verification) |
| `raf_census::test_crate::units::self_type_arguments_keep_shim_keys_beside_generic_self_callees` | test | [Contract](#contract) |
| `raf_census::test_crate::units::shim_keys_are_absent_for_trait_impl_methods_and_self_forwarders` | test | [Contract](#contract) |
| `raf_census::test_crate::units::shipping_is_true_when_any_reach_ships_and_the_shipping_path_is_the_symbol` | test | [Contract](#contract) |
| `raf_census::test_crate::units::strings_carry_their_absolute_lines` | test | [Verification](#verification) |
| `raf_census::test_crate::units::test_code_of_a_shipping_target_does_not_ship` | test | [Verification](#verification) |
| `raf_census::test_crate::units::this_repositorys_own_crates_load_into_distinct_units` | test | [Verification](#verification) |
| `raf_census::test_crate::units::written_units_exclude_generated_items_and_initializer_metadata_excludes_attributes` | test | [Constraints](#constraints) |
| `raf_census::units::tests::collection_worker_panic_keeps_its_payload_and_tears_down_without_invalidating_caller_spans` | test | [Contract](#contract), [Constraints](#constraints) |
| `raf_census::units::tests::collection_worker_tears_down_on_normalization_success_and_error_beside_a_preserved_caller_span` | test | [Constraints](#constraints) |
| `raf_census::version::tests::other_versions_are_refused_naming_both_and_the_migration` | test | [Contract](#contract) |
| `raf_census::version::tests::the_implemented_version_is_one` | test | [Contract](#contract) |
| `raf_census::version::tests::the_implemented_version_passes` | test | [Contract](#contract) |
<!-- raf:generated:end -->
