---
# SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
# SPDX-License-Identifier: CC-BY-4.0
type: Assessment
id: assessment:census-reference-scan-verification
subject: cap:census-reference-scan#verification
inputs:
  - kind: section
    name: cap:census-reference-scan#verification
    digest: 87763445658e838ec3ae2231e24ed99ea03514c990687033d7712485380615e7
  - kind: symbol
    name: raf_census::ArchiveCache
    digest: e5c3e45db9221f00ace57803096fe0f3a9ecc8a8489cb60eec94c90a2319b937
  - kind: symbol
    name: raf_census::ExternalReference
    digest: dff9ba21af812a6448881bf2fda85215d82d533591e85489c9f8e454bc9ba7ce
  - kind: symbol
    name: raf_census::Gate::check_locked_registry
    digest: 18e567345b54ab6eb659d1b79f54e0ceca2a8c00039567bcd1030a2cb845a3cf
  - kind: symbol
    name: raf_census::Gate::check_registry
    digest: 05eb63c9aea832829651a47e4007ab6dfed7e1562a6e52f3a0b275b97fd7d10e
  - kind: symbol
    name: raf_census::Gate::check_tree_with_references
    digest: f3326842d33589a53ec2f00346d0a7ae9018d5839ae14e28f3b3c4246635a85f
  - kind: symbol
    name: raf_census::Gate::external_references
    digest: 203e097a440d87e226a19737629540596262176ef6dba84291ce2bcd060f3adb
  - kind: symbol
    name: raf_census::Gate::reference_roots
    digest: fb7552389a703dcbb4da65f26224530d5b67448fa60350c87a0f9f48e66a93b5
  - kind: symbol
    name: raf_census::Gate::write_debt_registry
    digest: 02be942181adcc80b5a9e7a9d68101387978172640cd74a209a53fd8676d83ce
  - kind: symbol
    name: raf_census::GateReport::reference_matches
    digest: 6579a818276d968cf0797cd0c96dd6b3a9bb8da898936df6740f8c92a991c2e6
  - kind: symbol
    name: raf_census::GateReport::reference_providers
    digest: 31aeba0dc98c66ee6ef10b2762074ac16d73e8a43fec2ba8b5cf7b8a4d4a9b60
  - kind: symbol
    name: raf_census::Index::reference_matches
    digest: cb3006e0d8d897422f5c20977fc98970f35b7f89011655150c516906034eedf3
  - kind: symbol
    name: raf_census::LockedRegistry
    digest: f50014664e55ffdfd954c1ab91db21e18c7ed61f0d875dd7b1e8d0c1327e5b8e
  - kind: symbol
    name: raf_census::LockedRegistry::require_declared_features
    digest: 5f7974115fb85b850224d4e87f81b0dfe79f0cf17b74625a84ec8aa135bda51e
  - kind: symbol
    name: raf_census::LockedRegistry::seal_reference
    digest: 8630d9bb28400275a0144c776f012de16a769e9ccbbefd679b69bbd488654563
  - kind: symbol
    name: raf_census::ReferenceConstantRow
    digest: 553be507c6f6454a9bd7b7746d27c6f9f79e9461e1c2db7fc0c4c57582e02767
  - kind: symbol
    name: raf_census::ReferenceMatchReport
    digest: 06c62f6fb7991a181db7abca530b50b109f1d1a7a8feb2acfd861daf9a516f81
  - kind: symbol
    name: raf_census::ReferenceSource
    digest: 1194fa432612b8cace74775c68a615ba3405ffb79f8126ea16e4bdab700ed9fd
  - kind: symbol
    name: raf_census::ReferenceWitness
    digest: b2c06ca3ba1b22ec1504d2ff6838f1b7052f833014f4fb8932dd2d1068bc8e10
  - kind: symbol
    name: raf_census::gate::Gate::evaluate_reference_tree
    digest: 55603830a676968fe8ea92f0bfc3e1ad9cd0d40eceaaff2f4059bd91e0342102
  - kind: symbol
    name: raf_census::gate::reference
    digest: 776903a9f4a910417f2be6eaa654f3b287d4fb8fd9fe508967a6ef1755180413
  - kind: symbol
    name: raf_census::gate::reference::external
    digest: d6faa85048c70b024a9b94261c2e9f4525cc316eec3ddf11dbf78d74263ec76d
  - kind: symbol
    name: raf_census::report::reference
    digest: f64e78fa519027afedad69e5b1c38e44377e1048af8bb94bfab2f0ff16be893c
  - kind: symbol
    name: raf_source::PinnedGitTree
    digest: 3a9d76397494b37297a9f0e1c973cc8a7a1421636e4bf290901c060972d80038
  - kind: symbol
    name: raf_source::PinnedGitTree::open
    digest: 2fa638e11eb0331e6e2ad418287309b6534aad5decb2ecd6971f28d4d3f17169
  - kind: symbol
    name: raf_source::ReferenceObservation
    digest: de8fa7c6e008ee0dbfe4be3e089b77fc3351f0411c6552fd89aeb60a0edacb6d
  - kind: symbol
    name: raf_source::ReferenceRequest
    digest: 866ef48e0fd38b0cf973154ac083374c203f96c6a26983e604aae4eaeb3f15c1
  - kind: symbol
    name: raf_source::Workspace::package_version
    digest: 45f56b0b8440e3433775796a49c801e44862260c98590a3a820e6251ad90cf0a
  - kind: symbol
    name: raf_source::git::Repository::main_work_dir
    digest: e013eb3abf08341a4b162ba445bca36b9c558b121650cd3b18962f6cab61ff73
  - kind: symbol
    name: raf_source::workspace::locked::reference
    digest: d13e725f040377eb1f7f5836a0e3ac016456b75977850d2bf3783790b7cf55b0
verdict: accepted
by: agent
---
