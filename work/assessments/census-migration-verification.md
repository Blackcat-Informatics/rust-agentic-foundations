---
# SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
# SPDX-License-Identifier: CC-BY-4.0
type: Assessment
id: assessment:census-migration-verification
subject: cap:census-migration#verification
inputs:
  - kind: section
    name: cap:census-migration#verification
    digest: e1ecd4b35c9a591d978a584968e1b3d48e2b8233be8a994136632648127664a1
  - kind: symbol
    name: cargo_raf_census::bin_crate::cargo_raf_census::main
    digest: 9ad00c1e9220634d4a2b8f4bb1f4d6ac8a000b2a47e0bba5f0d8078638a1fc2e
  - kind: symbol
    name: cargo_raf_census::cli
    digest: 4791560b69c465d6dacc037ef00919586b17c0dbbc2242758a3dbd9409050920
  - kind: symbol
    name: cargo_raf_census::command
    digest: 59790bb28b99a3ef67ae95dbda71541932f3312f12f651b80cea4e7002e52df8
  - kind: symbol
    name: raf_census::ForeignField
    digest: ebd6fd21ce8d57aa961b445fc5759723901623cfa75ea3b47d088a33eb223e79
  - kind: symbol
    name: raf_census::ForeignLedgerAdapter
    digest: 49e905e6d6d0eb8ed6592aef9309c62e4d0b23b28fda185f0b988ca60dcfc7bf
  - kind: symbol
    name: raf_census::MAX_INDEX_BYTES
    digest: efed7ed0974ed665e9f3871c20d5db193a9fed4bb3d1e065723002a833619423
  - kind: symbol
    name: raf_census::Migration
    digest: a4b1700f9a59e69ba8b39c160bb236149fedd0f144060174483147a9ca8db047
  - kind: symbol
    name: raf_census::MigrationInput
    digest: 987b7c19088c8d8a1e31e5a7f6e107733f4162fd1aa6f7a2f945a92915c0703c
  - kind: symbol
    name: raf_census::ReportKind
    digest: 84696d630f1c00593a88198963a388cb8b62193094fe9e9cc9b4e5d70aa78e58
  - kind: symbol
    name: raf_census::ReportKind::max_bytes
    digest: 1e22feac727b166f138d2dfb7751f7403395a978a674f62c17f941cbe6629cce
  - kind: symbol
    name: raf_census::UnmappedRow
    digest: d88de92b0beefbf7e1559f7bbc139e4066bc0292bae5970c6e596d424bc0d599
  - kind: symbol
    name: raf_census::gate::migrate
    digest: 272ed66709b8a5e37a805a37d2206858add56809facaf6576eec9205fb7d8765
  - kind: symbol
    name: raf_census::migrate_index
    digest: 4b647b987c857e0b8879a5d2cfd0f7c9b1738f63c70635ef330e17533c92203e
  - kind: symbol
    name: raf_census::migrate_legacy
    digest: 5064a3635784908a42d1f77c635c5fe1505ce393ad8db54cd91d665eb2802eab
  - kind: symbol
    name: raf_census::migrate_legacy_with_extensions
    digest: 588257711d14e630e96fdf62920d8e1d07f4f473295289b6af1cec4f5eb1c102
  - kind: symbol
    name: raf_census::upgrade_report_form
    digest: b186dc8e88fff21b6d0c4a2b81208215910914949ff30fbd6c177242196a2445
verdict: accepted
by: agent
---
