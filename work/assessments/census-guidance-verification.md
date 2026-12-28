---
# SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
# SPDX-License-Identifier: CC-BY-4.0
type: Assessment
id: assessment:census-guidance-verification
subject: cap:census-guidance#verification
inputs:
  - kind: section
    name: cap:census-guidance#verification
    digest: c5376e95673b44f1167669234563e645d87cbf48a9f4d96d2003661c599163c0
  - kind: symbol
    name: cargo_raf_census::guidance::run
    digest: 7797233f8872f48ab9dd0d068fe4fc0a7a002db06f7ffca27335d667853af5b3
  - kind: symbol
    name: raf_census::CrateGuidance
    digest: f40cbdfa8a56168d7c638829f5211bbced4a7acfc424ad431e99a719bdc1da61
  - kind: symbol
    name: raf_census::CrateGuidance::discover
    digest: ccf9a81f67f71e74a1813c348b9c31a41987fe90332000023e4c2e3b7ce64c5c
  - kind: symbol
    name: raf_census::CrateGuidance::inventory
    digest: 5d4dfc5b3d8255e3d9ac5e5ed8db70cf39604dabebeef52b6e15d6de75f5b231
  - kind: symbol
    name: raf_census::CrateGuidance::open
    digest: ffe474958c67ca452fb28eeafcd8d02db6f927a1c5b5fdf24de090ada73704a2
  - kind: symbol
    name: raf_census::GuidanceSources
    digest: 3cdc9f37abb1ac4ece0b9f14fa1abf3bae4890f9425ce27b365b9b219bdcf4c2
  - kind: symbol
    name: raf_source::MemberDependencies
    digest: dac1a2224dec525081014f1cdc26a7f691ffcfa1f53f31a979a2e7d889ae2e36
  - kind: symbol
    name: raf_source::Workspace::member_dependencies
    digest: cd8fb61005f4843facc0a9d291e2aa8ae082f365b9869c9ee0c90c64fcc1dfa7
verdict: accepted
by: agent
---
