// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! Dependency policy is evaluated from static inputs, including external observations.

use raf_census::DependencyGate;
use raf_source::{MemoryTree, RelPath, Tree};
use std::collections::BTreeMap;

const PREFIX: &str =
    "VERSION \"1.2\"\nPREFIX raf: <https://blackcatinformatics.ca/raf/report/1#>\n";
const MANIFEST: &str = "[workspace]\n[package]\nname='app'\nversion='1.0.0'\n";
const LOCK: &str = "version=4\n[[package]]\nname='app'\nversion='1.0.0'\n";
const CLEAN: &str = "Locking 0 packages to highest compatible versions\nwarning: not updating lockfile due to dry run";
const OFFER: &str = r#"<> raf:schema "raf-providers-1" .
<#codec> raf:provider "small" ; raf:summary "Use a codec" ; raf:guide "guide" ; raf:caveat "Check case" ; raf:package "hex" ; raf:detector "hex-digit-radix" ."#;
const COPY: &str = "pub fn copy(s:&str){let _=u32::from_str_radix(s,16);}";
type Test = Result<(), Box<dyn std::error::Error>>;

fn policy(settings: &str, rules: &str) -> String {
    format!(
        "{PREFIX}<> raf:schema \"raf-deps-1\" ; raf:root \".\" ; raf:catalog \"local.ttl\" {settings} .\n{rules}"
    )
}

fn files<'a>(
    policy: &'a str,
    manifest: &'a str,
    lock: &'a str,
    source: &'a str,
    catalog: &'a str,
) -> [(&'static str, &'a str); 5] {
    [
        ("raf-deps.ttl", policy),
        ("local.ttl", catalog),
        ("Cargo.toml", manifest),
        ("Cargo.lock", lock),
        ("src/lib.rs", source),
    ]
}

fn snapshot(
    gate: &DependencyGate,
    tree: &dyn Tree,
    capture: &str,
    git: &BTreeMap<String, String>,
) -> Result<String, raf_census::Error> {
    gate.snapshot(
        tree,
        &gate.input_id(tree)?,
        42,
        &BTreeMap::from([(".".into(), capture.into())]),
        git,
    )
}

// A renamed inherited dependency still belongs to its declaring package. Removing the
// functionality satisfies the rule even when the replacement crate is absent.
#[test]
fn declarations_and_independent_source_hits_obey_consumer_levels() -> Test {
    let manifest = format!(
        "{MANIFEST}[workspace.dependencies]\ncodec={{package='hex',version='1'}}\n[target.'cfg(unix)'.dev-dependencies]\ncodec.workspace=true"
    );
    let source = "// codec::ignore\npub fn f(){let _=\"codec::ignore\";\ncodec::encode();}";
    let catalog = format!("{PREFIX}{OFFER}");
    for (rule, manifest, source, clean) in [
        ("", manifest.as_str(), source, true),
        (
            r#"<#codec> raf:level "required" ; raf:kind "dev" ."#,
            &manifest,
            source,
            false,
        ),
        (r#"<#codec> raf:level "required" ."#, MANIFEST, COPY, false),
        (r#"<#codec> raf:level "required" ."#, MANIFEST, "", true),
    ] {
        let hex = format!(
            "{LOCK}dependencies=['hex']\n[[package]]\nname='hex'\nversion='1.0.0'\nsource='registry+https://github.com/rust-lang/crates.io-index'\nchecksum='{}'",
            "a".repeat(64)
        );
        let lock = if manifest == MANIFEST { LOCK } else { &hex };
        let mut tree = MemoryTree::from(files(&policy("", rule), manifest, lock, source, &catalog));
        let gate = DependencyGate::load(&tree, &BTreeMap::new(), false)?;
        tree.create_new(
            &RelPath::new("raf-deps-snapshot.ttl")?,
            snapshot(&gate, &tree, CLEAN, &BTreeMap::new())?,
        )?;
        assert!(gate.scan(&tree)?.is_clean());
        let report = gate.check(&tree)?;
        assert_eq!(report.is_clean(), clean, "{report}");
        if rule.is_empty() {
            let text = report.to_string();
            assert!(
                text.contains("package=hex")
                    && text.contains("candidateLine=src/lib.rs:3")
                    && !text.contains("src/lib.rs:1"),
                "{text}"
            );
        }
    }
    Ok(())
}

// A crate cannot set compliance policy, hide an unknown matcher or claim a missing export.
#[test]
fn provider_authority_is_bounded_by_the_package() {
    let catalog = format!("{PREFIX}{}", OFFER.replace("small", "app"));
    let mut gate = DependencyGate::default();
    for property in [
        "level \"required\"",
        "detector \"invented\"",
        "entryPoint \"app::absent\"",
        "entryPoint \"app::copy\"",
    ] {
        let ttl = catalog.replace("raf:package", &format!("raf:{property} ; raf:package"));
        let tree = MemoryTree::from([
            ("Cargo.toml", MANIFEST),
            ("src/lib.rs", COPY),
            ("raf.ttl", &ttl),
        ]);
        assert_eq!(
            gate.providers(&tree, &RelPath::root()).is_ok(),
            property.ends_with("copy\""),
            "{property}"
        );
    }
    assert!(gate.catalog(&catalog).is_err());
}

// A change in a resolution input invalidates even a correctly sealed snapshot.
#[test]
fn resolution_evidence_is_complete_and_bound_to_inputs() -> Test {
    let catalog = format!("{PREFIX}{OFFER}");
    for (settings, clean) in [
        ("", false),
        (" ; raf:updates \"suggested\"", false),
        (
            " ; raf:held \"suggested\" ; raf:updates \"suggested\"",
            true,
        ),
    ] {
        let mut tree = MemoryTree::from(files(&policy(settings, ""), MANIFEST, LOCK, "", &catalog));
        let gate = DependencyGate::load(&tree, &BTreeMap::new(), false)?;
        let refs = BTreeMap::new();
        assert!(gate.check(&tree).is_err());
        assert!(snapshot(&gate, &tree, "Locking 1 package", &refs).is_err());
        let unknown = CLEAN.replace(
            "warning:",
            "Changed app v1.0.0 (available: v2.0.0)\nwarning:",
        );
        assert!(snapshot(&gate, &tree, &unknown, &refs).is_err());
        let update = CLEAN.replace("0 packages", "1 package").replace(
            "warning:",
            "Updating app v1.0.0 -> v1.1.0 (available: v2.0.0)\nwarning:",
        );
        tree.create_new(
            &RelPath::new("raf-deps-snapshot.ttl")?,
            snapshot(&gate, &tree, &update, &refs)?,
        )?;
        let report = gate.check(&tree)?;
        assert_eq!(report.is_clean(), clean, "{report}");
        assert!(
            report
                .to_string()
                .contains("resolved=1.1.0 available=2.0.0")
        );
        tree.replace(&RelPath::new("Cargo.lock")?, format!("{LOCK}\n"))?;
        assert!(gate.check(&tree).is_err());
    }
    Ok(())
}

// A reviewed revision needs no network observation. A moving head needs the right branch.
#[test]
fn pins_use_observed_heads_or_reviewed_revisions() -> Test {
    let repo = "https://example.org/repo";
    let hash = "a".repeat(40);
    let newer = "b".repeat(40);
    let lock = format!(
        "{LOCK}dependencies=['codec']\n[[package]]\nname='codec'\nversion='1.0.0'\nsource='git+{repo}?rev={hash}#{hash}'"
    );
    let manifest = format!("{MANIFEST}[dependencies]\ncodec={{git='{repo}',rev='{hash}'}}");
    let catalog = format!("{PREFIX}{OFFER}");
    for (selector, branch, observed, clean) in [
        ("", "HEAD", &newer, false),
        ("branch \"stable\"", "stable", &hash, true),
        (&format!("revision \"{hash}\""), "", &hash, true),
    ] {
        let rule = if selector.is_empty() {
            String::new()
        } else {
            format!("<#pin> raf:repository \"{repo}\" ; raf:{selector} .")
        };
        let mut tree = MemoryTree::from(files(&policy("", &rule), &manifest, &lock, "", &catalog));
        let gate = DependencyGate::load(&tree, &BTreeMap::new(), false)?;
        let mut refs = BTreeMap::new();
        if !branch.is_empty() {
            assert!(snapshot(&gate, &tree, CLEAN, &refs).is_err());
            refs.insert(repo.into(), format!("{branch}@{observed}"));
        }
        let capture = CLEAN.replace("0 packages", "1 package").replace(
            "warning:",
            &format!("Updating codec v1.0.0 ({repo}#aaaaaaaa) -> #bbbbbbbb\nwarning:"),
        );
        tree.create_new(
            &RelPath::new("raf-deps-snapshot.ttl")?,
            snapshot(&gate, &tree, &capture, &refs)?,
        )?;
        let report = gate.check(&tree)?;
        assert_eq!(report.is_clean(), clean, "{report}");
    }
    Ok(())
}

// Lowering debt removes permission permanently, including when the same code returns.
#[cfg(target_os = "linux")]
#[test]
fn adopted_sites_only_shrink() -> Test {
    let scratch = thin_rust_testkit::TempDir::new_in(env!("CARGO_TARGET_TMPDIR"))?;
    let root = scratch.path();
    std::fs::create_dir(root.join("src"))?;
    for (file, text) in files(
        &policy("", r#"<#codec> raf:level "ratchet" ."#),
        MANIFEST,
        LOCK,
        COPY,
        &format!("{PREFIX}{OFFER}"),
    ) {
        std::fs::write(root.join(file), text)?;
    }
    let tree = raf_source::DiskTree::new(root)?;
    let gate = DependencyGate::load(&tree, &BTreeMap::new(), false)?;
    std::fs::write(
        root.join("raf-deps-snapshot.ttl"),
        snapshot(&gate, &tree, CLEAN, &BTreeMap::new())?,
    )?;
    assert!(!gate.check(&tree)?.is_clean());
    gate.write_debt(&tree)?;
    assert!(gate.check(&tree)?.is_clean());
    // A second rule may adopt existing calls without reopening the first baseline.
    std::fs::write(
        root.join("local.ttl"),
        format!(
            r#"{PREFIX}{OFFER}
        <#calls> raf:provider "small" ; raf:summary "Review calls" ; raf:guide "guide" ; raf:caveat "Check case" ; raf:call "std::mem::drop" ."#
        ),
    )?;
    std::fs::write(
        root.join("raf-deps.ttl"),
        policy(
            "",
            r#"<#codec> raf:level "ratchet" ; raf:package "hex" .
        <#calls> raf:level "ratchet" ."#,
        ),
    )?;
    std::fs::write(
        root.join("src/lib.rs"),
        format!("{COPY}\nuse std::mem::drop as discard; fn f(){{discard(0);}}"),
    )?;
    let gate = DependencyGate::load(&tree, &BTreeMap::new(), false)?;
    std::fs::write(
        root.join("raf-deps-snapshot.ttl"),
        snapshot(&gate, &tree, CLEAN, &BTreeMap::new())?,
    )?;
    let report = gate.check(&tree)?;
    assert!(report.to_string().contains("evidence=pattern"), "{report}");
    assert!(!report.is_clean());
    gate.write_debt(&tree)?;
    assert!(gate.check(&tree)?.is_clean());
    std::fs::write(root.join("src/lib.rs"), "")?;
    assert!(!gate.check(&tree)?.is_clean());
    gate.write_debt(&tree)?;
    assert!(gate.check(&tree)?.is_clean());
    std::fs::write(root.join("src/lib.rs"), COPY)?;
    assert!(gate.write_debt(&tree).is_err());
    assert!(!gate.check(&tree)?.is_clean());
    Ok(())
}
