---
# SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
# SPDX-License-Identifier: CC-BY-4.0
type: Assessment
id: assessment:census-embedded-clones-verification
subject: cap:census-embedded-clones#verification
inputs:
  - kind: section
    name: cap:census-embedded-clones#verification
    digest: e59dc41d276d0baa6608a47a9c9351e29e202a6ffab998d1c9b0f5a54bb4a285
  - kind: symbol
    name: cargo_raf_census::embedded
    digest: 9a18197414f80824d1aec650b1b230da43c5021202f42fe531830df62c3baf11
  - kind: symbol
    name: raf_census::embedded
    digest: fb185a61e8ba6e6bc0f564819040324d08a344be355a915f21eeea641d947636
  - kind: symbol
    name: raf_census::embedded::analysis::Analysis
    digest: 952a30569a2c8ae5adb900d1d24ed71d0a0b2fa4710eebb1185064899f3977e3
  - kind: symbol
    name: raf_census::embedded::analysis::SyntaxExcess
    digest: bce9c0e2d4e524fb5e67d32dbd6cbe947931e515a794e81495fdb1fbe20f43b6
  - kind: symbol
    name: raf_census::embedded::collect::function
    digest: d1ffecd2a096370d97fb9e8b9e9a50e74f90ee55dc32bf7c1a90855ee5bafb39
  - kind: symbol
    name: raf_census::embedded::context::Ancestry
    digest: 91cc06bbbea41cde42d0bcf50a8087d92a0e1a7e1a67e682d74ed457aa0dff9f
  - kind: symbol
    name: raf_census::embedded::coordinates::Coordinates
    digest: be92ba7fbf2454d097904b52f6252bfe9161c61b99df4c5350dfefd642f53a7f
  - kind: symbol
    name: raf_census::embedded::debt::Record
    digest: a86731d27809f2b37b95272131a2d555dbc3b1716b8bb70ab70bcca81e560884
  - kind: symbol
    name: raf_census::embedded::derives::ImplementationsOnlyMacro
    digest: 04ba386c6d0bddf310b565926de66652b814da9feee1b1a6b59e1a9989c9a8bb
  - kind: symbol
    name: raf_census::embedded::error::Error
    digest: d63e91622544eb6dde8c35ac6c1e3e0d120dbc2f5349263e6038ce5e7fcd1298
  - kind: symbol
    name: raf_census::embedded::error::InspectionError
    digest: a521402ea6bd519724ea1e64517a9fc672829a73a13927efa6841b0f13624a8a
  - kind: symbol
    name: raf_census::embedded::error::InspectionError::cause
    digest: 5a852820596e132183c9c455e39af98e6fd20fb1e9670ec332d1b41911101310
  - kind: symbol
    name: raf_census::embedded::identity::endpoint
    digest: 82a9c6f5f539821441b047fe95b5dad10bc51aa9e7d53cbdc9d010997918ab93
  - kind: symbol
    name: raf_census::embedded::native_spans
    digest: bbe15c666591717fc7c8beca3d9d5cd73071c9ddb2359427447a90776987fd71
  - kind: symbol
    name: raf_census::embedded::options::Options
    digest: bd1a43157da5cd13fc2629856df88ffc422b3578eba56ca9b44bae68f8bd2e4e
  - kind: symbol
    name: raf_census::embedded::pairing::find
    digest: 9b1e14dbd661b9b03b9fd68604ed3df91c50b10f65f31629fd4bb0d13fe6d057
  - kind: symbol
    name: raf_census::embedded::policy::eligible
    digest: 5c40da54831fd1738ea8a60a0771b28d2485f5a7c39840b2ba0ea7bd4f5e05e2
  - kind: symbol
    name: raf_census::embedded::proof::digest
    digest: 0a4ab86526fcb502115a486915c3056392d460ee80ba8599953e74d95c3625fd
  - kind: symbol
    name: raf_census::embedded::publication::write_debt
    digest: 961de6431b67b996439f4e9f70de4b264f860377fded02392a8717ead97f661b
  - kind: symbol
    name: raf_census::embedded::regions::admit
    digest: 769a5432ebf6235df2fd566b9a6f935b219956ba66aa4ba2c9f713d497b80dc3
  - kind: symbol
    name: raf_census::embedded::report
    digest: e967dbb089de5a4b186a4f57d48172b3bf5dff8fddd1876b1315720db0e8bee6
  - kind: symbol
    name: raf_census::embedded::run::Run
    digest: 799f87351cfeca93db59ce835b4d702d66c3aba02b67bc26819ff800c98c1434
  - kind: symbol
    name: raf_census::embedded::run::Run::syntax_excesses
    digest: 7b489a70918f21fca4385811096cb54a4e4ce1811d533e8d2324e7325e6445ca
  - kind: symbol
    name: raf_census::embedded::tokens::inventory
    digest: b441f9135859ca2b5c806e22f005f7b6d02fbc50ccea5c227b86adcbc2058b9f
  - kind: symbol
    name: raf_census::embedded::tokens::join
    digest: f95df8a71f4d46af3addc2b8f9a479bbaa3176aac01bc2b75c90955d2215e136
  - kind: symbol
    name: raf_census::embedded::views
    digest: a01da73d72de3fd7921973f43325bc316791cb95c4b5805566b39e477a5d4d34
  - kind: symbol
    name: raf_census::embedded::workspace::collect_with
    digest: b3784abfe416aae4b06fadd6729229bb3c9ad582541b6b34399298f37a68d10c
  - kind: symbol
    name: raf_source::syntax_storage::SYNTAX_NODE_SIZES
    digest: 4f326d0dfb8ddc8dce53e9844012db5e53527c89378f2641fe1511f0205942e8
  - kind: symbol
    name: raf_source::syntax_storage::SyntaxBound
    digest: cb22bdd68d556de9e8bf4358d6be413602544bf94589ed6dbc6aac8e4e5e52e6
  - kind: symbol
    name: raf_source::syntax_storage::syntax_held
    digest: a9f208ca5d3128541cfeb6e44036130de7596532225af3cc093dd92c4e30084b
verdict: accepted
by: agent
---
