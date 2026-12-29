// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! Actual declared contexts gate dependency edges and definition syntax together.
use raf_source::{
    ActiveConfiguration, Budget, CfgAtom, DeclaredCfg, DeclaredConfiguration, LoadError,
    LoadErrorKind, LoadOptions, LockedCatalog, LockedEdge, LockedManifest, MemoryTree, Namespace,
    PackageId, RelPath, ResolveError, TargetKind, Workspace, cfg_attr_selected, cfg_selected,
    parse_source,
};
const LINUX: &[CfgAtom<'_>] = &[CfgAtom::Name("unix"), CfgAtom::Value("target_os", "linux")];
const WINDOWS: &[CfgAtom<'_>] = &[
    CfgAtom::Name("windows"),
    CfgAtom::Value("target_os", "windows"),
];
fn context<'a>(features: &'a [&'a str], name: &'a str) -> DeclaredConfiguration<'a> {
    DeclaredConfiguration::new(
        DeclaredCfg::complete("linux-target", LINUX),
        features,
        TargetKind::Lib,
        name,
    )
}
fn fixture(manifest: &str, source: &str) -> MemoryTree {
    fixture_workspace(
        "[workspace]\nmembers=['consumer','provider']",
        manifest,
        source,
    )
}
fn fixture_workspace(workspace: &str, manifest: &str, source: &str) -> MemoryTree {
    let manifest = manifest.replacen("[package]\n", "[package]\nedition='2024'\n", 1);
    MemoryTree::from([
        ("Cargo.toml", workspace),
        ("consumer/Cargo.toml", manifest.as_str()),
        ("consumer/src/lib.rs", source),
        ("consumer/src/chosen.rs", "pub struct Chosen;"),
        ("consumer/src/platform.rs", "pub struct Windows;"),
        ("consumer/src/linux.rs", "pub struct Linux;"),
        (
            "consumer/build.rs",
            "pub use renamed::Native as Alias; fn main() {}",
        ),
        (
            "provider/Cargo.toml",
            "[package]\nname='provider'\nversion='1.0.0'\n[features]\ndefault=['api']\napi=[]\nextra=[]",
        ),
        (
            "provider/src/lib.rs",
            "#[cfg(feature=\"api\")] pub struct Native;\n#[cfg(not(feature=\"api\"))] pub struct Native;\n#[cfg(feature=\"api\")] pub struct OnlyApi;\n#[cfg_attr(feature=\"api\",cfg(not(feature=\"api\")))] pub struct AppliedInactive;\npub trait Trait { #[cfg(feature=\"api\")] fn on(); #[cfg(not(feature=\"api\"))] fn off(); }\nimpl Native { #[cfg(feature=\"api\")] pub fn on() {} #[cfg(not(feature=\"api\"))] pub fn off() {} }\n#[cfg(test)] pub struct TestsOnly;\n#[test] fn unit() {}",
        ),
    ])
}

#[test]
#[expect(
    clippy::expect_used,
    reason = "fixture prerequisites and required observations carry their assertion messages"
)]
fn nested_cfg_attr_boolean_guards_escaped_values_and_test_builds_select_actual_declarations() {
    let source = "#[cfg(all(unix,any(target_os=\"linux\",not(unix))))] pub struct Active;\n#[cfg_attr(unix,cfg_attr(target_os=\"linux\",cfg(not(unix))))] pub struct Hidden;\n#[cfg(test)] pub struct TestsOnly;\n#[test] fn unit() {}\n#[cfg(custom=\"a\\\"b\")] pub struct Escaped;";
    let tree = fixture(MANIFEST, source);
    let atoms = [
        CfgAtom::Name("unix"),
        CfgAtom::Value("target_os", "linux"),
        CfgAtom::Value("custom", "a\"b"),
    ];
    let own = DeclaredConfiguration::new(
        DeclaredCfg::complete("linux-target", &atoms),
        &[],
        TargetKind::Lib,
        "consumer",
    );
    let ws = load(
        &tree,
        Some(own),
        Some(context(&[], "provider")),
        "",
        &LoadOptions::default(),
    )
    .expect("ordinary active syntax");
    assert!(ws.resolve("consumer::Active").is_ok());
    assert!(ws.resolve("consumer::Escaped").is_ok());
    assert!(ws.resolve("consumer::Hidden").is_err());
    assert!(ws.resolve("consumer::TestsOnly").is_err());
    assert!(ws.resolve("consumer::unit").is_err());
    let atoms = [
        CfgAtom::Name("unix"),
        CfgAtom::Name("test"),
        CfgAtom::Value("target_os", "linux"),
    ];
    let own = DeclaredConfiguration::new(
        DeclaredCfg::complete("linux-target", &atoms),
        &[],
        TargetKind::Lib,
        "consumer",
    );
    let ws = load(
        &tree,
        Some(own),
        Some(context(&[], "provider")),
        "",
        &LoadOptions::default(),
    )
    .expect("declared test build");
    ws.resolve_active_from_package_id_in(
        package(&ws, "consumer"),
        "consumer",
        "TestsOnly",
        Namespace::Type,
    )
    .expect("actual active test declaration");
    assert!(ws.resolve("consumer::unit").is_ok());
    for source in [
        "#[cfg(unknown_operator(unix))] pub struct Bad;",
        "#[cfg_attr(unix)] pub struct Bad;",
    ] {
        let tree = fixture(MANIFEST, source);
        assert!(
            load(
                &tree,
                Some(own),
                Some(context(&[], "provider")),
                "",
                &LoadOptions::default()
            )
            .is_err()
        );
    }
}

#[test]
#[expect(
    clippy::expect_used,
    reason = "fixture prerequisites and required observations carry their assertion messages"
)]
fn forwarding_default_and_inherited_feature_requirements_are_validated_at_the_actual_destination() {
    let manifest = MANIFEST.replace("features=['api']", "features=[]").replace(
        "native=['dep:renamed']",
        "native=['dep:renamed','renamed/api']",
    );
    let tree = fixture(&manifest, "pub use renamed::Native;");
    assert!(
        load(
            &tree,
            Some(context(&["native"], "consumer")),
            Some(context(&[], "provider")),
            "dependencies.renamed",
            &LoadOptions::default()
        )
        .is_err()
    );
    load(
        &tree,
        Some(context(&["native"], "consumer")),
        Some(context(&["api"], "provider")),
        "dependencies.renamed",
        &LoadOptions::default(),
    )
    .expect("actual forwarded api");
    assert!(
        load(
            &tree,
            Some(context(&["native", "renamed"], "consumer")),
            Some(context(&["api"], "provider")),
            "dependencies.renamed",
            &LoadOptions::default()
        )
        .is_err()
    );
    let weak = manifest.replace(
        "native=['dep:renamed','renamed/api']",
        "native=['renamed?/api']",
    );
    let tree = fixture(&weak, "pub use renamed::Native;");
    assert!(
        load(
            &tree,
            Some(context(&["native"], "consumer")),
            Some(context(&["api"], "provider")),
            "dependencies.renamed",
            &LoadOptions::default()
        )
        .is_err()
    );
    load(
        &tree,
        Some(context(&["native", "renamed"], "consumer")),
        Some(context(&["api"], "provider")),
        "dependencies.renamed",
        &LoadOptions::default(),
    )
    .expect("weak forwarding after implicit activation");
    let defaults = MANIFEST.replace("default-features=false,", "");
    let tree = fixture(&defaults, "pub use renamed::Native;");
    assert!(
        load(
            &tree,
            Some(context(&["native"], "consumer")),
            Some(context(&["api"], "provider")),
            "dependencies.renamed",
            &LoadOptions::default()
        )
        .is_err()
    );
    load(
        &tree,
        Some(context(&["native"], "consumer")),
        Some(context(&["api", "default"], "provider")),
        "dependencies.renamed",
        &LoadOptions::default(),
    )
    .expect("actual destination defaults");
    let workspace = "[workspace]\nmembers=['consumer','provider']\n[workspace.dependencies]\nrenamed={package='provider',path='provider',version='1',default-features=false,features=['api']}";
    let manifest = "[package]\nname='consumer'\nversion='1.0.0'\n[dependencies]\nrenamed={workspace=true,optional=true,features=['extra']}\n[features]\nnative=['dep:renamed']";
    let tree = fixture_workspace(workspace, manifest, "pub use renamed::Native;");
    for selected in [&["api"][..], &["extra"][..]] {
        assert!(
            load(
                &tree,
                Some(context(&["native"], "consumer")),
                Some(context(selected, "provider")),
                "dependencies.renamed",
                &LoadOptions::default()
            )
            .is_err()
        );
    }
    load(
        &tree,
        Some(context(&["native"], "consumer")),
        Some(context(&["api", "extra"], "provider")),
        "dependencies.renamed",
        &LoadOptions::default(),
    )
    .expect("workspace and member feature union");
}
const MANIFEST: &str = "[package]\nname='consumer'\nversion='1.0.0'\n[dependencies]\nrenamed={package='provider',path='../provider',version='1',optional=true,default-features=false,features=['api']}\n[features]\ndefault=['native']\nnative=['dep:renamed']\n";
const SOURCE: &str = "pub mod reader {#[cfg(feature=\"native\")] pub use renamed::Native as Alias;}\n#[cfg(feature=\"native\")] pub mod chosen;\n#[cfg(not(feature=\"native\"))] mod never_opened;\n#[cfg_attr(target_os=\"linux\",path=\"linux.rs\")] pub mod platform;";

#[test]
#[expect(
    clippy::expect_used,
    clippy::string_slice,
    reason = "a failed prerequisite or unexpected observation must fail this test at the point of use"
)]
fn unexpanded_occurrences_follow_the_exact_declared_syntax() {
    let tree = fixture(
        MANIFEST,
        "#[cfg(feature=\"native\")] make_native!();\n\
         #[cfg(not(feature=\"native\"))] make_portable!();\n\
         mod inner { #[cfg_attr(feature=\"native\", cfg(test))] make_inner!(); }\n\
         #[cfg(test)] mod tests { make_test!(); }\n\
         trait Api { #[cfg(feature=\"native\")] trait_native!(); #[cfg(not(feature=\"native\"))] trait_portable!(); }\n\
         impl Api for () { #[cfg(feature=\"native\")] impl_native!(); #[cfg(not(feature=\"native\"))] impl_portable!(); }\n\
         extern \"C\" { #[cfg(feature=\"native\")] foreign_native!(); #[cfg(not(feature=\"native\"))] foreign_portable!(); }\n\
         pub mod opaque { #[cfg(any())] const HIDDEN: u8; pub fn kept() {} }\n\
         pub struct Owner; impl Owner { #[cfg(any())] const HIDDEN: u8; }",
    );
    for enabled in [false, true] {
        let source = load(
            &tree,
            Some(context(if enabled { &["native"] } else { &[] }, "consumer")),
            Some(context(&["api"], "provider")),
            "",
            &LoadOptions::default(),
        )
        .expect("declared syntax");
        let disabled = source.disabled_syntax();
        assert_eq!(
            disabled
                .iter()
                .map(|record| record.module.as_str())
                .collect::<Vec<_>>(),
            ["consumer::opaque", "consumer"]
        );
        for record in disabled {
            assert_eq!(record.file.as_str(), "consumer/src/lib.rs");
            let text = source.source(&record.file).expect("recorded file");
            assert_eq!(
                &text[record.span.start_byte..record.span.end_byte],
                "#[cfg(any())] const HIDDEN: u8;"
            );
        }
        assert!(source.resolve("consumer::opaque::kept").is_ok());
        let actual: Vec<_> = source
            .unexpanded()
            .iter()
            .filter(|occurrence| occurrence.module.starts_with("consumer"))
            .map(|occurrence| occurrence.invoked.as_str())
            .collect();
        assert_eq!(
            actual,
            if enabled {
                vec![
                    "make_native",
                    "trait_native",
                    "impl_native",
                    "foreign_native",
                ]
            } else {
                vec![
                    "make_portable",
                    "make_inner",
                    "trait_portable",
                    "impl_portable",
                    "foreign_portable",
                ]
            }
        );
    }
    let active = fixture(MANIFEST, "pub fn kept() {}\nconst ACTIVE: u8;");
    let error = load(
        &active,
        Some(context(&[], "consumer")),
        Some(context(&["api"], "provider")),
        "",
        &LoadOptions::default(),
    )
    .expect_err("active opaque declaration");
    assert!(matches!(error.kind, LoadErrorKind::UnsupportedItem { .. }));
    assert_eq!(
        (error.file.as_str(), error.line),
        ("consumer/src/lib.rs", Some(2))
    );
}

#[expect(
    clippy::expect_used,
    clippy::unwrap_in_result,
    reason = "a failed prerequisite or unexpected observation must fail this test at the point of use"
)]
fn load(
    tree: &MemoryTree,
    consumer: Option<DeclaredConfiguration<'_>>,
    provider: Option<DeclaredConfiguration<'_>>,
    requested: &str,
    options: &LoadOptions,
) -> Result<Workspace, LoadError> {
    let catalog = LockedCatalog::load(
        &MemoryTree::from([(
            "Cargo.lock",
            "version=4\n[[package]]\nname='consumer'\nversion='1.0.0'\ndependencies=['provider']\n[[package]]\nname='provider'\nversion='1.0.0'\n",
        )]),
        &RelPath::new("Cargo.lock").expect("path"),
        &LoadOptions::default(),
    )?;
    let row = |name| {
        catalog
            .packages()
            .find(|row| row.name() == name)
            .expect("row")
            .id()
    };
    let edges = [LockedEdge::new(requested, None)];
    let requested = if requested.is_empty() {
        &[][..]
    } else {
        &edges[..]
    };
    let own = LockedManifest::new(
        row("consumer"),
        RelPath::new("consumer/Cargo.toml").expect("path"),
        requested,
    );
    let own = match consumer {
        Some(config) => own.with_configuration(config),
        None => own,
    };
    let native = LockedManifest::new(
        row("provider"),
        RelPath::new("provider/Cargo.toml").expect("path"),
        &[],
    );
    let native = match provider {
        Some(config) => native.with_configuration(config),
        None => native,
    };
    Workspace::load_locked_sources(&catalog, tree, &[own, native], &[], options)
}
#[expect(
    clippy::expect_used,
    reason = "fixture prerequisites and required observations carry their assertion messages"
)]
fn package(ws: &Workspace, name: &str) -> PackageId {
    ws.package_ids()
        .find(|id| ws.package(*id).expect("package").name == name)
        .expect("package")
}
#[expect(
    clippy::expect_used,
    reason = "fixture prerequisites and required observations carry their assertion messages"
)]
fn active<'a>(ws: &'a Workspace, name: &str) -> &'a ActiveConfiguration {
    ws.locked_binding(package(ws, name))
        .and_then(raf_source::LockedBinding::configuration)
        .expect("opaque active context")
}

#[test]
#[expect(
    clippy::expect_used,
    reason = "fixture prerequisites and required observations carry their assertion messages"
)]
fn configured_aliases_resolve_only_active_real_definitions_and_paths() {
    exact_target_keeps_unobserved_packages_and_targets_out();
    let tree = fixture(MANIFEST, SOURCE);
    let ws = load(
        &tree,
        Some(context(&["native"], "consumer")),
        Some(context(&["api"], "provider")),
        "dependencies.renamed",
        &LoadOptions::default(),
    )
    .expect("active configured edge");
    let resolved = ws
        .resolve_active_from_package_id_in(
            package(&ws, "consumer"),
            "consumer::reader",
            "Alias",
            Namespace::Type,
        )
        .expect("actual definition");
    assert_eq!(resolved.path, "provider::Native");
    assert_eq!(resolved.sites.len(), 1);
    let item = ws.item(resolved.sites[0]).expect("site");
    assert_eq!(item.name_line, 1);
    assert_eq!(
        ws.target(item.target).expect("target").package_id,
        package(&ws, "provider")
    );
    assert_eq!(active(&ws, "consumer").features(), ["native"]);
    assert_eq!(active(&ws, "consumer").optional_dependencies(), ["renamed"]);
    assert_eq!(active(&ws, "provider").target().triple(), "linux-target");
    assert!(ws.resolve("consumer::platform::Linux").is_ok());
    assert!(ws.resolve("consumer::platform::Windows").is_err());
    assert!(ws.resolve("provider::AppliedInactive").is_err());
    assert!(ws.resolve("provider::Native::on").is_ok());
    assert!(ws.resolve("provider::Native::off").is_err());
    assert!(
        ws.resolve_active_from_package_id_in(
            package(&ws, "provider"),
            "provider",
            "absent",
            Namespace::Type
        )
        .is_err()
    );
}

#[expect(
    clippy::expect_used,
    clippy::unwrap_used,
    reason = "a failed prerequisite or unexpected observation must fail this test at the point of use"
)]
fn exact_target_keeps_unobserved_packages_and_targets_out() {
    let tree = MemoryTree::from([
        (
            "Cargo.toml",
            "[package]\nname='chosen'\nversion='1.0.0'\nedition.workspace=true\n[workspace]\nmembers=['unobserved']\n[workspace.package]\nedition='2024'\n[lib]\nname='named_api'\n[[bin]]\nname='unobserved-bin'\npath='src/not-read.rs'\n[[bin]]\nname='requires-shown'\npath='src/requires.rs'\nrequired-features=['shown']\n[features]\nshown=[]\n[dependencies]\nsibling={path='unobserved'}\n",
        ),
        (
            "src/lib.rs",
            "mod inner { #[cfg(feature=\"shown\")] pub struct Selected; #[cfg(not(feature=\"shown\"))] pub struct Other; #[doc(hidden)] pub struct Hidden; pub(crate) struct Private; } #[cfg(feature=\"shown\")] pub use inner::Selected as Alias; #[cfg(not(feature=\"shown\"))] pub use inner::Other as Alias; pub use inner::Hidden; #[cfg(doc)] pub struct DocumentationOnly;",
        ),
        (
            "src/not-read.rs",
            "this unselected target must not be parsed",
        ),
        (
            "src/requires.rs",
            "#[cfg(feature=\"shown\")] pub fn chosen() {} fn main() {}",
        ),
        (
            "unobserved/Cargo.toml",
            "[package]\nname='sibling'\nversion='1.0.0'\nedition='2024'\n",
        ),
        (
            "unobserved/src/lib.rs",
            "this unobserved sibling must not be parsed",
        ),
    ]);
    let manifest = RelPath::new("Cargo.toml").unwrap();
    let atoms = [CfgAtom::Name("unix"), CfgAtom::Name("doc")];
    for (features, expected) in [(&["shown"][..], "Selected"), (&[][..], "Other")] {
        let selection = DeclaredConfiguration::new(
            DeclaredCfg::complete("linux-target", &atoms),
            features,
            TargetKind::Lib,
            "named_api",
        );
        let ws =
            Workspace::load_configured_target(&tree, &manifest, selection, &LoadOptions::default())
                .expect("exact target retains inherited edition and declared selection");
        assert_eq!(ws.packages().len(), 1);
        let targets: Vec<_> = ws.targets().collect();
        assert_eq!(targets.len(), 1);
        assert_eq!(targets[0].name, "named_api");
        assert!(ws.files().all(|file| file.path.as_str() == "src/lib.rs"));
        let package = ws.package_ids().next().unwrap();
        assert!(ws.locked_binding(package).is_none());
        assert!(matches!(
            ws.resolve_active_from_package_id_in(package, "named_api", "Alias", Namespace::Type),
            Err(ResolveError::UnconfiguredPackage(_))
        ));
        let resolved = ws.resolve("named_api::Alias").unwrap();
        assert!(resolved.path.ends_with(expected));
        let target = ws.item(resolved.sites[0]).unwrap().target;
        let exports = ws.exported_items(target).unwrap();
        assert!(
            exports
                .items
                .iter()
                .any(|item| item.path == "named_api::Alias")
        );
        assert!(
            !exports
                .items
                .iter()
                .any(|item| item.path.ends_with("Hidden") || item.path.ends_with("Private"))
        );
        assert!(ws.resolve_from("named_api", "sibling::Anything").is_err());
        ws.code_resolver()
            .unwrap()
            .with_configured_syntax(target, &RelPath::new("src/lib.rs").unwrap(), |_, syntax| {
                assert!(syntax.items.iter().any(|item| matches!(item,
                    syn::Item::Struct(item) if item.ident == "DocumentationOnly")));
            })
            .expect("configured syntax reuses the exact target's original declaration");
    }
    exact_target_required_features(&tree, &manifest, &atoms);
    assert!(
        Workspace::load_configured_target(
            &tree,
            &manifest,
            context(&[], "missing"),
            &LoadOptions::default(),
        )
        .is_err()
    );
    assert!(
        Workspace::load_configured_target(
            &tree,
            &RelPath::new("not-a-manifest").unwrap(),
            context(&[], "named_api"),
            &LoadOptions::default(),
        )
        .is_err()
    );
}

#[expect(
    clippy::expect_used,
    reason = "fixture prerequisites and required observations carry their assertion messages"
)]
fn exact_target_required_features(tree: &MemoryTree, manifest: &RelPath, atoms: &[CfgAtom<'_>]) {
    for features in [&[][..], &["shown"][..]] {
        let selection = DeclaredConfiguration::new(
            DeclaredCfg::complete("linux-target", atoms),
            features,
            TargetKind::Bin,
            "requires-shown",
        );
        let selected =
            Workspace::load_configured_target(tree, manifest, selection, &LoadOptions::default());
        if features.is_empty() {
            let error = selected.expect_err("required feature is inactive");
            assert!(
                error.to_string().contains("requires an inactive feature"),
                "{error}"
            );
        } else {
            let ws = selected.expect("enabled required feature admits the same target");
            let targets: Vec<_> = ws.targets().collect();
            assert_eq!(targets.len(), 1);
            assert_eq!(targets[0].name, "requires-shown");
            assert!(
                ws.files()
                    .all(|file| file.path.as_str() == "src/requires.rs")
            );
        }
    }
}

#[test]
#[expect(
    clippy::expect_used,
    reason = "fixture prerequisites and required observations carry their assertion messages"
)]
fn distinct_declared_sets_change_definitions_and_keep_their_exact_receipt() {
    let tree = fixture(MANIFEST, "pub struct Local;");
    let on = load(
        &tree,
        Some(context(&[], "consumer")),
        Some(context(&["api"], "provider")),
        "",
        &LoadOptions::default(),
    )
    .expect("api context");
    let off = load(
        &tree,
        Some(context(&[], "consumer")),
        Some(context(&[], "provider")),
        "",
        &LoadOptions::default(),
    )
    .expect("no api context");
    let resolved = off
        .resolve_active_from_package_id_in(
            package(&off, "provider"),
            "provider",
            "Native",
            Namespace::Type,
        )
        .expect("other actual declaration");
    assert_eq!(off.item(resolved.sites[0]).expect("site").name_line, 2);
    assert!(on.resolve("provider::OnlyApi").is_ok());
    assert!(matches!(
        off.resolve_active_from_package_id_in(
            package(&off, "provider"),
            "provider",
            "OnlyApi",
            Namespace::Type
        ),
        Err(ResolveError::NotFound(_))
    ));
    assert_eq!(active(&off, "provider").features().len(), 0);
    assert_eq!(active(&on, "provider").features(), ["api"]);
    let structural = Workspace::load(&tree, &["provider"]).expect("structural inventory");
    assert!(matches!(
        structural.resolve_active_from_package_id_in(
            package(&structural, "provider"),
            "provider",
            "Native",
            Namespace::Type
        ),
        Err(ResolveError::UnconfiguredPackage(_))
    ));
}

#[test]
#[expect(
    clippy::expect_used,
    reason = "fixture prerequisites and required observations carry their assertion messages"
)]
fn missing_unknown_inactive_or_incomplete_configuration_refuses_beside_valid_selection() {
    let tree = fixture(MANIFEST, "pub use renamed::Native;");
    for (own, provider) in [
        (Some(context(&["native"], "consumer")), None),
        (
            Some(context(&["missing"], "consumer")),
            Some(context(&["api"], "provider")),
        ),
        (
            Some(context(&["default"], "consumer")),
            Some(context(&["api"], "provider")),
        ),
        (
            Some(context(&[], "consumer")),
            Some(context(&["api"], "provider")),
        ),
        (
            Some(context(&["native"], "consumer")),
            Some(context(&[], "provider")),
        ),
        (
            Some(context(&["native"], "unknown_target")),
            Some(context(&["api"], "provider")),
        ),
    ] {
        assert!(
            load(
                &tree,
                own,
                provider,
                "dependencies.renamed",
                &LoadOptions::default()
            )
            .is_err()
        );
    }
    load(
        &tree,
        Some(context(&["native"], "consumer")),
        Some(context(&["api"], "provider")),
        "dependencies.renamed",
        &LoadOptions::default(),
    )
    .expect("valid complete feature evidence");
}

#[test]
#[expect(
    clippy::expect_used,
    reason = "fixture prerequisites and required observations carry their assertion messages"
)]
fn target_and_host_conditions_use_the_selected_compilation_role() {
    let manifest = "[package]\nname='consumer'\nversion='1.0.0'\n[target.'cfg(unix)'.build-dependencies]\nrenamed={package='provider',path='../provider',version='1',default-features=false,features=['api']}";
    let tree = fixture(manifest, "pub struct Local;");
    let cross = DeclaredCfg::complete("windows-target", WINDOWS);
    let own = DeclaredConfiguration::new(cross, &[], TargetKind::BuildScript, "build-script-build");
    assert!(
        load(
            &tree,
            Some(own),
            Some(context(&["api"], "provider")),
            "target.cfg(unix).build-dependencies.renamed",
            &LoadOptions::default()
        )
        .is_err()
    );
    let own = own.with_host(DeclaredCfg::complete("linux-target", LINUX));
    let ws = load(
        &tree,
        Some(own),
        Some(context(&["api"], "provider")),
        "target.cfg(unix).build-dependencies.renamed",
        &LoadOptions::default(),
    )
    .expect("host eligible build edge");
    assert_eq!(active(&ws, "consumer").target().triple(), "windows-target");
    assert_eq!(
        active(&ws, "consumer").host().expect("host").triple(),
        "linux-target"
    );
    ws.resolve_active_from_package_id_in(
        package(&ws, "consumer"),
        "consumer::build_script",
        "Alias",
        Namespace::Type,
    )
    .expect("host eligible alias definition");
    for condition in [
        "cfg(feature=\"native\")",
        "cfg(r#feature=\"native\")",
        "cfg(test)",
        "cfg(r#test)",
        "cfg(debug_assertions)",
        "cfg(proc_macro)",
    ] {
        let manifest = manifest.replace("cfg(unix)", condition);
        let key = format!("target.{condition}.build-dependencies.renamed");
        let error = load(
            &fixture(&manifest, "pub struct Local;"),
            Some(own),
            Some(context(&["api"], "provider")),
            &key,
            &LoadOptions::default(),
        )
        .expect_err("Cargo does not activate dependency tables using these predicates");
        assert!(
            error
                .to_string()
                .contains("Cargo target dependency predicates"),
            "{error}"
        );
    }
    let manifest = manifest.replace(".build-dependencies]", ".dependencies]");
    let tree = fixture(&manifest, "pub use renamed::Native;");
    let own = DeclaredConfiguration::new(cross, &[], TargetKind::Lib, "consumer")
        .with_host(DeclaredCfg::complete("linux-target", LINUX));
    assert!(
        load(
            &tree,
            Some(own),
            Some(context(&["api"], "provider")),
            "target.cfg(unix).dependencies.renamed",
            &LoadOptions::default()
        )
        .is_err()
    );
}

#[test]
#[expect(
    clippy::expect_used,
    reason = "fixture prerequisites and required observations carry their assertion messages"
)]
fn configured_syntax_and_feature_work_spend_the_original_combined_grant() {
    let tree = fixture(MANIFEST, SOURCE);
    let own = Some(context(&["native"], "consumer"));
    let native = Some(context(&["api"], "provider"));
    let baseline = load(
        &tree,
        own,
        native,
        "dependencies.renamed",
        &LoadOptions::default(),
    )
    .expect("baseline");
    let usage = baseline.usage();
    let mut options = LoadOptions::default();
    options.max_work = usage.work;
    options.max_item_bytes = usage.item_bytes;
    options.max_total_bytes = usage.total_bytes;
    load(&tree, own, native, "dependencies.renamed", &options)
        .expect("exact original combined grant");
    for budget in [Budget::Work, Budget::ItemBytes, Budget::TotalBytes] {
        let mut short = options.clone();
        match budget {
            Budget::Work => short.max_work -= 1,
            Budget::ItemBytes => short.max_item_bytes -= 1,
            Budget::TotalBytes => short.max_total_bytes -= 1,
            _ => unreachable!(),
        }
        let error =
            load(&tree, own, native, "dependencies.renamed", &short).expect_err("one short");
        assert!(
            matches!(error.kind,LoadErrorKind::Budget {budget:actual,..} if actual==budget),
            "{error}"
        );
    }
}

#[test]
#[expect(
    clippy::expect_used,
    reason = "fixture prerequisites and required observations carry their assertion messages"
)]
fn cargo_feature_names_use_rust_unicode_xid_with_actual_cargo_punctuation() {
    let manifest = format!("{MANIFEST}\n\"δelta+api\"=[]\n\"0feature\"=[]\n");
    let tree = fixture(
        &manifest,
        "#[cfg(all(feature=\"δelta+api\",feature=\"0feature\"))] pub struct Selected;",
    );
    let ws = load(
        &tree,
        Some(context(&["δelta+api", "0feature"], "consumer")),
        Some(context(&[], "provider")),
        "",
        &LoadOptions::default(),
    )
    .expect("actual Cargo feature names");
    assert!(
        ws.resolve_active_from_package_id_in(
            package(&ws, "consumer"),
            "consumer",
            "Selected",
            Namespace::Type
        )
        .is_ok()
    );
    let bad = manifest.replace("\"δelta+api\"=[]", "\"bad@feature\"=[]");
    assert!(
        load(
            &fixture(&bad, "pub struct Local;"),
            Some(context(&[], "consumer")),
            Some(context(&[], "provider")),
            "",
            &LoadOptions::default()
        )
        .is_err()
    );
    let duplicate = [CfgAtom::Name("unix"), CfgAtom::Name("unix")];
    let duplicate = DeclaredConfiguration::new(
        DeclaredCfg::complete("linux-target", &duplicate),
        &[],
        TargetKind::Lib,
        "consumer",
    );
    assert!(
        load(
            &tree,
            Some(duplicate),
            Some(context(&[], "provider")),
            "",
            &LoadOptions::default()
        )
        .is_err()
    );
}

#[test]
#[expect(
    clippy::expect_used,
    reason = "fixture prerequisites and required observations carry their assertion messages"
)]
fn a_physical_file_cannot_silently_merge_different_active_package_contexts() {
    let build = |root: &str| {
        let provider = format!(
            "[package]\nname='provider'\nversion='1.0.0'\nedition='2024'\n[lib]\npath={root:?}"
        );
        MemoryTree::from([
            ("Cargo.toml", "[workspace]\nmembers=['consumer','provider']"),
            (
                "consumer/Cargo.toml",
                "[package]\nname='consumer'\nversion='1.0.0'\nedition='2024'",
            ),
            ("provider/Cargo.toml", provider.as_str()),
            ("consumer/src/lib.rs", "pub struct Shared;"),
            ("provider/src/lib.rs", "pub struct Shared;"),
        ])
    };
    let other = DeclaredConfiguration::new(
        DeclaredCfg::complete("windows-target", WINDOWS),
        &[],
        TargetKind::Lib,
        "provider",
    );
    let error = load(
        &build("../consumer/src/lib.rs"),
        Some(context(&[], "consumer")),
        Some(other),
        "",
        &LoadOptions::default(),
    )
    .expect_err("distinct contexts cannot share one facts cache");
    assert!(
        error
            .to_string()
            .contains("different configured package contexts"),
        "{error}"
    );
    load(
        &build("src/lib.rs"),
        Some(context(&[], "consumer")),
        Some(other),
        "",
        &LoadOptions::default(),
    )
    .expect("equal bytes at distinct physical files remain separate");
}

#[test]
#[expect(
    clippy::expect_used,
    reason = "fixture prerequisites and required observations carry their assertion messages"
)]
fn raw_cfg_identifiers_have_one_logical_identity_and_cannot_bypass_feature_separation() {
    let source = "#[r#cfg(r#custom)] pub struct RawFlag;\n#[cfg(r#custom_value=\"yes\")] pub struct RawValue;\n#[cfg(r#feature=\"native\")] pub struct RawFeature;\n#[cfg_attr(r#custom,r#path=\"linux.rs\")] pub mod platform;";
    let tree = fixture(MANIFEST, source);
    let normal = [
        CfgAtom::Name("custom"),
        CfgAtom::Value("custom_value", "yes"),
    ];
    let raw = [
        CfgAtom::Name("r#custom"),
        CfgAtom::Value("r#custom_value", "yes"),
    ];
    for atoms in [&normal[..], &raw[..]] {
        let own = DeclaredConfiguration::new(
            DeclaredCfg::complete("linux-target", atoms),
            &["native"],
            TargetKind::Lib,
            "consumer",
        );
        let ws = load(
            &tree,
            Some(own),
            Some(context(&[], "provider")),
            "",
            &LoadOptions::default(),
        )
        .expect("raw and ordinary names are one cfg identity");
        for name in ["RawFlag", "RawValue", "RawFeature", "platform::Linux"] {
            ws.resolve_active_from_package_id_in(
                package(&ws, "consumer"),
                "consumer",
                name,
                Namespace::Type,
            )
            .expect("actual active declaration");
        }
        assert_eq!(
            active(&ws, "consumer").target().predicates(),
            ["custom", "custom_value = \"yes\""]
        );
    }
    for atom in [
        CfgAtom::Name("r#feature"),
        CfgAtom::Value("r#feature", "native"),
    ] {
        let atoms = [atom];
        let own = DeclaredConfiguration::new(
            DeclaredCfg::complete("linux-target", &atoms),
            &[],
            TargetKind::Lib,
            "consumer",
        );
        let error = load(
            &tree,
            Some(own),
            Some(context(&[], "provider")),
            "",
            &LoadOptions::default(),
        )
        .expect_err("raw spelling cannot smuggle feature cfg into target predicates");
        assert!(
            error.to_string().contains("feature values belong"),
            "{error}"
        );
    }
    let atoms = [CfgAtom::Name("custom"), CfgAtom::Name("r#custom")];
    let own = DeclaredConfiguration::new(
        DeclaredCfg::complete("linux-target", &atoms),
        &[],
        TargetKind::Lib,
        "consumer",
    );
    let error = load(
        &tree,
        Some(own),
        Some(context(&[], "provider")),
        "",
        &LoadOptions::default(),
    )
    .expect_err("duplicate logical cfg identity");
    assert!(
        error
            .to_string()
            .contains("duplicate declared configuration"),
        "{error}"
    );
}

#[test]
#[expect(
    clippy::expect_used,
    reason = "fixture prerequisites and required observations carry their assertion messages"
)]
fn configured_predicates_refuse_qualified_paths_beside_unqualified_names() {
    for predicate in [
        "::custom",
        "custom::flag",
        "::key=\"yes\"",
        "::all(custom)",
        "all(::custom)",
        "any(custom::flag)",
    ] {
        let source = format!("#[cfg({predicate})] pub struct Selected;");
        let error = load(
            &fixture(MANIFEST, &source),
            Some(context(&[], "consumer")),
            Some(context(&[], "provider")),
            "",
            &LoadOptions::default(),
        )
        .expect_err("qualified predicates cannot lose their path qualification");
        assert!(
            error.to_string().contains("unqualified identifiers"),
            "{error}"
        );
    }
    let atoms = [CfgAtom::Name("custom")];
    let own = DeclaredConfiguration::new(
        DeclaredCfg::complete("linux-target", &atoms),
        &[],
        TargetKind::Lib,
        "consumer",
    );
    let ws = load(
        &fixture(MANIFEST, "#[cfg(custom)] pub struct Selected;"),
        Some(own),
        Some(context(&[], "provider")),
        "",
        &LoadOptions::default(),
    )
    .expect("ordinary unqualified cfg remains valid");
    ws.resolve_active_from_package_id_in(
        package(&ws, "consumer"),
        "consumer",
        "Selected",
        Namespace::Type,
    )
    .expect("active unqualified neighbor");
}

#[test]
#[expect(
    clippy::expect_used,
    reason = "fixture prerequisites and required observations carry their assertion messages"
)]
fn empty_cfg_attr_requires_its_comma_and_boolean_literals_are_not_raw_flags() {
    let source = "#[cfg_attr(true,)] pub struct EmptyTrue;\n#[cfg_attr(false,)] pub struct EmptyFalse;\n#[cfg(true)] pub struct LiteralTrue;\n#[cfg(false)] pub struct LiteralFalse;\n#[cfg(r#true)] pub struct RawTrue;\n#[cfg(r#false)] pub struct RawFalse;";
    for enabled in [false, true] {
        let atoms = [CfgAtom::Name("r#true"), CfgAtom::Name("r#false")];
        let own = DeclaredConfiguration::new(
            DeclaredCfg::complete("linux-target", if enabled { &atoms } else { &[] }),
            &[],
            TargetKind::Lib,
            "consumer",
        );
        let ws = load(
            &fixture(MANIFEST, source),
            Some(own),
            Some(context(&[], "provider")),
            "",
            &LoadOptions::default(),
        )
        .expect("empty applied attribute list with required comma is valid");
        for (name, present) in [
            ("EmptyTrue", true),
            ("EmptyFalse", true),
            ("LiteralTrue", true),
            ("LiteralFalse", false),
            ("RawTrue", enabled),
            ("RawFalse", enabled),
        ] {
            let result = ws.resolve_active_from_package_id_in(
                package(&ws, "consumer"),
                "consumer",
                name,
                Namespace::Type,
            );
            assert_eq!(result.is_ok(), present, "{name}: {result:?}");
        }
    }
    for attr in ["cfg_attr(true)", "cfg_attr()", "cfg_attr(,)"] {
        let source = format!("#[{attr}] pub struct Missing;");
        load(
            &fixture(MANIFEST, &source),
            Some(context(&[], "consumer")),
            Some(context(&[], "provider")),
            "",
            &LoadOptions::default(),
        )
        .expect_err("missing predicate or comma is refused");
    }
}

/// A configured load selects the module declarations inside a block as it
/// selects those of an item list: an inactive one is not followed, and an
/// inactive `cfg_attr` path is not read as a live file, beside an active one.
#[test]
#[expect(
    clippy::panic,
    reason = "the assertion reports the unexpected outcome and terminates the test"
)]
fn block_local_modules_are_selected_by_the_configuration_beside_an_active_one() {
    let source = "#[cfg(windows)]\n#[path = \"missing.rs\"]\nmod listed;\n\
        pub fn f() {\n    \
        #[cfg(windows)]\n    #[path = \"gone.rs\"]\n    mod sys;\n    \
        #[cfg(unix)]\n    #[path = \"linux.rs\"]\n    mod active;\n    \
        #[cfg_attr(windows, path = \"platform.rs\")]\n    #[path = \"chosen.rs\"]\n    mod picked;\n}\n";
    let tree = fixture(MANIFEST, source);
    let ws = load(
        &tree,
        Some(context(&[], "consumer")),
        Some(context(&[], "provider")),
        "",
        &LoadOptions::default(),
    )
    .unwrap_or_else(|e| panic!("{e}"));
    let loaded: Vec<String> = ws.files().map(|f| f.path.to_string()).collect();
    assert!(
        loaded.iter().any(|p| p == "consumer/src/linux.rs"),
        "{loaded:?}"
    );
    assert!(
        loaded.iter().any(|p| p == "consumer/src/chosen.rs"),
        "{loaded:?}"
    );
    assert!(
        !loaded
            .iter()
            .any(|p| p.ends_with("platform.rs") || p.ends_with("gone.rs"))
    );
}

/// A configured load drops an inactive statement, match arm or struct field
/// before it reads the modules inside it, beside an active statement whose
/// module is followed.
#[test]
#[expect(
    clippy::panic,
    reason = "the assertion reports the unexpected outcome and terminates the test"
)]
fn modules_inside_inactive_statements_are_not_followed_beside_an_active_one() {
    let source = "pub struct S { a: u8, b: u8 }\n\
        pub fn f() {\n    \
        #[cfg(windows)]\n    {\n        #[path = \"gone1.rs\"]\n        mod one;\n    }\n    \
        #[cfg(windows)]\n    let _x = {\n        #[path = \"gone2.rs\"]\n        mod two;\n        0\n    };\n    \
        let _y = match 0 {\n        #[cfg(windows)]\n        _ => {\n            #[path = \"gone3.rs\"]\n            mod three;\n        }\n        _ => {}\n    };\n    \
        let _z = S {\n        #[cfg(windows)]\n        a: {\n            #[path = \"gone4.rs\"]\n            mod four;\n            0\n        },\n        b: 1,\n    };\n    \
        #[cfg(unix)]\n    {\n        #[path = \"linux.rs\"]\n        mod active;\n    }\n}\n";
    let tree = fixture(MANIFEST, source);
    let ws = load(
        &tree,
        Some(context(&[], "consumer")),
        Some(context(&[], "provider")),
        "",
        &LoadOptions::default(),
    )
    .unwrap_or_else(|e| panic!("{e}"));
    let loaded: Vec<String> = ws.files().map(|f| f.path.to_string()).collect();
    assert!(
        loaded.iter().any(|p| p == "consumer/src/linux.rs"),
        "{loaded:?}"
    );
}

#[expect(
    clippy::panic,
    reason = "the assertion reports the unexpected outcome and terminates the test"
)]
fn declared_load(tree: &MemoryTree) -> Workspace {
    load(
        tree,
        Some(context(&[], "consumer")),
        Some(context(&[], "provider")),
        "",
        &LoadOptions::default(),
    )
    .unwrap_or_else(|e| panic!("{e}"))
}

/// A configured load drops an inactive array element, call argument,
/// method-call argument and tuple element before it reads the modules inside
/// it, and does not read the types of an item nested in a body, beside an
/// active element whose module is followed.
#[test]
fn modules_inside_inactive_list_elements_and_nested_types_are_not_followed() {
    let source = "pub fn f() {\n    \
        let _a = [\n        #[cfg(windows)]\n        { #[path = \"gone1.rs\"] mod one; 1 },\n        \
        #[cfg(unix)]\n        { #[path = \"linux.rs\"] mod active; 2 },\n    ];\n    \
        g(\n        #[cfg(windows)]\n        { #[path = \"gone2.rs\"] mod two; 1 },\n        2,\n    );\n    \
        0.max(\n        #[cfg(windows)]\n        { #[path = \"gone3.rs\"] mod three; 1 },\n    );\n    \
        let _t = (\n        #[cfg(windows)]\n        { #[path = \"gone4.rs\"] mod four; 1 },\n        2,\n    );\n    \
        struct S([u8; { #[cfg(windows)] { #[path = \"gone5.rs\"] mod five; } 1 }]);\n}\n\
        fn g(_: u8) {}\n";
    let tree = fixture(MANIFEST, source);
    let ws = declared_load(&tree);
    let loaded: Vec<String> = ws.files().map(|f| f.path.to_string()).collect();
    assert!(
        loaded.iter().any(|p| p == "consumer/src/linux.rs"),
        "{loaded:?}"
    );
    assert!(!loaded.iter().any(|p| p.contains("gone")), "{loaded:?}");
}

/// A configured load drops an inactive parameter of a function or a closure, argument of a
/// function pointer type and field of a struct pattern with the module inside it, whose
/// file need not exist. The module inside an active one is followed, by the path that the
/// configuration selects, and its missing file is refused.
#[test]
fn modules_inside_inactive_parameters_and_pattern_fields_are_not_followed() {
    for position in [
        "pub fn f(@ _x: [u8; { Q 1 }]) {}",
        "pub struct S; impl S { pub fn f(@ self: P<{ Q 1 }>) {} }",
        "pub trait T { fn f(@ _x: [u8; { Q 1 }]); }",
        "pub fn f() { fn g(@ _x: [u8; { Q 1 }]) {} }",
        "pub fn f() { let _c = |@ _x: [u8; { Q 1 }]| (); }",
        "pub fn f() { let _c: fn(@ [u8; { Q 1 }]) = g; }",
        "pub fn f() { match s { S { @ a: <[u8; { Q 1 }] as T>::C, b: _ } => {} } }",
        "pub unsafe extern \"C\" fn f(@ S { a: <[u8; { Q 1 }] as T>::C }: ...) {}",
    ] {
        let source = |attribute: &str, module: &str| {
            fixture(
                MANIFEST,
                &position.replace('@', attribute).replace('Q', module),
            )
        };
        let linux = |tree: &MemoryTree| {
            declared_load(tree)
                .files()
                .any(|file| file.path.as_str() == "consumer/src/linux.rs")
        };
        declared_load(&source("#[cfg(windows)]", "mod gone;"));
        assert!(
            !linux(&source("#[cfg(windows)]", "mod linux;")),
            "{position}"
        );
        assert!(linux(&source("#[cfg(unix)]", "mod linux;")), "{position}");
        assert!(
            linux(&source(
                "#[cfg_attr(windows, cfg(windows))]",
                "#[cfg_attr(unix, path = \"linux.rs\")] mod chosen;"
            )),
            "{position}"
        );
        let refused = load(
            &source("#[cfg(unix)]", "mod gone;"),
            Some(context(&[], "consumer")),
            Some(context(&[], "provider")),
            "",
            &LoadOptions::default(),
        );
        assert!(
            matches!(&refused, Err(error) if error.to_string().contains("gone")),
            "{position}"
        );
    }
    // A bound holds no code of the item, so its module is not followed even when active.
    declared_load(&fixture(
        MANIFEST,
        "pub fn f() where [u8; { mod gone; 1 }]: Copy {}",
    ));
}

/// One declaration has one module path in the structural load and in a
/// configured load, even when the configuration removes the `cfg_attr` that
/// starts it.
#[test]
#[expect(
    clippy::expect_used,
    clippy::panic,
    reason = "a failed prerequisite or unexpected observation must fail this test at the point of use"
)]
fn a_block_module_has_the_same_path_in_a_structural_and_a_configured_load() {
    let source = "pub fn f() {\n    #[cfg_attr(windows, path = \"platform.rs\")]\n    \
        #[path = \"chosen.rs\"]\n    mod m;\n}\n";
    let tree = fixture(MANIFEST, source);
    let paths = |ws: &Workspace| -> Vec<String> {
        ws.files()
            .find(|f| f.path.as_str() == "consumer/src/chosen.rs")
            .expect("the chosen file is loaded")
            .reached
            .iter()
            .map(|r| r.module_path.to_string())
            .collect()
    };
    let structural = Workspace::load(&tree, &["."]).unwrap_or_else(|e| panic!("{e}"));
    let configured = declared_load(&tree);
    let expected = vec![format!(
        "consumer::{{m@{}}}",
        source.find("mod m;").expect("mod") + 4
    )];
    assert_eq!(paths(&configured), expected);
    assert_eq!(paths(&structural), expected);
}

/// INVARIANT: a visitor decides a written predicate under the declared set alone, an
/// unlisted predicate is false, and a predicate that cannot be decided is an error. The
/// declaration of a reach separates two declarations of one module path.
#[test]
#[expect(
    clippy::expect_used,
    reason = "fixture prerequisites and required observations carry their assertion messages"
)]
fn a_visitor_decides_written_predicates_and_tells_module_declarations_apart() {
    let decide = |attribute: &str| {
        let file = RelPath::new("lib.rs").expect("fixture path");
        parse_source(&file, &format!("{attribute} struct Item;"), |file| {
            let syn::Item::Struct(item) = &file.items[0] else {
                return Err("the fixture is one struct".to_owned());
            };
            let syn::Meta::List(list) = &item.attrs[0].meta else {
                return Err("the fixture has one attribute list".to_owned());
            };
            let declared = DeclaredCfg::complete("linux-target", LINUX);
            if list.path.is_ident("cfg") {
                return cfg_selected(&list.tokens, &declared).map(usize::from);
            }
            cfg_attr_selected(&list.tokens, &declared).map(|applied| applied.len())
        })
        .expect("valid fixture syntax")
    };
    for (attribute, expected) in [
        ("#[cfg(all(unix, target_os = \"linux\"))]", 1),
        ("#[cfg(any(windows, feature = \"api\"))]", 0),
        ("#[cfg_attr(unix, inline, cold)]", 2),
        ("#[cfg_attr(windows, inline, cold)]", 0),
        ("#[cfg_attr(unix,)]", 0),
    ] {
        assert_eq!(decide(attribute), Ok(expected), "{attribute}");
    }
    for attribute in [
        "#[cfg(unix::family)]",
        "#[cfg(only(unix))]",
        "#[cfg()]",
        "#[cfg_attr(unix)]",
        "#[cfg_attr()]",
    ] {
        assert!(decide(attribute).is_err(), "{attribute}");
    }

    let source =
        "#[cfg(unix)] #[path = \"a.rs\"] mod m;\n#[cfg(windows)] #[path = \"b.rs\"] mod m;";
    let tree = MemoryTree::from([
        (
            "Cargo.toml",
            "[package]\nname='fixture'\nversion='0.1.0'\nedition='2024'\n",
        ),
        ("src/lib.rs", source),
        ("src/a.rs", ""),
        ("src/b.rs", ""),
    ]);
    let workspace = Workspace::load(&tree, &["."]).expect("alternative module files");
    let declared = |path: &str| {
        let path = RelPath::new(path).expect("fixture path");
        workspace
            .files()
            .find(|file| file.path == path)
            .expect("reached file")
            .reached[0]
            .declaration()
            .map(|(file, byte)| (file.as_str().to_owned(), byte))
    };
    let names = source
        .match_indices("m;")
        .map(|(byte, _)| byte)
        .collect::<Vec<_>>();
    assert_eq!(
        declared("src/a.rs"),
        Some(("src/lib.rs".to_owned(), names[0]))
    );
    assert_eq!(
        declared("src/b.rs"),
        Some(("src/lib.rs".to_owned(), names[1]))
    );
    assert_eq!(declared("src/lib.rs"), None);
}

// The parse tree dies with its file, so a list that the configuration filters
// stays in place and charges nothing to the budget of the index.
#[test]
#[expect(
    clippy::expect_used,
    reason = "fixture prerequisites and required observations carry their assertion messages"
)]
fn a_filtered_list_keeps_its_storage_and_charges_no_index_bytes() {
    const FEATURES: [&str; 4] = ["alpha", "beta", "gamma", "native"];
    let manifest = format!("{MANIFEST}alpha=[]\nbeta=[]\ngamma=[]\n");
    let charged = |count: usize| {
        let arms =
            "#[cfg(unix)] 1 => (), #[cfg(any(windows, feature = \"beta\"))] 2 => (),".repeat(count);
        let source = format!(
            "{} pub fn choose(input: u32) {{ match input {{ {arms} _ => () }} }}",
            "#[inline]".repeat(count)
        );
        load(
            &fixture(&manifest, &source),
            Some(context(&FEATURES, "consumer")),
            Some(context(&[], "provider")),
            "",
            &LoadOptions::default(),
        )
        .expect("configured source")
        .usage()
        .item_bytes
    };
    assert_eq!(charged(1), charged(512));
}
