---
# SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
# SPDX-License-Identifier: CC-BY-4.0
type: Change
id: change:embedded-clones-admission
title: Admit native Source storage and the parser worker entry for embedded matching
description: Establish the worker-entry registry boundary and complete native lexing, parsing and span storage admission under the original resource account.
changes: [cap:census-embedded-clones]
affects:
  - cap:census-embedded-clones#contract
  - cap:census-embedded-clones#constraints
  - cap:census-embedded-clones#explanation
  - cap:census-embedded-clones#verification
contract_effect: changes
items:
  - claim: "Native parser worker entry establishes an owned source-registry boundary before registration; host spawn callbacks cannot silently invalidate registry occupancy, capacity or lifetime admission."
    outcome: implemented
  - claim: "The syntax tree that a native parse returns is charged to the original resource account by a bound computed before the parse and reconciled against the built tree, with exhaustion refusing actionably rather than returning partial success."
    outcome: implemented
  - claim: "The Source guard scan funds both delimiter stacks and replacement overlap through a temporary grant from the original analysis account."
    outcome: implemented
  - claim: "The syn token-buffer construction and one cursor pass of each native parse in the embedded analysis are debited to the original work grant before any parser callback runs: N + G + 1 buffer entries for N token-tree nodes and G groups, at 20 work units per entry (16 for construction and 4 for one cursor pass), cumulative, with exhaustion refusing at the file rather than returning partial success. Both factors are declared cost constants of the Census work scale, not measured or proven parser step counts."
    outcome: implemented
  - claim: "Native parser work beyond the token-buffer construction and one cursor pass is metered: repeated lookahead peeks at one position, fork re-scans, the buffers of nested parser entries, syntax-tree and error construction, and the drop of the buffer. It is metered under the original resource account, with exhaustion refusing actionably rather than returning partial success."
    outcome: implemented
---

## Summary

Discovery, proof, reporting and adoption charge the original resource account.
Every parser worker establishes its source-registry boundary at entry, and the
syntax tree that a native parse returns, the value `syn::parse2` builds in
`raf-source`'s parse step, is charged to that account by a bound computed before
the parse and reconciled against the built tree. The capability states the
bound, its measured basis and what it misses.

Before the parser runs, the same admission debits the token-buffer
construction and one cursor pass of the parse to the original work grant:
`N + G + 1` entries for `N` token-tree nodes and `G` groups, at 20 work units
per entry. Both factors are declared cost constants, not measured or proven
parser step counts. The rest of the native parser work has no charge: repeated
lookahead peeks, fork re-scans, nested parser entries, syntax-tree and error
construction, and the drop of the buffer. Its item stays open in this record.
