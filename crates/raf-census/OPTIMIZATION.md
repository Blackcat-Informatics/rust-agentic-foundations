<!-- SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca> -->
<!-- SPDX-License-Identifier: CC-BY-4.0 -->

# Choosing a Census query

Read this when dependency guidance feels slow in a large Rust workspace or an agent needs advice for only one crate.

Use `cargo raf-census discovery-skills --dependency PACKAGE` to limit archive
verification and decompression to that direct dependency. Keep the selector
when opening the document. Discovery reads member manifests and the lockfile
without building the Rust symbol index. Use `--file` for ranking. It reads the
selected file even when the source does not parse.

For inspection of hand-written alternatives use `cargo raf-census deps scan`
instead. A provider with source matchers needs the workspace source index.
For a declaration-only survey, supply a catalog containing only declaration
offers. That avoids building the Census of function bodies. Keep all policy
sources for enforcement.
