---
# SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
# SPDX-License-Identifier: CC-BY-4.0
type: Assessment
id: assessment:census-dependencies-verification
subject: cap:census-dependencies#verification
inputs:
  - kind: section
    name: cap:census-dependencies#verification
    digest: 94093d7c3d25d2dc59948c2b2a0942c0ba83a91db1fba89bd8bb28efe4e7ca00
  - kind: symbol
    name: cargo_raf_census::deps::run
    digest: bb006ab7945497687a050fa96d55a91a1ba8acf3499c05931c4dfb27a0cdc283
  - kind: symbol
    name: raf_census::DependencyGate
    digest: a89c105d9e5c7d0f46ab1f73416a55361cec0f02de315119524681d04ac5452f
  - kind: symbol
    name: raf_census::DependencyGate::check
    digest: f1e9ff54d5fc376a97d930f51807d522d9ebc7a2e5d22189e4cd4e51f3d9f0bc
  - kind: symbol
    name: raf_census::DependencyGate::load
    digest: 0554fd1e53f74950b375caee6df5aec01660213d7327475fdb908515f27ce1ed
  - kind: symbol
    name: raf_census::DependencyGate::providers
    digest: eadf0c5122481521ad7d8ac2f69e1eff755384d468b8076baeb4e148c480b750
  - kind: symbol
    name: raf_census::DependencyGate::snapshot
    digest: a08a5e61cbc99d787fa097b00e1399aa8433a4f806d13f17691b2e73590f97dc
  - kind: symbol
    name: raf_census::DependencyReport
    digest: b024b3db11270a92a6405497db37745e700f6b94d35abdb88794aa204fcc4c24
  - kind: symbol
    name: raf_source::Workspace::member_packages
    digest: 860e0f9d6f177b9315e824f826e9966fd75dd82ca2cdd46920aa74f395feaeaf
verdict: accepted
by: agent
---
