---
# SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
# SPDX-License-Identifier: CC-BY-4.0
type: Capability
id: cap:workplan-document-model
title: "Workplan document model"
description: "Capability and change documents, the four states, PROPOSED blocks, the graph, binding resolution and the check rules."
state: delivered
bindings:
  code:
    - raf_workplan::architecture
    - raf_workplan::Workplan::architecture_models
    - raf_workplan::Workplan::relate
    - raf_workplan::Workplan::unloaded
    - raf_workplan::load::load
    - raf_workplan::Workplan
    - raf_workplan::Workplan::load
    - raf_workplan::Workplan::authoring_dataset
    - raf_workplan::authoring
    - raf_workplan::authoring::repository_from_dataset
    - raf_workplan::authoring::RepositoryAuthoring
    - raf_workplan::authoring::Error
    - raf_workplan::Workplan::check
    - raf_workplan::Workplan::status
    - raf_workplan::Finding
    - raf_workplan::Graph
    - raf_workplan::Graph::code_of
    - raf_workplan::Graph::capabilities_of
    - raf_workplan::Graph::tests_for
    - raf_workplan::Graph::sections_of
    - raf_workplan::Graph::linking_sections
    - raf_workplan::Roadmap
    - raf_workplan::LinkContext
    - raf_workplan::Gate
    - raf_workplan::Gate::workspace
    - raf_workplan::Gate::assert_clean
    - raf_workplan::plain::check
    - raf_workplan::refs::banned_in_line
    - raf_workplan::Workplan::evidence
    - raf_workplan::Workplan::assessments
    - raf_workplan::Workplan::coverage
    - raf_workplan::Graph::evidence_of
    - raf_workplan::Graph::claims_on
    - raf_workplan::Graph::tested_by
    - raf_workplan::TestedByEdge
    - raf_workplan::Graph::assessments_of
    - raf_workplan::Graph::inputs_of
    - raf_workplan::digest::Digest
    - raf_workplan::digest::Digest::section
    - raf_workplan::digest::Digest::symbol
    - raf_workplan::digest::Digest::record
    - raf_workplan::record::Record
    - raf_workplan::record::create
    - raf_workplan::record::replace
    - raf_workplan::graph
    - raf_workplan::Loaded
    - raf_workplan::Opened
    - raf_workplan::Opened::tree
    - raf_workplan::GateError
    - raf_workplan::ExampleKind
    - raf_workplan::RoadmapEntry
    - raf_workplan::OpenChange
    - raf_workplan::Gap
    - raf_workplan::record
    - raf_workplan::files::target_in
    - raf_workplan::digest
    - raf_workplan::refs
    - raf_workplan::plain
    - raf_workplan::git::tracked_paths
    - raf_workplan::Workplan::debt
  tests:
    - raf_docs_contract::test_crate::docs_contract::repository_authoring_checks_declared_occurrences_and_refuses_incomplete_input
    - raf_docs_contract::test_crate::docs_contract::repository_authoring_preserves_authored_claims_and_refuses_extra_statement_layers
    - cargo_raf_workplan::test_crate::rdf::repository_export_round_trips_declared_documents_and_refuses_bad_input
    - raf_docs_contract::test_crate::docs_contract::repository_documents_satisfy_the_profile
    - raf_workplan::test_crate::complete::completion_rewrites_owned_documents_and_leaves_source_and_git_untouched
    - cargo_raf_workplan::test_crate::history::stored_reviews_report_item_changes_after_the_reviewed_commit_is_gone
    - raf_workplan::test_crate::sync::nothing_is_in_the_report_for_a_repository_that_is_in_sync
    - raf_workplan::test_crate::sync::the_report_is_a_pure_function_of_the_documents_and_is_sorted_by_path
    - raf_workplan::test_crate::complete::completion_rewrites_owned_documents_and_leaves_source_and_git_untouched
    - raf_workplan::test_crate::debt::the_record_keeps_its_spdx_lines_and_a_new_one_takes_those_it_is_given
    - raf_workplan::test_crate::complete::an_agent_assessment_satisfies_condition_six_and_a_rejected_one_by_either_never_does
    - cargo_raf_workplan::test_crate::new::the_printed_template_in_a_capability_of_each_state_gives_a_clean_check_and_one_unresolved_proposal
    - raf_workplan::test_crate::references::accepts_a_moved_outcome_that_names_an_existing_change
    - raf_workplan::test_crate::generated::the_stale_finding_points_at_the_opening_marker_of_the_block
    - raf_workplan::test_crate::claim_coverage::an_unbound_claim_marker_is_refused_beside_covered_neighbors
    - raf_workplan::test_crate::lines::an_exception_by_item_prefix_file_and_directory_takes_its_lines_out_and_one_beside_it_that_matches_nothing_is_a_finding
    - raf_workplan::test_crate::lines::a_ceiling_row_of_no_package_is_scope_crate_missing_at_ceilings
    - raf_workplan::test_crate::debt::a_row_of_a_kind_that_is_no_debt_or_a_subject_of_another_form_is_invalid
    - raf_workplan::test_crate::debt::a_paid_finding_fails_until_the_write_and_then_the_record_equals_the_present_debt
    - raf_workplan::test_crate::documents::accepts_valid_fixture
    - raf_workplan::test_crate::documents::the_model_holds_typed_values_and_bodies
    - raf_workplan::test_crate::documents::a_broken_document_is_a_finding_and_not_in_the_model
    - raf_workplan::test_crate::documents::rejects_type_in_the_wrong_directory
    - raf_workplan::test_crate::documents::rejects_nested_documents
    - raf_workplan::test_crate::documents::rejects_capability_without_frontmatter
    - raf_workplan::test_crate::documents::rejects_proposed_marker_in_architecture
    - raf_workplan::test_crate::rules::every_rule_has_a_fixture_reported_with_file_and_location
    - raf_workplan::test_crate::parse_errors::every_reader_error_has_a_fixture_reported_with_file_and_line
    - raf_workplan::test_crate::kinds::every_rule_and_every_reader_error_has_its_own_kind
    - raf_workplan::test_crate::kinds::every_kind_is_produced_by_a_named_fixture_and_every_produced_kind_is_a_kind
    - raf_workplan::test_crate::states::accepts_each_state_with_matching_content
    - raf_workplan::test_crate::states::rejects_considered_without_proposed_block
    - raf_workplan::test_crate::states::rejects_designed_with_proposed_block
    - raf_workplan::test_crate::states::rejects_delivered_with_proposed_block
    - raf_workplan::test_crate::states::rejects_delivered_with_open_change_record
    - raf_workplan::test_crate::states::rejects_each_non_delivered_state_without_an_open_record
    - raf_workplan::test_crate::states::rejects_orphan_proposed_marker
    - raf_workplan::test_crate::states::rejects_proposed_change_that_does_not_list_the_capability
    - raf_workplan::test_crate::states::rejects_proposed_section_missing_from_affects
    - raf_workplan::test_crate::states::a_marker_in_a_code_fence_is_not_read_as_a_block
    - raf_workplan::test_crate::states::surfaces_the_single_document_state_rules_from_the_profile
    - raf_workplan::test_crate::references::accepts_a_depends_on_an_existing_capability_and_an_acyclic_graph
    - raf_workplan::test_crate::references::rejects_depends_missing
    - raf_workplan::test_crate::references::rejects_changes_missing
    - raf_workplan::test_crate::references::rejects_moved_missing
    - raf_workplan::test_crate::references::rejects_depends_cycles_once_for_each_group_naming_its_members
    - raf_workplan::test_crate::references::a_slug_id_that_differs_from_the_file_name_is_refused
    - raf_workplan::test_crate::graph::the_graph_has_every_kind_of_node
    - raf_workplan::test_crate::graph::the_graph_has_every_kind_of_edge
    - raf_workplan::test_crate::graph::links_run_from_the_section_that_holds_them_to_the_section_they_name
    - raf_workplan::test_crate::graph::code_of_lists_the_items_that_realise_a_capability_in_path_order
    - raf_workplan::test_crate::graph::capabilities_of_names_every_capability_bound_to_a_symbol
    - raf_workplan::test_crate::graph::tests_for_a_binding_named_in_two_sections_substantiates_both
    - raf_workplan::test_crate::graph::sections_of_a_change_are_its_affected_sections_sorted
    - raf_workplan::test_crate::graph::linking_sections_are_section_granular
    - raf_workplan::test_crate::links::rejects_broken_relative_link
    - raf_workplan::test_crate::links::rejects_broken_anchor
    - raf_workplan::test_crate::links::rejects_link_to_a_tracked_symlink
    - raf_workplan::test_crate::links::rejects_link_leaving_the_repository
    - raf_workplan::test_crate::links::anchors_follow_github_rules
    - raf_workplan::test_crate::links::the_oracle_is_the_tracked_set_and_not_the_tree
    - raf_workplan::test_crate::refs::the_matcher_bans_references_and_process_wording
    - raf_workplan::test_crate::refs::the_matcher_spares_colours_prose_numbers_and_near_misses
    - raf_workplan::test_crate::refs::every_document_type_and_the_frontmatter_are_scanned
    - raf_workplan::test_crate::bindings::bindings_that_name_real_symbols_resolve
    - raf_workplan::test_crate::bindings::a_binding_through_a_re_export_resolves_to_its_definition
    - raf_workplan::test_crate::bindings::a_binding_to_a_missing_path_is_reported_with_its_capability
    - raf_workplan::test_crate::bindings::a_binding_to_a_macro_generated_function_is_not_found
    - raf_workplan::test_crate::bindings::a_path_two_globs_both_bring_in_is_ambiguous_and_names_both_definitions
    - raf_workplan::test_crate::bindings::a_tests_binding_must_name_a_function_marked_test
    - raf_workplan::test_crate::bindings::a_code_binding_must_name_a_shipping_item
    - raf_workplan::test_crate::bindings::an_examples_binding_is_an_example_target_or_a_documented_library_item
    - raf_workplan::test_crate::bindings::a_missing_example_target_is_reported_with_its_capability_list_and_binding
    - raf_workplan::test_crate::roadmap::the_groups_are_in_catalogue_order_and_sorted_by_slug
    - raf_workplan::test_crate::roadmap::an_implementing_capability_lists_its_gaps_exactly
    - raf_workplan::test_crate::roadmap::this_repository_lists_every_capability_once_in_its_state_group
    - raf_workplan::test_crate::roadmap::a_built_capability_is_delivered_or_reopened_under_an_open_change_and_has_no_gap
    - raf_workplan::test_crate::records::a_replacement_through_a_link_to_the_documents_never_overwrites_a_document
    - raf_workplan::test_crate::records::a_directory_link_inside_the_root_on_the_way_to_a_record_is_refused_and_a_real_directory_is_not
    - raf_workplan::test_crate::gate::a_clean_repository_passes
    - raf_workplan::test_crate::gate::a_broken_repository_panics_listing_every_finding
    - raf_workplan::test_crate::gate::a_missing_capabilities_directory_is_an_error
    - raf_workplan::test_crate::gate::a_capabilities_directory_without_a_capability_document_is_an_error
    - raf_workplan::test_crate::gate::a_missing_changes_directory_is_the_empty_set_of_changes
    - raf_workplan::test_crate::gate::inside_a_git_checkout_the_tracked_paths_come_from_the_index
    - raf_workplan::test_crate::plain::reads_markdown_outside_the_document_directories_with_or_without_frontmatter
    - raf_workplan::test_crate::plain::a_broken_link_and_a_split_link_are_reported_together_for_a_plain_file
    - raf_workplan::test_crate::generated::a_body_that_mixes_line_endings_is_refused_by_sync_and_reported_by_check
    - raf_workplan::test_crate::records::each_record_type_loads_from_its_directory_into_the_model
    - raf_workplan::test_crate::records::a_repository_without_record_directories_has_no_records_and_no_new_findings
    - raf_workplan::test_crate::records::work_coverage_holds_only_the_coverage_record
    - raf_workplan::test_crate::records::a_record_that_names_what_does_not_exist_is_a_finding_and_its_neighbour_is_clean
    - raf_workplan::test_crate::records::a_claim_on_unknown_evidence_names_the_file_and_the_line
    - raf_workplan::test_crate::records::a_claim_on_evidence_for_another_capability_is_a_finding
    - raf_workplan::test_crate::records::claims_are_section_granular_and_one_edge_per_named_record
    - raf_workplan::test_crate::records::the_records_are_nodes_with_their_edges
    - raf_workplan::test_crate::records::each_input_of_a_record_that_resolves_is_an_edge_and_one_that_does_not_is_no_finding
    - raf_workplan::test_crate::records::replace_renames_a_new_file_over_the_target_and_never_writes_into_it
    - raf_workplan::test_crate::records::a_written_record_reloads_with_no_finding_as_the_same_value
    - raf_workplan::test_crate::records::create_never_replaces_a_file
    - raf_workplan::test_crate::records::replace_puts_new_text_in_place_of_an_existing_record_only
    - raf_workplan::test_crate::records::a_record_that_would_not_load_clean_is_not_written
    - raf_workplan::test_crate::records::a_hundred_thousand_claims_load_with_one_finding_each
    - raf_workplan::test_crate::digest::each_kind_hashes_its_documented_encoding
    - raf_workplan::test_crate::digest::a_digest_is_the_same_on_every_run
    - raf_workplan::test_crate::digest::crlf_and_lf_give_the_same_digest
    - raf_workplan::test_crate::digest::a_regenerated_block_leaves_the_section_digest_and_an_edit_moves_it
    - raf_workplan::test_crate::digest::every_definition_of_a_path_counts_once_in_file_order
    - raf_workplan::digest::tests::sha256_gives_the_standard_test_vectors
    - raf_workplan::digest::tests::blake3_hex_gives_the_published_vector
    - raf_workplan::test_crate::bindings::a_binding_to_an_item_under_the_module_that_declares_its_file_is_not_found
    - raf_workplan::test_crate::bindings::a_capability_that_binds_nothing_has_no_binding_findings
    - raf_workplan::test_crate::bindings::a_failure_with_no_name_to_find_says_a_macro_or_derive_may_be_behind_it
    - raf_workplan::test_crate::bindings::a_library_that_runs_no_documentation_tests_has_no_doctest_examples
    - raf_workplan::test_crate::bindings::a_macro_in_the_file_of_a_module_is_read_for_the_path_of_that_module
    - raf_workplan::test_crate::bindings::a_name_held_only_inside_a_nested_group_of_the_arguments_is_still_named
    - raf_workplan::test_crate::bindings::every_finding_of_a_wrong_role_names_the_fix_for_its_list
    - raf_workplan::test_crate::bindings::every_unresolved_binding_of_every_list_is_reported
    - raf_workplan::test_crate::bindings::one_failing_site_fails_a_binding_that_resolves_to_several
    - raf_workplan::test_crate::bindings::only_a_path_before_a_bang_and_a_group_is_an_invocation
    - raf_workplan::test_crate::bindings::the_graph_keeps_each_resolution_for_the_rules_and_the_views_that_read_it
    - raf_workplan::test_crate::bindings::the_macro_hint_is_given_only_for_a_macro_at_the_item_level_of_the_parent_module
    - raf_workplan::test_crate::bindings::the_macro_hint_is_only_for_a_parent_that_is_a_module
    - raf_workplan::test_crate::bindings::the_role_is_judged_on_the_definition_a_re_export_leads_to
    - raf_workplan::test_crate::digest::a_digest_is_written_and_read_as_sixty_four_lowercase_hex_digits
    - raf_workplan::test_crate::digest::a_path_that_names_no_single_symbol_has_no_digest
    - raf_workplan::test_crate::digest::a_symbol_and_a_record_with_equal_bytes_differ
    - raf_workplan::test_crate::digest::a_symbol_digest_reads_the_definitions_of_the_path
    - raf_workplan::test_crate::documents::a_directory_that_cannot_be_listed_is_reported_by_name
    - raf_workplan::test_crate::documents::a_finding_renders_with_its_place_and_its_fix
    - raf_workplan::test_crate::documents::a_generated_index_may_carry_a_licence_header
    - raf_workplan::test_crate::documents::a_nested_typed_document_is_nested_and_not_read_as_a_document
    - raf_workplan::test_crate::documents::a_tree_that_cannot_be_built_is_a_finding_for_each_directory
    - raf_workplan::test_crate::documents::accepts_a_generated_capability_index
    - raf_workplan::test_crate::documents::accepts_a_generated_index_with_an_spdx_header
    - raf_workplan::test_crate::documents::accepts_comments_after_scalars
    - raf_workplan::test_crate::documents::accepts_optional_tags_and_timestamp
    - raf_workplan::test_crate::documents::accepts_quoted_and_block_forms
    - raf_workplan::test_crate::documents::an_empty_repository_has_no_findings
    - raf_workplan::test_crate::documents::an_index_is_navigation_and_not_a_stray_file
    - raf_workplan::test_crate::documents::an_oversize_file_is_reported_by_name_and_not_skipped
    - raf_workplan::test_crate::documents::comments_hide_text_but_not_the_text_beside_them
    - raf_workplan::test_crate::documents::files_that_are_not_markdown_are_not_documents
    - raf_workplan::test_crate::documents::findings_come_in_directory_then_name_order_and_repeat
    - raf_workplan::test_crate::documents::fixture_builder_is_self_consistent
    - raf_workplan::test_crate::documents::placeholder_scan_spares_code_and_longer_words
    - raf_workplan::test_crate::documents::placeholder_scan_spares_longer_words_and_dotted_prose
    - raf_workplan::test_crate::documents::rejects_id_filename_mismatch
    - raf_workplan::test_crate::documents::rejects_missing_section
    - raf_workplan::test_crate::documents::rejects_placeholder_spellings
    - raf_workplan::test_crate::documents::rejects_placeholder_tokens
    - raf_workplan::test_crate::documents::rejects_proposed_marker_in_change
    - raf_workplan::test_crate::documents::rejects_resource_key
    - raf_workplan::test_crate::documents::rejects_sections_left_empty_by_comments
    - raf_workplan::test_crate::documents::rejects_typed_document_outside_its_directory
    - raf_workplan::test_crate::documents::rejects_unclosed_frontmatter
    - raf_workplan::test_crate::documents::rejects_unknown_key
    - raf_workplan::test_crate::documents::rejects_unparseable_frontmatter
    - raf_workplan::test_crate::gate::a_directory_that_does_not_exist_is_an_error
    - raf_workplan::test_crate::gate::an_ambient_git_dir_cannot_redirect_native_repository_discovery
    - raf_workplan::test_crate::gate::a_link_to_a_file_the_tracked_set_leaves_out_is_link_broken
    - raf_workplan::test_crate::gate::a_link_to_a_symlink_the_tracked_set_names_is_link_symlink
    - raf_workplan::test_crate::gate::a_source_workspace_that_does_not_load_is_an_error
    - raf_workplan::test_crate::gate::a_work_tree_whose_index_cannot_be_listed_is_an_error_and_not_a_walk
    - raf_workplan::test_crate::gate::each_call_of_workplan_reads_the_documents_as_they_are_on_disk_then
    - raf_workplan::test_crate::gate::open_gives_the_tree_the_workspace_the_tracked_paths_and_the_documents
    - raf_workplan::test_crate::gate::open_is_the_load_of_try_check_and_refuses_what_it_refuses
    - raf_workplan::test_crate::gate::the_gate_under_a_git_dir_that_names_nothing
    - raf_workplan::test_crate::graph::a_code_span_that_continues_the_bound_path_with_a_segment_does_not_substantiate
    - raf_workplan::test_crate::graph::a_link_that_leads_nowhere_in_the_model_is_no_edge
    - raf_workplan::test_crate::graph::bindings_record_what_the_source_index_made_of_each_path
    - raf_workplan::test_crate::graph::hostile_an_anchor_only_another_document_has_is_no_edge_and_a_finding
    - raf_workplan::test_crate::graph::hostile_duplicate_ids_across_files_load_one_capability_and_report_the_other_file
    - raf_workplan::test_crate::graph::hostile_duplicated_heading_anchors_are_numbered_and_the_next_one_is_missing
    - raf_workplan::test_crate::graph::hostile_links_in_fences_and_code_spans_are_neither_edges_nor_findings
    - raf_workplan::test_crate::graph::hostile_self_dependency_is_one_cycle_and_one_edge
    - raf_workplan::test_crate::graph::hostile_unterminated_backticks_name_nothing_and_break_nothing
    - raf_workplan::test_crate::graph::tests_for_a_binding_named_only_in_prose_substantiates_verification
    - raf_workplan::test_crate::graph::tests_for_a_path_that_does_not_resolve_is_still_a_binding_of_its_sections
    - raf_workplan::test_crate::graph::tests_for_ignores_a_name_inside_a_proposed_block_or_a_fence
    - raf_workplan::test_crate::graph::the_fixture_loads_with_only_its_two_unresolved_bindings
    - raf_workplan::test_crate::graph::the_queries_are_deterministic
    - raf_workplan::test_crate::kinds::every_finding_names_a_fix_and_a_message
    - raf_workplan::test_crate::kinds::kinds_are_unique_kebab_case_names
    - raf_workplan::test_crate::links::a_directory_the_walk_cannot_list_is_reported_and_not_skipped
    - raf_workplan::test_crate::links::a_document_is_judged_against_the_supplied_tracked_set
    - raf_workplan::test_crate::links::a_fragment_link_is_judged_against_its_own_document
    - raf_workplan::test_crate::links::a_link_to_a_directory_resolves_and_its_anchor_is_not_read
    - raf_workplan::test_crate::links::a_symlink_the_caller_names_is_tracked_and_still_a_symlink
    - raf_workplan::test_crate::links::accepts_resolving_reference_and_attribute_links
    - raf_workplan::test_crate::links::an_anchor_in_a_non_markdown_file_is_not_judged
    - raf_workplan::test_crate::links::autolinks_are_external_and_not_judged
    - raf_workplan::test_crate::links::does_not_read_attributes_that_only_end_in_href_or_src
    - raf_workplan::test_crate::links::links_inside_documents_are_judged_wherever_the_document_is_valid_or_not
    - raf_workplan::test_crate::links::reads_an_attribute_value_that_starts_on_the_next_line
    - raf_workplan::test_crate::links::reads_attributes_with_spaces_around_the_equals_sign
    - raf_workplan::test_crate::links::rejects_a_link_whose_target_cannot_be_read_for_its_anchor
    - raf_workplan::test_crate::links::rejects_absolute_and_empty_link_targets_beside_relative_ones
    - raf_workplan::test_crate::links::rejects_an_empty_link_target
    - raf_workplan::test_crate::links::rejects_broken_attributes_in_tags_split_across_lines
    - raf_workplan::test_crate::links::rejects_broken_href_and_src_attributes
    - raf_workplan::test_crate::links::rejects_broken_link_outside_the_document_directories
    - raf_workplan::test_crate::links::rejects_broken_reference_definition
    - raf_workplan::test_crate::links::rejects_broken_unquoted_attribute_values
    - raf_workplan::test_crate::links::tag_scan_spares_prose_autolinks_and_closed_tags
    - raf_workplan::test_crate::links::tag_state_does_not_survive_a_blank_line_or_a_fence
    - raf_workplan::test_crate::links::the_directories_of_a_named_symlink_are_tracked_directories
    - raf_workplan::test_crate::links::the_symlinks_a_tree_lists_are_tracked_symlinks
    - raf_workplan::test_crate::links::the_tree_is_walked_only_when_a_relative_link_needs_it
    - raf_workplan::test_crate::plain::a_claim_marker_outside_a_capability_is_reported_and_a_misspelt_marker_is_refused
    - raf_workplan::test_crate::plain::a_tested_by_marker_outside_a_capability_is_reported_and_a_malformed_one_is_refused
    - raf_workplan::test_crate::plain::accepts_one_line_links_and_links_in_fences_beside_the_split_rule
    - raf_workplan::test_crate::plain::an_index_in_a_document_directory_other_than_the_capability_index_is_read_as_markdown
    - raf_workplan::test_crate::plain::does_not_read_links_or_placeholders_inside_html_comments
    - raf_workplan::test_crate::plain::reads_a_proposed_block_in_plain_markdown_as_outside_a_capability
    - raf_workplan::test_crate::plain::reads_placeholders_in_plain_markdown_outside_code
    - raf_workplan::test_crate::plain::rejects_a_link_split_across_lines_in_a_profile_document
    - raf_workplan::test_crate::plain::rejects_a_link_split_across_lines_in_any_tracked_markdown_file
    - raf_workplan::test_crate::plain::rejects_generated_marker_errors
    - raf_workplan::test_crate::plain::rejects_unclosed_frontmatter_in_plain_markdown
    - raf_workplan::test_crate::plain::reports_marker_errors_of_plain_markdown_once
    - raf_workplan::test_crate::records::a_broken_record_is_a_finding_and_not_in_the_model
    - raf_workplan::test_crate::records::a_claim_inside_a_proposed_block_is_not_a_claim_until_it_is_resolved
    - raf_workplan::test_crate::records::a_claim_on_evidence_that_covers_its_capability_is_clean_and_an_edge
    - raf_workplan::test_crate::records::a_record_at_the_size_bound_with_the_most_measures_loads
    - raf_workplan::test_crate::records::a_record_in_the_directory_of_another_type_is_wrong_directory
    - raf_workplan::test_crate::records::a_record_under_another_file_name_and_a_nested_record_are_refused
    - raf_workplan::test_crate::records::a_reference_that_does_not_resolve_makes_no_edge
    - raf_workplan::test_crate::records::a_symbolic_link_on_the_way_to_the_record_is_refused
    - raf_workplan::test_crate::records::the_record_directory_is_created_below_the_root_only
    - raf_workplan::test_crate::references::a_matching_kebab_slug_is_accepted
    - raf_workplan::test_crate::references::a_reference_to_a_broken_document_is_not_a_missing_one
    - raf_workplan::test_crate::references::a_reference_to_a_file_without_frontmatter_is_missing
    - raf_workplan::test_crate::references::a_slug_that_is_not_kebab_case_is_refused
    - raf_workplan::test_crate::references::accepts_a_moved_outcome_that_names_an_existing_change
    - raf_workplan::test_crate::references::accepts_moved_outcome
    - raf_workplan::test_crate::references::every_reference_case_is_reported_exactly
    - raf_workplan::test_crate::references::two_separate_cycles_are_two_findings_and_a_cycle_with_a_tail_is_one
    - raf_workplan::test_crate::refs::a_banned_line_names_why
    - raf_workplan::test_crate::refs::a_reference_is_reported_once_for_a_stray_page_and_a_document_that_does_not_read
    - raf_workplan::test_crate::refs::issue_token_scan_spares_hex_colours
    - raf_workplan::test_crate::refs::rejects_acceptance_label
    - raf_workplan::test_crate::refs::rejects_an_issue_url_a_pull_label_and_an_issue_label_in_documents
    - raf_workplan::test_crate::refs::rejects_issue_number_token
    - raf_workplan::test_crate::refs::rejects_process_wording
    - raf_workplan::test_crate::refs::the_matcher_pins_its_edge_cases
    - raf_workplan::test_crate::roadmap::a_fully_bound_implementing_capability_has_no_gap
    - raf_workplan::test_crate::roadmap::a_resolving_binding_of_the_wrong_role_is_not_a_gap
    - raf_workplan::test_crate::roadmap::an_empty_repository_has_an_empty_roadmap
    - raf_workplan::test_crate::roadmap::an_entry_carries_what_the_catalogue_row_needs
    - raf_workplan::test_crate::roadmap::only_an_implementing_capability_has_gaps
    - raf_workplan::test_crate::roadmap::open_change_slugs_are_the_open_changes_without_their_prefix
    - raf_workplan::test_crate::roadmap::open_changes_are_the_changes_that_list_the_capability
    - raf_workplan::test_crate::roadmap::planned_is_designed_then_considered_and_not_a_state
    - raf_workplan::test_crate::roadmap::slug_order_is_not_file_name_order
    - raf_workplan::test_crate::roadmap::the_open_changes_are_sorted_by_slug_whatever_the_order_of_the_files
    - raf_workplan::test_crate::roadmap::the_roadmap_does_not_depend_on_insertion_order_and_repeats
    - raf_workplan::test_crate::states::a_block_that_names_a_broken_change_is_not_a_missing_change
    - raf_workplan::test_crate::states::a_broken_record_does_not_make_the_capabilities_it_lists_unlisted
    - raf_workplan::test_crate::states::a_record_that_lists_two_capabilities_must_affect_the_section_of_each
    - raf_workplan::test_crate::states::rejects_open_capability_without_change_record
    - raf_workplan::test_crate::states::the_blocks_of_a_capability_that_does_not_validate_still_name_a_record
    - raf_workplan::bindings::tests::the_invocations_of_a_module_are_listed_once_however_many_bindings_miss
    - raf_workplan::digest::tests::fields_of_different_kinds_with_equal_bytes_differ
    - raf_workplan::digest::tests::sha256_is_the_same_over_block_boundaries_and_pieces
    - raf_workplan::digest::tests::symbol_definitions_are_deduplicated_by_source_key_and_ordered
    - raf_workplan::digest::tests::the_encoding_is_unambiguous_across_names_texts_and_fields
    - raf_workplan::finding::tests::each_location_answers_to_exactly_one_accessor
    - raf_workplan::finding::tests::native_operational_refusals_keep_typed_messages_and_actionable_kinds
    - raf_workplan::graph::tests::a_binding_with_a_raw_identifier_substantiates_the_section_that_names_it
    - raf_workplan::graph::tests::a_section_of_many_blocks_is_read_in_work_linear_in_its_blocks
    - raf_workplan::graph::tests::ten_thousand_named_paths_are_found_in_one_pass
    - raf_workplan::graph::tests::the_claims_of_many_capabilities_are_judged_against_sets_built_once
    - raf_workplan::graph::tests::the_paths_of_the_code_spans_are_the_paths_names_in_code_span_accepts
    - raf_workplan::work::tests::a_counter_increments_by_what_is_added
    - raf_workplan::work::tests::a_limited_kind_panics_at_its_ceiling
    - raf_workplan::work::tests::a_limited_measure_counts_the_other_kinds_without_a_ceiling
    - raf_workplan::work::tests::a_measure_that_panicked_leaves_neither_counts_nor_ceiling_behind
    - raf_workplan::work::tests::every_kind_has_its_own_counter
    - raf_workplan::work::tests::passing_the_ceiling_panics_at_once
    - raf_workplan::work::tests::reaching_the_ceiling_is_allowed
    - raf_workplan::work::tests::the_panic_comes_before_the_work_that_follows_it
    - raf_workplan::work::tests::the_result_of_the_closure_is_returned
    - raf_workplan::work::tests::the_tallies_are_reset_between_measures
    - raf_workplan::test_crate::digest::a_module_stands_for_its_files_and_the_modules_below_it_and_a_sibling_does_not_move_it
    - raf_workplan::test_crate::strict::the_removed_policy_key_is_rejected_even_for_its_former_values
    - raf_workplan::test_crate::strict::content_and_binding_findings_follow_load_findings
    - raf_workplan::test_crate::strict::the_default_gate_judges_the_complete_policy_in_its_opened_workplan
    - raf_workplan::test_crate::debt::a_file_other_than_the_one_record_is_a_finding
    - raf_workplan::test_crate::debt::an_empty_debt_record_is_judged_without_a_policy_switch
    - raf_workplan::record::tests::a_directory_swap_after_preflight_refuses_replacement_publication
  examples:
    - raf_workplan::Gate
    - raf_workplan::LinkContext
    - raf_workplan::plain::check
depends: [cap:okf-profile, cap:source-index]
---

# Workplan document model

## Purpose

Plan changes to the documented system. Implement those changes. Reconcile the
documentation with the result. Let Git retain the previous states. The workplan model
is built on that sentence. A capability has one permanent document that states its
current contract, and a change is a temporary record of how that document is about to
move. A reader never has to reconstruct chronology to learn what applies now.

## Contract

Native Markdown construction refusals are findings rather than partial documents.
A reader refusal uses `okf-parse-markdown` at the original physical line; a
decoded frontmatter code-span refusal uses `okf-markdown` at its key. Both retain
the native diagnostic and actionable repair text. The OKF error retains the typed
native cause before its conversion to the finding.
<!-- raf:tested-by raf_workplan::finding::tests::native_operational_refusals_keep_typed_messages_and_actionable_kinds -->

Document-owned architecture models bind components to unique shipping source
definitions, public exports or loaded capabilities. Actors remain outside the
containment forest. Typed artifact flows name producers and consumers, and an
artifact-bearing relationship must connect those roles. References and source
roles produce `model-invalid` findings with declaration locations and repair
guidance. Native PurRDF admission checks containment, contiguous explicit sibling
order, alternatives with branch/error arms and parallel regions with lanes.
<!-- raf:tested-by raf_workplan::test_crate::sync::the_report_is_a_pure_function_of_the_documents_and_is_sorted_by_path -->

Review records load from `work/reviews` through the shared document loader and record store. Their identities use `review:<slug>`, and graph relationships retain source scope and recorded inputs. Source digests identify each definition separately from its indexed children. Review status compares persisted inputs with current source without reopening the historical commit. Findings references inside the repository must remain readable; a URL remains opaque.
<!-- raf:tested-by cargo_raf_workplan::test_crate::history::stored_reviews_report_item_changes_after_the_reviewed_commit_is_gone -->

Capability and architecture documents may carry closed named diagram
declarations. The loaded model caches their native semantic bundles and checked
asset observations. Invalid declarations, unresolved bindings, unknown scopes,
unsupported relations and stale or missing assets produce actionable findings.
Malformed architecture documents stop synchronization as malformed capability
and change documents do, so their declarations cannot silently disappear.
<!-- raf:tested-by raf_workplan::test_crate::sync::nothing_is_in_the_report_for_a_repository_that_is_in_sync,raf_workplan::test_crate::sync::the_report_is_a_pure_function_of_the_documents_and_is_sorted_by_path -->


`Opened::tree` exposes the checked `Tree` used by the loaded model. Ordinary
opening uses its disk tree. Completion judges generated document replacements
and removal of the change record through a prospective in-memory overlay over
that tree. Source bindings remain static reads of the inspected workspace;
completion creates no physical execution copy and runs no consumer code.
<!-- raf:tested-by raf_workplan::test_crate::complete::completion_rewrites_owned_documents_and_leaves_source_and_git_untouched -->

### Capability identity and shape
<!-- raf:tested-by raf_workplan::test_crate::documents::the_model_holds_typed_values_and_bodies,raf_workplan::test_crate::references::a_slug_id_that_differs_from_the_file_name_is_refused,raf_workplan::test_crate::references::a_slug_that_is_not_kebab_case_is_refused,raf_workplan::test_crate::references::a_matching_kebab_slug_is_accepted -->

A capability lives at `docs/capabilities/<slug>.md`, with
the identity `cap:<slug>`, the keys and the seven sections defined in
[the RAF profile of OKF](../architecture/okf-profile.md) (its
[section table](../architecture/okf-profile.md#body-rules) says what each section holds) and read by
[the OKF reader](./okf-profile.md).

### Capability lifetime identity
<!-- raf:tested-by cargo_raf_workplan::test_crate::new::the_printed_template_in_a_capability_of_each_state_gives_a_clean_check_and_one_unresolved_proposal -->

The document is permanent: authors keep its identity and its path from the first
time the capability is considered until the capability is removed. Lifecycle
operations preserve that identity and path through state transitions.

### State and open-record consistency
<!-- raf:tested-by raf_workplan::test_crate::states::accepts_each_state_with_matching_content,raf_workplan::test_crate::states::rejects_each_non_delivered_state_without_an_open_record,raf_workplan::test_crate::states::rejects_delivered_with_open_change_record -->

`state` is one of the following, and each fixes what the
document and the change records may say.

| State | What the capability document holds | Change record |
| --- | --- | --- |
| `considered` | Purpose, open questions and the candidate contract, the candidate inside PROPOSED blocks | An open record lists it |
| `designed` | The designed contract, the selected approach, rationale and planned examples, stated plainly | An open record lists it |
| `implementing` | The same contract with real code and test bindings and the remaining gaps | An open record lists it |
| `delivered` | The supported contract, usage, examples, limitations, current rationale and verification links | No open record lists it |

### State transition policy
<!-- raf:tested-by cargo_raf_workplan::test_crate::new::the_printed_template_in_a_capability_of_each_state_gives_a_clean_check_and_one_unresolved_proposal,raf_workplan::test_crate::states::rejects_delivered_with_open_change_record -->

`change new` writes the open change record and moves a delivered or designed
capability to `implementing`. It preserves the current account. A `PROPOSED`
block holds candidate text beside that account. Reconciliation and verification
retain the current state. `change complete` moves an implementing capability to
`delivered` when it validates the delivered contract and removes the last
record that owns the capability.

### Proposal ownership and placement
<!-- raf:tested-by raf_workplan::test_crate::states::rejects_orphan_proposed_marker,raf_workplan::test_crate::states::rejects_proposed_section_missing_from_affects,raf_workplan::test_crate::states::rejects_proposed_change_that_does_not_list_the_capability,raf_workplan::test_crate::states::rejects_considered_without_proposed_block,raf_workplan::test_crate::states::rejects_delivered_with_proposed_block,raf_workplan::test_crate::states::rejects_designed_with_proposed_block,raf_workplan::test_crate::documents::rejects_proposed_marker_in_architecture,raf_workplan::test_crate::documents::rejects_proposed_marker_in_change -->

Text that a change proposes is written into the capability
document, marked as a block quote whose first line names the change:

```markdown
> [!PROPOSED change:incremental-parsing]
> The parser accepts input in arbitrary chunks and reports incomplete input when
> the caller finishes the stream.
```

The block continues while lines keep the quote marker, and ends at the first line
without it, at the next marker, or at a fenced code block. The branch diff therefore
shows the code and the documentation it produces together. Outside PROPOSED
blocks a document states the current contract only. A PROPOSED block is valid only in
a Capability document, only when `work/changes/<slug>.md` exists, only when that
record lists the capability, and only when the record's `affects` names the section
that holds the block. A `delivered` or `designed` capability has none, and a
`considered` capability has at least one.

### Change record structure
<!-- raf:tested-by raf_workplan::test_crate::documents::the_model_holds_typed_values_and_bodies,raf_workplan::test_crate::rules::every_rule_has_a_fixture_reported_with_file_and_location,raf_workplan::test_crate::references::accepts_a_moved_outcome_that_names_an_existing_change,raf_workplan::test_crate::references::rejects_moved_missing -->

A change lives at `work/changes/<slug>.md` with the identity
`change:<slug>`. Its keys are `type`, `id`, `title`, `description`, `changes`,
`affects`, `contract_effect` and `items`:

- `changes` lists the capabilities the change alters.
- `affects` lists `cap:<slug>#<section>` entries naming the sections that must be
  reconciled.
- `contract_effect` is `changes` when the documented contract moves and `none` when
  the change is internal.
- `items` lists the claims the change makes. Each has a `claim` and, before the
  change completes, an optional `outcome` of `implemented`, `dropped` or
  `moved:change:<slug>`. A `moved` outcome names an existing change that now carries
  the claim.

The body holds a non-empty `## Summary`.

### Completed change records
<!-- raf:tested-by raf_workplan::test_crate::complete::completion_rewrites_owned_documents_and_leaves_source_and_git_untouched -->

Completing a change deletes the file, and Git holds its history.

### Slug references
<!-- raf:tested-by raf_workplan::test_crate::references::a_slug_id_that_differs_from_the_file_name_is_refused,raf_workplan::test_crate::references::a_slug_that_is_not_kebab_case_is_refused,raf_workplan::test_crate::references::a_matching_kebab_slug_is_accepted -->

A slug is lowercase kebab case and equals the file name without
`.md`. Every reference between documents uses the id form, so a rename is one edit to
the file name, the id and the references, which `check` verifies.

### Typed loading and invalid-document exclusion
<!-- raf:tested-by raf_workplan::test_crate::documents::accepts_valid_fixture,raf_workplan::test_crate::documents::the_model_holds_typed_values_and_bodies,raf_workplan::test_crate::documents::a_broken_document_is_a_finding_and_not_in_the_model,raf_workplan::test_crate::documents::an_oversize_file_is_reported_by_name_and_not_skipped -->

`Workplan::load` reads `docs/capabilities`, `docs/architecture` and
`work/changes` through a source tree, validates each document with the OKF reader
and keeps the typed documents and their bodies. A document that does not validate is
a finding and is not in the model; nothing is skipped and nothing panics. Links are
judged against the tracked paths of a `LinkContext` (`Workplan::load_with`);
`Workplan::load` takes every file of the tree as tracked. `Workplan::check` returns
every finding.

### Finding vocabulary and diagnostics
<!-- raf:tested-by raf_workplan::test_crate::kinds::kinds_are_unique_kebab_case_names,raf_workplan::test_crate::kinds::every_rule_and_every_reader_error_has_its_own_kind,raf_workplan::test_crate::kinds::every_kind_is_produced_by_a_named_fixture_and_every_produced_kind_is_a_kind,raf_workplan::test_crate::kinds::every_finding_names_a_fix_and_a_message,raf_workplan::test_crate::documents::a_finding_renders_with_its_place_and_its_fix -->

A `Finding` has a stable kebab-case kind
from `Finding::KINDS`, the file, a location (a key, a section or a line) and a fix;
each rule of the profile and each reader error has its own kind.

### Typed records and absent directories
<!-- raf:tested-by raf_workplan::test_crate::records::a_repository_without_record_directories_has_no_records_and_no_new_findings,raf_workplan::test_crate::records::each_record_type_loads_from_its_directory_into_the_model,raf_workplan::test_crate::records::work_coverage_holds_only_the_coverage_record,raf_workplan::test_crate::debt::a_file_other_than_the_one_record_is_a_finding -->

`Workplan::load` also reads the records of the profile: the evidence
records of `work/evidence`, the assessments of `work/assessments`, the coverage
record `work/coverage/default.md` and the strict debt record `work/debt/default.md`
of [complete policy](./workplan-strict.md), each validated with the OKF reader and kept
as a typed record (`Workplan::evidence`, `Workplan::assessments`,
`Workplan::coverage`, `Workplan::debt`). A record directory holds its records
directly, as a document directory does, and `work/coverage` and `work/debt` hold only
`default.md`: any other file there is `singleton-other-file` and is not read. A
directory that does not exist holds nothing, so a repository without records loads
and reports no finding of the record rules; that it has no coverage record is the
one finding [two-way coverage](./workplan-two-way-coverage.md) gives it, and that it
has no debt record is none.

### Complete policy and finding order
<!-- raf:tested-by raf_workplan::test_crate::strict::content_and_binding_findings_follow_load_findings,raf_workplan::test_crate::strict::the_removed_policy_key_is_rejected_even_for_its_former_values,raf_workplan::test_crate::strict::the_default_gate_judges_the_complete_policy_in_its_opened_workplan -->

Every `Workplan::check` judges the complete
[content and binding policy](./workplan-strict.md) after the document-model and
generated-block findings, then applies the debt ratchet. Loading documents
retains only loading and relationship findings in `Workplan::findings`; it does
not select a lighter check. Gate callers, reconciliation and the completion check
after record removal use the same complete policy. There is no policy enum,
caller floor or coverage key that disables those checks.

### Graph nodes and document edges
<!-- raf:tested-by raf_workplan::test_crate::graph::the_graph_has_every_kind_of_node,raf_workplan::test_crate::graph::the_graph_has_every_kind_of_edge,raf_workplan::test_crate::graph::links_run_from_the_section_that_holds_them_to_the_section_they_name -->

`raf-workplan` builds a graph (`Workplan::graph`) from the documents
and the source.

- Nodes: capabilities, sections, changes, architecture pages, proposals, the
  code symbols, tests and examples that bindings name, evidence records,
  assessments, the coverage record, the crates the
  coverage record scopes and the symbols the inputs of records name.
- Edges: bindings (capability to symbol, test or example), `depends`, `changes`,
  `affects` and Markdown links. A link runs from the section that holds it to the
  section its anchor names, or to the document when it has no anchor.

### Repository authoring graph

`Workplan::authoring_dataset` projects the profile documents loaded from the
repository into one closed RDF 1.2 default graph. A fixed repository subject
lists records that bind each canonical repository-relative path to its asserted
OKF document IRI. Each document uses the ordinary closed authoring shape, with
its original styles, list forms, comments and body bytes. Export uses the parsed
document and path retained by profile validation during loading. Workplan also
retains the original frontmatter text for source rewrites.

The graph records every declared capability binding and dependency with its
owner and position in the authored list. Bindings retain the code, tests or
examples list and the exact written symbol. A dependency uses the declared
target IRI even when the target document is absent. Source resolution findings
leave these declarations available to the authoring graph.

Each Evidence Document contributes an `evidenceFor` row for every
authored `for` entry. The inventory record links to the owned row at
`evidence-for/<ordinal>`. A row has type `EvidenceFor`, its evidence
document IRI as owner, a zero-based ordinal and the canonical target
capability IRI. Absent targets still have their declared IRIs. These
statements count toward the graph limits and must agree with the
recovered Evidence Document.
<!-- raf:tested-by raf_docs_contract::test_crate::docs_contract::repository_authoring_checks_declared_occurrences_and_refuses_incomplete_input,cargo_raf_workplan::test_crate::rdf::repository_export_round_trips_declared_documents_and_refuses_bad_input -->

Each Evidence, Assessment and Review Document contributes an owned
occurrence for each declared input. The inventory record links to
`input/<ordinal>` with `input`. Each occurrence has type `Input`, its
document IRI as owner, a zero-based ordinal, the profile kind as an
authoring vocabulary IRI, and the exact input name and SHA-256 digest
as strings. An unavailable input retains its declaration. These
statements count toward the graph limits. Recovery requires the exact
input assertions from the recovered Documents.
<!-- raf:tested-by raf_docs_contract::test_crate::docs_contract::repository_authoring_checks_declared_occurrences_and_refuses_incomplete_input,cargo_raf_workplan::test_crate::rdf::repository_export_round_trips_declared_documents_and_refuses_bad_input -->

The capability inventory links each authored claim marker through
`workplan:occurrence` to the same stable `ClaimOccurrence` IRI used by
the selected-evidence query. The occurrence reifies an unasserted triple
term comprising the capability IRI, `workplan:claimedStatement` and the
exact statement string. Its annotations carry the source path, marker
line, optional section and all declared `workplan:supportedBy` evidence
IRIs. Unavailable evidence retains its declared identity. The graph
limits count the reifiers, quoted component text and annotations.
<!-- raf:tested-by raf_docs_contract::test_crate::docs_contract::repository_authoring_preserves_authored_claims_and_refuses_extra_statement_layers,cargo_raf_workplan::test_crate::rdf::repository_export_round_trips_declared_documents_and_refuses_bad_input -->

When Workplan loads `docs/capabilities/index.md`, the repository frame
enrolls it with one `index` edge to the fixed IRI
`https://blackcatinformatics.ca/raf/workplan/repository/1/index`.
The existing Index carrier preserves the loaded body bytes. A missing
Index leaves both membership and carrier absent. A present invalid Index
refuses export with its path and load diagnostic.

`authoring::repository_from_dataset` returns a `RepositoryAuthoring`
with the Documents keyed by repository-relative path and the optional
Index. It checks subject ownership and carrier closure, then requires
the exact inventory, relationship assertions, claim reifiers and
annotations derived from the recovered Documents. The operations refuse incomplete profile loads,
duplicate paths or identities, invalid carriers and extra or missing
assertions. A refusal names the affected path or graph identity.
<!-- raf:tested-by raf_docs_contract::test_crate::docs_contract::repository_authoring_checks_declared_occurrences_and_refuses_incomplete_input -->

The graph admits up to 4,096 documents and 1,048,576 rows across
assertions, claim reifiers and occurrence annotations. It admits up to
128 MiB of aggregate lexical text, including the components of quoted
triples. Export admits the native builder through a separate 256 MiB
ceiling. Each document retains the limits of the OKF codec. Assertions
use the default graph, IRI subjects and predicates, and IRI or untagged
literal objects. Claim reifiers and annotations follow the occurrence
shape above.
<!-- raf:tested-by raf_docs_contract::test_crate::docs_contract::repository_authoring_checks_declared_occurrences_and_refuses_incomplete_input,raf_docs_contract::test_crate::docs_contract::repository_documents_satisfy_the_profile -->

The Index membership and carrier rows count toward the repository
statement and text limits. The document count covers the profile
Documents. The Index also uses its own OKF carrier limits.
<!-- raf:tested-by raf_docs_contract::test_crate::docs_contract::repository_authoring_checks_declared_occurrences_and_refuses_incomplete_input -->

`docs export --repository` serializes the same dataset in Turtle or
N-Triples. The library inverse recovers the ordered authoring declarations
from either carrier.
<!-- raf:tested-by cargo_raf_workplan::test_crate::rdf::repository_export_round_trips_declared_documents_and_refuses_bad_input -->

### Record and proof edges
<!-- raf:tested-by raf_workplan::test_crate::records::the_records_are_nodes_with_their_edges,raf_workplan::test_crate::records::claims_are_section_granular_and_one_edge_per_named_record,raf_workplan::test_crate::records::each_input_of_a_record_that_resolves_is_an_edge_and_one_that_does_not_is_no_finding,raf_workplan::test_crate::records::a_claim_inside_a_proposed_block_is_not_a_claim_until_it_is_resolved,raf_workplan::test_crate::graph::the_graph_has_every_kind_of_edge -->

- Record edges: `for` from an evidence record to each capability it covers; a claim
  from the section of a capability that holds a claim marker to each evidence
  record the marker names; the subject of an assessment, a section; `scope` from
  the coverage record to each crate; and an input edge from a record to the
  section, the definitions of the symbol or the evidence record each of its input
  rows names. An input whose name resolves to nothing the repository holds makes no
  edge and is no finding of the load: an input that moved is a matter of the
  record's currency. A claim marker inside a PROPOSED block is not a claim until
  the block is resolved.
- Tested-by edges: from the section of a capability that holds a tested-by marker
  to each test or example binding of the same capability whose path the marker
  names.

### Graph queries and dependency cycles
<!-- raf:tested-by raf_workplan::test_crate::references::rejects_depends_cycles_once_for_each_group_naming_its_members,raf_workplan::test_crate::graph::code_of_lists_the_items_that_realise_a_capability_in_path_order,raf_workplan::test_crate::graph::capabilities_of_names_every_capability_bound_to_a_symbol,raf_workplan::test_crate::graph::tests_for_a_binding_named_in_two_sections_substantiates_both,raf_workplan::test_crate::graph::sections_of_a_change_are_its_affected_sections_sorted,raf_workplan::test_crate::graph::linking_sections_are_section_granular,raf_workplan::test_crate::records::the_records_are_nodes_with_their_edges,raf_workplan::test_crate::records::claims_are_section_granular_and_one_edge_per_named_record,raf_workplan::test_crate::records::each_input_of_a_record_that_resolves_is_an_edge_and_one_that_does_not_is_no_finding -->

The graph must have no `depends` cycle. It answers questions in both directions:
which code realises this capability (`Graph::code_of`), which capabilities a symbol
is bound to (`Graph::capabilities_of`), which tests address a section
(`Graph::tests_for`), which sections a change must update (`Graph::sections_of`),
and which sections link to a section (`Graph::linking_sections`). For the records it
lists the `for` edges (`Graph::covers`) and the evidence that covers a capability
(`Graph::evidence_of`), the claims (`Graph::claims`) and those on one evidence
record (`Graph::claims_on`), the tested-by edges (`Graph::tested_by`), the subjects of the assessments (`Graph::assesses`)
and the assessments of a section (`Graph::assessments_of`), the `scope` edges
(`Graph::scope`), and the input edges (`Graph::inputs`) and those of one record
(`Graph::inputs_of`).

### Binding roles and resolution
<!-- raf:tested-by raf_workplan::test_crate::bindings::a_binding_through_a_re_export_resolves_to_its_definition,raf_workplan::test_crate::bindings::the_role_is_judged_on_the_definition_a_re_export_leads_to,raf_workplan::test_crate::bindings::a_tests_binding_must_name_a_function_marked_test,raf_workplan::test_crate::bindings::a_code_binding_must_name_a_shipping_item,raf_workplan::test_crate::bindings::an_examples_binding_is_an_example_target_or_a_documented_library_item,raf_workplan::test_crate::bindings::a_binding_to_a_missing_path_is_reported_with_its_capability,raf_workplan::test_crate::bindings::a_path_two_globs_both_bring_in_is_ambiguous_and_names_both_definitions,raf_workplan::test_crate::bindings::a_binding_to_a_macro_generated_function_is_not_found -->

Each entry in `bindings.code` is a Rust path to a shipping
item, each entry in `bindings.tests` a path to a function marked `#[test]`, and each
entry in `bindings.examples` an example target (`<package>::example_crate::<name>`)
or a documented item of a library target that enables documentation tests. All resolve through
the [source index](./source-index.md), including re-exports, and the role is judged
on the definition the path leads to. A binding that does not resolve, that names more
than one definition, or whose item does not fit its list is an error naming the
capability, the list and the binding. A symbol that a macro generates is not in the
index, so it cannot be bound. A capability with nothing built binds nothing, so
`designed` capabilities carry empty lists. An `implementing` capability may have
empty or missing bindings; `status` and the catalogue report each one as a gap;
[reconcile](./workplan-reconcile.md) defines the obligation it becomes. A
`delivered` capability binds at least one code path and one test.

### Roadmap grouping and binding gaps
<!-- raf:tested-by raf_workplan::test_crate::roadmap::an_implementing_capability_lists_its_gaps_exactly,raf_workplan::test_crate::roadmap::only_an_implementing_capability_has_gaps,raf_workplan::test_crate::roadmap::a_resolving_binding_of_the_wrong_role_is_not_a_gap,raf_workplan::test_crate::roadmap::open_changes_are_the_changes_that_list_the_capability,raf_workplan::test_crate::roadmap::the_roadmap_does_not_depend_on_insertion_order_and_repeats,raf_workplan::test_crate::roadmap::slug_order_is_not_file_name_order -->

`Workplan::status` returns the `Roadmap`: every capability that loaded,
grouped by state in the order `delivered`, `implementing`, `designed`, `considered`
and sorted by slug inside a group. Each entry carries its state, the open changes
that list it and, for an `implementing` capability, its gaps: the binding lists that
are empty and the bindings that do not resolve.

### Profile and directory checks
<!-- raf:tested-by raf_workplan::test_crate::rules::every_rule_has_a_fixture_reported_with_file_and_location,raf_workplan::test_crate::parse_errors::every_reader_error_has_a_fixture_reported_with_file_and_line,raf_workplan::test_crate::documents::rejects_nested_documents,raf_workplan::test_crate::documents::rejects_type_in_the_wrong_directory,raf_workplan::test_crate::documents::rejects_capability_without_frontmatter,raf_workplan::test_crate::references::a_slug_id_that_differs_from_the_file_name_is_refused -->

`check` reports every violation of these rules, each naming its file:

- the schemas and closed key sets of every document;
- flat document directories, each document in the directory of its type, and no
  Markdown file without frontmatter beside the documents;
- ids that equal their file names, and references that exist;

### Relationship and Markdown checks
<!-- raf:tested-by raf_workplan::test_crate::references::rejects_depends_cycles_once_for_each_group_naming_its_members,raf_workplan::test_crate::references::rejects_depends_missing,raf_workplan::test_crate::references::rejects_changes_missing,raf_workplan::test_crate::references::rejects_moved_missing,raf_workplan::test_crate::links::rejects_broken_relative_link,raf_workplan::test_crate::links::rejects_broken_anchor,raf_workplan::test_crate::links::rejects_link_to_a_tracked_symlink,raf_workplan::test_crate::links::rejects_link_leaving_the_repository,raf_workplan::test_crate::refs::every_document_type_and_the_frontmatter_are_scanned,raf_workplan::test_crate::generated::a_body_that_mixes_line_endings_is_refused_by_sync_and_reported_by_check -->

The relationship and Markdown rules cover:

- an acyclic `depends` graph;
- links that resolve inside the repository against the tracked paths, including
  heading anchors, and no link to a tracked symlink;
- no issue or pull request reference and no development-process wording, by the
  one pattern set of `raf_workplan::refs` that every consumer's `check` applies;
- a document whose body mixes CRLF and LF line endings, which is an error;

### Binding, generated-content and state checks
<!-- raf:tested-by raf_workplan::test_crate::bindings::bindings_that_name_real_symbols_resolve,raf_workplan::test_crate::bindings::a_tests_binding_must_name_a_function_marked_test,raf_workplan::test_crate::bindings::a_code_binding_must_name_a_shipping_item,raf_workplan::test_crate::generated::the_stale_finding_points_at_the_opening_marker_of_the_block,raf_workplan::test_crate::states::rejects_orphan_proposed_marker,raf_workplan::test_crate::states::rejects_proposed_section_missing_from_affects,raf_workplan::test_crate::states::rejects_proposed_change_that_does_not_list_the_capability,raf_workplan::test_crate::states::rejects_each_non_delivered_state_without_an_open_record,raf_workplan::test_crate::states::surfaces_the_single_document_state_rules_from_the_profile -->

The binding, generated-content and state checks require:

- bindings that resolve through the source index in their roles;
- generated blocks that match what the sync operation (`Workplan::sync`) writes
  (see [generated documents](./workplan-generated-docs.md));
- PROPOSED blocks that name an existing change which lists their capability and
  affects their section;
- an open change record for every capability that is not `delivered`;
- a `delivered` capability with no PROPOSED block, no open change record and no
  empty required section;
- a `designed` capability with no PROPOSED block;
- a `considered` capability with its candidate contract in PROPOSED blocks;

### Record relationships and complete checks
<!-- raf:tested-by raf_workplan::test_crate::records::a_record_that_names_what_does_not_exist_is_a_finding_and_its_neighbour_is_clean,raf_workplan::test_crate::records::a_claim_on_unknown_evidence_names_the_file_and_the_line,raf_workplan::test_crate::records::a_claim_on_evidence_for_another_capability_is_a_finding,raf_workplan::test_crate::claim_coverage::an_unbound_claim_marker_is_refused_beside_covered_neighbors,raf_workplan::test_crate::strict::content_and_binding_findings_follow_load_findings,raf_workplan::test_crate::lines::an_exception_by_item_prefix_file_and_directory_takes_its_lines_out_and_one_beside_it_that_matches_nothing_is_a_finding,raf_workplan::test_crate::lines::a_ceiling_row_of_no_package_is_scope_crate_missing_at_ceilings,raf_workplan::test_crate::debt::a_row_of_a_kind_that_is_no_debt_or_a_subject_of_another_form_is_invalid,raf_workplan::test_crate::debt::a_paid_finding_fails_until_the_write_and_then_the_record_equals_the_present_debt -->

The record checks report:

- the references of the records and the claims, each with its file and, for a
  claim, the line of its marker: a claim on evidence that does not exist
  (`claim-evidence-missing`) or whose `for` does not list the capability
  (`claim-evidence-not-for`); an evidence record whose `for` names no capability
  document (`evidence-for-missing`); an assessment whose subject is a section of no
  capability document (`assessment-subject-missing`); an assessment whose id is not
  `assessment:<capability slug>-<section>` of its subject, the one id the
  assessment of that section has (`assessment-id-mismatch`); and a `scope` entry
  that is no package of the source workspace (`scope-crate-missing`). A name whose
  document or record exists and is broken is explained by the findings of that
  file;
- on every check, a tested-by marker entry that is no path of the
  capability's `tests` or `examples` bindings (`claim-test-unbound`), at the line of
  the marker; each entry that is one is a `TestedByEdge` of the graph
  (`Graph::tested_by`), from the section that holds the marker to the binding;
- on every check, the rules of [complete policy](./workplan-strict.md), each a `Finding`
  of a kind in `Finding::KINDS` with its file, location and fix;
- on every check, the rules of the line keys of the coverage record: a line
  exception that names nothing of the source index (`coverage-exception-unmatched`)
  and a `ceilings` row whose `crate` is no package of the source workspace
  (`scope-crate-missing`), each at its key.

- on every check, a debt row that holds no debt (`debt-entry-invalid`), and a row
  that records debt that is paid (`debt-resolved`).

### Tracked Markdown outside document directories
<!-- raf:tested-by raf_workplan::test_crate::plain::reads_markdown_outside_the_document_directories_with_or_without_frontmatter,raf_workplan::test_crate::plain::a_broken_link_and_a_split_link_are_reported_together_for_a_plain_file,raf_workplan::test_crate::refs::every_document_type_and_the_frontmatter_are_scanned -->

Markdown outside the document directories, such as a README, is judged by the same
link, marker and reference rules through `raf_workplan::plain::check`.

### Canonical input digests
<!-- raf:tested-by raf_workplan::test_crate::digest::each_kind_hashes_its_documented_encoding,raf_workplan::test_crate::digest::a_symbol_and_a_record_with_equal_bytes_differ,raf_workplan::test_crate::digest::crlf_and_lf_give_the_same_digest,raf_workplan::test_crate::digest::a_regenerated_block_leaves_the_section_digest_and_an_edit_moves_it,raf_workplan::test_crate::digest::every_definition_of_a_path_counts_once_in_file_order,raf_workplan::test_crate::digest::a_module_stands_for_its_files_and_the_modules_below_it_and_a_sibling_does_not_move_it,raf_workplan::test_crate::digest::a_digest_is_written_and_read_as_sixty_four_lowercase_hex_digits -->

`raf_workplan::digest::Digest` is the SHA-256 (FIPS 180-4) of a canonical
encoding of a record input, one or more fields
`<kind> NUL <name> NUL <length> NUL <text>`: the kind (`section`, `symbol`,
`record` or `artifact`) keeps the domains apart and the decimal length says where each field
ends.
`Digest::artifact` hashes the exact bytes of a file under the field name of its
repository-relative path, with no line-ending conversion. `Digest::section` hashes the authored text of a section, with the content of its
generated blocks left out; `Digest::symbol` hashes the source span of each
definition a path resolves to, once per source item and in file order, and for a
module below a crate root also the whole text of each file of the module and of the
modules below it, so a module binding stands for the module's content as it does in
coverage and an edit inside the module moves the digest; `Digest::record` hashes the
text of a record. Every text has CRLF read as LF, so a digest is the same on every
run and platform. A digest is written and read as 64 lowercase hexadecimal digits.

### Exclusive record creation
<!-- raf:tested-by raf_workplan::test_crate::records::create_never_replaces_a_file,raf_workplan::test_crate::records::a_written_record_reloads_with_no_finding_as_the_same_value,raf_workplan::test_crate::records::the_record_directory_is_created_below_the_root_only,raf_workplan::test_crate::debt::the_record_keeps_its_spdx_lines_and_a_new_one_takes_those_it_is_given -->

`raf_workplan::record::create` writes a new `Record` file
exclusively, never replacing a file, below the root, creating the directory of
its type when it is missing.

### Record replacement and safe paths
<!-- raf:tested-by raf_workplan::test_crate::records::replace_puts_new_text_in_place_of_an_existing_record_only,raf_workplan::test_crate::records::a_symbolic_link_on_the_way_to_the_record_is_refused,raf_workplan::test_crate::records::a_replacement_through_a_link_to_the_documents_never_overwrites_a_document,raf_workplan::test_crate::records::a_directory_link_inside_the_root_on_the_way_to_a_record_is_refused_and_a_real_directory_is_not,raf_workplan::test_crate::records::the_record_directory_is_created_below_the_root_only,raf_workplan::test_crate::debt::the_record_keeps_its_spdx_lines_and_a_new_one_takes_those_it_is_given -->

`record::replace` puts new text in place of an existing record file through a
temporary file and a rename. Each writer judges the way to
the record before anything is written, as every write of a record does: `work` and
the directory of the record type must each be a directory (`create` makes one that
is missing), and a symbolic link there, whether it leads inside the root or out of
it, a file or anything else is refused, naming that directory. The native disk
store retains the root, admitted parent directories and original destination
snapshot through staging and publication. A changed binding refuses. Checks and
renames are separate operations, with no isolation from adversarial concurrent
publishers; see the [evidence publication trust boundary](./workplan-evidence-claims.md#constraints).
<!-- raf:tested-by raf_workplan::record::tests::a_directory_swap_after_preflight_refuses_replacement_publication -->

### Record validation and SPDX headers
<!-- raf:tested-by raf_workplan::test_crate::records::a_written_record_reloads_with_no_finding_as_the_same_value,raf_workplan::test_crate::records::a_record_that_would_not_load_clean_is_not_written,raf_workplan::test_crate::debt::the_record_keeps_its_spdx_lines_and_a_new_one_takes_those_it_is_given -->

Both write the text the OKF writer renders for the record, opened with
the two SPDX comment lines of `RecordOptions` when both are given, and refuse,
before anything is written, one of the two lines given without the other and a
record whose text would not read back as a record with no finding.

## Usage

Call `Workplan::authoring_dataset` to obtain the repository's native
dataset. Serialize it as RDF 1.2 N-Triples with the native writer. Pass
the decoded dataset to `authoring::repository_from_dataset` to recover
the path-keyed Documents and optional Index.
<!-- raf:tested-by raf_docs_contract::test_crate::docs_contract::repository_documents_satisfy_the_profile -->

Use the typed record creation and replacement APIs for owned metadata. Their
native disk store opens lazily after model validation and retains one root and
the admitted destinations throughout publication.

Report native Markdown construction findings with their file and line or key.
Follow their repair text to inspect the input and native admission failure;
neither finding authorizes accepting a partial document.

Use `Workplan::architecture_models` to borrow the loaded typed declarations.
Select `components` or `artifacts` with the exact owning document id, or
`scenario` with `cap:routing#deliver`, and `model-provenance` for its complete RDF
audit detail. Primary diagrams select declared domain graphs; their linked
provenance retains the complete model. Focus and relation filters remain empty
and grouping is `none`.
<!-- raf:tested-by raf_workplan::test_crate::sync::the_report_is_a_pure_function_of_the_documents_and_is_sorted_by_path -->

Load the repository through `Workplan` and query its reviews through `review_status`, `review_coverage` and the shared record accessors. Use the native review writer to derive inputs from the actual committed tree rather than supplying caller-invented inputs.
<!-- raf:tested-by cargo_raf_workplan::test_crate::history::stored_reviews_report_item_changes_after_the_reviewed_commit_is_gone -->

Use the loaded model's `diagram` for an explicit automatic selection and
`named_diagram` for a checked owning-document reference. Generated-document
operations reuse these same bundles rather than extracting a separate graph.
<!-- raf:tested-by raf_workplan::test_crate::sync::the_report_is_a_pure_function_of_the_documents_and_is_sorted_by_path,raf_workplan::test_crate::sync::nothing_is_in_the_report_for_a_repository_that_is_in_sync -->


Use the returned tree through its `Tree` contract rather than assuming an
`Opened` model always owns a `DiskTree`. Static completion checks its prospective
document state through an in-memory overlay before publishing owned edits.

The runnable API example `raf_workplan::Gate` opens a repository through the same source and document boundary used by command callers.

A project runs the checks from a test with the dev-dependency API:

```rust
// tests/workplan.rs
#[test]
fn workplan() {
    raf_workplan::Gate::workspace(env!("CARGO_MANIFEST_DIR")).assert_clean();
}
```

`Gate::workspace` reads `docs/capabilities`, `docs/architecture` and `work/changes`
under the directory, and the records of `work/evidence`, `work/assessments`,
`work/coverage` and `work/debt`, loads the workspace sources from the roots `["."]`
(`Gate::source_roots` changes them), judges links against native Git index paths
(every file under the directory when native discovery finds no repository, and
the caller's list with `Gate::tracked_paths`), and runs the
checks; `assert_clean` panics with every finding, each with its
location and fix, when there is one. A directory without a capability document is an
error, not a clean verdict, a missing `work/changes` is the empty set of changes, and
a missing record directory holds no record.
A command line is specified separately ([command line](./workplan-cli.md)) and is
not part of this capability.

## Examples

Replacing an admitted record directory with another real directory refuses the
replacement and leaves both directories' record bytes unchanged. Restoring the
original directory permits an ordinary replacement through a fresh store.
<!-- raf:tested-by raf_workplan::record::tests::a_directory_swap_after_preflight_refuses_replacement_publication -->

An exhausted native Markdown work grant while reading a body produces
`okf-parse-markdown` at that body's source line. The corresponding refusal while
checking a decoded title produces `okf-markdown` at `title`. A complete code span
with an admitted grant remains ordinary accepted input.

The `component_model` consuming example defines a parcel service boundary, router,
storage and external customer. Its delivery scenario states success/error
alternatives and independent persistence/reply lanes. Source/test links establish
identity and navigation. Every interaction remains declared, including when an
associated execution record passes.
<!-- raf:tested-by raf_workplan::test_crate::sync::the_report_is_a_pure_function_of_the_documents_and_is_sorted_by_path -->

The real command fixture records crate and module scopes, prunes the original reviewed object and still reports currentness. Changing a leaf leaves its stable enclosing definitions current, while additions, deletions and renames retain their exact item identities.
<!-- raf:tested-by cargo_raf_workplan::test_crate::history::stored_reviews_report_item_changes_after_the_reviewed_commit_is_gone -->

An architecture ownership view resolves through `arch:overview#structure`.
An absent view or malformed declaration refuses, and the valid neighbor renders.
Renaming a resolved bound symbol refuses the ownership selection until its
binding is repaired; no partial ownership picture is returned.
<!-- raf:tested-by raf_workplan::test_crate::sync::nothing_is_in_the_report_for_a_repository_that_is_in_sync,raf_workplan::test_crate::sync::the_report_is_a_pure_function_of_the_documents_and_is_sorted_by_path -->


Completion resolves a binding through static workspace reads, then checks the
documents through an in-memory overlay with its selected record removed. An
absent module candidate remains an absent entry; a present non-directory parent
remains a hard source error.

A change to a delivered capability, shown as the capability document, in state
`implementing`, reads while the change is open. The note before the quote is plain
text; the quote is the proposal.

```markdown
## Contract

The parser accepts a complete input and returns its tree.

> [!PROPOSED change:incremental-parsing]
> The parser also accepts input in arbitrary chunks through `push` and `finish`.
```

and the matching change record frontmatter:

```yaml
type: Change
id: change:incremental-parsing
title: "Add incremental parsing"
description: "Chunked input for the streaming parser."
changes: [cap:streaming-parser]
affects:
  - cap:streaming-parser#contract
  - cap:streaming-parser#usage
  - cap:streaming-parser#verification
contract_effect: changes
items:
  - claim: "Input may arrive in arbitrary chunks."
```

## Constraints

- Types, keys and values are exactly those of the profile page; this model adds
  rules between documents and the source, and restates the profile's
  single-document binding minimum for `delivered`.
  <!-- raf:tested-by raf_workplan::test_crate::rules::every_rule_has_a_fixture_reported_with_file_and_location,raf_workplan::test_crate::parse_errors::every_reader_error_has_a_fixture_reported_with_file_and_line,raf_workplan::test_crate::bindings::a_tests_binding_must_name_a_function_marked_test,raf_workplan::test_crate::bindings::a_code_binding_must_name_a_shipping_item -->
- A document to be rewritten must use one consistent line-ending convention.
  <!-- raf:tested-by raf_workplan::test_crate::generated::a_body_that_mixes_line_endings_is_refused_by_sync_and_reported_by_check -->
- A change names at least one capability, and every `affects` slug is in `changes`.
  <!-- raf:tested-by raf_workplan::test_crate::rules::every_rule_has_a_fixture_reported_with_file_and_location -->
- Outside PROPOSED blocks, text states the current contract. A statement about
  behaviour that is not built belongs in a `designed` or `considered` capability or
  inside a PROPOSED block, never in a delivered contract. Authors and prose
  assessors judge that semantic requirement; the structural checks judge state
  and proposal placement, and completion requires current accepted assessments
  of the affected assessable sections.
  <!-- raf:tested-by raf_workplan::test_crate::states::rejects_delivered_with_proposed_block,raf_workplan::test_crate::states::rejects_designed_with_proposed_block,raf_workplan::test_crate::complete::an_agent_assessment_satisfies_condition_six_and_a_rejected_one_by_either_never_does -->
- Directories are flat: a document sits directly in its directory.
  <!-- raf:tested-by raf_workplan::test_crate::documents::rejects_nested_documents -->
- A state transition is part of a change to the capability. The check rules
  reject a state its content and owning records do not support.
  <!-- raf:tested-by cargo_raf_workplan::test_crate::new::the_printed_template_in_a_capability_of_each_state_gives_a_clean_check_and_one_unresolved_proposal,raf_workplan::test_crate::states::rejects_each_non_delivered_state_without_an_open_record,raf_workplan::test_crate::states::rejects_delivered_with_open_change_record -->
- Outside a git work tree, such as a copy of a commit's files, the gate takes every
  file under the directory as a tracked path, so a link to an untracked file passes
  there. `Gate::tracked_paths` supplies the list instead.
  <!-- raf:tested-by raf_workplan::test_crate::gate::a_link_to_a_file_the_tracked_set_leaves_out_is_link_broken -->

## Explanation

The pattern this model removes is the reader who has to apply amendments in their
head: the parser behaves as one decision says, except for a second decision, with an
error-handling adjustment from a third. The current documentation instead states the
complete contract that applies, and the historical sequence stays in Git, where
reading it is a deliberate investigation.

Each capability gets a permanent home because the work items that create or change it
are execution concerns, and the capability has a continuing identity. The roadmap
follows from the states: a considered or designed capability is upcoming work, an
implementing capability with unresolved bindings shows its gap, and a delivered one
is in the catalogue. A completed requirements document does not remain beside a
second, partly updated description of what was built.

Design begins in the shape of the eventual documentation. If the first design were
written as a proposal for approval, turning it into documentation would be a second
writing project, and that project is easy to neglect. With seven fixed sections from
the first draft, uncertainty is marked and resolved in place. Promotion to
`delivered` requires reconciliation: the implementation may
have changed the API, a guarantee may have proved impractical, and an attractive
option may have been dropped. Those outcomes are written into the current text before
the state moves. Design material maps to outcomes in the same way: a stated need
becomes a documented guarantee with linked tests, an open question becomes an
explicit contract with a short explanation of the choice, a sketched API becomes a
real reference with a compiling example, and a possibility that was not pursued
becomes either a stated limitation or a claim with the outcome `dropped` or
`moved:change:<slug>`. A claim is never left open as an outcome. Normal links between current topics
remain useful: the reader follows the structure of the system and not its
chronology.

The graph keeps intention, implementation and documentation aligned in both
directions. It follows the discipline of the GMEOW
[Grounding Contract](https://github.com/Blackcat-Informatics/gmeow-ontology/blob/a631f73e6e39b4493d295bcd83b4deec80637f54/docs/GROUNDING.md):
a design promise needs an accounted-for realisation, and built functionality needs
documentation that follows it. Documentation maintenance becomes work the system can
identify: the graph shows which sections a broken binding or a failing example
touches, and the obligations those sections receive are defined by
[reconcile](./workplan-reconcile.md).

## Verification

The repository export round trip recovers the exact document inventory in
both RDF carriers, including declared bindings and an absent dependency
target.
<!-- raf:tested-by cargo_raf_workplan::test_crate::rdf::repository_export_round_trips_declared_documents_and_refuses_bad_input -->

The tracked repository round trip recovers the exact navigation bytes
alongside the complete Document inventory. The focused inverse fixture
accepts optional absence and refuses an orphan carrier or membership,
incorrect membership, an extra carrier row and an invalid body.
<!-- raf:tested-by raf_docs_contract::test_crate::docs_contract::repository_authoring_checks_declared_occurrences_and_refuses_incomplete_input,raf_docs_contract::test_crate::docs_contract::repository_documents_satisfy_the_profile -->

The focused authoring fixture checks an exact evidence list with an
absent target before an available one. It verifies each owner,
position and target assertion. The inverse refuses a changed target,
a missing occurrence and an extra complete occurrence.
<!-- raf:tested-by raf_docs_contract::test_crate::docs_contract::repository_authoring_checks_declared_occurrences_and_refuses_incomplete_input -->

The same fixture checks owner, position, kind, name and digest for inputs
from Evidence, Assessment and Review. Its input cases include an absent
artifact beside changed, missing and additional digest assertions that
the inverse refuses.
<!-- raf:tested-by raf_docs_contract::test_crate::docs_contract::repository_authoring_checks_declared_occurrences_and_refuses_incomplete_input -->

The claim fixture preserves marker lines across a reordered frontmatter
head and recovers the exact statement and support for distinct markers
with equal text. The inverse refuses altered, missing and extra reifiers,
missing and extra annotations, reifiers on owned carrier subjects and
a quoted triple supplied as an assertion.
<!-- raf:tested-by raf_docs_contract::test_crate::docs_contract::repository_authoring_preserves_authored_claims_and_refuses_extra_statement_layers -->

The published vector of the empty input fixes the BLAKE3 identity of a text and its
lowercase hexadecimal form together, because two libraries supply them.
<!-- raf:tested-by raf_workplan::digest::tests::blake3_hex_gives_the_published_vector -->

Native disk fixtures refuse changed real-directory bindings, retain the requested
record path and original Source cause when opening fails, and permit ordinary
replacement after restoring the original directory.
<!-- raf:tested-by raf_workplan::record::tests::a_directory_swap_after_preflight_refuses_replacement_publication,raf_workplan::test_crate::records::the_record_directory_is_created_below_the_root_only -->

The native conversion fixture obtains a real work-admission refusal, then checks
both reader and decoded-scalar findings for their exact kinds, locations, native
diagnostic and repair text. The OKF fixtures retain the typed causes beside valid
body and decoded-scalar neighbors.
<!-- raf:tested-by raf_workplan::finding::tests::native_operational_refusals_keep_typed_messages_and_actionable_kinds -->

The existing completion cases exercise prospective document checks, owned
document writes and unchanged source and Git state beside successful completion.

- End-to-end fixtures for the Capability and Change documents: each rule of the OKF
  profile and each reader error surfaces through `check` with its file and location,
  and every kind in `Finding::KINDS` is produced by a named fixture.
- A state fixture per state: each accepted with matching content, and each rejected
  with a mismatch, such as a `delivered` capability holding a PROPOSED block or an
  open record, a `designed` capability holding a block, or a `considered` capability
  holding none.
- Marker fixtures: a block naming a missing change, a block whose change does not
  list the capability, a block whose section the change does not affect, a block in
  an Architecture document, and a marker inside a code fence that is not read as a
  block.
- Graph fixtures: every kind of node and edge, section-to-section links, each query,
  an acyclic graph that passes, cycles of one, two and three nodes that fail, and
  `depends`, `changes` and `moved` references to a missing document that fail.
- Link fixtures over every link form: a missing target, a missing anchor, a target
  outside the repository and a tracked symlink, judged against the tracked set and
  not the tree.
- Reference fixtures: issue and pull request numbers and process wording in every
  document type and in the frontmatter, beside hex colours and prose numbers that
  pass.
- Binding fixtures over a `MemoryTree` source: a symbol, a re-exported symbol, a test,
  an example target and a documented library item resolve; a missing path, an
  ambiguous path, a macro-generated symbol, a missing example target and an item of
  the wrong role fail with the capability, the list and the binding named.
- Roadmap fixtures: the group and slug order, the gaps of an `implementing`
  capability, and this repository with every capability once and each capability
  it has built either `delivered`, or `implementing` with the open change record
  named after it, with no gap in either case. The rule refuses a built capability
  that is `implementing` with no record of its name or with only a record of
  another name, one with a gap, one in another state and one that is absent, and
  accepts it `delivered` with no record or reopened under its own record.
- The dev-dependency API: `Gate::workspace(...).assert_clean()` passes on a clean
  fixture repository on disk, panics with every finding on a broken one, and is an
  error for a directory without capability documents.
- The documentation example of `Gate` writes a repository of one package and one
  delivered capability to a scratch directory and runs the gate over it with an
  empty tracked set: the bindings resolve, and the one finding is `index-missing`.
- Record fixtures in their directories: each record type loads into the model; a
  record in the directory of another type, under another file name or below its
  directory is refused; a file beside the coverage record is
  `singleton-other-file`; a repository without record directories reports nothing
  new.
- Reference fixtures for the records and the claims, each beside a neighbour that
  passes: a capability in `for` with no document, a subject with no capability, a
  `scope` crate that is no package, an assessment named otherwise than its
  subject, a claim on unknown evidence with its line, and a claim on evidence for
  another capability; a claim inside a PROPOSED block is
  not read. An input of each kind that resolves is an edge, a re-exported symbol
  leads to its definition, and an input of each kind that does not resolve is no
  edge and no finding.
- Digest fixtures: the SHA-256 test vectors (the empty message, `abc`, the 448-bit
  message and a million `a`), each encoding pinned against an independent SHA-256,
  two runs equal, CRLF and LF equal, a regenerated block that leaves a section
  digest, and each definition of a symbol counted once.
- Writer fixtures: a written record of each type reloads with no finding as the
  same value; `create` never replaces a file; `replace` needs a record file that
  exists, renames a new file over it, and in a directory that refuses a new file
  fails with the target unchanged and no temporary file left; a record that would
  not load clean, a bad slug and half an SPDX header are refused with nothing
  written.
- Link fixtures for the writer: a directory link inside the root at `work`, at
  `work/evidence`, at `work/assessments` and at `work/coverage`, with the record's
  own file behind it, is refused by `create` and by `replace`, naming the link, with
  the tree byte-identical, and the same writes through the real directory go
  through; with `work/coverage` a link to `docs` and `docs/default.md` there,
  `replace` of the coverage record is refused and the document keeps its text.
- Cost fixtures: a record at the size bound with the most measures loads, and a
  hundred thousand claims load with one finding for each citation of a record that
  does not exist. The work is counted, not timed: a section of many fenced blocks
  is read once, each character and each blanked range stepped over once, and the
  count at three sizes grows by no more than its second size did; the claims of
  many capabilities are judged against sets built once, each record entered
  once, and each slug of each claim is asked of the sets twice, a number the
  lookups of sets that count their own lookups pin exactly. A count sees the steps that are counted: a loop added
  elsewhere is not seen by it. The tallies are cfg(test)-only counters whose own
  tests pin that a count adds what it is given, that each kind has its own
  counter, that the tallies reset between measures, and that a ceiling panics at
  the step that passes it and is cleared when a measure ends, even by a panic.

<!-- raf:generated:verification-matrix -->
| Item | Kind | Section |
| --- | --- | --- |
| `cargo_raf_workplan::test_crate::history::stored_reviews_report_item_changes_after_the_reviewed_commit_is_gone` | test | [Contract](#contract), [Usage](#usage), [Examples](#examples) |
| `cargo_raf_workplan::test_crate::new::the_printed_template_in_a_capability_of_each_state_gives_a_clean_check_and_one_unresolved_proposal` | test | [Contract](#contract), [Constraints](#constraints) |
| `cargo_raf_workplan::test_crate::rdf::repository_export_round_trips_declared_documents_and_refuses_bad_input` | test | [Contract](#contract) |
| `raf_docs_contract::test_crate::docs_contract::repository_authoring_checks_declared_occurrences_and_refuses_incomplete_input` | test | [Contract](#contract) |
| `raf_docs_contract::test_crate::docs_contract::repository_authoring_preserves_authored_claims_and_refuses_extra_statement_layers` | test | [Contract](#contract) |
| `raf_docs_contract::test_crate::docs_contract::repository_documents_satisfy_the_profile` | test | [Contract](#contract), [Usage](#usage) |
| `raf_workplan::Gate` | doctest | [Usage](#usage) |
| `raf_workplan::LinkContext` | doctest | [Verification](#verification) |
| `raf_workplan::bindings::tests::the_invocations_of_a_module_are_listed_once_however_many_bindings_miss` | test | [Verification](#verification) |
| `raf_workplan::digest::tests::blake3_hex_gives_the_published_vector` | test | [Verification](#verification) |
| `raf_workplan::digest::tests::fields_of_different_kinds_with_equal_bytes_differ` | test | [Verification](#verification) |
| `raf_workplan::digest::tests::sha256_gives_the_standard_test_vectors` | test | [Verification](#verification) |
| `raf_workplan::digest::tests::sha256_is_the_same_over_block_boundaries_and_pieces` | test | [Verification](#verification) |
| `raf_workplan::digest::tests::symbol_definitions_are_deduplicated_by_source_key_and_ordered` | test | [Verification](#verification) |
| `raf_workplan::digest::tests::the_encoding_is_unambiguous_across_names_texts_and_fields` | test | [Verification](#verification) |
| `raf_workplan::finding::tests::each_location_answers_to_exactly_one_accessor` | test | [Verification](#verification) |
| `raf_workplan::finding::tests::native_operational_refusals_keep_typed_messages_and_actionable_kinds` | test | [Contract](#contract) |
| `raf_workplan::graph::tests::a_binding_with_a_raw_identifier_substantiates_the_section_that_names_it` | test | [Verification](#verification) |
| `raf_workplan::graph::tests::a_section_of_many_blocks_is_read_in_work_linear_in_its_blocks` | test | [Verification](#verification) |
| `raf_workplan::graph::tests::ten_thousand_named_paths_are_found_in_one_pass` | test | [Verification](#verification) |
| `raf_workplan::graph::tests::the_claims_of_many_capabilities_are_judged_against_sets_built_once` | test | [Verification](#verification) |
| `raf_workplan::graph::tests::the_paths_of_the_code_spans_are_the_paths_names_in_code_span_accepts` | test | [Verification](#verification) |
| `raf_workplan::plain::check` | doctest | [Contract](#contract) |
| `raf_workplan::record::tests::a_directory_swap_after_preflight_refuses_replacement_publication` | test | [Contract](#contract), [Examples](#examples) |
| `raf_workplan::test_crate::bindings::a_binding_through_a_re_export_resolves_to_its_definition` | test | [Contract](#contract) |
| `raf_workplan::test_crate::bindings::a_binding_to_a_macro_generated_function_is_not_found` | test | [Contract](#contract) |
| `raf_workplan::test_crate::bindings::a_binding_to_a_missing_path_is_reported_with_its_capability` | test | [Contract](#contract) |
| `raf_workplan::test_crate::bindings::a_binding_to_an_item_under_the_module_that_declares_its_file_is_not_found` | test | [Verification](#verification) |
| `raf_workplan::test_crate::bindings::a_capability_that_binds_nothing_has_no_binding_findings` | test | [Verification](#verification) |
| `raf_workplan::test_crate::bindings::a_code_binding_must_name_a_shipping_item` | test | [Contract](#contract), [Constraints](#constraints) |
| `raf_workplan::test_crate::bindings::a_failure_with_no_name_to_find_says_a_macro_or_derive_may_be_behind_it` | test | [Verification](#verification) |
| `raf_workplan::test_crate::bindings::a_library_that_runs_no_documentation_tests_has_no_doctest_examples` | test | [Verification](#verification) |
| `raf_workplan::test_crate::bindings::a_macro_in_the_file_of_a_module_is_read_for_the_path_of_that_module` | test | [Verification](#verification) |
| `raf_workplan::test_crate::bindings::a_missing_example_target_is_reported_with_its_capability_list_and_binding` | test | [Verification](#verification) |
| `raf_workplan::test_crate::bindings::a_name_held_only_inside_a_nested_group_of_the_arguments_is_still_named` | test | [Verification](#verification) |
| `raf_workplan::test_crate::bindings::a_path_two_globs_both_bring_in_is_ambiguous_and_names_both_definitions` | test | [Contract](#contract) |
| `raf_workplan::test_crate::bindings::a_tests_binding_must_name_a_function_marked_test` | test | [Contract](#contract), [Constraints](#constraints) |
| `raf_workplan::test_crate::bindings::an_examples_binding_is_an_example_target_or_a_documented_library_item` | test | [Contract](#contract) |
| `raf_workplan::test_crate::bindings::bindings_that_name_real_symbols_resolve` | test | [Contract](#contract) |
| `raf_workplan::test_crate::bindings::every_finding_of_a_wrong_role_names_the_fix_for_its_list` | test | [Verification](#verification) |
| `raf_workplan::test_crate::bindings::every_unresolved_binding_of_every_list_is_reported` | test | [Verification](#verification) |
| `raf_workplan::test_crate::bindings::one_failing_site_fails_a_binding_that_resolves_to_several` | test | [Verification](#verification) |
| `raf_workplan::test_crate::bindings::only_a_path_before_a_bang_and_a_group_is_an_invocation` | test | [Verification](#verification) |
| `raf_workplan::test_crate::bindings::the_graph_keeps_each_resolution_for_the_rules_and_the_views_that_read_it` | test | [Verification](#verification) |
| `raf_workplan::test_crate::bindings::the_macro_hint_is_given_only_for_a_macro_at_the_item_level_of_the_parent_module` | test | [Verification](#verification) |
| `raf_workplan::test_crate::bindings::the_macro_hint_is_only_for_a_parent_that_is_a_module` | test | [Verification](#verification) |
| `raf_workplan::test_crate::bindings::the_role_is_judged_on_the_definition_a_re_export_leads_to` | test | [Contract](#contract) |
| `raf_workplan::test_crate::claim_coverage::an_unbound_claim_marker_is_refused_beside_covered_neighbors` | test | [Contract](#contract) |
| `raf_workplan::test_crate::complete::an_agent_assessment_satisfies_condition_six_and_a_rejected_one_by_either_never_does` | test | [Constraints](#constraints) |
| `raf_workplan::test_crate::complete::completion_rewrites_owned_documents_and_leaves_source_and_git_untouched` | test | [Contract](#contract) |
| `raf_workplan::test_crate::complete::completion_rewrites_owned_documents_and_leaves_source_and_git_untouched` | test | [Contract](#contract) |
| `raf_workplan::test_crate::debt::a_file_other_than_the_one_record_is_a_finding` | test | [Contract](#contract) |
| `raf_workplan::test_crate::debt::a_paid_finding_fails_until_the_write_and_then_the_record_equals_the_present_debt` | test | [Contract](#contract) |
| `raf_workplan::test_crate::debt::a_row_of_a_kind_that_is_no_debt_or_a_subject_of_another_form_is_invalid` | test | [Contract](#contract) |
| `raf_workplan::test_crate::debt::an_empty_debt_record_is_judged_without_a_policy_switch` | test | [Verification](#verification) |
| `raf_workplan::test_crate::debt::the_record_keeps_its_spdx_lines_and_a_new_one_takes_those_it_is_given` | test | [Contract](#contract) |
| `raf_workplan::test_crate::digest::a_digest_is_the_same_on_every_run` | test | [Verification](#verification) |
| `raf_workplan::test_crate::digest::a_digest_is_written_and_read_as_sixty_four_lowercase_hex_digits` | test | [Contract](#contract) |
| `raf_workplan::test_crate::digest::a_module_stands_for_its_files_and_the_modules_below_it_and_a_sibling_does_not_move_it` | test | [Contract](#contract) |
| `raf_workplan::test_crate::digest::a_path_that_names_no_single_symbol_has_no_digest` | test | [Verification](#verification) |
| `raf_workplan::test_crate::digest::a_regenerated_block_leaves_the_section_digest_and_an_edit_moves_it` | test | [Contract](#contract) |
| `raf_workplan::test_crate::digest::a_symbol_and_a_record_with_equal_bytes_differ` | test | [Contract](#contract) |
| `raf_workplan::test_crate::digest::a_symbol_digest_reads_the_definitions_of_the_path` | test | [Verification](#verification) |
| `raf_workplan::test_crate::digest::crlf_and_lf_give_the_same_digest` | test | [Contract](#contract) |
| `raf_workplan::test_crate::digest::each_kind_hashes_its_documented_encoding` | test | [Contract](#contract) |
| `raf_workplan::test_crate::digest::every_definition_of_a_path_counts_once_in_file_order` | test | [Contract](#contract) |
| `raf_workplan::test_crate::documents::a_broken_document_is_a_finding_and_not_in_the_model` | test | [Contract](#contract) |
| `raf_workplan::test_crate::documents::a_directory_that_cannot_be_listed_is_reported_by_name` | test | [Verification](#verification) |
| `raf_workplan::test_crate::documents::a_finding_renders_with_its_place_and_its_fix` | test | [Contract](#contract) |
| `raf_workplan::test_crate::documents::a_generated_index_may_carry_a_licence_header` | test | [Verification](#verification) |
| `raf_workplan::test_crate::documents::a_nested_typed_document_is_nested_and_not_read_as_a_document` | test | [Verification](#verification) |
| `raf_workplan::test_crate::documents::a_tree_that_cannot_be_built_is_a_finding_for_each_directory` | test | [Verification](#verification) |
| `raf_workplan::test_crate::documents::accepts_a_generated_capability_index` | test | [Verification](#verification) |
| `raf_workplan::test_crate::documents::accepts_a_generated_index_with_an_spdx_header` | test | [Verification](#verification) |
| `raf_workplan::test_crate::documents::accepts_comments_after_scalars` | test | [Verification](#verification) |
| `raf_workplan::test_crate::documents::accepts_optional_tags_and_timestamp` | test | [Verification](#verification) |
| `raf_workplan::test_crate::documents::accepts_quoted_and_block_forms` | test | [Verification](#verification) |
| `raf_workplan::test_crate::documents::accepts_valid_fixture` | test | [Contract](#contract) |
| `raf_workplan::test_crate::documents::an_empty_repository_has_no_findings` | test | [Verification](#verification) |
| `raf_workplan::test_crate::documents::an_index_is_navigation_and_not_a_stray_file` | test | [Verification](#verification) |
| `raf_workplan::test_crate::documents::an_oversize_file_is_reported_by_name_and_not_skipped` | test | [Contract](#contract) |
| `raf_workplan::test_crate::documents::comments_hide_text_but_not_the_text_beside_them` | test | [Verification](#verification) |
| `raf_workplan::test_crate::documents::files_that_are_not_markdown_are_not_documents` | test | [Verification](#verification) |
| `raf_workplan::test_crate::documents::findings_come_in_directory_then_name_order_and_repeat` | test | [Verification](#verification) |
| `raf_workplan::test_crate::documents::fixture_builder_is_self_consistent` | test | [Verification](#verification) |
| `raf_workplan::test_crate::documents::placeholder_scan_spares_code_and_longer_words` | test | [Verification](#verification) |
| `raf_workplan::test_crate::documents::placeholder_scan_spares_longer_words_and_dotted_prose` | test | [Verification](#verification) |
| `raf_workplan::test_crate::documents::rejects_capability_without_frontmatter` | test | [Contract](#contract) |
| `raf_workplan::test_crate::documents::rejects_id_filename_mismatch` | test | [Verification](#verification) |
| `raf_workplan::test_crate::documents::rejects_missing_section` | test | [Verification](#verification) |
| `raf_workplan::test_crate::documents::rejects_nested_documents` | test | [Contract](#contract), [Constraints](#constraints) |
| `raf_workplan::test_crate::documents::rejects_placeholder_spellings` | test | [Verification](#verification) |
| `raf_workplan::test_crate::documents::rejects_placeholder_tokens` | test | [Verification](#verification) |
| `raf_workplan::test_crate::documents::rejects_proposed_marker_in_architecture` | test | [Contract](#contract) |
| `raf_workplan::test_crate::documents::rejects_proposed_marker_in_change` | test | [Contract](#contract) |
| `raf_workplan::test_crate::documents::rejects_resource_key` | test | [Verification](#verification) |
| `raf_workplan::test_crate::documents::rejects_sections_left_empty_by_comments` | test | [Verification](#verification) |
| `raf_workplan::test_crate::documents::rejects_type_in_the_wrong_directory` | test | [Contract](#contract) |
| `raf_workplan::test_crate::documents::rejects_typed_document_outside_its_directory` | test | [Verification](#verification) |
| `raf_workplan::test_crate::documents::rejects_unclosed_frontmatter` | test | [Verification](#verification) |
| `raf_workplan::test_crate::documents::rejects_unknown_key` | test | [Verification](#verification) |
| `raf_workplan::test_crate::documents::rejects_unparseable_frontmatter` | test | [Verification](#verification) |
| `raf_workplan::test_crate::documents::the_model_holds_typed_values_and_bodies` | test | [Contract](#contract) |
| `raf_workplan::test_crate::gate::a_broken_repository_panics_listing_every_finding` | test | [Verification](#verification) |
| `raf_workplan::test_crate::gate::a_capabilities_directory_without_a_capability_document_is_an_error` | test | [Verification](#verification) |
| `raf_workplan::test_crate::gate::a_clean_repository_passes` | test | [Verification](#verification) |
| `raf_workplan::test_crate::gate::a_directory_that_does_not_exist_is_an_error` | test | [Verification](#verification) |
| `raf_workplan::test_crate::gate::a_link_to_a_file_the_tracked_set_leaves_out_is_link_broken` | test | [Constraints](#constraints) |
| `raf_workplan::test_crate::gate::a_link_to_a_symlink_the_tracked_set_names_is_link_symlink` | test | [Verification](#verification) |
| `raf_workplan::test_crate::gate::a_missing_capabilities_directory_is_an_error` | test | [Verification](#verification) |
| `raf_workplan::test_crate::gate::a_missing_changes_directory_is_the_empty_set_of_changes` | test | [Verification](#verification) |
| `raf_workplan::test_crate::gate::a_source_workspace_that_does_not_load_is_an_error` | test | [Verification](#verification) |
| `raf_workplan::test_crate::gate::a_work_tree_whose_index_cannot_be_listed_is_an_error_and_not_a_walk` | test | [Verification](#verification) |
| `raf_workplan::test_crate::gate::an_ambient_git_dir_cannot_redirect_native_repository_discovery` | test | [Verification](#verification) |
| `raf_workplan::test_crate::gate::each_call_of_workplan_reads_the_documents_as_they_are_on_disk_then` | test | [Verification](#verification) |
| `raf_workplan::test_crate::gate::inside_a_git_checkout_the_tracked_paths_come_from_the_index` | test | [Verification](#verification) |
| `raf_workplan::test_crate::gate::open_gives_the_tree_the_workspace_the_tracked_paths_and_the_documents` | test | [Verification](#verification) |
| `raf_workplan::test_crate::gate::open_is_the_load_of_try_check_and_refuses_what_it_refuses` | test | [Verification](#verification) |
| `raf_workplan::test_crate::gate::the_gate_under_a_git_dir_that_names_nothing` | test | [Verification](#verification) |
| `raf_workplan::test_crate::generated::a_body_that_mixes_line_endings_is_refused_by_sync_and_reported_by_check` | test | [Contract](#contract), [Constraints](#constraints) |
| `raf_workplan::test_crate::generated::the_stale_finding_points_at_the_opening_marker_of_the_block` | test | [Contract](#contract) |
| `raf_workplan::test_crate::graph::a_code_span_that_continues_the_bound_path_with_a_segment_does_not_substantiate` | test | [Verification](#verification) |
| `raf_workplan::test_crate::graph::a_link_that_leads_nowhere_in_the_model_is_no_edge` | test | [Verification](#verification) |
| `raf_workplan::test_crate::graph::bindings_record_what_the_source_index_made_of_each_path` | test | [Verification](#verification) |
| `raf_workplan::test_crate::graph::capabilities_of_names_every_capability_bound_to_a_symbol` | test | [Contract](#contract) |
| `raf_workplan::test_crate::graph::code_of_lists_the_items_that_realise_a_capability_in_path_order` | test | [Contract](#contract) |
| `raf_workplan::test_crate::graph::hostile_an_anchor_only_another_document_has_is_no_edge_and_a_finding` | test | [Verification](#verification) |
| `raf_workplan::test_crate::graph::hostile_duplicate_ids_across_files_load_one_capability_and_report_the_other_file` | test | [Verification](#verification) |
| `raf_workplan::test_crate::graph::hostile_duplicated_heading_anchors_are_numbered_and_the_next_one_is_missing` | test | [Verification](#verification) |
| `raf_workplan::test_crate::graph::hostile_links_in_fences_and_code_spans_are_neither_edges_nor_findings` | test | [Verification](#verification) |
| `raf_workplan::test_crate::graph::hostile_self_dependency_is_one_cycle_and_one_edge` | test | [Verification](#verification) |
| `raf_workplan::test_crate::graph::hostile_unterminated_backticks_name_nothing_and_break_nothing` | test | [Verification](#verification) |
| `raf_workplan::test_crate::graph::linking_sections_are_section_granular` | test | [Contract](#contract) |
| `raf_workplan::test_crate::graph::links_run_from_the_section_that_holds_them_to_the_section_they_name` | test | [Contract](#contract) |
| `raf_workplan::test_crate::graph::sections_of_a_change_are_its_affected_sections_sorted` | test | [Contract](#contract) |
| `raf_workplan::test_crate::graph::tests_for_a_binding_named_in_two_sections_substantiates_both` | test | [Contract](#contract) |
| `raf_workplan::test_crate::graph::tests_for_a_binding_named_only_in_prose_substantiates_verification` | test | [Verification](#verification) |
| `raf_workplan::test_crate::graph::tests_for_a_path_that_does_not_resolve_is_still_a_binding_of_its_sections` | test | [Verification](#verification) |
| `raf_workplan::test_crate::graph::tests_for_ignores_a_name_inside_a_proposed_block_or_a_fence` | test | [Verification](#verification) |
| `raf_workplan::test_crate::graph::the_fixture_loads_with_only_its_two_unresolved_bindings` | test | [Verification](#verification) |
| `raf_workplan::test_crate::graph::the_graph_has_every_kind_of_edge` | test | [Contract](#contract) |
| `raf_workplan::test_crate::graph::the_graph_has_every_kind_of_node` | test | [Contract](#contract) |
| `raf_workplan::test_crate::graph::the_queries_are_deterministic` | test | [Verification](#verification) |
| `raf_workplan::test_crate::kinds::every_finding_names_a_fix_and_a_message` | test | [Contract](#contract) |
| `raf_workplan::test_crate::kinds::every_kind_is_produced_by_a_named_fixture_and_every_produced_kind_is_a_kind` | test | [Contract](#contract) |
| `raf_workplan::test_crate::kinds::every_rule_and_every_reader_error_has_its_own_kind` | test | [Contract](#contract) |
| `raf_workplan::test_crate::kinds::kinds_are_unique_kebab_case_names` | test | [Contract](#contract) |
| `raf_workplan::test_crate::lines::a_ceiling_row_of_no_package_is_scope_crate_missing_at_ceilings` | test | [Contract](#contract) |
| `raf_workplan::test_crate::lines::an_exception_by_item_prefix_file_and_directory_takes_its_lines_out_and_one_beside_it_that_matches_nothing_is_a_finding` | test | [Contract](#contract) |
| `raf_workplan::test_crate::links::a_directory_the_walk_cannot_list_is_reported_and_not_skipped` | test | [Verification](#verification) |
| `raf_workplan::test_crate::links::a_document_is_judged_against_the_supplied_tracked_set` | test | [Verification](#verification) |
| `raf_workplan::test_crate::links::a_fragment_link_is_judged_against_its_own_document` | test | [Verification](#verification) |
| `raf_workplan::test_crate::links::a_link_to_a_directory_resolves_and_its_anchor_is_not_read` | test | [Verification](#verification) |
| `raf_workplan::test_crate::links::a_symlink_the_caller_names_is_tracked_and_still_a_symlink` | test | [Verification](#verification) |
| `raf_workplan::test_crate::links::accepts_resolving_reference_and_attribute_links` | test | [Verification](#verification) |
| `raf_workplan::test_crate::links::an_anchor_in_a_non_markdown_file_is_not_judged` | test | [Verification](#verification) |
| `raf_workplan::test_crate::links::anchors_follow_github_rules` | test | [Verification](#verification) |
| `raf_workplan::test_crate::links::autolinks_are_external_and_not_judged` | test | [Verification](#verification) |
| `raf_workplan::test_crate::links::does_not_read_attributes_that_only_end_in_href_or_src` | test | [Verification](#verification) |
| `raf_workplan::test_crate::links::links_inside_documents_are_judged_wherever_the_document_is_valid_or_not` | test | [Verification](#verification) |
| `raf_workplan::test_crate::links::reads_an_attribute_value_that_starts_on_the_next_line` | test | [Verification](#verification) |
| `raf_workplan::test_crate::links::reads_attributes_with_spaces_around_the_equals_sign` | test | [Verification](#verification) |
| `raf_workplan::test_crate::links::rejects_a_link_whose_target_cannot_be_read_for_its_anchor` | test | [Verification](#verification) |
| `raf_workplan::test_crate::links::rejects_absolute_and_empty_link_targets_beside_relative_ones` | test | [Verification](#verification) |
| `raf_workplan::test_crate::links::rejects_an_empty_link_target` | test | [Verification](#verification) |
| `raf_workplan::test_crate::links::rejects_broken_anchor` | test | [Contract](#contract) |
| `raf_workplan::test_crate::links::rejects_broken_attributes_in_tags_split_across_lines` | test | [Verification](#verification) |
| `raf_workplan::test_crate::links::rejects_broken_href_and_src_attributes` | test | [Verification](#verification) |
| `raf_workplan::test_crate::links::rejects_broken_link_outside_the_document_directories` | test | [Verification](#verification) |
| `raf_workplan::test_crate::links::rejects_broken_reference_definition` | test | [Verification](#verification) |
| `raf_workplan::test_crate::links::rejects_broken_relative_link` | test | [Contract](#contract) |
| `raf_workplan::test_crate::links::rejects_broken_unquoted_attribute_values` | test | [Verification](#verification) |
| `raf_workplan::test_crate::links::rejects_link_leaving_the_repository` | test | [Contract](#contract) |
| `raf_workplan::test_crate::links::rejects_link_to_a_tracked_symlink` | test | [Contract](#contract) |
| `raf_workplan::test_crate::links::tag_scan_spares_prose_autolinks_and_closed_tags` | test | [Verification](#verification) |
| `raf_workplan::test_crate::links::tag_state_does_not_survive_a_blank_line_or_a_fence` | test | [Verification](#verification) |
| `raf_workplan::test_crate::links::the_directories_of_a_named_symlink_are_tracked_directories` | test | [Verification](#verification) |
| `raf_workplan::test_crate::links::the_oracle_is_the_tracked_set_and_not_the_tree` | test | [Verification](#verification) |
| `raf_workplan::test_crate::links::the_symlinks_a_tree_lists_are_tracked_symlinks` | test | [Verification](#verification) |
| `raf_workplan::test_crate::links::the_tree_is_walked_only_when_a_relative_link_needs_it` | test | [Verification](#verification) |
| `raf_workplan::test_crate::parse_errors::every_reader_error_has_a_fixture_reported_with_file_and_line` | test | [Contract](#contract), [Constraints](#constraints) |
| `raf_workplan::test_crate::plain::a_broken_link_and_a_split_link_are_reported_together_for_a_plain_file` | test | [Contract](#contract) |
| `raf_workplan::test_crate::plain::a_claim_marker_outside_a_capability_is_reported_and_a_misspelt_marker_is_refused` | test | [Verification](#verification) |
| `raf_workplan::test_crate::plain::a_tested_by_marker_outside_a_capability_is_reported_and_a_malformed_one_is_refused` | test | [Verification](#verification) |
| `raf_workplan::test_crate::plain::accepts_one_line_links_and_links_in_fences_beside_the_split_rule` | test | [Verification](#verification) |
| `raf_workplan::test_crate::plain::an_index_in_a_document_directory_other_than_the_capability_index_is_read_as_markdown` | test | [Verification](#verification) |
| `raf_workplan::test_crate::plain::does_not_read_links_or_placeholders_inside_html_comments` | test | [Verification](#verification) |
| `raf_workplan::test_crate::plain::reads_a_proposed_block_in_plain_markdown_as_outside_a_capability` | test | [Verification](#verification) |
| `raf_workplan::test_crate::plain::reads_markdown_outside_the_document_directories_with_or_without_frontmatter` | test | [Contract](#contract) |
| `raf_workplan::test_crate::plain::reads_placeholders_in_plain_markdown_outside_code` | test | [Verification](#verification) |
| `raf_workplan::test_crate::plain::rejects_a_link_split_across_lines_in_a_profile_document` | test | [Verification](#verification) |
| `raf_workplan::test_crate::plain::rejects_a_link_split_across_lines_in_any_tracked_markdown_file` | test | [Verification](#verification) |
| `raf_workplan::test_crate::plain::rejects_generated_marker_errors` | test | [Verification](#verification) |
| `raf_workplan::test_crate::plain::rejects_unclosed_frontmatter_in_plain_markdown` | test | [Verification](#verification) |
| `raf_workplan::test_crate::plain::reports_marker_errors_of_plain_markdown_once` | test | [Verification](#verification) |
| `raf_workplan::test_crate::records::a_broken_record_is_a_finding_and_not_in_the_model` | test | [Verification](#verification) |
| `raf_workplan::test_crate::records::a_claim_inside_a_proposed_block_is_not_a_claim_until_it_is_resolved` | test | [Contract](#contract) |
| `raf_workplan::test_crate::records::a_claim_on_evidence_for_another_capability_is_a_finding` | test | [Contract](#contract) |
| `raf_workplan::test_crate::records::a_claim_on_evidence_that_covers_its_capability_is_clean_and_an_edge` | test | [Verification](#verification) |
| `raf_workplan::test_crate::records::a_claim_on_unknown_evidence_names_the_file_and_the_line` | test | [Contract](#contract) |
| `raf_workplan::test_crate::records::a_directory_link_inside_the_root_on_the_way_to_a_record_is_refused_and_a_real_directory_is_not` | test | [Contract](#contract) |
| `raf_workplan::test_crate::records::a_hundred_thousand_claims_load_with_one_finding_each` | test | [Verification](#verification) |
| `raf_workplan::test_crate::records::a_record_at_the_size_bound_with_the_most_measures_loads` | test | [Verification](#verification) |
| `raf_workplan::test_crate::records::a_record_in_the_directory_of_another_type_is_wrong_directory` | test | [Verification](#verification) |
| `raf_workplan::test_crate::records::a_record_that_names_what_does_not_exist_is_a_finding_and_its_neighbour_is_clean` | test | [Contract](#contract) |
| `raf_workplan::test_crate::records::a_record_that_would_not_load_clean_is_not_written` | test | [Contract](#contract) |
| `raf_workplan::test_crate::records::a_record_under_another_file_name_and_a_nested_record_are_refused` | test | [Verification](#verification) |
| `raf_workplan::test_crate::records::a_reference_that_does_not_resolve_makes_no_edge` | test | [Verification](#verification) |
| `raf_workplan::test_crate::records::a_replacement_through_a_link_to_the_documents_never_overwrites_a_document` | test | [Contract](#contract) |
| `raf_workplan::test_crate::records::a_repository_without_record_directories_has_no_records_and_no_new_findings` | test | [Contract](#contract) |
| `raf_workplan::test_crate::records::a_symbolic_link_on_the_way_to_the_record_is_refused` | test | [Contract](#contract) |
| `raf_workplan::test_crate::records::a_written_record_reloads_with_no_finding_as_the_same_value` | test | [Contract](#contract) |
| `raf_workplan::test_crate::records::claims_are_section_granular_and_one_edge_per_named_record` | test | [Contract](#contract) |
| `raf_workplan::test_crate::records::create_never_replaces_a_file` | test | [Contract](#contract) |
| `raf_workplan::test_crate::records::each_input_of_a_record_that_resolves_is_an_edge_and_one_that_does_not_is_no_finding` | test | [Contract](#contract) |
| `raf_workplan::test_crate::records::each_record_type_loads_from_its_directory_into_the_model` | test | [Contract](#contract) |
| `raf_workplan::test_crate::records::replace_puts_new_text_in_place_of_an_existing_record_only` | test | [Contract](#contract) |
| `raf_workplan::test_crate::records::replace_renames_a_new_file_over_the_target_and_never_writes_into_it` | test | [Verification](#verification) |
| `raf_workplan::test_crate::records::the_record_directory_is_created_below_the_root_only` | test | [Contract](#contract) |
| `raf_workplan::test_crate::records::the_records_are_nodes_with_their_edges` | test | [Contract](#contract) |
| `raf_workplan::test_crate::records::work_coverage_holds_only_the_coverage_record` | test | [Contract](#contract) |
| `raf_workplan::test_crate::references::a_matching_kebab_slug_is_accepted` | test | [Contract](#contract) |
| `raf_workplan::test_crate::references::a_reference_to_a_broken_document_is_not_a_missing_one` | test | [Verification](#verification) |
| `raf_workplan::test_crate::references::a_reference_to_a_file_without_frontmatter_is_missing` | test | [Verification](#verification) |
| `raf_workplan::test_crate::references::a_slug_id_that_differs_from_the_file_name_is_refused` | test | [Contract](#contract) |
| `raf_workplan::test_crate::references::a_slug_that_is_not_kebab_case_is_refused` | test | [Contract](#contract) |
| `raf_workplan::test_crate::references::accepts_a_depends_on_an_existing_capability_and_an_acyclic_graph` | test | [Verification](#verification) |
| `raf_workplan::test_crate::references::accepts_a_moved_outcome_that_names_an_existing_change` | test | [Contract](#contract) |
| `raf_workplan::test_crate::references::accepts_a_moved_outcome_that_names_an_existing_change` | test | [Contract](#contract) |
| `raf_workplan::test_crate::references::accepts_moved_outcome` | test | [Verification](#verification) |
| `raf_workplan::test_crate::references::every_reference_case_is_reported_exactly` | test | [Verification](#verification) |
| `raf_workplan::test_crate::references::rejects_changes_missing` | test | [Contract](#contract) |
| `raf_workplan::test_crate::references::rejects_depends_cycles_once_for_each_group_naming_its_members` | test | [Contract](#contract) |
| `raf_workplan::test_crate::references::rejects_depends_missing` | test | [Contract](#contract) |
| `raf_workplan::test_crate::references::rejects_moved_missing` | test | [Contract](#contract) |
| `raf_workplan::test_crate::references::two_separate_cycles_are_two_findings_and_a_cycle_with_a_tail_is_one` | test | [Verification](#verification) |
| `raf_workplan::test_crate::refs::a_banned_line_names_why` | test | [Verification](#verification) |
| `raf_workplan::test_crate::refs::a_reference_is_reported_once_for_a_stray_page_and_a_document_that_does_not_read` | test | [Verification](#verification) |
| `raf_workplan::test_crate::refs::every_document_type_and_the_frontmatter_are_scanned` | test | [Contract](#contract) |
| `raf_workplan::test_crate::refs::issue_token_scan_spares_hex_colours` | test | [Verification](#verification) |
| `raf_workplan::test_crate::refs::rejects_acceptance_label` | test | [Verification](#verification) |
| `raf_workplan::test_crate::refs::rejects_an_issue_url_a_pull_label_and_an_issue_label_in_documents` | test | [Verification](#verification) |
| `raf_workplan::test_crate::refs::rejects_issue_number_token` | test | [Verification](#verification) |
| `raf_workplan::test_crate::refs::rejects_process_wording` | test | [Verification](#verification) |
| `raf_workplan::test_crate::refs::the_matcher_bans_references_and_process_wording` | test | [Verification](#verification) |
| `raf_workplan::test_crate::refs::the_matcher_pins_its_edge_cases` | test | [Verification](#verification) |
| `raf_workplan::test_crate::refs::the_matcher_spares_colours_prose_numbers_and_near_misses` | test | [Verification](#verification) |
| `raf_workplan::test_crate::roadmap::a_built_capability_is_delivered_or_reopened_under_an_open_change_and_has_no_gap` | test | [Verification](#verification) |
| `raf_workplan::test_crate::roadmap::a_fully_bound_implementing_capability_has_no_gap` | test | [Verification](#verification) |
| `raf_workplan::test_crate::roadmap::a_resolving_binding_of_the_wrong_role_is_not_a_gap` | test | [Contract](#contract) |
| `raf_workplan::test_crate::roadmap::an_empty_repository_has_an_empty_roadmap` | test | [Verification](#verification) |
| `raf_workplan::test_crate::roadmap::an_entry_carries_what_the_catalogue_row_needs` | test | [Verification](#verification) |
| `raf_workplan::test_crate::roadmap::an_implementing_capability_lists_its_gaps_exactly` | test | [Contract](#contract) |
| `raf_workplan::test_crate::roadmap::only_an_implementing_capability_has_gaps` | test | [Contract](#contract) |
| `raf_workplan::test_crate::roadmap::open_change_slugs_are_the_open_changes_without_their_prefix` | test | [Verification](#verification) |
| `raf_workplan::test_crate::roadmap::open_changes_are_the_changes_that_list_the_capability` | test | [Contract](#contract) |
| `raf_workplan::test_crate::roadmap::planned_is_designed_then_considered_and_not_a_state` | test | [Verification](#verification) |
| `raf_workplan::test_crate::roadmap::slug_order_is_not_file_name_order` | test | [Contract](#contract) |
| `raf_workplan::test_crate::roadmap::the_groups_are_in_catalogue_order_and_sorted_by_slug` | test | [Verification](#verification) |
| `raf_workplan::test_crate::roadmap::the_open_changes_are_sorted_by_slug_whatever_the_order_of_the_files` | test | [Verification](#verification) |
| `raf_workplan::test_crate::roadmap::the_roadmap_does_not_depend_on_insertion_order_and_repeats` | test | [Contract](#contract) |
| `raf_workplan::test_crate::roadmap::this_repository_lists_every_capability_once_in_its_state_group` | test | [Verification](#verification) |
| `raf_workplan::test_crate::rules::every_rule_has_a_fixture_reported_with_file_and_location` | test | [Contract](#contract), [Constraints](#constraints) |
| `raf_workplan::test_crate::states::a_block_that_names_a_broken_change_is_not_a_missing_change` | test | [Verification](#verification) |
| `raf_workplan::test_crate::states::a_broken_record_does_not_make_the_capabilities_it_lists_unlisted` | test | [Verification](#verification) |
| `raf_workplan::test_crate::states::a_marker_in_a_code_fence_is_not_read_as_a_block` | test | [Verification](#verification) |
| `raf_workplan::test_crate::states::a_record_that_lists_two_capabilities_must_affect_the_section_of_each` | test | [Verification](#verification) |
| `raf_workplan::test_crate::states::accepts_each_state_with_matching_content` | test | [Contract](#contract) |
| `raf_workplan::test_crate::states::rejects_considered_without_proposed_block` | test | [Contract](#contract) |
| `raf_workplan::test_crate::states::rejects_delivered_with_open_change_record` | test | [Contract](#contract), [Constraints](#constraints) |
| `raf_workplan::test_crate::states::rejects_delivered_with_proposed_block` | test | [Contract](#contract), [Constraints](#constraints) |
| `raf_workplan::test_crate::states::rejects_designed_with_proposed_block` | test | [Contract](#contract), [Constraints](#constraints) |
| `raf_workplan::test_crate::states::rejects_each_non_delivered_state_without_an_open_record` | test | [Contract](#contract), [Constraints](#constraints) |
| `raf_workplan::test_crate::states::rejects_open_capability_without_change_record` | test | [Verification](#verification) |
| `raf_workplan::test_crate::states::rejects_orphan_proposed_marker` | test | [Contract](#contract) |
| `raf_workplan::test_crate::states::rejects_proposed_change_that_does_not_list_the_capability` | test | [Contract](#contract) |
| `raf_workplan::test_crate::states::rejects_proposed_section_missing_from_affects` | test | [Contract](#contract) |
| `raf_workplan::test_crate::states::surfaces_the_single_document_state_rules_from_the_profile` | test | [Contract](#contract) |
| `raf_workplan::test_crate::states::the_blocks_of_a_capability_that_does_not_validate_still_name_a_record` | test | [Verification](#verification) |
| `raf_workplan::test_crate::strict::content_and_binding_findings_follow_load_findings` | test | [Contract](#contract) |
| `raf_workplan::test_crate::strict::the_default_gate_judges_the_complete_policy_in_its_opened_workplan` | test | [Contract](#contract) |
| `raf_workplan::test_crate::strict::the_removed_policy_key_is_rejected_even_for_its_former_values` | test | [Contract](#contract) |
| `raf_workplan::test_crate::sync::nothing_is_in_the_report_for_a_repository_that_is_in_sync` | test | [Contract](#contract), [Usage](#usage), [Examples](#examples) |
| `raf_workplan::test_crate::sync::the_report_is_a_pure_function_of_the_documents_and_is_sorted_by_path` | test | [Contract](#contract), [Usage](#usage), [Examples](#examples) |
| `raf_workplan::work::tests::a_counter_increments_by_what_is_added` | test | [Verification](#verification) |
| `raf_workplan::work::tests::a_limited_kind_panics_at_its_ceiling` | test | [Verification](#verification) |
| `raf_workplan::work::tests::a_limited_measure_counts_the_other_kinds_without_a_ceiling` | test | [Verification](#verification) |
| `raf_workplan::work::tests::a_measure_that_panicked_leaves_neither_counts_nor_ceiling_behind` | test | [Verification](#verification) |
| `raf_workplan::work::tests::every_kind_has_its_own_counter` | test | [Verification](#verification) |
| `raf_workplan::work::tests::passing_the_ceiling_panics_at_once` | test | [Verification](#verification) |
| `raf_workplan::work::tests::reaching_the_ceiling_is_allowed` | test | [Verification](#verification) |
| `raf_workplan::work::tests::the_panic_comes_before_the_work_that_follows_it` | test | [Verification](#verification) |
| `raf_workplan::work::tests::the_result_of_the_closure_is_returned` | test | [Verification](#verification) |
| `raf_workplan::work::tests::the_tallies_are_reset_between_measures` | test | [Verification](#verification) |
<!-- raf:generated:end -->

<!-- raf:generated:relationships -->
| Relation | Capability |
| --- | --- |
| Depends on | [okf-profile](./okf-profile.md) |
| Depends on | [source-index](./source-index.md) |
| Depended on by | [repository-contract](./repository-contract.md) |
| Depended on by | [workplan-code-reviews](./workplan-code-reviews.md) |
| Depended on by | [workplan-current-rationale](./workplan-current-rationale.md) |
| Depended on by | [workplan-entity-history](./workplan-entity-history.md) |
| Depended on by | [workplan-evidence-claims](./workplan-evidence-claims.md) |
| Depended on by | [workplan-generated-docs](./workplan-generated-docs.md) |
| Depended on by | [workplan-prose-assessment](./workplan-prose-assessment.md) |
| Depended on by | [workplan-reconcile](./workplan-reconcile.md) |
| Depended on by | [workplan-two-way-coverage](./workplan-two-way-coverage.md) |
<!-- raf:generated:end -->
