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
  - claim: "The syntax tree that a native parse returns is charged to the item budget at the file's canonical grant, from the held-size estimate of the built tree, with exhaustion refusing actionably rather than returning partial success. The estimate omits vector capacity and transient storage and can double-count inline nodes. Each speculative tree is reported with its held size before the canonical decision; parked siblings whose trees, with the canonical tree, exceed the speculative ceiling are drained and re-parsed when their turn comes. The reservation bounds parked trees only. It is not charged to the item budget, and a speculative tree cancelled before its grant is not charged to that budget. This item is open until those cases are covered."
  - claim: "The Source guard scan funds both delimiter stacks and replacement overlap through a temporary grant from the original analysis account."
    outcome: implemented
  - claim: "The syn token-buffer construction and cursor pass of a native parse on the production Census path are debited to the original resource account before any parser callback runs: N + G + 1 buffer entries for N token-tree nodes and G groups, at 20 work units per entry (16 for construction and 4 for one cursor pass), cumulative, with exhaustion refusing at the file rather than returning partial success. Both factors are declared cost constants of this crate's work scale, not values derived from a measured or proven parser step count."
    outcome: implemented
  - claim: "Native parser work beyond the buffer construction and one cursor pass, namely fork-based backtracking in the pinned syn parser, is metered under the original resource account. This is open: no charge for it exists, and the measured contract does not yet cover it."
---

## Summary

Discovery, proof, reporting and adoption charge the original resource account.
Every parser worker establishes its source-registry boundary at entry. The
syntax tree that a native parse returns, the value `syn::parse2` builds in
`raf-source`'s parse step, is charged to the item budget at its file's canonical
grant from the held-size estimate of the built tree. That estimate omits vector
capacity and transient storage, can double-count inline nodes, and a speculative
parse cancelled before its grant is not charged to the item budget.

Each speculative worker reports the held size of its built tree before it waits
for a grant. Before the canonical grant, the scheduler drains parked siblings
only when their trees, with the canonical tree, exceed the speculative ceiling.
The drained siblings are re-parsed when their turn comes. Parked trees are
bounded by that ceiling; they are not charged to the item budget.

On the production Census path, the parser's pass over each measured token stream
is charged to the original analysis meter before the parser callbacks run. That
debit covers the syn token buffer construction and one cursor pass:
`N + G + 1` entries for `N` token-tree nodes and `G` groups (`buffer.rs`,
`TokenBuffer::new2`), at 20 units per entry (16 construction, 4 cursor), added to
the literal conversion work. Both factors are declared cost constants, not
measured or proven parser step counts. Storage for that pass is prepaid before
parsing and refunded only after the worker joins. Fork-based backtracking has no
charge yet and remains open as its own item. Items 2 and 5 stay open until the
estimate is replaced by a measured or reserved account that covers the
overlapping, cancelled and backtracking cases.
