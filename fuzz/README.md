<!-- SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca> -->
<!-- SPDX-License-Identifier: CC-BY-4.0 -->

# Fuzz harness

This directory is its own cargo-fuzz workspace with its own lockfile. It consumes the
workspace libraries by path.

## Dependency skills

The reviewed skill for `raf-census` is recorded in [`raf-skills.ttl`](raf-skills.ttl).
Sync installs it, together with `raf-discovery`, into `.agents/skills` and `.claude/skills`.
Run the sync from the repository root after building the census CLI:

```sh
cargo build --locked -p cargo-raf-census
"${CARGO_TARGET_DIR:-target}/debug/cargo-raf-census" discovery-skills --workspace fuzz \
  --local raf-okf=. --local raf-source=. --local raf-census=. --local raf-fixtures=. \
  --sync
```

Each `--local` grant names the repository root. A grant that names a crate directory
cannot inherit `edition` and `version` from the root `[workspace.package]`, so discovery
refuses it. A second sync reports no `installed` lines when nothing changed. A stale
approval stops the sync before it publishes a copy.

The root workspace keeps its own policy in `raf-skills.ttl` at the repository root.
