<!-- SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca> -->
<!-- SPDX-License-Identifier: CC-BY-4.0 -->

# Supported targets

Through the 0.10 release, RAF supports and qualifies the primary native Linux
target used by its standard repository gates.

Other operating systems, secondary Linux architectures and ABIs, and foreign
execution runtimes are outside this release scope. The cross-target checks are
the Apple compile and the hosted macOS build and test described below.
Additional targets will be reassessed after the 0.10 release. That reassessment
determines any additional support.

Native libraries, binaries, tests, benchmarks, examples and build scripts remain
covered. The stable minimum supported Rust version and the development nightly
are compiler versions for the same primary target. Static documentation output
and browser verification on Linux remain covered.

Source analysis may read target-conditional Rust declarations on Linux. Those
declarations describe input syntax and configuration; they do not establish
execution support or qualification for another target. Existing platform
adapters may remain in source without additional support claims.

The `cross-check` gate compiles `raf-source` for `x86_64-apple-darwin`. That
compilation is a build check only and establishes no execution or qualification
claim. The speculative module walk runs only on Linux, where a parallel parser
exists. Every other target walks the same modules, in the same order and with
the same results, without it.

Hosted CI jobs build the workspace on macOS for each commit on main that changes
code, and for a pull request that changes macOS code. They run its
library, binary, test and documentation test targets there; examples compile but
do not run. The jobs find platform failures; they do not qualify macOS. Lint
capture, descriptor-relative publication and the `parallel_cost` example refuse
on macOS with a named error, and tests whose subject is such a refused operation
are reported as ignored there.

Published workspace members configure docs.rs with
`default-target = "x86_64-unknown-linux-gnu"` and `targets = []`. The empty list
restricts that host to the default target; omitting the metadata would build
multiple targets. See the [docs.rs metadata contract](https://docs.rs/about/metadata).

Docs.rs [permits documentation JavaScript without guaranteeing its compatibility](https://docs.rs/about).
Interactive hosting therefore requires its own evidence. Its [downloaded Rustdoc archives](https://docs.rs/about/download)
omit shared toolchain assets and retain host-specific asset paths, so they require
processing before offline use. RAF's self-contained standalone diagram bundle
has a separate offline publication contract.

The [development guide](../CONTRIBUTING.md) states the required native checks.
