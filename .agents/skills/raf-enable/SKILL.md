---
# SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
# SPDX-License-Identifier: CC-BY-4.0
name: raf-enable
description: Make a Rust crate discoverable to RAF consumers. Use for raf-enable with an optional Cargo package name, or to create or update raf.ttl, bundled skills, supporting Rust examples, optimization guidance and package checks.
---

# Enable a Rust crate for RAF

Invoke as `$raf-enable [crate-name]` or ask to enable a crate by Cargo package name.
Complete the provider changes and verify the consumer experience.

## Select the package

Read the repository rules, manifests and public contract. Resolve a supplied
name against workspace packages. Without a name, use the package containing
the current directory or the sole workspace package. If several remain,
ask which one. Do not change every workspace member by default.

Read the selected library's public exports, feature flags, tests, examples,
existing `raf.ttl`, guide and skills. Inspect Cargo packaging rules and any
release inventory. Preserve existing identifiers and unrelated content.
Check the current implementation before repeating a claim in an existing file.

## Describe the provider

Create or update `raf.ttl` beside the package manifest. Use RDF 1.2 Turtle
and the repository's license header. This example describes a fictional
crate. Replace every value with verified information.

```turtle
VERSION "1.2"
PREFIX raf: <https://blackcatinformatics.ca/raf/report/1#>
<> raf:schema "raf-providers-1" .
<#example-hex> raf:provider "example-hex" ;
    raf:summary "Encode bytes as lowercase hexadecimal" ;
    raf:guide "https://example.org/example-hex/usage" ;
    raf:entryPoint "example_hex::encode" ;
    raf:package "hex" ;
    raf:caveat "Check case, output allocation and error handling." .
```

Use the published Cargo name for the provider and competing packages.
Name indexed public Rust paths for each entry point. Give each operation
a distinct stable slug. State exactly which behavior overlaps, where it
differs and what the consumer must verify. Omit `raf:package` when there is
no substantiated competitor. A descriptive record can stand alone.
Use `raf:action "adopt"` for a helper that keeps the other dependency.

For a hand-written equivalent, use a separate offer with a supported Census
detector or one precise matcher such as `raf:call` or `raf:typePath`. Test a
real match and a nearby nonmatch. Keep enforcement, baseline and installation
trust in the consumer. Never add an invented competitor or an enforcement
level to make the provider look more useful.

## Teach one concrete operation

Create or update `skills/NAME/SKILL.md` inside the crate. Choose a distinctive
lowercase hyphenated name, normally prefixed by the package. Keep the file
self-contained and portable. Begin with YAML frontmatter.

```markdown
---
name: example-hex-encoding
description: Use when encoding byte slices as lowercase hex or reducing temporary strings in an encoding loop.
---

Check whether the caller needs uppercase output. For lowercase output,
call the documented encoder and test empty input and a leading zero byte.
```

Describe the actual decision, exact imports, features, smallest useful Rust
example, failure modes and a focused verification command. Put long examples
in `references/*.md` under that skill. Give each extra skill a distinct
trigger. Avoid agent-specific commands, secrets, permission requests and
automatic execution. Add or improve root `OPTIMIZATION.md` when there is a
specific performance decision. Open with when to read it. Document workload,
tradeoffs and measured evidence. Do not invent a benchmark result.

Make the supporting code real. Reuse a tested example or add a compiling
doctest, example or focused regression for the operation. Fix broken examples
and genuine integration gaps within the crate's contract. Preserve public
semantics and avoid unrelated dependencies or speculative APIs. Update
package include lists, license records, release inventories and documentation
links where required. Keep skills and references in the published crate.

## Verify the result

Use a Census executable with both `deps` and `discovery-skills`. In RAF itself
build it with `make deps-build` and use `target/debug/cargo-raf-census`.
Use the selected package name for `PACKAGE`.

1. Run the relevant Rust tests or doctests with the repository's locked
   settings. Run `cargo raf-census deps validate-provider` at the provider
   workspace root. Check each offered entry point and caveat.
2. Run `cargo package --locked --list -p PACKAGE` and inspect the actual list
   for `raf.ttl`, the skill, references and any optimization guide. Follow
   repository rules for packaging a dirty checkout. Do not publish a release.
3. Use a controlled consumer with a direct dependency on the selected
   package and a matching lockfile. Grant `--local PACKAGE=PATH` for an
   external path, or `--git URL=PATH` for a locked Git checkout. Run
   `cargo raf-census discovery-skills --dependency PACKAGE --task "specific goal"`.
   Open the reported digest with `--open` and read a reference when present.
   Keep the same source grants on each command. Verify that the result tells
   a developer why and when to use the crate.
4. For offers with matchers, run `cargo raf-census deps scan --catalog PATH`
   in a controlled consumer and verify the intended findings and nonmatches.
   Test installation only in a disposable consumer or with explicit approval
   of the exact skill. Never grant trust in other repositories.
5. Run the required local gates. Report the selected package, files shipped,
   checks and any unverified claims. A second run should preserve correct
   files and make no cosmetic churn.
<!-- raf-skill-sha256 4ce28bf34cc8f39ab5c6b01b5744bd09097dcec5424769d378729c57a3184af1 -->
