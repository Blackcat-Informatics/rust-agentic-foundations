<!-- SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca> -->
<!-- SPDX-License-Identifier: CC-BY-4.0 -->

# Changelog

All notable changes to RAF are recorded here. The workspace ships one version
across all crates. Until 1.0.0 a breaking change bumps the minor version.

## [Unreleased]

### Added

- `LoadOptions::max_module_paths` sets the module paths that one source load may record and the
  cost of finding the members of one workspace manifest. The default stays 262144.
- `CargoLintManifest::host_tool_setting` names a linker or a runner that is the whole content of
  a table below `host` in the Cargo configuration.

### Changed

- The production lint check refuses a `host.NAME` table that holds only a linker or a runner by
  the name of that setting, and says to move it to the `host` table.
- `raf-deps-snapshot.ttl` and the dependency report keep only the scheme, host and path of a URL.
  A snapshot that holds the user information, query or fragment of a URL is refused; refresh it.

## [0.13.0] - 2026-12-30

### Added

- `cargo raf-census lint-capture` verifies a generated Rust file. A package declares one file in
  `raf-lint-bindings.json` with its target, inputs and digest. The capture compares the build
  output with the declaration, and the production lint check compares the declaration with the
  receipt. `ProductionInputs::verify_bindings` and `ProductionInputs::clippy_args` serve a
  library caller.
- `Gate::max_item_bytes` and `--max-item-bytes` set the bytes of index records that
  one source load may charge. The default stays 536870912. `Gate::load_options` states the
  limits of a gate, and `ProductionInputs::read_with` takes explicit load limits.
- `cargo raf-census check --reference-providers FILE` and `GateReport::reference_providers`
  state the receipt and the number of comparable units of every selected reference
  package, including a package that only re-exports another and holds none.
- `raf_source::Workspace::called_macro` finds the definition that a macro call names, from the
  place that a `raf_source::MacroScope` gives, and states what the call adds to its scope as a
  `raf_source::MacroEffect`. `raf_source::macro_effect` states the effect of one definition.
- `raf_source::Workspace::import_excludes_macro` states whether a named import brings in no macro
  of that name. `Workspace::root_calls_only_implement` states whether the macro calls at a crate
  root add implementations only. `Reach::declaring_reach` gives the position of the reach that
  declares a module file.
- `LoadError::budget` gives the budget that stopped a load, and `LoadError::exhausted` states the
  refusal of a total that several loads share. `with_configured_limit` of `LoadError`,
  `CodeResolveError` and `ExportError` states the limit that the caller chose.
- `DeclaredConfiguration::with_unit_tests` declares the unit tests of a library to a locked
  source load.
- `CargoLintManifest::profile_rustflags` names the compiler flags of the `dev` profile.

### Changed

- `CargoLintManifest::production_config_override` returns the full key as an `Option<String>`
  in place of an `Option<&str>`.
- A refused detector call is `raf_census::Error::DetectorCall` with a `DetectorCallRefusal`, in
  place of `Error::Source`. These refusals are `Error::Reference`, in place of `Error::Options`: a
  pinned reference or a reference tree that cannot be loaded, a cached archive that matches its
  checksum but cannot be read as source, and an exhausted total that references share. A missing
  or mismatched archive stays `Error::Options`.
- A Git object above the item limit is a refusal of the `ItemBytes` budget, in place of
  `LoadErrorKind::GitIo`.
- The `max_file_bytes` of the ledger also limits the lock file, the archives and the production
  lint inputs of a check that seals registry packages. A ledger with a low limit can refuse a file
  that 0.12.0 read.
- The source index follows a module file that is declared in a block inside a type or a pattern,
  such as an array length or a match guard.
- The embedded census compares more code, so a report can hold more witnesses and a debt check
  can find clones that 0.12.0 did not prove. Names stay proved beside a statement macro that
  resolves to a standard expression macro, or to one visible workspace definition in which every
  arm has an accepted form. On one fixed PurRDF tree the unproved places fall from 723,926 to
  516,962 and the witnesses rise from 38,577 to 60,768. The normal form stays 1.
- The embedded census compares module files that are declared inside a function, constant,
  static, impl or trait body. A debt descriptor writes such a module without its byte offset.
- The exact requirement on `syn` is `=3.0.14`. Code that reads a raw string's value through `syn`,
  such as the source index and most detectors, see LF where the file has CRLF. The census reads the
  written carriage returns of a raw string for its stored site keys and its literal patterns, so
  existing debt records and pattern matches keep their meaning.
- The embedded census charges slightly more of its work limit for each native parse, because
  `syn` 3.0.14 tests more tokens in expressions and trait items. The default limit is unchanged.
- RAF requires the current thin-rust patch releases. `raf-source` depends on `gix` only on Unix
  and Windows.

### Fixed

- The production lint check refuses a `[target.TRIPLE.LINKS]` table and a `[host]` table with
  `rustflags` or a nested table in the Cargo configuration, and `rustflags` in the `dev`
  profile of the configuration or the root manifest. Each could turn the lints off behind a
  passing receipt. `lint-capture` refuses the environment variables that set the same flags.
- `cargo raf-census check` accepts a sealed registry package that is a development
  dependency of a package with only a library target.
- A check that seals many registry packages no longer spends its index budget on
  the parse trees that configuration filters or on the features that it compares. An otherwise
  empty consumer that selects no features fits 29 packages of the PurRDF family in the default
  limit.
- `cargo raf-census embedded debt shrink` finds a module path attribute in macro input before
  configuration filters the file.
- A Cargo Git dependency without a fragment resolves when its revision query names the full
  commit of the matching package.
- An import that renames `self` resolves to its containing module in the type name space.
- On a target without filesystem identities, such as WebAssembly, `raf-source` refuses disk and
  repository access with a specific reason. In-memory trees need neither.

## [0.12.0] - 2026-12-28

### Added

- `cargo raf-census deps` checks dependency declarations and hand-written
  implementations against replacement rules. Consumers can suggest a replacement,
  require it immediately or allow existing uses to decrease over time. Providers
  can publish `raf.ttl` with a crate or supply a local catalog.
- The dependency gate checks Cargo updates and Git revisions against a separately
  refreshed snapshot. RAF checks the snapshot age in CI and runs the gate after
  each commit.
- `cargo raf-census discovery-skills` finds bundled skills and optimization
  guides in direct dependencies and ranks them by file and task. On Linux,
  `--sync` installs the discovery skill and the crate skills a repository approves.
  Census ships `raf-enable` to help authors prepare a crate for discovery.
- The release workflow attests each package and checks its digest before upload.
  The contribution guide explains how to verify an archive against the release commit.

### Changed

- Census streams normal forms into fingerprints. Workplan batches reference
  scans and avoids intermediate allocations when computing digests.

## [0.11.0] - 2026-12-28

### Added

- `cargo raf-workplan check --timings` prints the time of each part of the check.
  `raf_workplan::Gate::try_check_observed` tells a caller of each `CheckPart` as it ends.
- `raf_source::Workspace::reach_walk` gives a `ReachWalk`, which takes the roots of one
  reachability walk in several steps.
- `raf_source::ReachWalk::paths` gives each path that the own tokens of a reached node write, as
  a `raf_source::WrittenPath`.
- `cargo raf-census embedded` accepts an option for each analysis limit, for `report`, `check`
  and `debt`: `--max-work`, `--max-memory` and one for each count limit. A refusal names the
  option that raises its limit.
- `cargo raf-census embedded --implementations-only-macro PATH[=HELPER,...]` declares that a
  derive or attribute macro adds implementations only, so a module that uses it keeps its names
  proved and a function that it marks is compared.
  `raf_census::embedded::Options::implementations_only_macros` does the same for a library
  caller. The report and the debt record state the declarations.
- `raf_source::Workspace::imported_value` states what a named import brings into the value name
  space. The embedded report uses it to prove a pattern that has an imported name.
- `raf_source::Workspace::name_is_unclaimed` states whether a path in a module that starts at a
  name such as `core` can only start at a crate or a tool that the toolchain supplies.
- `raf_source::PreparedSource::native_group_bound` bounds the native groups of a text
  before it is lexed.
- The embedded report states the names and code whose meaning the source does not prove, as a count
  for each function and for each reason. `raf_census::embedded::Run::unproved_places` gives
  the total, and the command writes it to its diagnostics.
- The embedded report states the configuration that decides `cfg`, `cfg_attr` and `test`, and
  each file, item and part of a function that the configuration leaves out.
  `Run::configuration` and `Run::left_out` give the configuration and the number of places.
- The root of the embedded report states in `assumption` what the loaded source cannot show: no
  dependency outside it has a library named `core`, `std` or `rustfmt`.
- `raf_source::cfg_selected` and `raf_source::cfg_attr_selected` decide written predicates
  under a `DeclaredCfg`, and `Reach::declaration` names the `mod` declaration of a reach.
- `raf_rdf::AdmittedGraph::write_with_memory` writes canonical text to a destination row by
  row and keeps none of it. `raf_rdf::WriteError` separates its two causes.
- The `index` and `job` reports state a match that lies outside every function body. It names a
  `SourceItem` and has a `MatchFinding` for each rule and line. `raf_census::JobMatch::findings`
  gives the same to a library caller. The report form stays 6, and a report without such a match
  keeps its bytes.
- `cargo raf-census embedded debt create` and `debt shrink` state how many places the run left
  out or could not prove, as `report` and `check` do.

### Changed

- RAF takes BLAKE3, Git SHA-1, Workplan SHA-256, fixed hashing, FNV, integer mixing, field
  framing, gzip and test support from thin-rust. Existing BLAKE3 digests and
  report encodings keep their bytes.

- The minimum supported Rust version is 1.101.0.
- The exact requirements are `syn` `=3.0.12`, `proc-macro2` `=1.0.113` and `gix` `=0.91.0`, and
  every other dependency is at the newest release that the crates which use it allow. A consumer
  must align its own requirements.
- A `const` block is read as a generic argument, as in `call::<const { N + 1 }>()`, as an associated
  argument and as the default of a const parameter. A source with one of these was refused before.
- `raf-census` and `cargo-raf-census` require `capnp` 0.28.8 or a newer 0.28 release in place of
  exactly 0.28.1. A workspace can take a correction of `capnp` without a RAF release.
- A name or a keyword directly before a `#`, a `"` or a `'`, as in `name"text"` and `extern"C"`, is
  refused in a source of every edition, and so is a lifetime directly before a `"`, as in
  `'a"text"`. Rust reserves the first form from edition 2021 only and reads the second. A space
  separates the tokens. Literals with a prefix, such as `b"text"`, and raw identifiers are read as
  before.
- `k#name` is read as one identifier with that text, and a lifetime that starts with `k#` is refused.
- `thin-rust-hex` writes and reads all hexadecimal text in place of `purrdf-hash`. The text and the
  accepted and refused inputs are the same.
- The locked Census check accepts a `no_std` crate as a preferred provider.
- `raf_census::embedded::Options` is no longer `Copy`.
- `raf_census::embedded::Evidence::write` replaces `Evidence::to_text`. The embedded report is
  written as it is produced, and neither its text nor an imported report has a byte limit.
  When the command refuses during the writing, standard output holds an incomplete text. The
  path of `--out` gets the report only when it is complete. Every report command writes to a
  file beside the destination first and needs a file system with hard links.
- The embedded analysis finds the same witnesses with less work. The complete report of this
  repository needs about 14.2 billion units and 467 MB; it did not finish before. An alignment
  that is too small or too uniform to hold a witness is no longer a candidate. The default
  count limits are 1,000,000 postings and 10,000,000 seed pairs in place of 250,000 and
  1,000,000.
- An imported embedded report with two alignments at one offset that share atoms is refused.
- `cargo raf-census embedded debt shrink` keeps the allowance of a pair that it does not find
  while code that is not compared can hold one of its functions. `embedded check` accepts such an allowance
  and states the number. `raf_census::embedded::Comparison` is a structure with the numbers
  `removed` and `held`, and the observer of `raf_census::embedded::write_debt` receives the run.
- The embedded report has form two. A report of form one is refused; write it again.
- The embedded analysis accepts `cfg`, `cfg_attr` and `#[test]` in place of refusing the
  workspace. One declared configuration decides them. Code with an unknown attribute is
  not compared, and neither is code that uses a name which the attribute can declare in its
  module. An unknown attribute on a module or a file still refuses the report. An unknown
  derive leaves open the names of its own module only.
- A `raf:methodOn` pattern also finds calls through references, on `self`, on named and tuple
  fields, and on a local initialized by a call whose signature writes its return type. A
  ledger with such a pattern can report calls that it did not report before. Each `self`
  parameter now spends the shared matching grant as an annotated parameter does.
- An embedded-clone parse charges all of its native parser work to the analysis work
  grant before the parser runs: token tests, re-scans, recovered errors, spelling
  reads and copies, syntax construction and buffer drops as well as the token buffer.
  A file whose parse exceeds the grant is refused at that file. The default limit is
  unchanged.
- The embedded analysis charges the work that it does before each parse. The native
  node bound counts each kind of token in place of three nodes for every guard unit, a
  literal is charged for its position and its kind, and span registrations are charged
  for numeric literals only. A module's parent files are parsed once in a run, not again
  for each file below them. Admission of this repository falls from 5.30 to 1.94 billion
  units.

- Syntax in a function that the embedded analysis does not model, such as a const closure, a
  yield expression or an unknown attribute on a parameter, leaves the body of that function
  unproved. So does a condition on a parameter that cannot be parsed. A documentation comment in
  the compared code of a body is one unproved place, and a function in a module inside the value
  of a constant is listed as unproved. None of these refuses the report any longer.
- The embedded analysis no longer refuses a workspace for a name with an open meaning, such
  as a name below a glob import or beside an unexpanded macro. It compares no region that
  holds the name.
- The embedded analysis reserves the storage of the native lexer and of the parser input
  from the scanned nodes and groups of a file, not from its length. The largest file of
  this repository needs 357 MB in place of 753 MB.
- `cargo raf-workplan check` does less than half of its former work. The line coverage continues
  one walk of the bound items and takes the paths that an item writes from that walk. It parses
  only a file that can hold a module-level unit, and the sections that a binding substantiates are
  read once for each document. On Linux the gate parses source files on four workers, and the
  walk reads up to four files at once.

### Fixed

- The parser bounds read `r#match` as a name. The block in `if r#match(x) { a | b }` was counted as the
  arms of a `match`, so a long chain of `|` in it reached the native parser without a refusal.
- `raf_source::Workspace::par_load` reads files ahead for the whole load. A module path that
  names no file and the roots of later targets no longer hold every worker slot.
- The reachability walk and the line coverage read a path that starts with `::` after a keyword, a
  lifetime, an arrow or a generic parameter list, as `return ::demo::made()`, `-> ::demo::T` and
  `impl<T> ::demo::Tr for S`. An item that only such a path names is no longer orphan.
- The line coverage takes the names of generated items from the paths that the source index reads.
  `*const Made`, `&raw const MADE`, `&'static Made`, `where Made: Tr` and `super::super::made` now
  cover the invocation that generates the item. The name that a `macro_rules!` inside a function
  declares, a doc comment, a lifetime, a metavariable such as `$name`, a
  path that goes on from one, such as `$t::made`, and a name before a `:` with no space after it,
  such as `made:&u8`, no longer do, so an invocation that only one of these covered is reported as
  orphan. A path is looked up whole, also after `&'static`, `*const` and `let`, so
  `*const limits::Made` covers no invocation when that item exists. The keywords are those of the
  edition of the target. In edition 2015, `Self::made` and `<T>::made` also count where the crate
  root has an item `made`.
- The line coverage reads a source that several targets share once for each reached copy, in the
  module of that copy. A path that names an item in one target and a generated item in another
  covers the invocation only from the target that generates the item.
- The line coverage reads the pattern of a `let` as a whole. `Made` in `let Made(x)`,
  `let Made { x }` and `if let Made | Other` now covers the invocation that generates it. The name
  that `let mut made` or `let ref made` binds no longer does.
- The source index gives a target the edition of its own `edition` key, and takes an inherited
  value from the workspace that `package.workspace` names. `raf_source::Target::edition` holds
  the key.
- The source index reads the dependency tables `dev_dependencies` and `build_dependencies`, the
  older spelling that Cargo accepts.
- A pinned or locked Git commit with a symbolic link outside its packages loads. The link is
  classified inside the commit as a checkout classifies it; reading through a link still refuses.
- A refusal while an embedded report or debt record is written or read names the exhausted
  limit and how to raise it, once.
- The guard scan of a source file ends a quoted literal after its suffix and lexes the name
  of a lifetime again after its quote, as the native lexer does. A text such as
  `"a"r#"b"` no longer hides the tokens after it from the delimiter and recursion limits.
- A type or path pattern accepts `Self` inside a struct, enum or union declaration. Such a
  declaration no longer makes the gate refuse the path.
- `cargo raf-workplan check` and `coverage lines` complete on a workspace of more than 3,000 source files under
  the default limits. The walk of the bound items no longer counts memory that a finished query has
  released, no longer keeps lexical scopes that no formatting call needs, and stores offsets into
  a file in 32 bits. What one item or block leads to is charged to `max_glob_bytes` while the walk
  holds it, so `Workspace::reachable` can refuse on that limit.
- `cargo raf-census reseal --in-place` applies the ledger size limit to the read before the
  rename. When a refused replacement cannot remove its staged file, the error states both
  the refusal and the file that stays behind.
- A debt, documentation or change-record publication releases its directory lock explicitly.
  A process that is just starting and holds a copy of the descriptor no longer makes the next
  publication refuse.
- `raf-workplan` reports a recorded debt row as paid only when its rule judged the subject. A
  file that hides a capability, a coverage record that does not load or is missing beside a
  capability, and a binding that does not resolve no longer mark the rows that they hide as
  `debt-resolved`.

## [0.10.1] - 2026-12-23

### Fixed

- Embedded Census accepts unshadowed built-in derives and inert attributes
  such as `#[unsafe(no_mangle)]`. A single unconditional module import keeps
  its name in value expressions. Ambiguous patterns and unknown expansions
  still refuse, and an unsupported item attribute reports its byte position.
- The repository dispatch test isolates its fixtures and the gate omits the
  benchmark build.

## [0.10.0] - 2026-12-02

### Added

- `cargo raf-census reseal` re-seals a form 6 ledger after its rows were edited, to stdout, `--out` or `--in-place`.
- `raf_census::Ledger::reseal_turtle` re-seals the Turtle text of an edited form 6 ledger.
- `raf_rdf::Graph::reseal_text` re-seals an edited report: it checks the closed profile without
  comparing the snapshot BASE and returns canonical text whose BASE names the digest of its content.
- `raf_rdf::Node::name` returns the local name of a node's subject.

### Fixed

- `raf-source` compiles for Apple targets. A device number is converted with a checked conversion, and the speculative walk is compiled only where a parallel parser exists. `make cross-check` gates the Apple compile.
- `PinnedGitTree::list` visits only each directory's contiguous child range. Listing a real pinned tree no longer exceeds the work bound through repeated scans of every entry.
- A `tokens` pattern has its own matching allowance. Each admitted file is normalized within a fresh copy of the configured matching grant, and a file larger than the grant is refused with the rules that admitted it.
- `cargo raf-workplan assess` against an existing record keeps every line it does
  not own, including the SPDX header, comments, tags and line endings. Version 0.9.0
  dropped the SPDX lines.
- A renewal given the copyright and licence options replaces only the first copyright
  and licence lines and keeps any other header line.
- A renewal is refused, with nothing written, when a line it keeps carries a finding
  of the reference scan. Version 0.9.0 dropped such a line and the renewal succeeded.
- A header line is recognised with any run of spaces around its comment marker, key
  and value, in a renewal and in the debt record.

- The workspace builds and tests on macOS. `cargo raf-census lint-capture` refuses
  there with an error that names the command and the platform, and the
  `parallel_cost` example refuses off Linux. Publication writes refuse on macOS with
  a named error, as before; the tests whose subject is such a write are reported as
  ignored there.
- `make merge-gate` resolves `..` components and symbolic links in the Cargo target
  directory before refusing one inside the checkout, without GNU `realpath`.

### Changed

- A renewal no longer keeps a `timestamp` line; the writer sets none.
- An embedded-clone parse charges the syn token buffer construction and one cursor
  pass to the analysis work grant before the parser runs, so a file whose parse
  exceeds the grant is refused at that file. Other native parser work is not
  charged.

## [0.9.0] - 2026-11-27

### Added

- `raf-workplan` adds the read-only `cargo raf-workplan docs current-design` view and `Workplan::current_design()`, which render the current Architecture decisions.
- `raf-workplan` verifies the retirement of superseded decisions, and refuses opaque macros in retirement source.
- `raf-census` reports public visibility demand by target.
- `raf-source` preserves proven standard `Type` re-exports, and resolves standard `Type` candidates on shipping routes.

### Changed

- `raf-okf` runs the member checks of capability identifier lists, `review_required` and a non-empty `changes` list through native SHACL shapes. The same lists are refused as before.
- `raf-census` matches a tokens pattern only in the files its scope admits. Before, every source file was normalized and scanned, so a path-scoped rule could exhaust the shared matching grant from code it could never report. Reported findings are unchanged; the same work now costs less grant. Running out of the grant names the file and the admitting rule, and lists the unfinished admitted files.
- `raf-census` attributes a top-level detector hit in an out-of-line module file to the one module that declares the file. 0.8.1 refused such a hit with `detector hit requires one physical source item`; 0.9.0 reports it. A file that two declaring locations own is still refused, and that refusal now names the file, the line and the remedy.
- `raf-census` prescan charges its delimiter stacks, in both layouts, to the census memory grant, and refunds the temporary grant before source preparation returns. A run at the edge of its limit can be refused. The positioned delimiter refusal and the resource refusal are unchanged.
- `raf-source` classifies an item under `#[cfg_attr(A, cfg(B))]` as test-only only when the guard provably excludes it from non-test builds. 0.8.1 classified it as test-only whenever `A` and `B` together implied test. For example, `#[cfg_attr(test, cfg(test))] use core::marker::PhantomData;` is test-only in 0.8.1 and a shipping item in 0.9.0, because the `test` predicate does not apply in a non-test build. Such items are shipping items for the shipping-only census rules and Workplan test roles, so unchanged source can yield new census findings, copies or debt.
- `raf-source` `exported_items` can return the new `ExportError::AmbiguousStandardType`.

### Fixed

- `raf-workplan` reads the `items` list that mdBook 0.5 sends. Before, every mdBook build was refused. Explorer pages stay free of remote resources.

## Earlier versions

- RAF uses PurRDF 5. Census report form 6 adopts its literal spelling.
  `cargo raf-census migrate --report-form` converts forms 3 through 5 after
  verifying the original bytes and snapshot digest.

- **Breaking, 0.8.0:** The RAF command packages and executables are `cargo-raf-census` and
  `cargo-raf-workplan`. Invoke them as `cargo raf-census` and
  `cargo raf-workplan`. Both ship with the RAF libraries at version 0.8.0.
- The document-contract tests run in the private `raf-docs-contract` package,
  with a separate hosted test job and no Census dependencies.

- **Breaking, 0.2.0:** RAF analysis libraries launch no processes. Native
  read-only Git replaces subprocesses; verification and completion judge static
  source and document contracts. Consumer tests, examples, doctests and arbitrary
  commands are never executed. Documentation compilation is confined to a private
  CLI operation requiring invocation-scoped `--trust-docs`; this explicitly accepts
  arbitrary build-script and procedural-macro effects. Imported artifacts remain
  data and do not authenticate compiler execution. Explicit owned data writes remain.
  Native history refuses invalid UTF-8 and unsupported commit-message encodings
  instead of replacing undecodable subject bytes. UTC dates use `+00:00` rather
  than `Z` in report output.

- **Self-Census:** the repository gate runs the locked check and enforces a `purrdf.*` preferred-provider job for the BLAKE3 digest and its hexadecimal text, with no exclusion and no debt. The registry sources are sealed from archives authenticated by the lock checksums; a missing archive or a mismatch refuses. Test helpers shared by several packages moved into the unpublished `raf-fixtures` crate.

- **`raf-workplan`:** line coverage recognizes direct compiler allocator
  registrations in participating target contexts, preserving test-only roles and
  refusing malformed or unindexed registrations without partial totals.
- **`raf-okf` tests:** native allocation windows measure synchronous parse peaks,
  preserving the numerical refusal/heading bounds and hard 1 GiB process ceiling.
- **`raf-okf`:** shared quoted-escape values use the native lexical library,
  preserving the six-member profile, NUL extension and refusal positions.
- **`raf-workplan`:** unresolved re-export origins use the source resolver's
  edition and import context, including crate-root bare paths in Rust 2015.
- **Test fixtures:** native PurRDF helpers validate child-output UTF-8 and build
  balanced Rust inputs while retaining fixture-specific process and grammar rules.
- **`raf-workplan`:** generated-name line coverage roots nested lexical macro
  definitions in their own module in edition 2015 as well as newer editions.
- **`raf-source`:** `same_source` returns no source group for whole-file crate
  roots, including a root whose byte-zero key also names the first written item.
  Ordinary written-item groups retain their reached copies.
- **`raf-okf`, `raf-workplan` and `raf-census`:** record hex and integer checks,
  Git and execution-result counts, scalar float quoting and hexadecimal table
  recognition use native PurRDF readers and encoders while preserving their
  closed RAF subsets. Overflowing Git numeric patch components are refused
  rather than silently replaced by zero.
- **Repository checks and examples:** native digest, hexadecimal and numeric
  readers replace copied gate hashing and example/test scalar parsing. Census
  decimal and hexadecimal literal values use native readers without changing
  normal-form bytes. Terminal formatting uses the native bidirectional-control
  predicate alongside RAF's control-character and line-formatting policy.
- **`raf-okf` and `raf-workplan`:** RFC timestamp/date reading and Gregorian
  normalization use native PurRDF operations with RAF’s closed lexical subsets
  and field diagnostics. Git author dates explicitly refuse leap-second text
  outside `%aI` output; ordinary seconds and numeric offsets remain supported.
- **`raf-okf`:** `Number::exact` borrows its retained native exact Decimal for
  callers performing arithmetic; line-ceiling products reuse that value.

- **`raf-rdf`:** a closed ground RDF 1.2 profile with validated IRI terms,
  depth-one triple terms, canonical Turtle and N-Triples, and one full BLAKE3
  snapshot identity shared by both formats. Typed workplan finding and item/test
  coverage projections retain result ordinals, source provenance and domain fields.
- **`raf-census`:** breaking report layout 2 uses the versioned shared vocabulary
  and exposes `to_ntriples` and `from_ntriples` beside the Turtle methods. Shared
  ground-profile errors replace syntax-specific report errors; closed census
  shape validation and normal-form fingerprint bytes are unchanged.

- **`raf-workplan`:** the complete [workplan policy](docs/capabilities/workplan-strict.md)
  is the sole policy of ordinary checks and lifecycle commands. Every delivered capability is checked for
  `strict-example-missing`, `strict-matrix-missing`, `strict-section-thin` (a section
  with fewer than `strict::MIN_SECTION_WORDS`, 20, words of prose),
  `strict-usage-unbound` and `strict-limitations-missing`, and the two-way coverage
  gaps of every package outside `scope` that a binding reaches. Breaking:
  policy selectors and floors are removed. Coverage records reject the former
  `strictness` key, and the command line rejects the former `--strict` flag.
- **`cargo-raf-workplan`:** every command uses typed domain results for canonical
  Turtle 1.2 and N-Triples 1.2 output. JSON output is removed and its former flag
  is refused. Diagnostic write and flush failures propagate as output errors.
- **`raf-okf`:** the tested-by marker `<!-- raf:tested-by <path>[,<path>...] -->`
  is a third marker family beside the generated and the claim markers:
  `Body::tested_by` returns each as a `TestedBy` with its paths, line, section and
  the statement it maps (the paragraph or list item above it, a heading above it, or
  the statement of the claim marker above it). A malformed one is
  `ErrorKind::MalformedTestedBy`, one with no statement above it or directly before a
  claim marker is `ErrorKind::UnattachedTestedBy`, and one outside a Capability is
  `Rule::TestedByOutsideCapability`. Breaking: `ErrorKind`, `ErrorTag` and
  `ErrorKind::ALL` gain two variants, and `Rule`, `RuleTag` and `Rule::ALL` one.
- **`raf-workplan`:** claim coverage of the complete policy. The claims of a delivered
  capability are the clauses of its Contract, cut at a paragraph that opens with a
  bold lead or at a `###` or `####` heading, with the text before the first one as
  the opening, and each top-level list item, paragraph and table of its
  Constraints. A tested-by marker covers the clause that holds it or the
  Constraints unit its statement starts in. `check` reports
  `strict-claim-uncovered` for each claim no marker covers and
  `strict-claim-unit-collapsed` for a Contract of more than 20 words with no clause
  start; a marker entry that is no path of the capability's
  `tests` or `examples` bindings is `claim-test-unbound`. A path a marker names
  substantiates the marker's section in the verification matrix, as a code span
  does, and the graph holds a `TestedByEdge` for it (`Graph::tested_by`).
  `Workplan::claims_report` lists every claim with its key, line and tests
  (`strict::ClaimsReport`), rendered as a human table or a typed RDF graph.
  Breaking: `EdgeKind` and `Edge` gain a variant, and
  `EdgeKind::ALL` has eleven entries.
- **`cargo-raf-workplan`:** `coverage claims [--capability cap:<slug>]` prints the claims
  report as a table or typed RDF, and exits 1 when a claim of
  a delivered capability names no test, 0 when every claim names one, and 2 when
  `--capability` names no loaded capability.
- **`raf-okf`:** a change item takes the optional key `reason`, a non-empty line of
  text in `ChangeItem::reason`, beside any outcome or none; an empty one, or one
  that is not text, is the rule `Rule::ItemReasonEmpty`, which the workplan
  reports as `okf-item-reason-empty`, and the placeholder rule reads it. The fix of
  `okf-item-unknown-key` names `claim`, `outcome` and `reason`. Breaking:
  `ChangeItem` gains a field, and `Rule`, `RuleTag` and `Rule::ALL` gain a variant.
- **`raf-workplan`:** the change lifecycle uses the complete policy. The obligation
  `outcome-without-reason` is owed at a `dropped` or `moved` item with no `reason`,
  and condition 2 of `change complete` refuses on it, counted in the headline as an
  item without a reason. The obligation `contract-effect-understated` is owed on a
  change that says `contract_effect: none` while a bound public item, an item of the
  public surface or a trait impl member of an exported type that a `code` binding
  covers, is touched. Each item is compared with the item of the same path, kind
  and impl header in a source index loaded at the merge base, as a token stream,
  doc comments included and whitespace and plain comments left out; an item whose
  tokens differ, that is new, removed or off the public surface now, and a
  re-export path that names another item are touched (`obligation::Touch`). The
  index at the merge base is read from one `git ls-tree -r -z --full-tree` and one
  `git cat-file blob` for each file it loads, once for both judgements of
  `change complete`. `contract_effect: none` leaves out
  `section-untouched` for the Contract alone, so an untouched Usage or Examples in
  `affects` is owed. Breaking: `ObligationKind` has fifteen kinds,
  `Needed` gains the variants `Reason` and `StatedEffect`
  (with `obligation::Touched` and `obligation::Touch`), `LifecycleError` gains
  `Surface`, and `Invocation` gains `git_tree`.
- **`raf-source`:** `Workspace::resolve_from` and `resolve_from_in` read from a
  module of any target, named by its crate path (`<pkg>::test_crate::<t>`,
  `::bench_crate::`, `::example_crate::`, `::bin_crate::`, `::build_script` and the
  modules below each), where a module of the library alone was read before; a
  module path that is a module of two crates is `Ambiguous`.
- **`raf-source`:** `Workspace::impls` lists every impl block of every target as
  an `ImplBlock`: its span, module, target, test role, written self type and
  trait, the key of its self type and its members, and `Workspace::impl_block`
  takes its `ImplId` back. Each record is charged to the item-bytes budget, so a
  load holds a little more of it. A negative impl keeps its `!` in its trait
  path (`!Sync`).
- **`raf-source`:** `Workspace::reachable` gives the items and impl blocks of every
  target that root `Node`s reach over the edges contains (a type to its members,
  a trait to its members, a module that a root opens to its items and blocks),
  impl-of (a type to its impl blocks, a block to its members) and references (the
  `Ident (:: Ident)*` runs of an item's own tokens, read as code of its module
  reads them with the keywords of its package's edition, and in a `where` clause
  the type a bound is put on; a run that `Self` starts and a method called on
  `self` name the members of that name of the impl block's type, of the block
  and of its trait, or of the trait). The answer is a `Reachability` of
  `Reached` nodes with the `Edge` each was first reached by, breadth first from
  the sorted roots; a root past the items or the impl blocks of the workspace is
  a `ReachError`, and since an id is a place, an in-range id of another
  workspace reads as the node of this one at that place. Each file is lexed once per package edition
  and each run is resolved at most once for each module, in one walk of its
  segments, and what the walk holds is charged to the item-bytes budget of the
  load, past which the walk is `ReachError::Budget`.
- **`raf-okf`:** the coverage record takes the optional keys `ceilings` and
  `exceptions` of the reverse coverage of strict mode. A `Ceiling` holds a crate,
  a `CeilingLimit` of whole `lines` or a `percent` from 0 to 100, and the
  `CeilingClass` of its optional `of` (`shipping`, `test`, or `all` without the
  key), one row for each class of a crate; any other shape is `Rule::BadCeiling`.
  An `Exception` holds an `ExceptionTarget`, an item path, a `<module>::*` prefix,
  a repository-relative file or a directory ending in `/`, and a non-empty reason;
  a row with neither or both of `item` and `file`, a crate root and an absolute or
  `..` path are `Rule::BadException`. `CoverageRecord::with_ceilings` and
  `with_exceptions` set them, and the writer writes them after the exclusions and
  leaves out a key that holds none. Breaking: `CoverageRecord` gains two fields,
  `ValueKind` two variants, and `Rule`, `RuleTag` and `Rule::ALL` two variants; the
  message of `Rule::EmptyReason` names an exclusion or an exception.
- **`raf-workplan`:** reverse coverage of strict mode. `Workplan::lines_report`
  (`coverage::lines::LinesReport`) counts the lines of the units of every package the
  loader reaches (items but modules and `extern crate`, impl blocks, and macro
  invocations and `const _` at the item level of a module), and covers a line when a
  unit that holds it is in the closure of the bound items over contains, impl-of and
  references, or is a macro invocation of a bound module or one that a covered unit
  names what it generates of. A line that nothing covers is excepted by an exception
  of the coverage record that matches its unit or its file, with the first reason in
  the record, and is an orphan line otherwise, under the innermost unit that holds
  it, as a shipping or a test line. `coverage::render::lines_table` and
  the typed RDF projection write crate, module and item rows with merged
  ranges. `check` holds each package to
  its ceilings, the shipping and the test lines each to 0 unless their own row or an
  `all` row bounds them, a percent compared in whole numbers, and reports
  `coverage-lines-over-ceiling` at `ceilings`; an exception
  that names nothing of the source index is `coverage-exception-unmatched` and a
  ceiling of no package is `scope-crate-missing`. `Finding::KINDS` gains the two kinds.
- **`cargo-raf-workplan`:** `coverage lines [--crate <package>]`, also spelled
  `coverage --reverse`, prints `Workplan::lines_report` as its three tables or as
  typed RDF, and exits 1 when it prints an orphan line or could not
  count the lines, 0 otherwise and 2 when `--crate` names no package. Ceilings
  are enforced by ordinary checks.
- **`raf-okf`:** the profile has a seventh type, the record `Debt` in `work/debt`
  with the prefix `debt:` and the one id `debt:default`. It has the keys `type`,
  `id`, the optional `tags` and `timestamp`, `findings`, rows of exactly `kind` and
  `subject`, and `lines`, rows of exactly `item` and a whole number `orphans`, each
  row once, and no body. It is validated into `RafDocument::Debt` holding a
  `DebtRecord` of `DebtFinding` and `DebtLine` rows, which `DebtRecord::new` sorts
  and `DebtRecord::to_document` writes. Breaking: `DocType` and `RafDocument` gain
  a variant, `DocType::ALL` has seven entries, `ValueKind` gains two variants, and
  the message of `Rule::UnknownType` names `Debt`.
- **`raf-workplan`:** the debt record and the ratchet of strict mode
  ([the debt ratchet](docs/architecture/debt-ratchet.md)). `Workplan::load` reads
  `work/debt/default.md` (`Workplan::debt`) and any other file in `work/debt` is
  `singleton-other-file`. Under strict, `check` leaves out a finding whose kind and
  subject a `findings` row holds, and the orphan lines of the items a `lines` row
  holds in a package over a ceiling, and reports `debt-resolved` for a row whose
  debt is paid until the write lowers the record, and for an unrecorded finding, an
  item above its row or an item with no row the finding itself;
  `Gate::write_debt` and `Opened::write_debt` write the present debt, creating a missing
  record, refusing growth (`DebtError::Growth`) and refusing while a finding stands
  that no row can hold (`DebtError::Findings`). A debt record under `default` is
  `debt-without-strict`, and a row of a kind that is no debt, a subject that is not of
  the form of its kind or an item that is no path is `debt-entry-invalid`.
  `LinesReport` rows show the debt in `CrateLines::debt`. `Finding::KINDS` gains the
  three kinds. Breaking: `record::Record` gains a variant.
- **`cargo-raf-workplan`:** `debt --write [--copyright <text> --licence <id>]` writes
  `work/debt/default.md` through `Gate::write_debt` and prints a `debt-written`
  record; it exits 0 when it writes, 1 when it prints the findings that stop it, and
  2 when the repository is not judged strict.
### Changed

- Census report layout 2 uses the shared native RDF kernel for both canonical
  Turtle and N-Triples 1.2, with one normalized-body snapshot identity. Native
  storage, term parsing and emission replace the private report graph and parser.
  Closed Census shape validation and normal-form 1 fingerprint bytes are retained.

- Census unit collection owns a fresh worker thread and preserves caller-owned
  proc-macro spans. Worker teardown releases its lexical storage on success,
  error and panic; spawn failures retain a typed I/O source and panic payloads
  resume unchanged. The supplied Tree needs no Send or Sync bound.

- Census reports use canonical RDF 1.2 Turtle with ground snapshot IRIs, typed
  named match reifiers and a strict closed-shape reader. The layout version is
  independent of the normal-form version. The shared native dependency revision
  retains audited, crate-scoped Unicode and BSD license exceptions; census no
  longer depends on `serde` or `serde_json`.

- **`raf-census`:** the census normal form 1 is delivered. `Census::load` collects
  the functions, methods, constants and statics of a workspace once per source item,
  and a `Normalizer` rewrites each body through four passes (`rename_params`,
  `rename_locals`, `kind_literals`, `erase_held`) into its shim, structural and value
  forms; only the names a body binds are renamed, together with its parameters and
  by first appearance, and every threshold counts the value form. A `body` or
  `shim` fingerprint is `<kind>:` and all 32 bytes of the
  BLAKE3 hash of the form, and `Normalizer::explain` names the level at which two
  bodies part. The census groups units by fingerprint, finds hex-digit tables and
  large constants shared across packages, matches `Job`s as home, variant or copy,
  and renders the baseline and index reports as canonical RDF 1.2 Turtle with a closed-shape reader; the `baseline`
  example prints them. `check_normal_form` refuses any version but 1, naming
  `cargo raf-census migrate`. The architecture page of the normal form is its normative
  definition.
- **`raf-source`:** a work budget bounds the glob tables of a load by count.
  `Budget::Work` ("glob table work steps") counts each step of glob table work
  one load makes, before it is made and never released: each glob read listed
  and each name gathered when a table is built, each reader a change is passed
  on to, each name a new reader is given, each glob read of a module read again when what its globs bring in under
  a name is read again, and each step of the search for the modules that hold an
  item apart from a reading module. These are the steps whose number grows with
  the square or the cube of the globs on the fan-in of private globs, the prelude
  pattern and the hub, so those loads are now refused at the limit instead of
  settling to the end. `LoadOptions::max_work` sets the limit, by default that of
  `Budget::Work` (2^31 steps); a load that passes it is a `Budget` error naming
  the file and line of a glob, and `Usage::work` reports the steps a load made,
  none for a load without glob imports. `Budget::ALL` has fifteen entries.
- **`raf-source`:** the `registry_scan` example reads no clock. It bounds each crate
  by count with `--max-work N` (a whole number of at least 1, by default the limit
  of `Budget::Work`), prints `work=N` in its `OK` line and its closing block, and
  waits for each child to end. The `--timeout` flag and the `timeout` outcome kind
  are removed; a crate that passes the limit is an `ERR Budget` line, counted under
  `# err Budget`. A child that spins in code the work counter does not see is not
  stopped. The example's tests now run with the workspace.
- **`raf-source`:** `use` paths follow two more visibility rules of rustc. A named
  re-export or a glob that reads a binding through a glob the importing module
  cannot access keeps the narrower of its own visibility and the visibility of
  the binding it reads, measured on the importing module's ancestor chain, so a
  module that globs such a re-export cannot read a name rustc hides from it. A
  name that two globs bring in as different items is ambiguous in that module
  for every reader that can access at least one of the items, and such a reader
  gets `ResolveError::Ambiguous` listing every candidate, as rustc refuses the
  path; a path through a module that two globs bring in as different modules is
  ambiguous in the same way. For a name that two globs bring in as different
  items the reader gets `Ambiguous` in every declaration order. Where a definition
  or an explicit import, or a glob of a module that defines or imports the item
  and is reached other than through the reading module, supplies an item that
  another glob also carries as a companion (a hidden item riding along with
  it), the index gives that item in every order, and an import that reads the
  name through the glob that carries the companion supplies nothing, so the name
  stays `Ambiguous`. Where rustc's own answer varies with the order of the
  declarations, the index gives one answer in every order, the ambiguity for some
  shapes and the item for others.
  `Workspace::resolve_from(module, path)` and `resolve_from_in` resolve a path as
  a `use` written in the named module would, and `ResolveError::UnknownModule`
  names a module that is not in the index. The crate's resolution is compared
  with rustc on generated programs with private, public and crate-visible
  globs; the divergences that remain are a glob cycle rustc settles differently
  in a name space, the glob re-export rustc only warns about, and shapes on
  which rustc's own answer depends on declaration order. An item that a cycle
  of globs carries back to a module no longer leaves a companion item in that
  module's view, so the internal consistency check of a debug build no longer
  stops the load in the shapes fixed. The crate's tests no longer read the clock:
  they count work through a counting tree and test-only tallies, and the
  repository gate refuses clock use in the crate's source and tests.
- **`raf-source`:** a path whose first segment is a bare name that two globs bring
  in as different modules is ambiguous, as a later segment is, and an import that
  starts with it binds nothing. The `cfg` alternatives of one module that a glob
  brings in are one candidate at any segment. `Workspace::resolve_from` and
  `resolve_from_in` answer `Ambiguous`, as `resolve` does, for a reading module
  of a crate name that libraries of several packages share. A companion item
  that an explicit import or a defining glob supplies, one that arrives where the
  reader cannot access it, or one that a cycle of globs carries back, no longer
  makes the answer depend on the order of the declarations. The comparison with
  rustc probes bare first segments and fails an index answer that changes with
  the order of the declarations.
- **`raf-source`:** an item or a module that a cycle of globs carries back to a
  module beside a glob that holds it from elsewhere no longer leaves a hidden
  companion next to it, so the name resolves to the item, the same in every order
  of the declarations, instead of `Ambiguous`. Whether a module holds an item
  apart from each reading module is answered for all of them from one dominator
  tree for each item, name and name space, each step charged to the budget of the
  load before it is made. Settling the glob views still costs quadratic or
  worse in the number of globs on three shapes. The
  comparison with rustc draws from two families of seeds by default, selects one
  with `RAF_ORACLE_SEED_BASE`, lists every divergence with `RAF_ORACLE_LIST` and
  states its runs on both families; the glob and import cycles that the index
  settles differently from rustc remain the only programs it leaves unclassified.
- **`raf-okf`:** reads and writes the RAF profile of OKF documents. It parses
  Markdown with YAML frontmatter in a closed subset, validates the closed key sets
  and typed values of capability, change and architecture documents and reports
  every violation with its file, rule and position, models the body (sections,
  links, fenced code, generated and PROPOSED blocks) and rewrites spans in it, and
  writes documents back deterministically so a parsed document renders to its own
  bytes. Input is bounded in size and nesting, anchors and aliases are refused, and
  the crate reads no file.
- **`raf-okf`:** the profile gains three record types beside the documents:
  `Evidence` (`work/evidence`), `Assessment` (`work/assessments`) and `Coverage`
  (the one record `work/coverage/default.md`). A record states a result in its
  frontmatter, with no title, description or body. Evidence and an assessment
  share the trace keys `subject`, `inputs` (rows of a kind, a name and a SHA-256
  digest), `verdict` and `by` (`human` or `agent`, never a name); evidence adds
  the capabilities it covers, the command, the commit, and measured values with
  their limits, and the coverage record holds the crates in scope and the
  exclusions with their reasons. `Profile::validate` returns `EvidenceRecord`,
  `AssessmentRecord` and `CoverageRecord`, and reports one rule for each fault.
  `Body::claims` reads the claim marker
  `<!-- raf:claim evidence=<slug>[,<slug>...] -->` with the paragraph or list item
  it supports; a malformed or unattached claim marker and any other `raf:` comment
  that is not a `raf:generated:` comment are parse errors, and a claim outside a
  capability is a violation. `DocType`, `RafDocument`, `Rule::ALL` and
  `ErrorKind::ALL` grow, so an exhaustive match over them names the new variants.
- **`raf-okf`:** a record is built with `EvidenceRecord::new`,
  `AssessmentRecord::new` or `CoverageRecord::new` (with `RecordHeader::new`,
  `Input::new`, `SectionRef::new`, `Measure::new` and `Exclusion::new`) and
  written by its `to_document`: keys in key-table order, numbers unquoted as
  written, an empty list as `[]`, absent optional keys left out and an empty body,
  so `Profile::validate` reads the text back as the same record.
  `EvidenceVerdict::name`, `AssessmentVerdict::name` and `EvidenceSubject::text`
  give the key values. The limits of an evidence record are judged against its
  values in time linear in their number.
- **`raf-okf`:** `Number::compare` and `Number::exceeds` order two numbers
  exactly on their decimal texts (sign, whole part without leading zeros,
  fraction without trailing zeros, any length), and `Profile::validate` judges the
  limits of a passing evidence record with them, so a value over its limit by less
  than an `f64` tells apart is refused. A limit of a failing evidence record may
  name no value, since a failing execution may have printed none.
- **`raf-source`:** `Workspace::exported_items` lists the public surface of a
  library or a binary: the items another crate can name through its crate root,
  each as an `ExportedItem` with the path it is exported under and the item that
  defines it, so a re-export under another name maps back to its definition. An
  item is exported through a route of `pub` declarations back to a `pub`
  definition, through `pub` modules and named, renamed and glob `pub use`
  re-exports, so a `pub` item of a private module is exported only through a
  re-export and a restricted item or a re-export that is not `pub` keeps a name in.
  The `pub` members of the inherent impls of an exported type and the members of an
  exported trait follow it; test code is never exported. A re-export of another
  crate, of an enum variant or of a path the index cannot follow is a `Reexport`
  and not an item, also where a `pub` glob carries it into the module that reads
  the glob. `Item::macro_export` tells a `#[macro_export]` macro.
  `#[doc(hidden)]` paths are left out unless `ExportOptions::include_hidden` lists
  them, flagged. An ambiguous or cyclic public name, or a `pub` glob of nothing,
  fails with the resolver's error, and the listing is charged to the item-bytes
  budget left after the load; a listing whose decision of a carried re-export
  passes it is `ExportError::CarryBudget`, naming the re-export.
- **`raf-workplan`:** `Workplan::load` reads the records: the evidence of
  `work/evidence`, the assessments of `work/assessments` and the coverage record
  `work/coverage/default.md` (`Workplan::evidence`, `Workplan::assessments`,
  `Workplan::coverage`). Any other file in `work/coverage` is
  `singleton-other-file`, and a repository without these directories loads as
  before. The graph gains record and crate nodes and the `for`, claim, assessment
  subject, `scope` and input edges (`Graph::evidence_of`, `Graph::claims_on`,
  `Graph::assessments_of`, `Graph::inputs_of`); a symbol a record input names is
  a node, and an input that resolves to nothing is no edge and no finding. `check`
  reports `claim-evidence-missing` and
  `claim-evidence-not-for` with the line of the marker, `evidence-for-missing`,
  `assessment-subject-missing` and `scope-crate-missing`. `NodeKind`, `EdgeKind`,
  `Node` and `Edge` grow. `digest::Digest` is the SHA-256 of a section, a symbol
  or a record over a domain-separated, length-prefixed encoding with CRLF read as
  LF, computed in the crate with no new dependency. `record::create` writes a new
  record exclusively and `record::replace` replaces one through a temporary file
  and a rename, each with optional SPDX lines and refusing a record that would not
  load clean.
- **`raf-workplan` history:** `Workplan::history(id, options, runner)` returns the
  `History` of a `cap:`, `change:`, `arch:`, `evidence:` or `assessment:` id: the
  commits of its document through its moves (`git log --follow --cc --root
  --name-only`, with the name it had at each, the merges whose resolution changed
  it and the first commit whatever `log.showRoot` says) and, for a capability, of each resolved `code` binding's
  span (`git log -L<start>,<end>:<file>`) and, for a binding of a module below its
  crate root, of each file its digest reads (the module's own file and the file of
  every module below it, with the document's `git log --follow` row), each commit
  once with all its `Source`s and paths, newest first by author date and then by
  commit id. A file of a bound module that no commit holds is
  `HistoryError::Uncommitted`, which names the binding and the file. A `code` binding
  that no longer resolves is a `RemovedBinding`: the newest commit that changed how
  often the last segment of its path occurs in its crate's directory
  (`git log --root -S<identifier> -n 1`) as the commit that removed it, and its
  first parent (`%P` of the same query) as the last commit in which it resolved.
  `--since` keeps the entries whose author date is at or after 00:00:00 UTC of its
  day, so a date selects the same commits on every clock and in every time zone; it
  is compared in process and reaches no `git` process, whose own `--since` reads
  the committer date. The id is
  matched against the loaded documents and never reaches a process; an unknown,
  unloaded or wrong-kind id, a binding that names no single symbol and any value
  that fails its pattern are refused before any process starts. Then `git
  --version` refuses a Git older than 2.30, and `git rev-parse
  --is-shallow-repository` refuses a shallow clone. A log over 16 MiB is
  `GitError::LogTooLarge`; a record is split at `0x1f` at most twice, so a subject
  keeps every byte but a newline. `history::render::table` and
  `history::render::json` write the same entries in the same order. `exec` gains
  the patterns `TreePath` (a path given only after `--` or after the colon of one
  `-L` argument, so it may begin with `-`), `Identifier` (one `-S` argument) and
  `Date` (`YYYY-MM-DD` from 1970 to 2099, the `--since` day), `LineRange`, and
  the argument variants and rows of the four commands; `git` gains
  `is_shallow`, `document_log`, `symbol_log` and `last_change` (`LastChange`).
  Table cells escape control and bidirectional formatting characters.
  `Pattern::ALL`, `Arg` and `GitError` grow. A `git log -L` that `git` refuses,
  as for a bound file that is not committed or whose copy in `HEAD` ends before
  the line the symbol starts at, is `HistoryError::SymbolLog`, which names the
  binding and the file, quotes `git` and names committing the file as one way to
  read the lines. The history writes nothing.
- **`raf-workplan` evidence:** `Workplan::record_evidence(root, runner, request)`
  runs one execution and writes the evidence record `work/evidence/<id>.md`. The
  verdict comes from one `VerdictSource`: the caller's own command
  (`exec::TrustedArgv`, the words after `--` of the command line of the running
  process, which `TrustedArgv::from_command_line` takes from `std::env::ArgsOs`
  and no document or record text can build; `Program::Trusted`,
  `Invocation::trusted`, `Arg::Trusted` and `Limits::trusted`), run with no shell,
  standard input null, the workspace root as its directory, the caller's
  environment, 16 MiB per stream and 1800 seconds, its exit status deciding pass
  or fail and its `name=number` output lines giving the values; or a bound test or
  example of a capability of `for`, run by the `bound::Executor`. A value over its
  limit (compared exactly on the decimal texts), a failing status and a signal
  record `fail`, `Recorded::failed` naming each reason, and so does a kill at the
  time limit, whatever the limits; a value that is not a number (an exponent
  included), a name printed twice, more than `MAX_VALUES` (1024) values, a limit a
  command that exited never printed and output past the bound are `MeasureError`s
  or `EvidenceError`s and write nothing, and so does a command that cannot start. The
  inputs are the `Digest::symbol` of each `code` binding of each capability of
  `for`, which must be loaded and bind code that resolves. `parse_limit` reads a
  `name=number` limit. `Workplan::evidence_claims` lists the statements resting on a
  record (file, line, section and text), and `Workplan::evidence_for` the records
  supporting a capability, by `for` and by claim. `Programs::path_of` returns an
  `Option`, `None` for the caller's own command.
- **`raf-workplan` claim and evidence obligations:** `ObligationKind` gains
  `claim-unsupported` (a claim whose evidence does not load, fails or holds a value
  over its limit, once for each that holds), `evidence-stale` (a record input whose digest now differs, or
  that no longer resolves, named), both from `Workplan::reconcile`, and the process
  kind `evidence-changed`, which `Lifecycle::reconcile` and `Lifecycle::complete`
  raise by reading each record a claim names at the merge base: a pass that now
  fails, a value over its limit or the merge base's, a limit gone, or the record
  gone. `Needed` gains `SupportingEvidence`, `RecordedAgain` and `ReviewedClaim`,
  with `ClaimProblem`, `OverLimit`, `InputMoved` and `EvidenceChange`.
- **`raf-workplan` prose assessment:** the `assessment` module records the
  verdict of a human or an agent on one authored section, `cap:<slug>#<section>`,
  as the record `work/assessments/<capability slug>-<section>.md`
  (`record_slug`), one for each section. Its inputs, each kept with its digest, are
  the section (generated blocks left out), the `code` bindings of the capability
  the section names in code spans (by the path or a `::`-suffix of two segments
  or more, beside those it names by the last segment alone; every `code` binding
  when it names none by a path), and the evidence records its claims name. `Workplan::assess_context` gives the
  assessor the section, the bound symbols with their source text and the evidence
  with its verdicts, the same for a human and an agent;
  `Workplan::assessment_record` builds the record and `Workplan::record_assessment`
  writes it, replacing the assessment of the section, refusing a bound symbol that
  does not resolve, a claim on a record that does not load and a record over the
  document bound; `Workplan::list_assessments` says of each record whether it is
  current and which inputs moved (`Currency`, `MovedInput`, `InputChange`). A
  section with nothing outside its generated blocks and comments is not assessed.
  `check` reports `assessment-id-mismatch` for an assessment named otherwise than
  its subject. The `prose_of` pass over a section is linear in its text and blocks.
- **`raf-workplan` assessment obligations and condition 6:** `ObligationKind` gains
  `assessment-missing`, `assessment-stale` (once for each input that moved, named)
  and `assessment-rejected`, raised by `Workplan::reconcile` for each authored
  section in `affects` whatever the `contract_effect`, with `Needed::Assessed`,
  `Needed::AssessedAgain` and `Needed::AcceptedAssessment`. `Lifecycle::complete`
  gains condition 6 (`Condition::Assessments`, `Failure::Assessment`): each
  authored section in `affects` needs a current assessment with the verdict
  `accepted`, by a human or an agent, judged with the static conditions before any
  bound run; a refusal counts the sections without one, each section once however
  many of its inputs moved. `complete` leaves the assessment records as they are.
- **`raf-workplan` two-way coverage:** the `coverage` module judges the public
  items and the tests of the workspace against the bindings of the capabilities.
  `Workplan::coverage_report` returns a `CoverageReport` of every package: the
  public items (from `Workspace::exported_items`, `doc(hidden)` left out) that no
  `code` binding covers, the public re-exports of the workspace the index cannot
  follow to an item (a type a macro generates) as `unresolved re-export` entries,
  the tests (`#[test]` functions, unit tests included) that no `tests` binding
  names, what the exclusions of the coverage record take out with their reasons,
  and each surface that cannot be listed as a typed `SurfaceError`, all sorted by
  package and path; `coverage::render` writes each direction as a table and as
  JSON. Binding an item covers the items below it, a binding is followed through
  re-exports to the definition, and an item bound only in `examples` is a gap.
  `check` enforces the crates of the record's `scope`: `coverage-item-unbound`,
  `coverage-reexport-unbound`, `coverage-test-unbound` and
  `coverage-surface-unreadable`, with `coverage-exclusion-unmatched` for an
  exclusion of nothing and one `coverage-record-missing` for a repository with
  capability documents and no record (`scope: []` enforces nothing). A `scope`
  entry written as a crate name is named as the package it means. The
  repository's own record enforces `raf-workplan` and `cargo-raf-workplan` with no
  exclusion: their capabilities bind every public item and every test of them,
  unit tests included.
- **`raf-workplan` digests of modules:** `Digest::symbol` of a module below a
  crate root hashes, after the module's own span, the whole text of each file of
  the module and of the modules below it, so a module binding stands for the
  module's content in evidence and assessment inputs as it does in coverage, and
  an edit inside a bound module makes its records stale while an edit of a
  sibling module does not. A digest recorded against a module before this change
  differs from the one computed now.
- **`raf-workplan` current rationale:** `check` reports an architecture page that
  no capability, change or other architecture page links to
  (`architecture-page-unlinked`; a link from the page to itself does not count,
  and no page is reported while a document that may hold the link does not load),
  a decision page (an architecture page with a `## Decision` heading) without a
  `## Conditions to revisit` heading and a `## Conditions to revisit` heading with
  no list item (`decision-conditions-missing`), and a `### Decision` in the
  Explanation of a capability that no `### Conditions to revisit` follows before
  the next decision, or such a subheading with no list item
  (`explanation-conditions-missing`). Headings match their exact text and level;
  headings in fenced code and in PROPOSED blocks do not count. A condition is
  plain prose and nothing judges whether it has been met. A link to a page or a
  heading that does not exist stays `link-broken` or `anchor-broken`.
- **`raf-workplan` the time of an output kill:** `ExecError::OutputTooLarge`
  gains `elapsed`, the time the process had run when it was killed for writing
  more than the bound, and its message gives it, so a bound test or example killed
  for too much output fails its binding with the time it ran and the bound, as a
  kill at the timeout does, and its run keeps that time in place of zero. A
  pattern outside the crate that names the fields of `OutputTooLarge` without `..`
  names `elapsed` too.
- **`raf-workplan` writes through real directories:** `record::create`,
  `record::replace`, the checks `Workplan::record_evidence` and
  `Workplan::record_assessment` make before they write, `Workplan::write` and the
  removal of a completed record judge each directory on the way to the file
  (`work` and the directory of the record type, `docs` and `docs/capabilities`, or
  `work` and `work/changes`) and refuse one that is a symbolic link, whether it
  leads inside the root or out of it, or that is not a directory, before anything
  runs or is written. A directory link inside the root no longer lets a
  replacement land on another file, such as a capability document.
  `LifecycleError` gains `RecordRefused`, which `Lifecycle::complete` returns for
  a refused way to the record at either judgement of the static conditions, the
  first before any process runs and the second after the bound tests and
  examples ran; its `ran` field and its message say which.
- **`raf-okf` a marker split over lines:** a comment that `<!--` opens at the
  end of a line and whose first non-blank text below is `raf:` in any letter case,
  other than `raf:generated:`, is a malformed claim marker for `raf:claim` and an
  unknown marker for any other word, at the line of `<!--`, so a claim marker
  written over several lines is a parse error and never a plain comment. Split
  `raf:generated:` comments, SPDX headers and other multi-line comments stay plain.
- **`raf-workplan` claims while a capability does not load:**
  `Workplan::evidence_claims` returns the new
  `EvidenceLookupError::UnloadedCapabilities`, naming each capability document
  that exists and does not load, in place of an answer that leaves out the claims
  such a document may hold, so `evidence claims` exits 2 as `evidence for` does. A
  change record or an evidence record that does not load leaves the answer as it
  is.
- **`raf-workplan` coverage of unresolved re-exports and unloaded
  capabilities:** the path an unresolved re-export names is read from the module
  that declares it, the innermost inline module whose braces hold the declaration
  or else the module of its file, with each `super::` one module up, so a binding
  of the module it reaches covers it and a binding of the declaring module that
  the path leaves no longer does. While a capability document exists and does
  not load, `check` reports its own findings and no `coverage-item-unbound`,
  `coverage-test-unbound` or `coverage-reexport-unbound`, in place of one finding
  for every item and test that document binds.
- **`raf-workplan` coverage exclusions by index:** the exclusions of the coverage
  record are put into an index once, an item by its path and a prefix by its
  module, and each public item, re-export and test looks up each of its paths and
  each module above them, so the work of judging coverage grows with the entries
  plus the exclusions and not with their product. The index finds every exclusion
  that matches an entry and marks each, so an exclusion that matches nothing is
  reported as `coverage-exclusion-unmatched`, and the first in the record gives
  the reason; the report and the findings of `check` are unchanged.
- **`raf-workplan` the caller's command in messages:** the text of a trusted
  `Invocation`, which the messages of `ExecError` quote, is the command as
  `TrustedArgv::text` writes it and the evidence record stores it, each word a
  shell would split or expand in single quotes, so `sh -c 'yes >&2'` and
  `sh -c yes '>&2'` no longer read the same. `SECURITY.md` states the limits of
  the trusted command: an interrupt of `cargo-raf-workplan` does not reach it, a
  descendant that leaves its process group escapes the kill, a relative program
  resolves against the workspace root, a hand-written record may hold more than
  1024 values, the write checks judge paths and not handles, and the time the
  exported-items listing may take before its budget stops it.
- **Escaped document text on a terminal:** `raf_workplan::escape::shown_lines`
  writes each control character but the line feed and the tab, and each
  bidirectional formatting character, as its `\u{..}` escape, the rule the history
  and coverage tables apply to their cells. The text output of `evidence claims`
  and `assess --context` goes through it, so a document cannot clear the screen,
  set the title of a terminal or reorder a line; the JSON forms are unchanged.
- **`cargo-raf-workplan` record commands:** `history <id> [--since <YYYY-MM-DD>]`
  prints the table or the JSON of `Workplan::history` (exit 0, or 2 for an id no
  document has, a shallow clone or a Git older than 2.30). `evidence record --id
  <slug> --for cap:<slug>... --by human|agent [--limit name=number]... [--revision
  <commit>] [--update] [--copyright <text> --licence <id>]` runs the command after
  `--`, or the bound test or example of `--from-binding <path>`, and writes one
  evidence record: exit 0 for `pass`, 1 for `fail`, 2 when no record is written.
  Every word after the first `--` of the command line is the command, options
  included; the parser's reading and the `TrustedArgv` of `std::env::args_os()`
  must agree word by word, an option whose value would be `--` is a usage error,
  and a program name of `--` and `--from-binding` beside a `--` are refused before
  any process starts. A replacement holds only the SPDX lines its own run is
  given. `evidence claims <evidence-id>` and `evidence for cap:<slug>` print what
  rests on a record and what supports a capability. `assess cap:<slug>#<section>`
  takes one of `--context` (the same for `--by human` and `--by agent`),
  `--verdict accepted|rejected --by human|agent` (one record written, exit 0 for
  either verdict) and `--list` (each assessment with its currency, exit 0; a
  section given to it must exist).
  `coverage code|tests [--crate <package>]` prints one direction of the coverage
  report of the whole workspace or of one package, and exits 1 when it names a
  gap. Each id, day, limit, revision, section and package is checked when the
  arguments are parsed, before any process starts. The JSON kinds
  `history-entry`, `history-removed`, `evidence-recorded`, `evidence-claim`,
  `evidence-for`, `assess-context`, `assessment-recorded`, `assessment`,
  `coverage-gap`, `coverage-excluded` and `coverage-error` are documented in the
  crate documentation with their members in order.
- **`raf-workplan`:** loads a repository's capability, change and architecture
  documents through a `raf-source` `Tree` into typed values with their bodies,
  validating each with `raf-okf`. `Workplan::load` never fails and never panics:
  every problem is a `Finding` with a stable kind, a file, a location, a message
  and a fix. `Finding::KINDS` lists every kind, with one `okf-<rule>` kind for each
  rule of the profile, one `okf-parse-<error>` kind for each way a document fails
  to read, and the kinds of the flat document directories (`wrong-directory`,
  `nested-directory`, `stray-markdown`) and of unreadable input
  (`unreadable-file`, `unreadable-directory`). A file the tree refuses is reported
  by name and never skipped. The load also builds one `Graph` of the documents and
  the source they bind to: capabilities, their seven sections, changes, PROPOSED
  blocks, and the symbols, tests and examples the bindings resolve to, joined by
  binding, `depends`, `affects`, `changes` and section-granular link edges. The
  queries `code_of`, `capabilities_of`, `tests_for`, `sections_of` and
  `linking_sections` return typed, sorted values. The rules between documents are
  the kinds `depends-missing`, `changes-missing`, `moved-missing` and
  `depends-cycle`. The rules of PROPOSED blocks and states are the kinds
  `proposed-missing-change`, `proposed-change-not-listing`,
  `proposed-section-not-affected`, `state-considered-no-proposal`,
  `state-designed-proposal`, `state-delivered-open-record`,
  `state-delivered-proposal` and `no-open-record`. Links are judged against a
  caller-supplied `LinkContext` of tracked paths and tracked symlinks (or the
  files of the tree) as `link-broken`, `anchor-broken`, `link-outside` and
  `link-symlink`, over inline, reference, image and HTML `href` and `src`
  links, with anchors by GitHub rules. `plain::check` applies the same rules to
  tracked Markdown outside the document directories. `refs` holds the one
  pattern set for issue and pull request numbers and process wording, which
  `check` reports as `issue-reference` and the repository gates call.
  Each entry of `bindings` is resolved through the source index once, when the
  graph is built, and the result is kept: `Graph::bindings_of` returns the
  bindings of a capability with their sites or their resolve error, and
  `Binding::example_kind` says whether a bound example is an example target
  crate root or a documentation test item (`ExampleKind`). `check` reports the
  kinds `binding-unresolved`, `binding-ambiguous`, `binding-wrong-role` and
  `binding-macro-generated`. The roles are: `code` is a shipping item, `tests` is
  a `#[test]` function, `examples` is an example target's crate root or a
  documented item of a library whose documentation tests run; a binding that
  resolves to several definitions fits only when each one does, and the role of
  a re-exported item is judged on its definition. `binding-macro-generated` is
  reported when the path does not resolve and an item-level macro invocation of
  its parent module holds the name, so the symbol may be generated, which the
  index cannot see.
  `Gate::workspace(dir)` is the dev-dependency entry point: it loads the
  documents and the source workspace (roots `["."]`, or `source_roots`) of a
  checkout on disk and runs `check`; `assert_clean` panics listing every finding
  as `kind file:line message (fix)`. Links are judged against the paths
  `git ls-files` lists inside a git work tree, or against a list given to
  `tracked_paths`; a path that is a symlink on disk is a tracked symlink. A
  `git` that cannot run, fails, is told by `GIT_DIR` or `GIT_WORK_TREE` about
  a repository it cannot use, or cannot list the index is a `GateError`. The one
  fallback is taken when `git` itself answers that the directory is not inside a
  git work tree (a copy of the files such as a commit hook's snapshot): every
  file of the directory then stands for a tracked path, which makes the rule
  that a link to an untracked file is broken weaker.
  A missing `docs/capabilities`, or one with no capability document, is an error
  (`GateError`, `try_check`) and not a clean verdict; a missing `work/changes` is
  an empty set of changes. The repository's own document-contract test now loads
  its tracked files through `raf-workplan` and keeps only the repository's policy:
  the capability inventory (now with the generated `docs/capabilities/index.md`),
  tracked symlinks, Markdown-only document directories, no frontmatter on a page
  outside the document directories, and the equality of the Usage and Examples
  blocks with the crate doctests. `docs/capabilities/index.md`
  is created by `make docs-sync`.
- **`raf-workplan` preview:** `Workplan::preview(change)` returns, for each
  capability a change record lists (sorted by id), the whole document as it reads
  once that change is reconciled, as `Preview { capability, path, text }`. The
  slug is taken with or without the `change:` prefix. Each PROPOSED block of the
  change is replaced by its content: the marker line goes, and so does the quote
  marker (`>` and one space after it, if there is one) of each following line,
  after the block's own indentation, which stays; a tab after `>` is kept as
  written. The blocks of other changes and
  all text outside blocks are kept byte for byte, each line keeps its own line
  ending, and a listed capability with no block of the change is returned
  unchanged. The result is a pure function of the loaded documents and writes
  nothing. A `PreviewError` names an unknown slug (with the open changes), a
  change record or a listed capability that did not load (with its findings), a
  listed capability with no document, a line whose quote prefix cannot be removed
  unambiguously (with file and line, including a quote that goes on into a fenced
  code block, which ends a block in the document model), and a reconciled text
  that does not read back. No finding kind is added.
- **`raf-workplan` processes:** the `exec` module is the one place a `cargo` or
  `git` process is started. An `Invocation` is a `Program` and a list of `Arg`s: fixed
  text, or a value built through one of the patterns of the completion gate by hand
  (`<name>`; `<pkg>`, `<bin>`, `<test>` and `<example>`; `<item-path>`, which allows
  `Wrapper<T>::get`; the relative source path of the list output, which refuses empty,
  `.` and `..` segments), or a full Git reference name or commit id. A value that
  fails its pattern is a `PatternError` and never becomes an argument, so document
  text reaches a command line only after its pattern. The constructors of
  `Invocation` are the rows of the argv tables and root discovery. `Programs` names
  `cargo` (from `$CARGO`, else `cargo`), `git` and the working directory, and each can
  be replaced. `SystemRunner` starts the process directly with no shell, null standard
  input and the argv vector as given, in the working directory, with `LC_ALL=C` when
  its output is parsed and no other change to the environment. It captures standard
  output and standard error, each up to a bound (16 MiB, or 64 MiB for `cargo
  metadata`), and kills the process, and on Unix its process group, when the bound is
  passed or the wall-clock limit is (1800 s for a build or test run, 300 s for an
  example's run and for a query). Each case is a typed `ExecError` and none is a skip.
  `FakeRunner` answers invocations from a script in process, on every platform, applies
  the same output bound and time limit and records every call. The general
  constructor of `Invocation` and the constructor of `Literal`, the type of fixed
  argument text, are private to the crate, so only the table-row constructors build an
  invocation. The group is signalled directly with `rustix` (the `process` feature, the
  version `raf-source` already uses, Unix only) and not through a `kill` program on
  `PATH`; a kill that cannot be sent is an `ExecError::Io`. `rustix` is the one
  dependency `raf-workplan` has beyond the RAF crates and `proc-macro2`.
- **`raf-workplan` git, root discovery and one load path:** the `git` module asks
  `git` its questions through an `exec` runner, in the C locale and in the runner's
  directory. `require_version` reads `git --version` (vendor suffixes such as
  `2.45.1.windows.1` and `2.39.5 (Apple Git-154)` are tolerated), accepts 2.30 and
  newer and refuses 2.29 with a typed `GitError`. `tracked_paths` is the listing the
  `Gate` made inline, moved onto the runner with the same results: `None` only when
  `git` answers that the directory is not inside a work tree, and every other failure
  an error; it now also runs under the runner's limits (16 MiB per stream, 300 s), so a
  listing larger than that is an error. `default_branch_ref` reads the full reference name
  `git symbolic-ref refs/remotes/origin/HEAD` prints and, when it is unset, fails with
  an error that names `git remote set-head origin --auto`; `resolve_commit`,
  `merge_base` and `blob_at` follow the argv rows of the reconcile contract, and
  `blob_at` reads up to 1 MiB (the document bound), returns `None` for a path absent
  at the merge base, and fails on a larger file instead of cutting it. `exec` gains
  the two rows the tracked-path listing needs, `git rev-parse --is-inside-work-tree`
  and `git ls-files -z`. `root::discover` runs `cargo metadata --format-version 1
  --no-deps --frozen` through the runner (64 MiB bound) and reads only the
  top-level `workspace_root` string: a small scanner validates the whole text as JSON
  without a JSON dependency, and a text that is not JSON, nests deeper than 128
  levels, has the member twice or not at all, or holds a non-string or a relative path
  is an error; a `workspace_root` key nested deeper is not the field. Cargo does not
  run the `build.rustc`, `build.rustc-wrapper` or `build.rustc-workspace-wrapper`
  program of the workspace's configuration for this command, which a fixture shows.
  `Gate::open` returns an `Opened` repository (the disk tree, the source `Workspace`
  and the tracked paths); `Opened::workplan` loads the documents as they are on disk at
  the call, because a `Workplan` borrows the workspace and cannot be kept beside it.
  `Gate::programs` names the programs the gate starts, `try_check`, `check` and
  `assert_clean` run on `open` and are unchanged, and the Git version gate is not part
  of the gate. `Workplan::change` is the shared lookup of a change record by slug
  (`ChangeLookupError::Unknown` or `NotLoaded`), and `Workplan::preview` is built on
  it with the same errors. The `docs_sync` example opens the repository through
  `Gate::open`: a root that is inside a git work tree but holds no `.git` entry now
  lists its tracked paths, and a root that holds source but no capability document is
  exit 2 with the gate's message instead of a sync with nothing to write.
- **`raf-workplan` bound executions:** the `bound` module runs the tests,
  documentation tests and examples a capability binds, through an `exec` runner only.
  An `Executor` over the source index plans a `Binding` before any process starts: a
  path that does not resolve, an item that is not a `#[test]` function, a target with
  `harness = false` or `required-features`, a test in a benchmark, example or
  build-script target, and a value that fails its pattern are each a typed `Refusal`
  that names the binding and the target, and nothing reaches `cargo`. The libtest name
  is the path within the crate (`documents::x`, `bindings::tests::x`), and the target is
  pinned as `--lib`, `--bin=<bin>` or `--test=<test>` under its Cargo name, hyphens
  included. A test passes only when the list pass shows exactly one `<name>: test`
  entry and the run pass reports `1 passed; 0 failed; 0 ignored` in one `test result:`
  line; zero entries, two entries, `0 passed` and an `#[ignore]`d test (listed, then
  reported as ignored) are refused. A documentation test is selected by the item part
  of the package's list (impl items as rustdoc writes them, `Wrapper<T>::get`), run
  with the bare item path as a substring filter, and passes only when every selected
  entry has the whole line `test <name> ... ok`; a `no_run` (`- compile ... ok`) or
  `compile_fail` (`- compile fail ... ok`) test is refused with a request for a
  runnable one, and a failing sibling the substring also matches fails the exit status
  and so the binding. An example is run with `cargo run` and standard input null, and
  its exit status decides. Each pass of a test or documentation test has the 1800 s
  limit and the run of an example the 300 s limit, which also covers the build `cargo
  run` does first (`Executor::with_limits` replaces them); a process killed at its limit
  or for its output is a failed binding that reports how long it ran, and a process that
  cannot be started is an `ExecError`, not a verdict. The result is an `Evidence` value
  per binding (the invocations that ran, the counts of the proof, the verdict as
  `BoundOutcome::{Passed, Failed, Unresolved}` and the wall time) with a `Display`;
  nothing is written. The fixtures run the real `cargo` against crates generated into a
  scratch directory on every platform.
- **`raf-workplan` change lifecycle, first steps:** the `lifecycle` module opens and
  reads a change. `Workplan::new_change` takes a `NewChangeRequest` (a slug, one or
  more `cap:<name>` capabilities, any number of `cap:<name>#<section>` `affects`
  entries) and writes `work/changes/<slug>.md`, the only file it writes, with the
  `raf-okf` writer: the id `change:<slug>`, the capabilities in `changes`,
  `contract_effect: changes`, an empty `items` list, a title and description for the
  author to replace and a non-empty `## Summary`. The slug must be a lowercase
  kebab-case slug (`raf_okf::is_kebab`, now public, the one pattern of the profile),
  so `Upper`, `-rf`, `--since=x`, an empty slug, a path separator and `..` are refused
  before anything is written; each capability must be a loaded capability; every
  `affects` entry must name a listed capability and one of the seven sections; with
  none given the record affects the `contract` section of each listed capability. A
  capability or `affects` entry given twice is listed once. The file is created with
  `create_new`, so an existing file or link is a typed `Exists` error and is never
  overwritten, `work/changes` is created when it is missing and refused when a file or
  link stands in its place, and the record is read back through the loader: one that
  has a finding (a slug that reads as a tracker reference) is removed again and
  reported as `Invalid`. `NewChangeError` is `#[non_exhaustive]` and tells a bad slug,
  an existing file, an unknown capability, a capability that did not load, a bad
  `affects` entry and a write failure apart. The `NewChange` result carries the path,
  the PROPOSED block template (`> [!PROPOSED change:<slug>]` and a placeholder line),
  one `CapabilityGuidance` per listed capability (`delivered` or `designed`: set
  `state: implementing` in the same commit, since a PROPOSED block is a finding in
  both; `considered` and `implementing`: nothing) and whether the new record makes a
  generated block stale (the relationship tables name the changes that list a
  capability), and its `Display` is the text a command prints. `Workplan::impact`
  returns one `Impact` value for a change slug: the capabilities in `changes`, the
  sections in `affects`, the bindings of those capabilities with what the source index
  made of each, the capabilities that depend on them and the sections that link to the
  affected sections, each list sorted and without repeats, with a `Display`; it writes
  nothing, and an unknown slug and a record that did not load are told apart as
  `ChangeLookupError`. `SectionId` now has a `Display` (`cap:<slug>#<section>`) and
  `BindingKind::key` names the list of a binding, replacing two private copies.
- **`raf-workplan` obligations:** `Workplan::reconcile` returns the `Reconciled` list of
  a change, what the documentation still owes it, from the loaded documents alone. An
  `Obligation` has a closed `ObligationKind` (`unresolved-proposal`,
  `item-without-outcome`, `binding-missing`, `section-untouched`, `example-failing`,
  `generated-stale`, `tense-mismatch`, with `ALL`, `name` and a check that `ALL` lists
  every kind), a `Subject` (a capability, the change record or the capability index), a
  `Part` (a section, an item counted from 1, or the document), a `Place` (file and
  line) and a typed `Needed` evidence whose `Display` is the evidence column of the
  reconcile contract followed by the one thing it is about, such as `(bindings.tests is
  empty)`. Each is derived from a value the model holds: the PROPOSED blocks of the
  graph for the change (the line of the marker) and the blocks of capability documents
  that did not validate, which the load keeps (a block stays owed wherever it stands),
  the items of the record (a `moved`
  outcome that names no change record, or the record itself, is owed too), the roadmap
  gaps of each listed `implementing` or `delivered` capability (a `delivered` one owes
  `code` and `tests` only) with the bindings that resolve to an item their list does
  not take, and the stale and missing generated blocks of a sync in the listed
  capabilities and the index. A `delivered` capability whose only fault is an empty
  `code` or `tests` list is refused by the profile and does not load; reconcile reads
  the empty list as the binding it owes. Any other listed capability that did not load
  is `ReconcileError::CapabilityNotLoaded`, with the findings of its document, and an
  unknown change and a record that did not load are `ReconcileError::Change`.
  `tense-mismatch` reads the prose of a listed `implementing` or `delivered` capability
  against `obligation::tense::PHRASES` (`will`, `is planned`, `are planned`,
  `proposed`, `to be implemented`, `in the future`, `going to`, `not yet`) outside
  fenced code, code spans, HTML comments, PROPOSED blocks, generated blocks and link
  destinations; words match whole (`goodwill`, `William` and `willing` do not), a phrase
  may wrap over one line break, the marker name `PROPOSED` in capitals is not wording (`WILL` is), and a
  delivered capability with a PROPOSED block owes the same kind. The scan is linear in
  the size of the text. The list is sorted by subject, section (the document, then the seven sections in
  document order, then items), kind, line and then
  evidence text and has no repeats, so two blocks in one section print in document
  order and equal documents print equal text, whatever the load order; `Display` prints
  one line each (`cap:x  contract  unresolved-proposal  line 31: ...`) and nothing for
  an empty list. `contract_effect: none` suppresses `section-untouched` for the
  `contract`, `usage` and `examples` sections and nothing else (`obligation::suppressed`).
  `section-untouched` and `example-failing` need `git` and `cargo`; they are in the
  closed set, with their evidence, and `reconcile` does not raise them from the
  documents.
- **`raf-workplan` reconcile with a process, and verify:** `Lifecycle::open` is the
  entry point of the commands that start a process. It runs `git --version` before any
  other process and refuses a Git older than 2.30 (the Git version gate belongs to this
  entry point and not to `Gate::open`, and `change new`, `change impact` and `verify`
  do not go through it), then opens the repository; `Lifecycle::open_with` takes a
  `Gate` and any `Runner`. `Lifecycle::reconcile` returns the whole obligation list: the
  static kinds of `Workplan::reconcile` and the two that need a process. A section in
  `affects` is `section-untouched` when its authored text is the text it has at the
  merge base of `HEAD` and the default branch of `origin`: `git::default_merge_base`
  runs the three questions in order, and `blob_at` now takes only a `git::MergeBase`, a
  value that only `merge_base` makes, so a commit id from anywhere else (which `git`
  would report as an absent file) cannot be asked about; two `compile_fail` doctests pin
  that. The comparison is `lifecycle::section_digest`: the heading and the content of the
  section with the content of each generated block taken out on both sides, in LF line
  endings, so a regenerated block is not an edit, and the marker lines, fences and
  PROPOSED blocks are. A file or a section that is absent at the merge base counts as
  touched, the default branch itself reports every affected section, a merge-base file that
  exists and is not UTF-8 or does not parse as a body is an error, a blob over 1 MiB is an
  error, and a repository with no default branch is an error that names `git remote
  set-head origin --auto`. Nothing is asked of `git` when `contract_effect: none` leaves
  out every affected section. `git` names a file at a commit from the top of the work
  tree, so `Lifecycle::open` also runs `git rev-parse --show-prefix` (`git::show_prefix`,
  a `Prefix`) after the version gate and reads each document at `<prefix><path>`: a
  workspace in a subdirectory of a repository, however deep, compares correctly, a
  prefix outside the source-path pattern (a space, a non-ASCII letter) is an error and not
  a guess, a linked work tree is its own top, and a root outside a git work tree is an
  error. `example-failing` runs the example targets and documentation tests that the
  listed capabilities bind and that resolve through the executor; one that fails to build
  or run, runs nothing (a documented item with no documentation test, an item that is not
  an example), is killed at its limit or writes too much is owed, with a
  `RunProblem` in its evidence (`Needed::PassingRun` gains the field); test bindings are
  not run by `reconcile`. `lifecycle::verify` (also `Lifecycle::verify`) runs the bound
  tests and examples of a change or of every capability and returns a `VerifyReport` of
  per-binding `Evidence`: `Display` is one line a binding (`pass` or `fail`, the
  capability, the list, the path, and the counts or the reason), `passed()` is true only
  when every binding passed, a binding that does not resolve or whose value fails its
  pattern is a `fail` that never reaches `cargo`, and nothing is written. An unknown
  slug, a record that did not load, a listed capability that did not load, and (for every
  capability) any capability document that did not load are errors, as is a process that
  cannot be started. The tests use real `git` repositories (the merge-base matrix, a
  linked work tree, a local branch named like the remote one, a default branch named like
  an option), stub `git` programs that record their argv, and real `cargo` fixtures.
- **`raf-workplan` complete:** `Lifecycle::complete` is the transition from an open
  change to a delivered one, and returns a `Completion`: `Completed { removed, rewritten }`
  or `Refused { failures }`. The order is fixed. First the static conditions are judged,
  every one and with no early exit: the obligation list of `reconcile` (every kind except
  `example-failing`), the outcome of each item (a `moved` outcome names a record that
  exists), the PROPOSED blocks of the change in any capability document whether it loads
  or not, the generated blocks (`docs sync` would write nothing, from the one analysis
  `check` and `sync` use), and `check` of the repository as it will be once the writes
  are done, which is loaded through a tree that does not show the record and shows the
  rewritten generated blocks (`Opened::workplan_after`). The state rules are therefore
  judged there and not before: a `delivered` capability beside its still-open record is
  what `complete` resolves, and a capability that is not `delivered` and is listed by no
  other open record is the `no-open-record` finding, which says to move the state to
  `delivered`. The author sets the state; `complete` never edits prose. Only when no static
  condition failed are the bound tests and examples of the listed capabilities run through
  the executor, so a static failure spends no process on `cargo`; a failing example is an
  `example-failing` obligation and a failure of condition 5, a failing test is a separate
  failure, and a capability with empty `bindings.tests` and `bindings.examples` satisfies
  condition 5 only while it is `designed` or `considered`. Then the repository is opened
  again with the same `Gate` and the static conditions are judged again immediately before
  the writes, because the documents and the source can change while `cargo` runs; a
  failure, or a different set of bindings to run, refuses and names the change first. The
  writes are the rewrite of the generated blocks the removal stales (the `Changed by` rows
  of the relationship tables), through `Workplan::write`, which stages every file and
  then renames, and then, as the very last step, the removal of `work/changes/<slug>.md`;
  nothing else is written. A rewrite that fails leaves the record in place
  (`LifecycleError::Rewrite`), and a removal that fails after the rewrite names the
  files already rewritten (`LifecycleError::Remove`), so a removed record is never found
  beside stale blocks. A `Failure` is one of: an obligation (condition 1), an item
  without outcome (2), a PROPOSED block (3), a generated block or file `docs sync` would
  write or refuse (4), a bound test or a bound example that did not pass (5), a finding
  once the record is removed, or a change during the run; `Failure::condition` and
  `Failure::obligation_kind` say which. `Display` prints `refused:` and a count for each
  kind of failure (`refused: 2 obligations, 1 item without outcome, 1 stale generated
  block`), then one line for each failure that no other line repeats, and `completed:
  removed work/changes/<slug>.md` with a `rewrote <path>` line for each rewritten file.
  An unknown slug, a record or a listed capability that did not load, a process that
  cannot be started and a failing write are errors and not refusals. The tests use real
  `git` repositories and real `cargo` fixtures for the refusal of each kind of
  obligation (the record and the tree byte-identical afterwards, and the repair
  completing), each condition, the happy path (the gate clean afterwards and the
  tree's only changes the rewrite and the removal), and scripted runners for the order
  of the processes, hostile bindings, the repository changing during the run and the
  order of the writes.
- **`cargo-raf-workplan`:** the cargo subcommand of the workplan, a new workspace member
  (package and binary `cargo-raf-workplan`) with two dependencies of its own, `clap`
  (derive; the colour feature is off) and `serde_json`, both under the licences
  `deny.toml` allows with no exception and no skip. It runs as `cargo raf-workplan
  <command>` (cargo passes the argument vector `cargo-raf-workplan raf-workplan <command>`) and
  as `cargo-raf-workplan <command>`; both forms take the same arguments and give the
  same result. The commands are `check` (the findings of `Gate::try_check`, one line
  each in the library's order), `status` (the roadmap of `Workplan::status`: a row for
  each state in the order delivered, implementing, designed, considered, with the gaps
  of each implementing capability and the open changes that list it, and a row for the
  open changes; a gap is not a violation, so it exits 0), `docs sync` (the generated
  blocks of `Workplan::sync` through `Workplan::write`, `rewrote <path>` for each
  file; `--copyright <text>` and `--licence <id>` are read only when
  `docs/capabilities/index.md` has to be created, and a missing one is exit 2 that names
  the flag) and `docs preview <slug>` (each capability the change lists as it reads
  once reconciled, under a `==> <path> <==` line; it never writes). The options are
  `--root <dir>`, `--format text|json` and `-q`, each accepted before or after the
  command. Without `--root` the root is `raf_workplan::root::discover`, exactly
  `cargo metadata --format-version 1 --no-deps --frozen`, run in the current
  directory with the `cargo` named by `$CARGO` or else on `PATH`. The exit codes are 0
  (no finding), 1 (findings) and 2 (the tool could not run: a usage error, a
  directory that is not a repository, a `git` or `cargo` that cannot run, an unknown or
  unloaded change, a sync that refuses a file); standard output holds the findings in a
  stable order and standard error the diagnostics, and `-q` prints nothing but
  findings (so `status`, `docs sync` and `docs preview` print nothing under it, and a
  failure is still written to standard error). A slug is checked against the slug
  pattern of the profile when the arguments are parsed, so a slug that starts with `-`
  is a usage error, exit 2, before any process starts. `--format json` prints one JSON
  array for the run: one object for each printed record, `kind` first, then the fields
  of its kind (a rule of the document model has `path`, `section`, `line`, `key`,
  `message` and `fix`; the others are `rewrote`, `state`, `open-changes` and `preview`),
  documented in the crate documentation and pinned by tests; standard output is empty
  when the tool could not run. The binary holds no rule of its own: each command is a
  call into `raf-workplan` and a rendering of what it returns, and a test shows that
  `check` prints the findings of `Gate::workspace(..).check()` and exits 0 exactly
  when `assert_clean` does not panic. The tests run the built binary in both shapes
  of the argument vector against repositories written to a scratch directory: every
  command with exit 0, 1 and 2, `-q`, the JSON schema, the tree byte-identical after
  `check`, `status` and `docs preview`, root discovery from a subdirectory and
  `--root` overriding it, and with stub programs the exact `cargo metadata` argv
  from `$CARGO` and from `PATH`, no process before a slug that starts with `-`
  is refused, a missing `git`, and a `build.rustc` program that discovery does not run.
  The macOS and Windows CI jobs run these tests too. The change lifecycle commands
  and `verify` are described in the next entry.
- **`cargo-raf-workplan` change commands:** `change new <slug> --capability cap:<name>
  [--capability ...] [--affects cap:<name>#<section> ...] [--copyright <text> --licence
  <id>]`, `change impact <slug>`, `change reconcile <slug>`, `change complete <slug>`
  and `verify [<slug>]`, each a call into `raf-workplan` (`Workplan::new_change`,
  `Workplan::impact`, `Lifecycle::reconcile`, `Lifecycle::complete`,
  `lifecycle::verify`) and a rendering of what it returns. `change new` writes exactly
  one file and prints the library's text: the path, the PROPOSED block to place, the
  state each listed capability needs and, when the record stales a generated block, the
  note to stage the record (`git add work/changes/<slug>.md`, since the table that names it links to a file git must track) and then run `docs sync`; `--capability` and `--affects` repeat, and `--copyright` and
  `--licence` are given together or not at all (a usage error otherwise). `change
  impact` prints the capabilities, sections, bindings, dependants and linking sections.
  `change reconcile` prints one line for each obligation and exits 1 exactly when there
  is one; it writes no file in the repository (a bound example builds into the cargo
  target directory). `change complete` prints `refused:` with the counts and the lines
  of the failures, exit 1, or `completed: removed <path>` with a `rewrote <path>` line
  for each file rewritten, exit 0. `verify` prints `pass` or `fail` for each bound
  binding and exits 1 when one fails; a run with nothing to run exits 0 and says so on
  standard error. Exit 2 is the tool that could not run: a usage error, a slug that
  starts with `-` or is not a slug (refused when the arguments are parsed, before any
  process starts), a slug with no record (and, for `change new`, one that has a
  record), a record that does not load (an `outcome` that is not one), a `git` that is
  missing or older than 2.30 (`change reconcile` and `change complete` ask `git
  --version` before any other process of theirs), a repository with no default branch.
  `--format json` prints, besides the earlier kinds, `new-change`, `impact`,
  `obligation`, `refused`, `refusal` (one for each failure, with the condition it is a
  fault of, its number in the Contract and whether another line repeats it), `completed`
  and `binding` objects, documented in the crate documentation and pinned by tests. The
  tests run the built binary against a fixture repository for each command with exit 0,
  1 and 2, in both shapes of the argument vector and through a real `cargo raf-workplan`
  dispatch to a `cargo-raf-workplan` found on `PATH`, with `-q`, the JSON objects, the tree
  byte-identical after `change impact` and `change reconcile`, a slug that starts with
  `-` for every command that takes one, a stub `git` of version 2.29 (only `git
  --version` runs), the printed template placed in a capability of each of the four
  states (after following the printed guidance: a clean `check` and one
  `unresolved-proposal` line), and the whole path from `change new` to a completed
  change.
- **`raf-workplan` for the command line:** `NewChangeRequest` takes an optional
  `copyright` and `licence`; when both are set the record opens with the two SPDX
  comment lines of the frontmatter, in the form the change records of this repository
  carry them, so a record the tool created passes `make reuse`; one without the other
  is `NewChangeError::SpdxUnset` naming the missing field, and a value that is empty or
  not one line (a control character, U+2028 or U+2029 included) is `NewChangeError::SpdxInvalid`. The state guidance for a `delivered`
  capability now names both findings it avoids (`state-delivered-proposal` and
  `state-delivered-open-record`) and the one for a `designed` capability names
  `state-designed-proposal`. `NewChange::sync_needed` is now true whenever the record
  changes what a sync writes, so it is no longer silent when the target file was
  already stale. The command line reads values through accessors instead of decomposing
  them: `Finding::section`, `line` and `key`; `Workplan::open_changes` (the loaded
  records sorted by slug, as `OpenChange`) and `RoadmapEntry::open_change_slugs`;
  `StateAdvice::name`; `Condition::name`, `Failure::name`, `Failure::is_repeated_in`
  and `Completion::headline`; `VerifyReport::lines`; and `BoundOutcome::name` and
  `reason`. All are additive.
- **Workplan capabilities delivered:** the workplan document model and the
  generated documentation blocks are `delivered`, bound to the `raf-workplan` code,
  tests and examples that realise them, with their verification matrices,
  relationship tables and the catalogue generated by `make docs-sync`.
- **Workplan change lifecycle capabilities delivered:** the reconcile step, the
  completion gate and the command line are `delivered`, bound to the `raf-workplan`
  and `cargo-raf-workplan` code, tests and documentation tests that realise them, with
  their verification matrices and relationship tables. Their documents state the
  built contract: the options of `change new`, the `git` commands of `reconcile` with
  `git rev-parse --show-prefix`, the order of `complete` (static conditions, the bound
  runs, the second judgement, the rewrite of the generated blocks and the removal of
  the record), the time and output bounds of each process, the JSON encoding and the
  two forms of the command line.
- **`raf-workplan` documentation tests of an impl in another file:** rustdoc names a
  method by the module of its impl block, so a doc-test binding to a method whose
  impl block sits in another file than its type (`Workplan::sync`, whose impl is in
  `src/sync.rs` while the type is in `src/model.rs`) is listed and run under the
  module of that file, `sync::Workplan<'_>::sync`. Before, the list pass selected
  nothing and the binding was refused. An impl in an inline module of another file,
  or under another spelling of its self type, is still refused and never run wrongly.
  The module documentation of `bound` states that the proof is not a defence against
  the code it runs: output shaped like a result from a bound test, which is trusted
  workspace code, is read as the run reports it.
- **`make docs-sync`** runs `cargo-raf-workplan docs sync` with the SPDX text of a new
  capability index, in place of the `docs_sync` example of `raf-workplan`; the
  example stays.
- **`raf-okf` rule and error tags:** `Rule::ALL` and `ErrorKind::ALL` list the
  payload-free `RuleTag` and `ErrorTag` of every variant, with `Rule::kind`,
  `ErrorKind::tag` and a kebab-case `name`, so a caller can name and map every rule
  and every reader error. Both tag enums are exhaustive, and an in-crate test keeps
  each list equal to the variants it names. The change is additive.
- **`raf-source`:** indexes Rust source for other tools. A `Tree` trait with disk
  and memory backends gives every path confinement to the workspace root; package
  and target discovery finds library, binary, test, bench, example and build
  targets; the module tree follows `mod`, `#[path]` and `cfg_attr` paths; and the
  symbol and use-alias index resolves a path through renames, globs and re-exports
  with typed failures. Files are size-capped and told apart by identity, so a file
  is read and parsed once whatever spellings reach it. A token pre-scan bounds
  recursion, with one count summed over every open delimiter level that keeps an
  admitted file within half of the parse stack; the tokens of each file and the bytes a load reads, keeps in its index
  and keeps as facts are budgeted, with limits a caller can set; the walks keep
  stacks of their own; parsing runs on a dedicated stack; and committed fuzz
  targets cover the parser and a whole load of a workspace built in memory.
- **Public API of `raf-source` and `raf-okf`:** the data structs a caller reads
  (`Package`, `Target`, `SourceFile`, `Reach`, `Entry`, `SpanFact`, beside `Item`)
  are `#[non_exhaustive]`, so a later field is not a breaking change, and a `Tree`
  backend builds a listing entry with `Entry::new`. `Target` carries the test
  settings of its manifest table (`harness`, `required_features`, `test`,
  `doctest`) with cargo's defaults. `SpanFact` gives its lines as a 1-based
  half-open `lines` range, as `raf_okf::Span` does. The per-file facts the index
  is built from stay inside the crate; callers read items through the `Workspace`
  accessors. `LoadOptions` is `Clone` and not `Copy`. `raf_okf::Outcome` and
  `raf_okf::LinkTarget` are exhaustive, since the profile closes both sets.
- **Workspace scaffold:** a Cargo workspace on edition 2024 with a floating
  nightly development toolchain and a minimum supported Rust version of 1.98.1,
  shared workspace lints (missing documentation, unreachable `pub` and unsafe
  code denied, clippy pedantic), formatting and clippy settings, and a
  supply-chain policy for `cargo deny`.
- **Licensing:** first-party code is offered under `MIT OR Apache-2.0 OR
  MulanPSL-2.0` and every Markdown document under CC-BY-4.0, with the licence
  texts, a Chinese-language rendering of the licensing terms, and REUSE
  metadata checked by `reuse lint`.
- **Gates:** `make check` runs formatting, clippy, tests, release-mode tests of
  `raf-source`, documentation, `cargo deny`, REUSE, the minimum-version build, the
  fuzz harness checks and a bounded fuzz run, a `cargo check` for the Apple and
  Windows targets, the licence digests and the issue-reference gate. A pre-commit
  hook runs the fast subset on a checkout of the staged index, and a CI workflow
  runs the same gates.
- **Repository gates:** `tests/repo_gates.rs` checks the Mulan licence digests
  and the Chinese-rendering fingerprint, scans every tracked file for issue and
  pull request references and process wording, and requires `CITATION.cff` and
  the workspace package to carry one version. The gates are written in Rust, share
  one pattern set and file list with the document contract, and each rule has a
  negative fixture. `make licenses` and `make issue-refs` select them.
- **CI:** tool versions are pinned, a concurrency group cancels superseded pull
  request runs, Dependabot keeps the pinned actions current, and a
  `pre-merge-commit` hook runs the fast gates on merge commits that skip
  pre-commit.
- **Project documents:** an agent guide, contributing guide, code of conduct,
  security policy, issue and pull request templates, citation metadata and a
  release-notes configuration driven by conventional commits.
- **Brand and README:** the RAF brand guide, logo, social preview image and a
  README with the crate table and dev-dependency snippets.
- **Capability specifications:** 21 capability documents covering the census
  (normal form, fingerprints, ledger, detectors, rule API, patterns, debt
  ratchet, reference scan, command line, migration), the source index, the OKF
  profile and the workplan (document model, reconcile, completion gate, two-way
  coverage, evidence claims, entity history, generated sections, prose
  assessment, current rationale, command line), plus two architecture pages: the
  normal form and the RAF profile of OKF, which defines the seven body
  sections.
- **`raf-workplan` roadmap:** `Workplan::status` returns one `Roadmap`, computed
  from the graph: every capability grouped by state in the order `delivered`,
  `implementing`, `designed`, `considered`, each group sorted by slug. An entry
  carries the id, slug, title, description, state, document path, the link
  target beside `docs/capabilities/index.md`, the ids of the changes that list
  the capability, and for an `implementing` capability its `Gap`s: a binding
  list that is empty, or an entry that does not resolve. `Roadmap::planned` is a
  view over the `designed` and `considered` groups, not a fifth state.
- **`raf-workplan` generated blocks:** `Workplan::sync` computes the whole new
  text of every stale or missing file as a `SyncReport`, writing nothing, and
  `Workplan::write` puts a report on a disk through a temporary file and a
  rename, refusing any target that is not an existing regular file or the new
  `docs/capabilities/index.md`. Three kinds of block are generated:
  `verification-matrix` (one row per `tests` and `examples` binding, sorted by
  path, with the sections that name it), `relationships` (depends on, depended
  on by, changed by) and `catalogue` (a table per state in the order delivered,
  implementing, designed, considered, with the gaps of an implementing
  capability). `check` judges staleness with the same renderers, so a clean
  `check` is a sync with nothing to write. New finding kinds: `index-missing`,
  `generated-stale`, `generated-unknown-kind`, `generated-misplaced`,
  `index-hand-written` (which replaces `okf-parse-index-text`) and
  `mixed-line-endings`. A block is written in the line ending of the body it
  sits in; a body that mixes CRLF and LF is refused. Table cell text is escaped
  by one fixed rule. The `docs_sync` example and `make docs-sync` run a sync,
  with `--check` for a read-only comparison.
- **Document contract:** `crates/raf-docs-contract/tests/docs_contract.rs` runs in `cargo test` and
  enforces the OKF profile on every capability, change and architecture
  document: closed key sets, values, the seven sections, markers, links,
  bindings by state, and the exact capability inventory. It shares its pattern
  set and file list with the repository gates, and each rule has a negative
  fixture.
- **Security:** `SECURITY.md` states the trust model (the checked workspace is
  trusted build input) and the hardened contracts for parsing and subprocesses:
  containment, bounds, no-shell spawning and validated arguments. The
  capability specifications carry the same contracts.
- **Release notes:** each changelog entry is printed once per release.
- **Planning essay:** the original planning essay is retired; its content now
  lives in the capability documents and architecture pages.
