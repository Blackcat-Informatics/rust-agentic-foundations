---
# SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
# SPDX-License-Identifier: CC-BY-4.0
type: Capability
id: cap:census-guidance
title: Discover and install crate guidance
description: Find relevant skills and performance guides in direct dependencies and install approved skills in a consumer repository.
state: delivered
bindings:
  code:
    - raf_census::CrateGuidance
    - raf_census::CrateGuidance::discover
    - raf_census::CrateGuidance::open
    - raf_census::CrateGuidance::inventory
    - raf_census::GuidanceSources
    - raf_source::MemberDependencies
    - raf_source::Workspace::member_dependencies
    - cargo_raf_census::guidance::run
  tests:
    - cargo_raf_census::test_crate::guidance::locked_guidance_is_ranked_and_opened_on_demand
    - cargo_raf_census::test_crate::guidance::sync_binds_approvals_and_preserves_other_skills
    - raf_census::publication::tests::retirement_preserves_a_racing_save
  examples:
    - raf_census::CrateGuidance::discover
depends: [cap:census-dependencies, cap:source-index]
---

## Purpose

Help a developer or coding agent find the instructions for the actual version of a Rust dependency without searching Cargo caches.

## Contract

**Discovery.** Census selects direct dependency declarations of workspace
members, including inherited, renamed, build, development and target
dependencies. It matches outgoing lock rows without evaluating features.
It reads workspace members from the working tree, registry archives by lock
checksum and explicitly granted Git repositories at the locked commit.
<!-- raf:tested-by cargo_raf_census::test_crate::guidance::locked_guidance_is_ranked_and_opened_on_demand -->

**Relevance.** The inventory shows package, version, document location,
summary, selection reasons and an open command. A file mention of the
dependency alias, ownership by the enclosing workspace member and words
in the goal increase relevance. Performance goals favor optimization guides.
These are text hints, including comments and incomplete edits.
<!-- raf:tested-by cargo_raf_census::test_crate::guidance::locked_guidance_is_ranked_and_opened_on_demand -->

**Approval.** Only the consumer can install a crate skill. Bind its name
and package to the exact digest shown in the inventory. This digest covers
package, version, source identity, document location, instructions and
Markdown references. A changed digest requires review and a policy update.
A stale approval stops sync before publication. Remove the approval and
sync to retire the installed copy.
<!-- raf:tested-by cargo_raf_census::test_crate::guidance::sync_binds_approvals_and_preserves_other_skills -->

**Installation.** Sync installs the built-in discovery skill and approved
Markdown entry points. It reads only selected providers. An unchanged sync
makes no writes. An edited or unowned file at a destination blocks replacement.
Removing an approval or destination retires unchanged managed files. The
trailing digest identifies generated copies and detects local edits.
<!-- raf:tested-by cargo_raf_census::test_crate::guidance::sync_binds_approvals_and_preserves_other_skills -->

## Usage

Run `cargo raf-census discovery-skills` at the workspace root. For a library
survey use `raf_census::CrateGuidance::discover`. Narrow a query with
`--dependency PACKAGE`. Keep `--workspace PATH`, `--cache CACHE`, `--git URL=PATH`
and `--local PACKAGE=PATH` grants on subsequent reads. Supply a checkout
containing the Git commit or a local Cargo root containing the package.
The cache contains Cargo's per-index directories. Run `cargo fetch --locked`
on a trusted host if registry archives are missing.

Add `cargo raf-census discovery-skills --sync` to trusted repository setup
and the dependency update command. Review the consumer policy before
running setup. With no policy this installs only `raf-discovery` in
`.agents/skills`. Reload the agent's skill inventory after installation.
For agents that read project instructions, add this sentence to the
instructions they load.

> Before changing Rust code, run `cargo raf-census discovery-skills --file PATH --task "goal"` and open the relevant guidance with the printed command.

In RAF, `make hooks` installs Git hooks on every host. On Linux it first
runs `make skills` with the local executable.
[RAF's policy](../../raf-skills.ttl) installs
[raf-enable](../../crates/raf-census/skills/raf-enable/SKILL.md) from
`raf-census`. Ask to enable the current crate or supply its Cargo name.

## Examples

For a consumer that encodes records, run these commands from its root.
Use the actual digest from the first command. Append a reference only
when the skill lists that document.

```sh
cargo raf-census discovery-skills --file src/export.rs --task "reduce allocations"
cargo raf-census discovery-skills --dependency codec --open DIGEST
cargo raf-census discovery-skills --dependency codec --open DIGEST --reference references/batch.md
```

To install the reviewed skill by name, create `raf-skills.ttl`, replace
`DIGEST` and run sync. Supported roots are `.agents/skills`, `.claude/skills`,
`.github/skills`, `.gemini/skills` and `.cursor/skills`.

```turtle
VERSION "1.2"
PREFIX raf: <https://blackcatinformatics.ca/raf/report/1#>
<> raf:schema "raf-skills-1" ; raf:target ".agents/skills", ".claude/skills" .
<#codec-batching> raf:package "codec" ; raf:digest "DIGEST" .
```

## Constraints

- Ship `OPTIMIZATION.md` or `SKILL.md` beside the crate manifest, or use
  `skills/NAME/SKILL.md` or a supported skill root inside the package.
  Use a lowercase slug and a description in YAML frontmatter. The directory
  name must match the skill for nested skills. Confirm Cargo packages the
  documents. No [provider file](census-dependencies.md) is required for discovery.
  <!-- raf:tested-by cargo_raf_census::test_crate::guidance::locked_guidance_is_ranked_and_opened_on_demand -->
- Read at most 256 KiB per Markdown document and 8 MiB across a survey.
  The survey admits up to 512 guides and 512 reference entries per skill.
  Only Markdown files below the skill's `references` directory can be
  opened as references. Installation leaves these in the source and gives
  a read command. It never installs scripts.
  <!-- raf:tested-by cargo_raf_census::test_crate::guidance::locked_guidance_is_ranked_and_opened_on_demand -->
- Run sync on Linux. Publication is atomic per file. Repeat after repairing
  an interrupted sync. Retirement moves the file to `.raf-skill.retiring`
  in the same directory and checks its identity and contents before deletion.
  On a mismatch, RAF restores the moved entry without replacing a newer
  save. Close in-place writers before sync. Directory locking coordinates
  RAF writers only. A process holding an open descriptor can still write
  to the detached file after the last check.
  If the recovery file remains, inspect both files, preserve
  any edits and move the recovery file aside before retrying.
  A repository must review its own policy and generated
  files before trusting them. A digest binds content and cannot authenticate
  the author.
  <!-- raf:tested-by cargo_raf_census::test_crate::guidance::sync_binds_approvals_and_preserves_other_skills,raf_census::publication::tests::retirement_preserves_a_racing_save -->

## Explanation

A short index gives agents enough context to choose a guide without loading
every instruction. The command also works for tools without a skill loader.
Discovery starts no processes and cannot establish whether an agent applied
advice. A repository decides which instructions can load by name.

## Verification

Run `cargo test --locked -p cargo-raf-census --test guidance` for locked
archive discovery, contextual selection, reference containment and approved
installation. Run `make skills` twice to verify the checked-in copies stay
unchanged.

<!-- raf:generated:verification-matrix -->
| Item | Kind | Section |
| --- | --- | --- |
| `cargo_raf_census::test_crate::guidance::locked_guidance_is_ranked_and_opened_on_demand` | test | [Contract](#contract), [Constraints](#constraints) |
| `cargo_raf_census::test_crate::guidance::sync_binds_approvals_and_preserves_other_skills` | test | [Contract](#contract), [Constraints](#constraints) |
| `raf_census::CrateGuidance::discover` | doctest | [Usage](#usage) |
| `raf_census::publication::tests::retirement_preserves_a_racing_save` | test | [Constraints](#constraints) |
<!-- raf:generated:end -->

<!-- raf:generated:relationships -->
| Relation | Capability |
| --- | --- |
| Depends on | [census-dependencies](./census-dependencies.md) |
| Depends on | [source-index](./source-index.md) |
<!-- raf:generated:end -->
