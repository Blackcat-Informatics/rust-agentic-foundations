---
# SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
# SPDX-License-Identifier: CC-BY-4.0
type: Assessment
id: assessment:census-rule-api-verification
subject: cap:census-rule-api#verification
inputs:
  - kind: section
    name: cap:census-rule-api#verification
    digest: 4a4c1c762ab62610e0de44499d0ff5de8ca02d4a8fe8608ce48a8ba833ec7127
  - kind: symbol
    name: raf_census::Gate::assert_clean
    digest: 311c08fb6e81e3c5fab51fa00e901b82571f509110ebf5694df21829a0549107
  - kind: symbol
    name: raf_census::Gate::extensions
    digest: f4325ff16655a45eb8216b2658b9c48879346d2934b729c2f1d4922854c1acf1
  - kind: symbol
    name: raf_census::Gate::require_module_paths_in_package
    digest: c2fc99a581d8c9d066311c7d6915371401ef6a37aa6df5363f59f2c593a4d679
  - kind: symbol
    name: raf_census::Gate::require_rules
    digest: 7d71c7f0aa2e18b4d87e55e6658f72530d98014815dd7756c3e5016c3d5ca267
  - kind: symbol
    name: raf_census::Gate::rules
    digest: d32147afa2dc624555778ac873967a55756ee85a2100657e2751d3981c7cf051
  - kind: symbol
    name: raf_census::Gate::self_test
    digest: f2c6b0abfe9c026c6f57fcd57bc2e4c943f71a5cb8b494d5979cff3a06f4dd86
  - kind: symbol
    name: raf_census::Gate::with_production_lint_run
    digest: 0d8a51a9b223dce2b179a65de00ed2947d9cdf48a199674c2f7e402b9b53355d
  - kind: symbol
    name: raf_census::Gate::without_production_lints
    digest: 620a9a9df0171d6398c862e126dc7e1ae0a0ce1741530b10f07095fd7c60aa86
  - kind: symbol
    name: raf_census::Gate::workspace
    digest: 414b49315e0b567820bd6f4f427530088c261a5a1dab4dc57253fefe594433ed
  - kind: symbol
    name: raf_census::MAX_LINT_BYTES
    digest: 03ad06f0960c4ffc013545cefe10d46a3727259e1e546efb056a55859a45b9fc
  - kind: symbol
    name: raf_census::PRODUCTION_CLIPPY_ARGS
    digest: cada9bb2eaa7eb61ee8ab541538aea42fac4c9d9e33b737d62611753f9179b1b
  - kind: symbol
    name: raf_census::ProductionInputs
    digest: acb2e262fc818003d3771ee5bcd51aa29cd7a169f8a600711f3d80dcef13a917
  - kind: symbol
    name: raf_census::ProductionInputs::clippy_args
    digest: d604b3cd0fa6c6f80e9064e50a2c4ebf219a296e7d53f88d5d27899e1fc066a9
  - kind: symbol
    name: raf_census::ProductionInputs::digest
    digest: f2b1e0236c5f75b53c54a1f5b96f24c84643ca8e0fa8600395121079ef9bd6fe
  - kind: symbol
    name: raf_census::ProductionInputs::read
    digest: c8ca61a89bbbd62e7b71e19cbfeb0f7b0eadc52414046b5d2f9523d3813976a4
  - kind: symbol
    name: raf_census::ProductionInputs::verify_bindings
    digest: 139a140c857e2092f7db821bf5f1f935f37f440cf9e54987ccf3c8b7a907bd67
  - kind: symbol
    name: raf_census::ProductionLintRun
    digest: 1a3542f40078943b8bfda5c31ba5733309968c586192f2be119b34ff42a329e4
  - kind: symbol
    name: raf_census::ProductionLintRun::capture
    digest: c4bc6624bfcdba5e5d2f8875986cb72d3662dd0ce4665081277bfa12b4e0a696
  - kind: symbol
    name: raf_census::ProductionLintRun::from_turtle
    digest: a2261cbab90f6d445e902b693641831022cd37bf8f62ce7d75603b23e1c3fdad
  - kind: symbol
    name: raf_census::ProductionLintRun::read_external
    digest: 2e0215ecf4b3ad7cfbbc2042cb92017a1e3fa98eb88812b68bc289303bf8791d
  - kind: symbol
    name: raf_census::ProductionLintRun::to_turtle
    digest: 5384a39232763d4731c9ccafc2c716062887cdd601df42dd382fcfcc455bd733
  - kind: symbol
    name: raf_census::gate::module_paths
    digest: 555ba10ab2f0f84ce48c296b5d50840bb632b0462be969692e8eef99b25b8fc7
  - kind: symbol
    name: raf_census::gate::rules
    digest: 59c9854a939962bf9143ed905a919a1d2e1ab6de95d99ecc4bc371c0daac35c8
  - kind: symbol
    name: raf_census::rule
    digest: cd623ae43036600b4791b82d9442d7f6305472d959d8329aef8eeeeb80d67c3c
  - kind: symbol
    name: raf_source::CargoLintManifest
    digest: be9eb40e540b21eb67f9f5441cf28d834c7b29cabd754e536b7cab4c18675ecc
  - kind: symbol
    name: raf_source::CargoLintManifest::host_tool_setting
    digest: 55f40523d192fe2d013f7fd4488ff534d5c5dcc60f603958036e607350f86a24
  - kind: symbol
    name: raf_source::CargoLintManifest::inherits
    digest: 0697a74f0bbaeb8e4cd753f0f4c5eac541606cd0b4f79f3bd6119d119673efae
  - kind: symbol
    name: raf_source::CargoLintManifest::parse
    digest: '0b3c096375f7f54fd6ce5fab86f204289bbd14ec5eaa1d051ea1577b7676b6a2'
  - kind: symbol
    name: raf_source::CargoLintManifest::parse_config
    digest: 155838c214ecd8fe09ddca09839cb160fd6babb3ee7485b017206f0fefadd8f4
  - kind: symbol
    name: raf_source::CargoLintManifest::production_config_override
    digest: 22c82e258d54fd31d6c4c2481fb41fe951c118f507df6e63ec9c30b052a9c474
  - kind: symbol
    name: raf_source::CargoLintManifest::profile_rustflags
    digest: 0710f59af7e7005ea6b8714be9472ea9ed9beb2cc9b743b9fdc58e7d0b0255c2
  - kind: symbol
    name: raf_source::CargoLintManifest::setting
    digest: 96759e3fff87df823709d5553186918929e6d0cbee1ab1058e16e1213c27c6d9
  - kind: symbol
    name: raf_source::Workspace::load_shipping_members
    digest: b24629146be42d59694fa5aff780063c6bbe743471213963d7374c0bc0b08ca9
verdict: accepted
by: agent
---
