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
    digest: fe8ac1dc5f69c7178ca1b6d7c8eacabc1bcc009400724463caa3dfb7c0b888b1
  - kind: symbol
    name: raf_census::DependencyGate::check
    digest: 2ac7864ed1d3fded610b5e3b93065a03d0488097d896555676e1be58912b0125
  - kind: symbol
    name: raf_census::DependencyGate::load
    digest: 2178ae12d43448a383d222ede5c555ade373189e85eb6b6db22ae59e457f966f
  - kind: symbol
    name: raf_census::DependencyGate::providers
    digest: eadf0c5122481521ad7d8ac2f69e1eff755384d468b8076baeb4e148c480b750
  - kind: symbol
    name: raf_census::DependencyGate::snapshot
    digest: 591e913adc1daf4708f10f6bd1b517c72b8d574a64acc8db225226271f9707ea
  - kind: symbol
    name: raf_census::DependencyReport
    digest: b024b3db11270a92a6405497db37745e700f6b94d35abdb88794aa204fcc4c24
  - kind: symbol
    name: raf_source::Workspace::member_packages
    digest: 860e0f9d6f177b9315e824f826e9966fd75dd82ca2cdd46920aa74f395feaeaf
verdict: accepted
by: agent
---
