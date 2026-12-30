---
# SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
# SPDX-License-Identifier: CC-BY-4.0
type: Change
id: change:ledger-limit
title: Admit a ledger of sixteen MiB
description: Raise the ledger source limit to sixteen MiB and give lint receipts their own one MiB limit.
changes: [cap:census-ledger, cap:census-migration, cap:census-rule-api]
affects:
  - cap:census-ledger#contract
  - cap:census-ledger#verification
  - cap:census-migration#contract
  - cap:census-migration#constraints
  - cap:census-rule-api#contract
contract_effect: changes
items:
  - claim: "A ledger source, its serialized form and a foreign TOML ledger admit sixteen MiB, and a longer one is refused."
    outcome: implemented
  - claim: "A lint receipt and the captured diagnostics admit one MiB under their own limit, apart from the ledger limit."
    outcome: implemented
---

## Summary

A ledger holds one row for each job and variant of a workspace, and a large workspace
exceeds one MiB. The ledger limit is sixteen MiB, the size a debt record admits. Lint
receipts and diagnostics keep a one MiB limit under a separate constant. Node, depth and
string bounds are unchanged, and no stored byte changes.
