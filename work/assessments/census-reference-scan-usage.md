---
# SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
# SPDX-License-Identifier: CC-BY-4.0
type: Assessment
id: assessment:census-reference-scan-usage
subject: cap:census-reference-scan#usage
inputs:
  - kind: section
    name: cap:census-reference-scan#usage
    digest: fcb85e63ad8e8e58c9c9c42bee05f608e1c537fb8b67838d86dff5201bfc5fbb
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
    name: raf_census::LockedRegistry
    digest: f50014664e55ffdfd954c1ab91db21e18c7ed61f0d875dd7b1e8d0c1327e5b8e
  - kind: symbol
    name: raf_census::gate::reference
    digest: 776903a9f4a910417f2be6eaa654f3b287d4fb8fd9fe508967a6ef1755180413
  - kind: symbol
    name: raf_census::report::reference
    digest: f64e78fa519027afedad69e5b1c38e44377e1048af8bb94bfab2f0ff16be893c
  - kind: symbol
    name: raf_source::workspace::locked::reference
    digest: d13e725f040377eb1f7f5836a0e3ac016456b75977850d2bf3783790b7cf55b0
verdict: accepted
by: agent
---
