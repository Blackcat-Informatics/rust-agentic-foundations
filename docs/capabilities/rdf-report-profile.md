---
# SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
# SPDX-License-Identifier: CC-BY-4.0
type: Capability
id: cap:rdf-report-profile
title: "Canonical ground RDF reports"
description: "The closed shared RDF 1.2 ground profile, snapshot identities, and typed domain projections."
state: delivered
bindings:
  code:
    - raf_rdf::graph
    - raf_rdf::Builder

    - raf_rdf::read
    - raf_rdf::write
    - raf_rdf::term
    - raf_rdf::Error
    - raf_rdf::Format
    - raf_rdf::Graph
    - raf_rdf::AdmittedGraph
    - raf_rdf::AdmittedNode
    - raf_rdf::AdmittedValue
    - raf_rdf::BuildCause
    - raf_rdf::BuildFailure
    - raf_rdf::CallerFailure
    - raf_rdf::Construction
    - raf_rdf::ConstructionExit
    - raf_rdf::ConstructionFailure
    - raf_rdf::ConstructionStopped
    - raf_rdf::ImportFailure
    - raf_rdf::Graph::to_text_with_memory
    - raf_rdf::Graph::to_text_bounded
    - raf_rdf::Builder::for_import
    - raf_rdf::Node
    - raf_rdf::Value
    - raf_rdf::Triple
    - raf_rdf::vocab
    - raf_workplan::report
    - raf_census::Baseline::to_ntriples
    - raf_census::Index::to_ntriples
    - raf_census::DebtRecord::to_ntriples
    - raf_census::Ledger::graph
    - raf_census::RegisteredCheck::to_ntriples
    - raf_census::RegisteredDebtWrite::to_ntriples
    - raf_census::ReferenceMatchReport
    - cargo_raf_workplan::bin_crate::cargo_raf_workplan::result
    - cargo_raf_workplan::bin_crate::cargo_raf_workplan::result_graph
  tests:
    - raf_census::test_crate::census_gate::reusable_jobs_compose_into_the_native_ledger_without_overriding_policy
    - cargo_raf_census::test_crate::delivery::reference_options_select_a_pinned_commit_or_a_labelled_unpinned_directory
    - raf_census::test_crate::reports::report_form_five_conversion_checks_original_digest_and_literal_bytes
    - raf_census::embedded::debt::tests::descriptors_and_debt_tables_share_exact_grants_and_release_failed_projection_storage
    - cargo_raf_workplan::test_crate::history::stored_reviews_report_item_changes_after_the_reviewed_commit_is_gone
    - cargo_raf_workplan::test_crate::rdf::standalone_publication_preserves_host_files_and_refuses_changed_owned_bytes
    - raf_census::test_crate::census_gate::ledger_core_nodes_refuse_unknown_missing_and_orphan_assertions_with_valid_neighbours
    - raf_census::test_crate::census_gate::written_receiver_method_selector_refuses_non_nominal_and_malformed_paths
    - raf_census::test_crate::reports::canonical_reports_preserve_golden_output_documentation_and_roundtrip
    - raf_census::test_crate::reports::native_scalar_readers_preserve_canonical_report_refusals_in_both_formats
    - raf_census::test_crate::reports::every_report_reader_refuses_a_property_outside_its_vocabulary_by_name
    - raf_census::registered::tests::native_responses_preserve_order_multiplicity_and_evaluation_errors
    - raf_rdf::graph::tests::native_physical_statement_overlap_is_refused_without_losing_the_valid_statement
    - raf_rdf::test_crate::profile::duplicate_native_membership_and_real_subject_queries_have_valid_neighbors
    - raf_rdf::test_crate::profile::parsed_statement_duplicates_and_repeated_source_bytes_refuse_with_valid_neighbors
    - raf_rdf::test_crate::profile::malformed_escapes_and_predicates_refuse_beside_canonical_neighbors
    - raf_rdf::test_crate::profile::caller_supplied_large_literals_are_validated_without_a_profile_byte_budget
    - raf_rdf::test_crate::profile::ingestion_order_does_not_change_either_format_or_snapshot

    - cargo_raf_workplan::test_crate::registry::command_extension_registry_matches_the_documented_terms
    - cargo_raf_workplan::bin_crate::cargo_raf_workplan::result_graph::tests::actual_reach_budget_refusal_projects_a_lines_error_without_partial_rows
    - rust_agentic_foundations::test_crate::repo_gates::dependencies::rdf_first_party_manifests_have_no_json_result_dependency
    - rust_agentic_foundations::test_crate::repo_gates::dependencies::rdf_dependency_refusal_covers_aliases_targets_workspace_and_every_dependency_class
    - rust_agentic_foundations::test_crate::repo_gates::dependencies::rdf_dependency_scan_refuses_malformed_manifests_instead_of_skipping_them
    - raf_rdf::test_crate::profile::ingestion_order_does_not_change_either_format_or_snapshot
    - raf_rdf::test_crate::profile::roles_missing_roots_and_dangling_references_refuse_beside_valid_graphs
    - raf_rdf::test_crate::profile::absolute_iris_use_component_validation_without_normalizing_identity
    - raf_rdf::test_crate::profile::absolute_iri_and_literal_profile_refusals_keep_valid_neighbors
    - raf_rdf::test_crate::profile::roles_missing_roots_and_dangling_references_refuse_beside_valid_graphs
    - raf_rdf::test_crate::profile::exact_bytes_include_cr_final_lf_and_multibyte_diagnostic_neighbors
    - raf_rdf::test_crate::profile::both_readers_preserve_role_language_depth_and_ownership_refusals
    - raf_rdf::test_crate::profile::an_external_iri_sharing_a_snapshot_prefix_is_not_local
    - raf_rdf::test_crate::profile::abbreviations_blank_nodes_and_quads_are_outside_the_closed_profile
    - raf_rdf::test_crate::profile::ground_validation_does_not_apply_domain_shapes_or_datatype_value_spaces
    - raf_rdf::test_crate::profile::both_readers_preserve_role_language_depth_and_ownership_refusals
    - raf_rdf::test_crate::profile::pinned_registry_expansions_remain_distinct_from_native_canonical_bytes
    - raf_rdf::read::tests::ownership_normalization_checks_the_selected_root_boundary
    - raf_workplan::test_crate::rdf_reports::findings_preserve_all_location_variants_and_refuse_unknown_kinds
    - raf_workplan::test_crate::rdf_reports::real_coverage_keeps_packages_gaps_exclusions_and_named_source_provenance
    - raf_workplan::test_crate::rdf_reports::unreadable_public_surface_retains_its_structured_failure
    - raf_workplan::test_crate::rdf_reports::unresolved_reexports_keep_declaration_observations_without_claiming_a_definition
    - raf_workplan::coverage::report_projection_tests::emitted_application_iris_belong_to_the_documented_registry
    - raf_workplan::coverage::report_projection_tests::surface_failure_projection_preserves_optional_paths_and_direction
    - raf_workplan::coverage::report_projection_tests::registry_collection_visits_quoted_atoms_and_both_datatype_positions
    - cargo_raf_workplan::test_crate::assess::moved_inputs_preserve_raw_unresolved_reasons_only_for_unresolved_changes
  examples:
    - raf_rdf::example_crate::report

depends: []
---

## Purpose

`raf-rdf` owns the closed report profile and format-independent snapshot identity
used by census and workplan reports. PurRDF owns RDF storage, mutable assertion
membership, indexed queries, term representation, parsing, term traversal,
lexical output, hashing and standard vocabularies.
Domain consumers own their closed classes, properties, cardinalities and semantic
invariants. A ground graph is not proof that a census or workplan result is valid.

## Contract

Review list and show export the semantic review dataset in the shared Workplan claims vocabulary, preserving document identities, source inputs, findings and reified verdicts. Status, changed-since, unreviewed and coverage use the command report vocabulary. Review JSON is native RDF 1.2 JSON-LD serialization of the same complete dataset statement layer; it retains triple terms and refuses any dropped statement representation.
<!-- raf:tested-by cargo_raf_workplan::test_crate::history::stored_reviews_report_item_changes_after_the_reviewed_commit_is_gone -->

Verification reports describe the static repository check and its declared source
bindings. `StaticVerification` records whether that check has findings, the
selected change when given, the declared-binding count and ordered
`DeclaredBinding` and `Finding` children. Completion and refusal outcomes contain
static publication decisions. They carry no test execution result or runtime
receipt. Documentation imports identify the selected package, admitted artifact
path, exact SHA-256 digest and provenance string through `DocumentationArtifact`.
Imported metadata and messages remain supplied data; their successful status does
not authenticate a compiler execution.
<!-- raf:tested-by cargo_raf_workplan::test_crate::registry::command_extension_registry_matches_the_documented_terms -->

### Native storage and membership
<!-- raf:tested-by raf_rdf::test_crate::profile::duplicate_native_membership_and_real_subject_queries_have_valid_neighbors,raf_rdf::test_crate::profile::parsed_statement_duplicates_and_repeated_source_bytes_refuse_with_valid_neighbors,raf_rdf::graph::tests::native_physical_statement_overlap_is_refused_without_losing_the_valid_statement -->

The parser's native `RdfDataset` is the authoritative immutable storage, retained
through `Arc`. Ordinary assertions, reifiers and annotation layers all contribute
to the ground report meaning. `Builder` constructs membership through the native
mutable dataset and `finish` freezes a validated `Graph`. `Graph::get` returns a
borrowed `Node` only for an asserted subject, and `Node::values` yields borrowed
native `Value` views. Interning an object or predicate does not create a subject.
RAF retains no parallel assertion map. A statement repeated across physical
native representations is refused rather than silently dropped.

`Builder::for_import` chooses an unused construction owner from the supplied
graphs when assembling normalized assertions. Their local roots and fragments
belong to the new graph, and absolute IRIs and datatypes retain their existing
identities, including those that name the ordinary construction namespace.
<!-- raf:tested-by raf_census::test_crate::census_gate::reusable_jobs_compose_into_the_native_ledger_without_overriding_policy -->

`Node::objects` streams borrowed outgoing objects from the same native subject
query, including reifier and annotation assertions. It yields each whole object;
a triple term's components remain available through `Value::quoted`. Predicate
and datatype IRIs are not emitted as separate object values. Domain code can
traverse ownership without copying assertions into a second graph.
<!-- raf:tested-by raf_rdf::graph::tests::native_physical_statement_overlap_is_refused_without_losing_the_valid_statement -->

### Ground graph invariants
<!-- raf:tested-by raf_rdf::test_crate::profile::roles_missing_roots_and_dangling_references_refuse_beside_valid_graphs -->

`Graph` contains duplicate-free ground triples. Its top-level subjects
are the owned root or nonempty ASCII percent-encoded fragments. Predicates and
literal datatypes are absolute IRIs. Objects are named IRIs, typed literals or
depth-one RDF 1.2 triple terms whose object is atomic. Every owned reference,
including references inside triple terms, must name a subject, and the root must
exist. Quoted subjects can be owned or external named IRIs. Duplicate triples,
missing roots, dangling owned references and invalid term roles are errors.

### Term validation
<!-- raf:tested-by raf_rdf::test_crate::profile::absolute_iris_use_component_validation_without_normalizing_identity,raf_rdf::test_crate::profile::absolute_iri_and_literal_profile_refusals_keep_valid_neighbors,raf_rdf::test_crate::profile::both_readers_preserve_role_language_depth_and_ownership_refusals -->

Absolute IRIs are validated with the shared RFC 3987 parser, retaining their exact
lexical spelling. No URI normalization rewrites identity. The profile excludes
blank nodes, named graphs, quads, comments, language-tagged literals and recursive
triple terms. The language-only datatypes `rdf:langString` and `rdf:dirLangString`
are refused in this profile. Numeric lexical and range semantics
belong to the domain consumer. Native computed-scalar constructors emit canonical
integer and boolean text. Census retains the upper half of the u128 range with
native typed literals because the computed integer constructor accepts i128.

### Vocabulary ownership
<!-- raf:tested-by raf_workplan::coverage::report_projection_tests::emitted_application_iris_belong_to_the_documented_registry,cargo_raf_workplan::test_crate::registry::command_extension_registry_matches_the_documented_terms -->

The application vocabulary is `https://blackcatinformatics.ca/raf/report/1#`.
Standard structural terms are `rdf:type` and `rdf:reifies`; literal primitives use
the XML Schema namespace. Domain registries enumerate the terms they permit.

### Census vocabulary
<!-- raf:tested-by raf_census::test_crate::reports::canonical_reports_preserve_golden_output_documentation_and_roundtrip,raf_census::test_crate::reports::native_scalar_readers_preserve_canonical_report_refusals_in_both_formats,raf_census::test_crate::reports::every_report_reader_refuses_a_property_outside_its_vocabulary_by_name,raf_census::registered::tests::native_responses_preserve_order_multiplicity_and_evaluation_errors -->

Engine-owned Census report terms occupy the shared versioned namespace.
The inventories cover baseline, index, selected queries, debt, native Ledger
policy and registered response outcomes. Ordinary Census report readers require
report form 6. It admits the optional grouping-scope properties as
additions omitted at their default, under the version-bump rule of the
[normal-form decision](../architecture/normal-form.md#version-bump-rule); a reader that lacks a
property refuses a record stating it, by name. Each reader refuses a property
outside its vocabulary on a node of every class it admits. The nodes a ledger
job's `extension` reaches belong to the consumer: the Ledger reader passes them
unchanged to the consumer's validator, so they carry no engine vocabulary.

| Census class | Properties and object types |
|---|---|
| `Baseline` | `normalForm`, `reportForm` version integers; `minTokens` positive integer; `unitCount` nonnegative integer; optional grouping scope |
| `Index` | `normalForm`, `reportForm` integers; optional `referenceSource` links to source receipts; optional grouping scope |
| `JobQuery` | `normalForm`, `reportForm` integers; selected `jobId` string; exactly one `job` link to its complete job |
| `CountQuery` | `normalForm`, `reportForm` integers; selected `jobId` string; `copies` nonnegative integer |
| `FingerprintQuery` | `normalForm`, `reportForm` integers; selected `symbol` string; one or more `member` links to every matching physical unit |
| `ReferenceMatches` | `normalForm`, `reportForm` integers; optional `witness` links to committed Git reference witnesses; optional `matchRole` links to selected roles |
| `ReferenceProviders` | `normalForm`, `reportForm` integers; optional `provider` links, one for each selected reference package |
| `ReferenceProvider` | `referenceSource` link to its source receipt; `comparableUnits` nonnegative integer |
| `ReferenceMatchRole` | `jobId` string; `member` link to a witness endpoint; `matchClass` match-role IRI |
| `BodyGroup`, `ShimGroup` | `fingerprint` normal-form fingerprint IRI; `tokens` integer; `member` links to units |
| `Unit` | `symbol`, `file` strings; `line` positive integer; `startByte` nonnegative integer; index units also carry `package` string, `tokens` integer and `shipping` boolean; optional `body`, `shim` fingerprint IRIs; `holds` links to hexadecimal-table IRIs; optional `referenceSource` receipt link |
| `ReferenceSource` | `package`, `version`, `sourceKind`, `repository`, `selector`, `revision`, `manifest`, `checksum`, `observation` strings; identity is its native RDF snapshot |
| `ReferenceWitness` | `consumer` and `reference` unit links and their equal full `fingerprint` |
| `ReferenceConstant` | `value` integer greater than 65535; one or more `firstPartyMember` unit links to first-party units and one or more `referenceMember` unit links to reference units |
| `Job` | `jobId`, `homeSymbol` strings; `copies` integer; `match` links to units and to source items without a unit |
| `Match` | `matchClass` match-role IRI; standard RDF reifies links the quoted match of the job; `finding` links to one finding for each rule and line, present exactly for a source item |
| `SourceItem` | `symbol`, `file` strings; `line` positive integer; `startByte` nonnegative integer; the item or module without a unit that holds a match outside a body |
| `MatchFinding` | `ruleId` string; `line` positive integer in the file of its source item |
| `Home`, `Variant`, `Copy` | Enumerated match-role IRIs, with no owned properties |
| `SharedConstant` | `value` integer greater than 65535; `packageCount` integer at least two and no greater than the member count; `member` links to units |
| `DebtRecord` | `normalForm`, `reportForm` integers; optional grouping scope; repeated `ratchetedRule` strings naming the ratcheted patterns and rules, written only when there is one |
| `BodyDebt`, `ShimDebt` | Repeated `memberSymbol` strings; optional `multiplicity` links to counted members |
| `MemberMultiplicity` | `symbol` string; `copies` integer greater than one |
| `JobDebt` | `jobId` string; `copies` positive integer |
| `SiteDebt` | `file`, `ruleId` strings; `siteKey` string of 64 lowercase hexadecimal digits; `copies` positive integer; one row per counted site of a ratcheted rule, its rule named by `ratchetedRule` |
| Grouping scope | On a `Baseline`, `Index` or `DebtRecord` root: optional `excludeTestItems` boolean, written only as true; repeated `excludeDir` directory-name strings; both absent for the complete scope. Excluded items stay units and leave only body and shim grouping and its group debt; jobs, sanctions and detectors still see them, and a job copy inside an excluded file still counts |

| Census Ledger class | Properties and object types |
|---|---|
| `Ledger` | `normalForm`, `reportForm` version integers; optional `minTokens` positive integer and `maxFileBytes` nonnegative integer; optional `excludeTestItems` boolean, stated only as true; repeated `excludeDir` directory-name strings, which leave excluded units out of body and shim grouping only; repeated `root`, `reference` strings; `job`, `distinct`, `pattern`, `enumUsage` links to owned declarations and optional `numericBounds` link to one owned registry |
| `LedgerJob` | `jobId`, `summary`, `homeSymbol` strings; `enforced` boolean; repeated `entryPoint`, `forbiddenName`, `forbiddenFingerprint`, `forbiddenPattern`, `ratchetedRule`, `vectorPath` and `benchTarget` strings, one optional `specRef` string, and `forbiddenConstant` unsigned integer values; `variant`, `extension`, `preferredProvider` links to owned declarations |
| `Variant` | `symbol`, `file`, `detector`, `criterion`, `reason` strings; `anchor` documentation IRI |
| `Distinct` | Repeated `memberSymbol` strings; optional `multiplicity` links to counted members; `kind` string body or shim; `criterion`, `reason` strings; `anchor` documentation IRI |
| `MemberMultiplicity` | `symbol` string; `copies` integer greater than one |
| `NumericBounds` | `mode` string strict or ratcheted; repeated `bound` links to owned rows |
| `NumericBound` | `file`, `siteKey`, `classification` strings; sanctioned rows require a `reason` string and `anchor` documentation IRI |
| `EnumUsage` | `symbol` string; repeated `retainedVariant` links to owned rows |
| `EnumVariantRetention` | `variantName` and `reason` strings |
| `Pattern` | `patternId`, `summary` strings; exactly one matcher string: `call`, `path`, `macro`, `typePath`, `methodOn`, `literalRegex` or `tokens`; optional scope: repeated `targetKind`, `excludeTargetKind` strings (lib, bin, test, bench, example or buildScript), repeated `includePath`, `excludePath` workspace-relative path strings, `shippingOnly` stated only as boolean true; and optional `ratcheted`, stated only as boolean true |
| `PreferredProvider` | `package` string; repeated nonempty `entryPoint`, `consumer` strings |
| `Extension` | Consumer-owned content; no additional engine-owned properties |

The native Ledger table describes the validated graph retained by the Ledger
accessor, which dump-ledger serializes directly. Its complete closed shapes
and scalar bounds belong to the [Ledger contract](./census-ledger.md).
Ledger selectors are literals, with no additional enumerated object IRIs.
The root selects the domain shape: Variant is a structured sanction in a Ledger
and a match-role IRI in an Index.
<!-- raf:tested-by raf_census::test_crate::census_gate::ledger_core_nodes_refuse_unknown_missing_and_orphan_assertions_with_valid_neighbours,raf_census::test_crate::census_gate::written_receiver_method_selector_refuses_non_nominal_and_malformed_paths -->

| Registered Census class | Properties and object types |
|---|---|
| `RegisteredCheck` | `protocolVersion` fixed protocol IRI; `status` string; `findingCount` integer; `finding` links to owned findings; `errorMessage` string only for evaluation error |
| `CensusFinding` | `ordinal` nonnegative integer; `message` string |
| `RegisteredDebtWrite` | `protocolVersion` fixed protocol IRI; `status` string; `groupCount`, `jobCount` integers and optional positive `siteCount` integer only for a written response; `errorMessage` string only for publication error |

The inventories cover engine-emitted classes, properties and enumerated object
IRIs in the shared namespace, including references inside triple terms. Literal
datatypes in that namespace are checked too. Counts are nonnegative unless a row
states a stricter bound. Each inventory must equal the terms observed from actual
native serializers in both directions: an undocumented emission and a declared
term with no emission are failures. These tables inventory vocabulary and RDF
object types. Complete per-class cardinalities, scalar ranges and admitted
versions remain governed by the domain shape rules.

Query units carry the complete index-unit fields. Job queries retain every
match and named reifier; their copies equal the number of Copy roles. A count
query carries no unrelated nodes. Fingerprint members must have the selected
symbol, and a known unit may have neither optional fingerprint. Query readers
refuse unrelated result nodes. Layout conversion preserves every normalized
assertion except reportForm; owned snapshot names rebase while external IRIs
and literal audit pins remain unchanged.

Consumer extension IRIs retain their consumer-owned meaning. Inspecting a
declared ledger preserves its entire graph; it does not register arbitrary
caller-provided IRIs as built-in report vocabulary. The registered check and
debt protocol IRIs, status values and outcome shapes are defined by the
[Census command contract](./census-cli.md).

### Snapshot identity
<!-- raf:tested-by raf_rdf::test_crate::profile::ingestion_order_does_not_change_either_format_or_snapshot,raf_rdf::test_crate::profile::pinned_registry_expansions_remain_distinct_from_native_canonical_bytes,raf_census::test_crate::reports::report_form_five_conversion_checks_original_digest_and_literal_bytes -->

One fixed normalized spelling supplies identity: UTF-8 `VERSION "1.2"` followed
by LF, then one complete-predicate Turtle triple per line in the graph's derived
term order, each ending ` .` and LF. Owned nodes use `<>` or `<#fragment>`.
Terms use PurRDF's native canonical term output and `TermValue` ordering. Subject
and predicate keys use exact string ordering; object values use native `Ord`.
The current spelling escapes U+FFFE and U+FFFF in literals.
`Graph::from_purrdf4_text` verifies the original spelling and snapshot for
explicit historical conversion. Rendering the returned graph uses the current
spelling.
The snapshot BASE is `https://blackcatinformatics.ca/.well-known/genid/raf-report/`
followed by the full lowercase BLAKE3 digest of those normalized bytes. No BASE
line participates in the preimage. This is an unkeyed integrity check, not an
authentication claim, and relies on the cryptographic collision assumption.

### Admitted canonical rendering

`Graph::to_text_with_memory` renders an existing validated immutable graph
through separate caller-owned scratch and output accounts. Selection rows,
distinct native object copies, comparison and digest work, traversal scratch
and destination growth use those accounts. Failure returns typed storage,
lookup or invariant errors without exposing partial text. The caller retains
the output's surviving capacity grant until the returned string is destroyed.
Embedded Census text owners enforce that lifetime against their original run
account. Graph construction, parsing and profile validation remain outside
these renderer accounts. Ordinary serialization uses the same implementation
with resident allocation and identical canonical bytes.
<!-- raf:tested-by raf_census::embedded::debt::tests::descriptors_and_debt_tables_share_exact_grants_and_release_failed_projection_storage,raf_rdf::test_crate::profile::ingestion_order_does_not_change_either_format_or_snapshot,raf_census::test_crate::reports::canonical_reports_preserve_golden_output_documentation_and_roundtrip -->

`Graph::to_text_bounded` caps the emitted UTF-8 bytes of the requested
carrier. N-Triples feeds the normalized identity bytes directly to the
hasher and bounds the expanded output. Turtle includes the BASE directive
in the bound. An oversized report returns a typed limit error before any
text is returned to the caller.
<!-- raf:tested-by cargo_raf_census::test_crate::delivery::reference_options_select_a_pinned_commit_or_a_labelled_unpinned_directory -->

### Equivalent formats and owned names
<!-- raf:tested-by raf_rdf::test_crate::profile::ingestion_order_does_not_change_either_format_or_snapshot,raf_rdf::read::tests::ownership_normalization_checks_the_selected_root_boundary,raf_rdf::test_crate::profile::an_external_iri_sharing_a_snapshot_prefix_is_not_local -->

Canonical Turtle inserts exactly `BASE <snapshot>` and LF after the version
line. Canonical N-Triples has no directives and expands each owned root/fragment
with that same BASE. Both formats preserve the same absolute ground graph and
snapshot identity. Selection of output format never changes the preimage.
The root sorts before fragments; the N-Triples reader obtains its BASE from the
unique root subject. It normalizes only that exact absolute root and its nonempty
validated fragments, never an arbitrary textual prefix or another digest.
Construction maps local names through a private owner IRI and rejects caller
IRIs that alias that owner. Parsed names are normalized only against the selected
actual report owner; a longer external IRI sharing its prefix remains external.

### Exact canonical acceptance
<!-- raf:tested-by raf_rdf::test_crate::profile::exact_bytes_include_cr_final_lf_and_multibyte_diagnostic_neighbors,raf_rdf::test_crate::profile::both_readers_preserve_role_language_depth_and_ownership_refusals -->

Both readers validate the graph, recompute identity and compare exact selected
canonical bytes. Unsupported syntax, digest edits, reordered triples, alternate
escapes, whitespace changes, CRLF and a missing or extra final LF are errors.
Canonical spelling errors identify the first differing line including newline
bytes. Error display escapes untrusted control characters.

### Typed observations
<!-- raf:tested-by raf_workplan::test_crate::rdf_reports::findings_preserve_all_location_variants_and_refuse_unknown_kinds,raf_workplan::test_crate::rdf_reports::real_coverage_keeps_packages_gaps_exclusions_and_named_source_provenance,raf_workplan::test_crate::rdf_reports::unresolved_reexports_keep_declaration_observations_without_claiming_a_definition,raf_workplan::test_crate::rdf_reports::unreadable_public_surface_retains_its_structured_failure -->

Workplan's typed adapters preserve ordered result membership with named result
nodes and explicit zero-based ordinal values. Finding locations retain their
line, key or section; document locations omit all three. Item coverage retains
package totals, scope, gaps, exclusions, reasons and public-surface failures.
SourceLocation nodes reify the exact reported item-name assertion and name its
file and line. An unresolved re-export points to its declaration and written
target, not a resolved definition. These observations do not assert a source
content digest or test execution.
Human tables and command exit policy remain stated by their respective
capabilities; this profile owns their shared carrier and vocabulary.

### Static verification and documentation provenance
<!-- raf:tested-by cargo_raf_workplan::test_crate::registry::command_extension_registry_matches_the_documented_terms -->

A declared binding retains its capability, binding kind and source path. The
`valid` boolean states whether the static check has findings; it does not state
that a test, example or doctest ran. Authored evidence and assessment inputs
retain their stated digests and verdicts without gaining process observations.
Documentation-artifact provenance distinguishes imported data from explicitly
trusted CLI compilation. Both routes retain exact admitted artifact bytes and
paths; the report does not attest to a build script's behavior.

### Shared finding append
<!-- raf:tested-by cargo_raf_workplan::test_crate::registry::command_extension_registry_matches_the_documented_terms -->

Composite command results use the same finding projection through `finding_into`
on the shared `Builder`;
there is no second finding-field encoder. The caller supplies its owned subject,
membership and ordinal. A failed append requires discarding the partial builder.

### Workplan projection registry
<!-- raf:tested-by raf_workplan::coverage::report_projection_tests::emitted_application_iris_belong_to_the_documented_registry,raf_workplan::coverage::report_projection_tests::surface_failure_projection_preserves_optional_paths_and_direction -->

The semantic RDF view of `evidence claims` uses native general datasets and the
[semantic claim vocabulary](./workplan-evidence-claims.md#contract),
with stable document references and unasserted triple terms. It is not a snapshot
report and has no `EvidenceClaim` string-row projection. The snapshot ownership
and report forms of other commands remain unchanged.


The workplan projection registry below names application terms; every class has
one `rdf:type`. Required properties occur once unless stated otherwise. String
fields preserve their exact text, integer counts are nonnegative, and membership
ordinals preserve the order of the typed report. Source line values are positive.
`reportForm` is 1 for these
projections. Census's separate report profile and full closed shapes are stated
in [the normal-form architecture](../architecture/normal-form.md#reports).

| Class | Properties and object types |
|---|---|
| `Report` | `reportForm` integer, `command` string; `result` owned node zero or more; `direction` string for coverage only |
| `Finding` | `ordinal` integer, `kind`, `file`, `message`, `fix` strings; optional mutually exclusive `line` integer, `section` string or `key` string |
| `CoveragePackage` | `ordinal`, `items`, `coveredItems`, `tests`, `coveredTests` integers; `package` string, `inScope` boolean |
| `CoverageGap` | `ordinal`, `line` integers; `kind`, `package`, `path`, `item`, `file` strings; `inScope` boolean; `source` owned node |
| `CoverageExcluded` | All `CoverageGap` properties, then `exclusion`, `reason` strings |
| `CoverageError` | `ordinal` integer; `package`, `target`, `root`, `failure`, `message` strings; `inScope` boolean; optional `failurePath` string for carry-budget only |
| `SourceLocation` | `rdf:reifies` triple term; `file` string and `line` integer |

### Typed command registry
<!-- raf:tested-by cargo_raf_workplan::test_crate::registry::command_extension_registry_matches_the_documented_terms,cargo_raf_workplan::bin_crate::cargo_raf_workplan::result_graph::tests::actual_reach_budget_refusal_projects_a_lines_error_without_partial_rows -->

The command extension registry is `COMMAND_TERMS`, disjoint from `TERMS` above.
The following table uses shared properties from the first registry where their
class-specific meaning applies. Every result and ordered child has one `ordinal`
integer, including reference, range and declared-binding rows. Child
properties link to owned named nodes; repeated child links preserve sequence
through those ordinals. Optional scalar properties are absent. All counts are
nonnegative integers. Decimal measurements remain
exact string data. The command root remains the `Report` above, with
`reportForm` 1. These typed results do not introduce a generic object/array value
or a string containing another machine serialization.

A `Retirement` result carries its pinned base and ordered section and definition
recovery locations. Each location gives its original identity, blob path and
inclusive line numbers in that commit.

| Command class | Properties and object types |
|---|---|
| `Rewritten` | `path` string |
| `DocumentationBuilt` | `view`, `directory`, `entry` strings naming the selected view, owned version directory and actual explorer entry |
| `DocumentationArtifact` | `package`, `entry`, `sha256`, `provenance` strings naming the selected package, admitted existing artifact, exact content digest and source of the observation |
| `Completed` | `path` string naming the removed change record |
| `Preview` | `path`, `subject`, `text` strings |
| `State` | `state` string, `count` integer; `capability` ordered `Capability` nodes |
| `Capability` | `id`, `slug`, `title`, `path` strings; `gap` ordered `BindingGap` nodes; `openChange` ordered `ChangeReference` nodes |
| `BindingGap` | `list`, `message` strings; optional `binding` string |
| `ChangeReference` | `slug` string |
| `OpenChanges` | `count` integer; `change` ordered `OpenChange` nodes |
| `OpenChange` | `id`, `slug`, `path` strings; `capability` ordered `CapabilityReference` nodes |
| `CapabilityReference` | `id` string |
| `NewChange` | `slug`, `path`, `template` strings, `syncNeeded` boolean; `capability` ordered `CapabilityReference` nodes; `affects` ordered `SectionReference` nodes; `guidance` ordered `Guidance` nodes |
| `SectionReference` | `subject` string |
| `Guidance` | `capability`, `state`, `advice` strings |
| `Impact` | `change` string; `capability` ordered `CapabilityReference` nodes; `section` ordered `SectionReference` nodes; `binding` ordered `BindingResolution` nodes; `dependant` ordered `Dependant` nodes; `link` ordered `SectionLink` nodes |
| `SourceImpact` | `base` commit id and ordered `symbol` children of type `ChangedSymbol` |
| `Retirement` | `base` commit id and ordered `section` and `definition` children of types `RetiredSection` and `RetiredDefinition` |
| `RetiredSection` | `id` decision section reference, `path` blob path, inclusive `first` and `last` line integers |
| `RetiredDefinition` | `id` full source index path, `path` blob path, inclusive `first` and `last` line integers |
| `ChangedSymbol` | `path` and `change` strings, `public` and `unowned` booleans, ordered `binding` children of type `ImpactBinding` |
| `ImpactBinding` | `capability`, `list` and `path` strings, `atBase` boolean indicating historical declarations, ordered `section` children of type `SectionImpact` |
| `SectionImpact` | `subject` and `reason` strings, ordered `guarantee`, `test`, `example` and `assessment` children of types `GuaranteeReference`, `TestReference`, `ExampleReference` and `AssessmentReference` |
| `GuaranteeReference` | `id` and `reason` strings identifying the claim and how its binding selects it |
| `ExampleReference` | `path` string identifying the example binding |
| `AssessmentReference` | `id` string identifying the stored assessment |
| `BindingResolution` | `capability`, `list`, `path` strings, `resolves` boolean; optional `reason` string |
| `Dependant` | `capability`, `dependsOn` strings |
| `SectionLink` | `from`, `target` strings |
| `Obligation` | `kind`, `subject`, `section`, `path`, `evidence` strings; optional `line` positive integer |
| `Refused` | `failures` integer, `message` string describing static conditions |
| `Refusal` | `condition`, `source`, `message` strings, `repeated` boolean; optional `number` integer; optional `obligation` node of class `Obligation` |
| `StaticVerification` | `valid` boolean, `declaredBindings` nonnegative integer; optional `change` string; `binding` ordered `DeclaredBinding` nodes; `finding` ordered `Finding` nodes |
| `DeclaredBinding` | `capability`, `kind`, `path` strings |
| `Measure` | `name`, `decimal` strings |
| `Input` | `kind`, `name`, `digest` strings retaining authored assessment inputs |
| `EvidenceSupport` | `capability`, `evidence`, `path` strings, `listed` boolean; optional `verdict` string; `claim` ordered `ClaimReference` nodes |
| `ClaimReference` | `line` positive integer |
| `AssessmentContext` | `subject`, `record`, `recordPath`, `document`, `section` strings; `symbol` ordered `ContextSymbol` nodes; `evidence` ordered `ContextEvidence` nodes; `input` ordered `CurrentInput` nodes |
| `ContextSymbol` | `path` string, `named` boolean; optional `unresolved` string; `definition` ordered `Definition` nodes |
| `Definition` | `file`, `text` strings of an actual resolved definition |
| `ContextEvidence` | `id`, `path` strings; optional `verdict` string; `value`, `limit` ordered `Measure` nodes |
| `CurrentInput` | `kind`, `name` strings; exactly one of `digest` or `unresolved` string |
| `AssessmentRecorded` | `path`, `id`, `subject`, `verdict`, `by` strings, `replaced` boolean; `input` ordered `Input` nodes |
| `Assessment` | `id`, `path`, `subject`, `verdict`, `by` strings, `current` boolean; `moved` ordered `MovedInput` nodes |
| `MovedInput` | `kind`, `name`, `change`, `message` strings; `unresolved` string only when `change` is unresolved, retaining the underlying reason separately from the display message |
| `ReviewStatus` | `kind`, `state` strings; `scope` ordered `Selector` nodes; optional `review`, `revision`, `diffCommand` strings; `change` ordered `ReviewChange` nodes |
| `Selector` | `value` string |
| `ReviewChange` | `item`, `kind` strings |
| `ReviewCoverage` | `package`, `kind` strings; `total`, `reviewed`, `percentHundredths` nonnegative integers |
| `UnreviewedSelection` | `kind` string; optional `package` string; `item` ordered `UnreviewedItem` nodes |
| `UnreviewedItem` | `path` string |
| `ReviewRecorded` | `id`, `path` strings |
| `History` | `id`, `path` strings; `entry` ordered `HistoryEntry` nodes; `removed` ordered `RemovedBinding` nodes |
| `HistoryEntry` | `commit`, `date`, `subject` strings; `source` ordered `HistorySource` nodes; `path` ordered `FileReference` nodes |
| `HistorySource` | `kind` string; optional `binding` string for a symbol source |
| `FileReference` | `path` string |
| `RemovedBinding` | `binding`, `identifier`, `removal` strings; `directory` ordered `DirectoryReference` nodes; optional `commit`, `date`, `subject`, `lastResolved` strings for a found removal |
| `DirectoryReference` | `path` string |
| `ClaimCoverageReport` | `claim` ordered `ClaimCoverage` nodes |
| `ClaimCoverage` | `capability`, `section`, `claim` strings, `line` positive integer; `test` ordered `TestReference` nodes |
| `TestReference` | `path` string |
| `LinesReport` | `package` ordered `CrateLines` nodes; `module` ordered `ModuleLines` nodes; `orphan` ordered `UnitLines` nodes; `excepted` ordered `ExceptedLines` nodes; `error` ordered `LinesError` nodes |
| `CrateLines` | `package`, `ceiling` strings; `counted`, `covered`, `excepted`, `orphan`, `shippingCounted`, `testCounted`, `shippingOrphan`, `testOrphan`, `debt` integers; `ceilingRow` ordered `Ceiling` nodes |
| `Ceiling` | `of` string; exactly one of `lines` or `percent` exact decimal string |
| `ModuleLines` | `package`, `module` strings, `counted`, `orphan` integers |
| `UnitLines` | `package`, `module`, `item`, `unit`, `file` strings; `range` ordered `LineRange` nodes |
| `LineRange` | `first`, `last` inclusive positive line integers |
| `ExceptedLines` | All `UnitLines` properties, then `exception`, `reason` strings |
| `LinesError` | `message` string; a report with errors contains no partial package or line rows |
| `DebtWritten` | `path`, `change` strings, `findings`, `lines` integers |

Static verification retains declared paths and findings without creating
invocation rows, execution identifiers or timestamps. Stored evidence inputs
retain their authored digests; an assessment's unresolved input retains its
refusal instead of substituting a digest. Human rendering and command exits
are stated by the [command line](./workplan-cli.md).

Finding `kind` must be a member of `Finding::KINDS`. Gap `kind` is `public item`,
`unresolved re-export` or `test`. Surface `failure` is `budget`, `carry-budget`,
`unresolved` or `other`. The finding and item-coverage adapters use command values
`check` and `coverage`; typed command results preserve their actual command names. These enums
are domain text, not extensible ad-hoc application IRIs.

## Usage

Use `cargo raf-workplan --format json review show review:raf-rdf-design` for JSON-LD, or choose `turtle` or `nt` for the corresponding native carrier. The native RDF parser can recover each carrier into the same statement meaning.
<!-- raf:tested-by cargo_raf_workplan::test_crate::history::stored_reviews_report_item_changes_after_the_reviewed_commit_is_gone -->

Select `--format turtle` or `--format ntriples` for `docs build standalone` to
retain the selected view and published locations in a `DocumentationBuilt` row.
The directory and explorer entry are actual admitted filesystem paths, carried
as strings rather than reconstructed public URLs.
<!-- raf:tested-by cargo_raf_workplan::test_crate::rdf::standalone_publication_preserves_host_files_and_refuses_changed_owned_bytes,cargo_raf_workplan::test_crate::registry::command_extension_registry_matches_the_documented_terms -->

Use `verify` to inspect ordered declared bindings and static findings. Read
`DocumentationArtifact` provenance before interpreting supplied Cargo carriers;
`docs artifacts` reads existing files, while `docs build rustdoc --trust-docs`
explicitly authorizes selected-library documentation compilation and the
arbitrary side effects of build scripts and procedural macros.
<!-- raf:tested-by cargo_raf_workplan::test_crate::registry::command_extension_registry_matches_the_documented_terms -->


Use the Census query report API to select a job, exact copy count or physical
symbol occurrences from a validated native index. The selected result has its
own closed root class and shares the native carrier and snapshot machinery.
Use explicit carrier layout conversion for stored form-3 Census data; ordinary
current readers do not silently accept an earlier layout.

Select the domain inventory for the report's root class. Classes, properties and
enumerated object IRIs share the versioned report namespace; source symbols,
messages and other literal values remain data. Validate consumer extensions with
their registered owner rather than treating their IRIs as built-in declarations.

For dump-ledger, select the native Ledger inventory and inspect its validated
native graph. Consumer extension content remains under its registered owner;
native TOML import terms retain their provider-owned vocabulary.
<!-- raf:tested-by raf_census::test_crate::census_gate::ledger_core_nodes_refuse_unknown_missing_and_orphan_assertions_with_valid_neighbours -->

Walk a native subject's outgoing objects with `Node::objects`. For a quoted
object, use `Value::quoted` to inspect its subject, predicate and object while
retaining their original native identities.

Run `raf_rdf::example_crate::report` to serialize the same typed ground graph in either supported canonical format.

Build native `TermValue` values and insert `Triple` assertions into `Builder`,
which validates their profile roles. Call `finish` to obtain the immutable
`Graph`, then `to_text(Format::Turtle)` or `to_text(Format::NTriples)`.
`from_text` reads only that exact canonical profile. `reseal_text` checks the same
closed profile without comparing the stored BASE, and returns the canonical text
whose BASE names the digest of the content; it refuses syntax and profile errors
only. `snapshot` returns the shared content-addressed BASE. `dataset` borrows the authoritative native store;
`get`, `nodes`, `Node::values` and `Value` support borrowed domain validation.
`raf_workplan::report` projects actual typed findings and
item/test coverage. The bound `report` example builds typed values and provenance.

Use `Graph::to_text_with_memory` when the caller owns storage/work accounts.
Keep scratch separate from the output grant so both may charge one shared
aggregate while native term traversal writes the result. Keep the returned
string with its original output grant; release the grant after destroying the
string. `AdmittedGraph::write_with_memory` writes the same text to a destination and
keeps none of it. `WriteError` separates a refusal of the graph or an account from one of
the destination, and either can follow text that is already written. This operation starts from an already validated graph and does not
admit the graph's original construction or parsing.
<!-- raf:tested-by raf_census::embedded::debt::tests::descriptors_and_debt_tables_share_exact_grants_and_release_failed_projection_storage -->

## Examples

The embedded debt fixture keeps a descriptor table live while rendering three
literals with shared prefixes and escaped characters. A separate render-only
case keeps one result alive during a second operation. A budget that admits
one render refuses that overlap; dropping the held text permits
another render. Turtle and N-Triples preserve the same lifetime rule, while
the canonical report fixture retains the established bytes and identities.
<!-- raf:tested-by raf_census::embedded::debt::tests::descriptors_and_debt_tables_share_exact_grants_and_release_failed_projection_storage,raf_census::test_crate::reports::canonical_reports_preserve_golden_output_documentation_and_roundtrip -->

The consuming review fixture parses all three machine carriers and compares their full statement sets. Both accepted review identity spellings yield the same semantic selection. After source edits, typed report rows preserve the exact changed, added and removed paths.
<!-- raf:tested-by cargo_raf_workplan::test_crate::history::stored_reviews_report_item_changes_after_the_reviewed_commit_is_gone -->

Publishing `cap:api#workspace` into an existing site directory returns one
`DocumentationBuilt` result. Its `view` is `cap:api#workspace`; `directory` names
the owned version directory, and `entry` names its `workspace.html` explorer.
Both RDF carriers retain those values and the ordinary Report identity.
<!-- raf:tested-by cargo_raf_workplan::test_crate::rdf::standalone_publication_preserves_host_files_and_refuses_changed_owned_bytes,cargo_raf_workplan::test_crate::registry::command_extension_registry_matches_the_documented_terms -->

A clean static `verify` result represents `demo::test_crate::it::case` as a
`DeclaredBinding` with capability `cap:demo`, kind `tests` and that exact path.
The containing `StaticVerification` has `valid` set to true when the repository
has no static findings. The row contains no invocation or test-pass count.
<!-- raf:tested-by cargo_raf_workplan::test_crate::registry::command_extension_registry_matches_the_documented_terms -->

Importing an existing `doc/demo/index.html` for package `demo` returns a
`DocumentationArtifact` with its admitted path and exact SHA-256. Its provenance
is `imported artifact data; compiler execution is not verified`. The import
leaves source and artifact files unchanged and never executes the build script.
<!-- raf:tested-by cargo_raf_workplan::test_crate::registry::command_extension_registry_matches_the_documented_terms -->


JobQuery exposes every classified physical match of one configured job.
CountQuery exposes the job identity and exact copies, including zero.
FingerprintQuery links all physical sites sharing the requested symbol,
including sites without either optional hash. These results expose their own
classes and properties through the same exact vocabulary inventory checks.

A registered clean check emits a RegisteredCheck root with status clean and
findingCount zero. A report with findings adds owned CensusFinding nodes with
contiguous ordinals and messages; an evaluation error instead carries its cause.
A written debt response has both counts, while a failed publication has its
error message and no counts. These complete outcomes expose every protocol term.

The Census index example classifies a documented home, a configured variant and
an unsanctioned copy. Body and shim groups, a hexadecimal table, constants shared
by two packages, counted debt members and job debt expose the core inventory
without inventing another report representation.

The native Ledger cases retain source limits, entry selectors, forbidden names
and constants, fingerprint selectors, variants, counted distinct members, every
pattern matcher and preferred-provider declarations. Both carriers validate to
the same native graph before the shared term collector checks the inventory.
Removing an emitted declaration or adding a never-emitted declaration fails
beside the complete valid inventory.
<!-- raf:tested-by raf_census::test_crate::census_gate::ledger_core_nodes_refuse_unknown_missing_and_orphan_assertions_with_valid_neighbours -->

The native statement-layer fixture exposes one reifier triple term and its
annotation value through `Node::objects`, alongside exact property queries.
Duplicate physical assertions still refuse before that graph is accepted.
<!-- raf:tested-by raf_rdf::graph::tests::native_physical_statement_overlap_is_refused_without_losing_the_valid_statement -->

`cargo run -p raf-rdf --example report` emits canonical Turtle. Passing `nt` to
that example selects N-Triples over the identical graph, including a custom typed
literal, control and Unicode text, an integer, a boolean and a named reifier.
Census's baseline and index expose `to_turtle`, `from_turtle`, `to_ntriples` and
`from_ntriples` under the same ground profile and their own report shape.

## Constraints

- Reified source observations preserve their exact reported assertions. Static
  verification and imported artifact rows carry no runtime execution evidence.
  Stored command text remains authored data.
  <!-- raf:tested-by cargo_raf_workplan::test_crate::registry::command_extension_registry_matches_the_documented_terms -->

- Physical native statement and term-ID order is not canonical report order.
  Canonical output selects exact normalized subject/predicate keys and native
  object ordering across the complete ground assertion meaning.
  <!-- raf:tested-by raf_rdf::test_crate::profile::ingestion_order_does_not_change_either_format_or_snapshot,raf_rdf::graph::tests::native_physical_statement_overlap_is_refused_without_losing_the_valid_statement -->

- This is a closed canonical profile, not a general RDF parser. It accepts no
  arbitrary Turtle abbreviations, prefix declarations, blank nodes or quads.
  <!-- raf:tested-by raf_rdf::test_crate::profile::abbreviations_blank_nodes_and_quads_are_outside_the_closed_profile -->
- Accepted triple-term nesting has depth one.
  <!-- raf:tested-by raf_rdf::test_crate::profile::both_readers_preserve_role_language_depth_and_ownership_refusals -->
- Typed domain consumers must validate closed shapes, ranges and cross-field
  invariants; a caller-built generic graph has only ground-profile validation.
  <!-- raf:tested-by raf_rdf::test_crate::profile::ground_validation_does_not_apply_domain_shapes_or_datatype_value_spaces -->
- The ordinary read/write conveniences use resident allocation: they admit a
  64 KiB literal through native parsing and ground validation. Parsing precedes
  exact-profile rejection. Native parsing and resident output impose no RAF
  allocation or stack ceiling. The explicit rendering API accounts for its
  working storage and output; consumers retain responsibility for admitting
  graph construction and parsing. The semantic triple-term depth restriction
  is not a parser budget.
  <!-- raf:tested-by raf_rdf::test_crate::profile::caller_supplied_large_literals_are_validated_without_a_profile_byte_budget -->

## Explanation

### Native parsing and allocation boundary

PurRDF parses the input before closed profile validation; the profile does not
impose a parser allocation or stack budget. Native indexes and canonical sorting
also contribute to reader cost. Rendering sorts native row keys, hashes the normalized
rows as it produces them, and then produces them again under the resulting BASE. It keeps
no normalized text. Queries of an admitted graph read its frozen subject order and build no
native index. The explicit accounts cover working storage, native traversal
and output;
resident conveniences impose no allocation ceiling. This layer does not load
files or admit a filesystem load
budget; consumers enforce source/report input admission limits before supplying
text. The accepted depth of ground graphs is a semantic profile restriction,
not a bound on the parser or its temporary allocation.

Census and workplan need the same lexical, ownership and identity laws without a
dependency from one domain to the other. A small owned graph permits complete
validation and deterministic rendering while domain-specific indices retain
their own invariants. A fixed normalized Turtle spelling gives both serializers
one concrete preimage, avoiding circular hashes or format-dependent identities.
The design revisits depth one only when a concrete consumer needs nested
provenance, and revisits the ordered representation only with counted evidence
that its storage or comparison cost exceeds admitted workloads.

## Verification

The original-account fixture retains descriptor storage during rendering,
refuses work and storage exhaustion beside valid neighbors, and recovers
after failed construction. Its render-only cases keep an output live during
another operation and release that grant before retrying, in both canonical
formats. Existing profile and Census report cases retain exact canonical
bytes, identities and physical statement meaning.
<!-- raf:tested-by raf_census::embedded::debt::tests::descriptors_and_debt_tables_share_exact_grants_and_release_failed_projection_storage,raf_rdf::test_crate::profile::ingestion_order_does_not_change_either_format_or_snapshot,raf_census::test_crate::reports::canonical_reports_preserve_golden_output_documentation_and_roundtrip -->

The command completion cases retain the removed record path and static refusal
conditions in both native RDF carriers.
<!-- raf:tested-by cargo_raf_workplan::test_crate::registry::command_extension_registry_matches_the_documented_terms -->

The Census scalar-report case emits JobQuery, CountQuery and FingerprintQuery in
both canonical formats. The report inventory comparison includes
ReferenceMatches alongside complete Index and Baseline graphs. Each
selected-result reader enforces its closed domain shape.
<!-- raf:tested-by raf_census::test_crate::reports::native_scalar_readers_preserve_canonical_report_refusals_in_both_formats -->

A reader case gives the Ledger, Baseline, Index, DebtRecord, ReferenceMatches
and query readers, in both carriers, a record with one property outside the vocabulary, in the
census namespace and in a foreign one, on one node of each class the reader
admits. Every node of a class passes through the same validation, so the
parses grow with the classes and not with the size of a record. The classes
injected must equal the classes each reader admits: every report shape row
under each reader it applies to, by the rule the readers validate with, and
every class of the Ledger field table. Job and fingerprint queries of an index
with reference observations supply the units, jobs, matches, reference
sources and witnesses those queries carry, so a class without a fixture node
fails the case. The layout conversion of each report kind receives the
property on the root of a prior layout. Each refuses by the property's name,
and the same record without it reads. The same properties on the extension
root of a ledger job and on the consumer node it reaches are accepted and
reach the consumer through the extension graph.
<!-- raf:tested-by raf_census::test_crate::reports::every_report_reader_refuses_a_property_outside_its_vocabulary_by_name -->

The claim-view integration case uses native parsers for its semantic dataset;
the snapshot registry and its remaining golden carriers cover the other command
results without admitting semantic document subjects into snapshot ownership.

The existing core Ledger case validates complete policy graphs in both carriers
and compares their native graph terms with the Ledger inventory in both
directions. It preserves structured variants, counted memberships, every pattern
matcher and preferred-provider declarations without accepting arbitrary
consumer-owned terms into the shared vocabulary.
<!-- raf:tested-by raf_census::test_crate::census_gate::ledger_core_nodes_refuse_unknown_missing_and_orphan_assertions_with_valid_neighbours -->

Actual command cases retain static verification findings, declared bindings,
authored assessment inputs, document publication outcomes and existing artifact
provenance in both canonical formats. The command registry pins changed absolute
graphs through a separate exact native parser revision as well as canonical
bytes. The artifact-import case reads supplied carriers and checks that source
and artifact files remain unchanged, including a build script whose body must never execute.
Artifact paths are instantiated as native terms. Dated History templates retain
every row, source and removal field while commit identities come from the
fixture's actual signed Git history.
<!-- raf:tested-by cargo_raf_workplan::test_crate::registry::command_extension_registry_matches_the_documented_terms -->

The existing Census report and registered-response cases compare actual native
emissions with both documented inventories using native ordered tables and term
visitation. The core cases include all match roles, both group kinds, shared
constants, table references and counted debt; the protocol cases include clean,
findings, evaluation error, written and publication error outcomes. Removing an
emitted term from the document fixture and adding a never-emitted declaration
each refuse beside the complete matching inventories. No report wire format or
normal-form identity changes for this vocabulary check.

The bound profile tests cover both formats, canonical bytes, term roles, Unicode
and control escapes, IRI components, language-datatype refusals, duplicate and
dangling references, exact ownership boundaries and valid refusal neighbors.
Workplan integration tests project actual check and coverage results and verify
typed fields, exclusions, surface errors, result ordinals and named provenance.
RDF 1.2 expansions from a separately pinned revision of the PurRDF parser family
pin the emitted absolute graph; census
retains its separate semantic and normal-form golden checks.

<!-- raf:generated:verification-matrix -->
| Item | Kind | Section |
| --- | --- | --- |
| `cargo_raf_census::test_crate::delivery::reference_options_select_a_pinned_commit_or_a_labelled_unpinned_directory` | test | [Contract](#contract) |
| `cargo_raf_workplan::bin_crate::cargo_raf_workplan::result_graph::tests::actual_reach_budget_refusal_projects_a_lines_error_without_partial_rows` | test | [Contract](#contract) |
| `cargo_raf_workplan::test_crate::assess::moved_inputs_preserve_raw_unresolved_reasons_only_for_unresolved_changes` | test | [Verification](#verification) |
| `cargo_raf_workplan::test_crate::history::stored_reviews_report_item_changes_after_the_reviewed_commit_is_gone` | test | [Contract](#contract), [Usage](#usage), [Examples](#examples) |
| `cargo_raf_workplan::test_crate::rdf::standalone_publication_preserves_host_files_and_refuses_changed_owned_bytes` | test | [Usage](#usage), [Examples](#examples) |
| `cargo_raf_workplan::test_crate::registry::command_extension_registry_matches_the_documented_terms` | test | [Contract](#contract), [Usage](#usage), [Examples](#examples), [Constraints](#constraints) |
| `raf_census::embedded::debt::tests::descriptors_and_debt_tables_share_exact_grants_and_release_failed_projection_storage` | test | [Contract](#contract), [Usage](#usage), [Examples](#examples) |
| `raf_census::registered::tests::native_responses_preserve_order_multiplicity_and_evaluation_errors` | test | [Contract](#contract) |
| `raf_census::test_crate::census_gate::ledger_core_nodes_refuse_unknown_missing_and_orphan_assertions_with_valid_neighbours` | test | [Contract](#contract), [Usage](#usage), [Examples](#examples) |
| `raf_census::test_crate::census_gate::reusable_jobs_compose_into_the_native_ledger_without_overriding_policy` | test | [Contract](#contract) |
| `raf_census::test_crate::census_gate::written_receiver_method_selector_refuses_non_nominal_and_malformed_paths` | test | [Contract](#contract) |
| `raf_census::test_crate::reports::canonical_reports_preserve_golden_output_documentation_and_roundtrip` | test | [Contract](#contract), [Examples](#examples) |
| `raf_census::test_crate::reports::every_report_reader_refuses_a_property_outside_its_vocabulary_by_name` | test | [Contract](#contract) |
| `raf_census::test_crate::reports::native_scalar_readers_preserve_canonical_report_refusals_in_both_formats` | test | [Contract](#contract) |
| `raf_census::test_crate::reports::report_form_five_conversion_checks_original_digest_and_literal_bytes` | test | [Contract](#contract) |
| `raf_rdf::example_crate::report` | example target | [Usage](#usage) |
| `raf_rdf::graph::tests::native_physical_statement_overlap_is_refused_without_losing_the_valid_statement` | test | [Contract](#contract), [Examples](#examples), [Constraints](#constraints) |
| `raf_rdf::read::tests::ownership_normalization_checks_the_selected_root_boundary` | test | [Contract](#contract) |
| `raf_rdf::test_crate::profile::abbreviations_blank_nodes_and_quads_are_outside_the_closed_profile` | test | [Constraints](#constraints) |
| `raf_rdf::test_crate::profile::absolute_iri_and_literal_profile_refusals_keep_valid_neighbors` | test | [Contract](#contract) |
| `raf_rdf::test_crate::profile::absolute_iris_use_component_validation_without_normalizing_identity` | test | [Contract](#contract) |
| `raf_rdf::test_crate::profile::an_external_iri_sharing_a_snapshot_prefix_is_not_local` | test | [Contract](#contract) |
| `raf_rdf::test_crate::profile::both_readers_preserve_role_language_depth_and_ownership_refusals` | test | [Contract](#contract), [Constraints](#constraints) |
| `raf_rdf::test_crate::profile::both_readers_preserve_role_language_depth_and_ownership_refusals` | test | [Contract](#contract), [Constraints](#constraints) |
| `raf_rdf::test_crate::profile::caller_supplied_large_literals_are_validated_without_a_profile_byte_budget` | test | [Constraints](#constraints) |
| `raf_rdf::test_crate::profile::duplicate_native_membership_and_real_subject_queries_have_valid_neighbors` | test | [Contract](#contract) |
| `raf_rdf::test_crate::profile::exact_bytes_include_cr_final_lf_and_multibyte_diagnostic_neighbors` | test | [Contract](#contract) |
| `raf_rdf::test_crate::profile::ground_validation_does_not_apply_domain_shapes_or_datatype_value_spaces` | test | [Constraints](#constraints) |
| `raf_rdf::test_crate::profile::ingestion_order_does_not_change_either_format_or_snapshot` | test | [Contract](#contract), [Constraints](#constraints) |
| `raf_rdf::test_crate::profile::ingestion_order_does_not_change_either_format_or_snapshot` | test | [Contract](#contract), [Constraints](#constraints) |
| `raf_rdf::test_crate::profile::malformed_escapes_and_predicates_refuse_beside_canonical_neighbors` | test | [Verification](#verification) |
| `raf_rdf::test_crate::profile::parsed_statement_duplicates_and_repeated_source_bytes_refuse_with_valid_neighbors` | test | [Contract](#contract) |
| `raf_rdf::test_crate::profile::pinned_registry_expansions_remain_distinct_from_native_canonical_bytes` | test | [Contract](#contract) |
| `raf_rdf::test_crate::profile::roles_missing_roots_and_dangling_references_refuse_beside_valid_graphs` | test | [Contract](#contract) |
| `raf_rdf::test_crate::profile::roles_missing_roots_and_dangling_references_refuse_beside_valid_graphs` | test | [Contract](#contract) |
| `raf_workplan::coverage::report_projection_tests::emitted_application_iris_belong_to_the_documented_registry` | test | [Contract](#contract) |
| `raf_workplan::coverage::report_projection_tests::registry_collection_visits_quoted_atoms_and_both_datatype_positions` | test | [Verification](#verification) |
| `raf_workplan::coverage::report_projection_tests::surface_failure_projection_preserves_optional_paths_and_direction` | test | [Contract](#contract) |
| `raf_workplan::test_crate::rdf_reports::findings_preserve_all_location_variants_and_refuse_unknown_kinds` | test | [Contract](#contract) |
| `raf_workplan::test_crate::rdf_reports::real_coverage_keeps_packages_gaps_exclusions_and_named_source_provenance` | test | [Contract](#contract) |
| `raf_workplan::test_crate::rdf_reports::unreadable_public_surface_retains_its_structured_failure` | test | [Contract](#contract) |
| `raf_workplan::test_crate::rdf_reports::unresolved_reexports_keep_declaration_observations_without_claiming_a_definition` | test | [Contract](#contract) |
| `rust_agentic_foundations::test_crate::repo_gates::dependencies::rdf_dependency_refusal_covers_aliases_targets_workspace_and_every_dependency_class` | test | [Verification](#verification) |
| `rust_agentic_foundations::test_crate::repo_gates::dependencies::rdf_dependency_scan_refuses_malformed_manifests_instead_of_skipping_them` | test | [Verification](#verification) |
| `rust_agentic_foundations::test_crate::repo_gates::dependencies::rdf_first_party_manifests_have_no_json_result_dependency` | test | [Verification](#verification) |
<!-- raf:generated:end -->
