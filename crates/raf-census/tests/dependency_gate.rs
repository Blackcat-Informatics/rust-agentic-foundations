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

// A wrapper's seed notice is part of a healthy capture. Each unrecognised line is refused by
// its own branch: a plain line is named in the refusal, and a line that holds a URL is refused
// without its text, so a token in a query never reaches an error.
#[test]
fn cargo_wrapper_notices_pass_and_unknown_lines_are_named() -> Test {
    let catalog = format!("{PREFIX}{OFFER}");
    let tree = MemoryTree::from(files(&policy("", ""), MANIFEST, LOCK, "", &catalog));
    let gate = DependencyGate::load(&tree, &BTreeMap::new(), false)?;
    let refs = BTreeMap::new();
    let seeded = format!("cargo seed: reflinked 12 files\n{CLEAN}");
    snapshot(&gate, &tree, &seeded, &refs)?;
    for (line, expected) in [
        (
            "Frobnicate app v1.0.0",
            "unexpected Cargo output, inspect the verbose dry run: Frobnicate app v1.0.0",
        ),
        (
            "Adding app",
            "unrecognized Cargo action, check the verbose dry run: Adding app",
        ),
        (
            "Frobnicate https://host.test/x?token=hunter2",
            "the line holds a URL, which is not echoed",
        ),
        (
            "Adding app v1.1.0 (https://user:hunter2@example.test/x)",
            "remove credentialed URLs from Cargo sources",
        ),
        (
            "Unchanged app v1.0.0 (https://host.test/x?token=hunter2)",
            "the line holds a URL, which is not echoed",
        ),
        (
            "Adding https://host.test/x?token=hunter2",
            "the line holds a URL, which is not echoed",
        ),
        (
            "Updating app v1.0.0 -> v",
            "unexpected Cargo change: Updating app v1.0.0 -> v",
        ),
    ] {
        let Err(refusal) = snapshot(&gate, &tree, &format!("{line}\n{CLEAN}"), &refs) else {
            return Err(format!("a Cargo line must be refused: {line}").into());
        };
        assert!(refusal.to_string().contains(expected), "{refusal}");
        assert!(!refusal.to_string().contains("hunter2"), "{refusal}");
    }
    Ok(())
}

// The snapshot is a tracked file and the report reaches logs. Each keeps the host and path of
// a URL, and never its user information, query or fragment.
#[test]
fn a_url_keeps_only_its_host_and_path_in_the_snapshot_and_the_report() -> Test {
    let hash = "a".repeat(40);
    let newer = "b".repeat(40);
    let repo = "https://user:hunter2@example.org/repo";
    let lock = format!(
        "{LOCK}dependencies=['codec']\n[[package]]\nname='codec'\nversion='1.0.0'\nsource='git+{repo}?rev={hash}#{hash}'"
    );
    let manifest = format!("{MANIFEST}[dependencies]\ncodec={{git='{repo}',rev='{hash}'}}");
    let catalog = format!("{PREFIX}{OFFER}");
    let mut tree = MemoryTree::from(files(&policy("", ""), &manifest, &lock, "", &catalog));
    let gate = DependencyGate::load(&tree, &BTreeMap::new(), false)?;
    let refs = BTreeMap::from([(repo.to_owned(), format!("HEAD@{newer}"))]);
    let capture = CLEAN.replace("0 packages", "2 packages").replace(
        "warning:",
        "Updating codec v1.0.0 (https://example.org/repo?token=(hunter2)#aaaaaaaa) -> #bbbbbbbb\n\
         Updating app v1.0.0 (registry `https://host.test?token=hunter2`) -> v1.1.0\nwarning:",
    );
    // An observation names the source that asks for it, user information included.
    for foreign in [
        "https://other:hunter2@example.org/repo",
        "https://example.org/repo",
        // A raw `=` in a pasted password ends the key inside the secret.
        "https://other:hunter2",
    ] {
        let supplied = BTreeMap::from([(foreign.to_owned(), format!("HEAD@{newer}"))]);
        let Err(refusal) = snapshot(&gate, &tree, &capture, &supplied) else {
            return Err("an observation of another source must be refused".into());
        };
        let refusal = refusal.to_string();
        assert!(refusal.contains("no locked source asks"), "{refusal}");
        assert!(!refusal.contains("hunter2"), "{refusal}");
    }

    // One observation does not serve two locked sources that differ only in user information.
    let other = "https://other:hunter2@example.org/repo";
    let pair = format!(
        "{}\n[[package]]\nname='twin'\nversion='1.0.0'\nsource='git+{other}?rev={hash}#{hash}'",
        lock.replace("['codec']", "['codec','twin']")
    );
    let both = format!("{manifest}\ntwin={{git='{other}',rev='{hash}'}}");
    let approved = format!("<#pin> raf:repository \"{other}\" ; raf:revision \"{hash}\" .");
    for (rule, accepted) in [("", false), (approved.as_str(), true)] {
        let tree = MemoryTree::from(files(&policy("", rule), &both, &pair, "", &catalog));
        let gate = DependencyGate::load(&tree, &BTreeMap::new(), false)?;
        let refusal = snapshot(&gate, &tree, CLEAN, &refs)
            .err()
            .map(|error| error.to_string());
        assert_eq!(refusal.is_none(), accepted, "{refusal:?}");
        if let Some(text) = refusal {
            assert!(
                text.contains("differ only in the user information"),
                "{text}"
            );
            assert!(!text.contains("hunter2"), "{text}");
        }
    }

    // Two observations of sources that differ only in user information have one stored key.
    let both_refs = BTreeMap::from([
        (repo.to_owned(), format!("HEAD@{newer}")),
        (other.to_owned(), format!("HEAD@{newer}")),
    ]);
    let two = MemoryTree::from(files(&policy("", ""), &both, &pair, "", &catalog));
    let gate_of_two = DependencyGate::load(&two, &BTreeMap::new(), false)?;
    let Err(refusal) = snapshot(&gate_of_two, &two, CLEAN, &both_refs) else {
        return Err("two observations with one stored key must be refused".into());
    };
    let refusal = refusal.to_string();
    assert!(refusal.contains("duplicate Git observation"), "{refusal}");
    assert!(!refusal.contains("hunter2"), "{refusal}");
    let sealed = snapshot(&gate, &tree, &capture, &refs)?;
    for kept in [
        "Updating codec v1.0.0 (https://example.org/repo) -> #bbbbbbbb",
        "Updating app v1.0.0 (registry `https://host.test`) -> v1.1.0",
        "\"https://example.org/repo\"",
    ] {
        assert!(sealed.contains(kept), "{sealed}");
    }
    assert!(!sealed.contains("hunter2"), "{sealed}");

    let file = RelPath::new("raf-deps-snapshot.ttl")?;
    tree.create_new(&file, sealed)?;
    let report = gate.check(&tree)?.to_string();
    for kept in [
        "Git pin differs for https://example.org/repo",
        "(registry `https://host.test`) -> v1.1.0",
    ] {
        assert!(report.contains(kept), "{report}");
    }
    assert!(!report.contains("hunter2"), "{report}");
    Ok(())
}

// One shared body keeps each remaining owner's path when another reach disappears.
#[test]
fn removing_a_sibling_preserves_the_surviving_site() -> Test {
    let mut tree = [
        (
            "raf-deps.ttl",
            policy("", r#"<#codec> raf:level "ratchet" ."#),
        ),
        ("local.ttl", format!(r#"{PREFIX}{OFFER}
<#docs> raf:provider "small" ; raf:summary "Inspect docs" ; raf:guide "guide" ; raf:caveat "Review" ; raf:literalRegex "marker" ."#)),
        ("Cargo.toml", "[workspace]\nmembers=['a','b']".into()),
        (
            "Cargo.lock",
            format!(
                "version=4\n{}",
                ["a", "b"]
                    .map(|name| format!("[[package]]\nname='{name}'\nversion='1.0.0'\n"))
                    .concat()
            ),
        ),
        (
            "a/Cargo.toml",
            "[package]\nname='a'\nversion='1.0.0'".into(),
        ),
        (
            "b/Cargo.toml",
            "[package]\nname='b'\nversion='1.0.0'".into(),
        ),
        (
            "a/src/lib.rs",
            "#[path=\"../../shared.rs\"] mod common;".into(),
        ),
        (
            "b/src/lib.rs",
            "#[path=\"../../shared.rs\"] mod common;".into(),
        ),
        ("shared.rs", format!("#![doc = \"marker\"]\n{COPY}")),
    ]
    .into_iter()
    .collect::<MemoryTree>();
    let gate = DependencyGate::load(&tree, &BTreeMap::new(), false)?;
    tree.create_new(
        &RelPath::new("raf-deps-snapshot.ttl")?,
        snapshot(&gate, &tree, CLEAN, &BTreeMap::new())?,
    )?;
    let surviving = |report: String| {
        report
            .lines()
            .find(|line| line.contains("owner=b") && line.contains("evidence=hex-digit-radix"))
            .map(str::to_owned)
    };
    let report = gate.check(&tree)?.to_string();
    assert!(
        report
            .lines()
            .any(|line| line.contains("Inspect docs") && line.contains("symbol=b::common")),
        "{report}"
    );
    let before = surviving(report).ok_or("missing owner b")?;
    assert!(before.contains("b::common::copy"), "{before}");
    tree.replace(&RelPath::new("a/src/lib.rs")?, String::new())?;
    assert_eq!(surviving(gate.check(&tree)?.to_string()), Some(before));
    Ok(())
}

// A patch must agree with the outgoing lock row and the original version constraint.
#[test]
fn patches_are_explicit_and_cargo_includes_are_refused() -> Test {
    let lock = format!("{LOCK}dependencies=['hex']\n[[package]]\nname='hex'\nversion='1.0.1'");
    for (patch, valid) in [
        ("", false),
        (
            "[patch.crates-io]\nhex={path='vendor/hex',version='2'}",
            false,
        ),
        ("[patch.crates-io]\nhex={path='vendor/hex'}", true),
        (
            "[patch.crates-io]\nhex={path='one',version='1'}\nother={package='hex',path='two',version='2'}",
            true,
        ),
    ] {
        let manifest = format!("{MANIFEST}[dependencies]\nhex='1'\n{patch}");
        let mut tree = MemoryTree::from(files(
            &policy("", ""),
            &manifest,
            &lock,
            "",
            &format!("{PREFIX}{OFFER}"),
        ));
        let gate = DependencyGate::load(&tree, &BTreeMap::new(), false)?;
        let capture = CLEAN.replace(
            "warning:",
            "Unchanged hex v1.0.1 (requires Rust 1.68)\nwarning:",
        );
        tree.create_new(
            &RelPath::new("raf-deps-snapshot.ttl")?,
            snapshot(&gate, &tree, &capture, &BTreeMap::new())?,
        )?;
        let report = gate.check(&tree);
        assert_eq!(report.is_ok(), valid, "{report:?}");
        if valid {
            let report = report?;
            assert!(report.is_clean() && report.to_string().contains("requires Rust"));
            tree.create_new(
                &RelPath::new(".cargo/config.toml")?,
                "include=['extra.toml']".into(),
            )?;
            assert!(gate.input_id(&tree).is_err());
        }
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
    let stale = gate;
    let gate = DependencyGate::load(&tree, &BTreeMap::new(), false)?;
    std::fs::write(
        root.join("raf-deps-snapshot.ttl"),
        snapshot(&gate, &tree, CLEAN, &BTreeMap::new())?,
    )?;
    assert!(stale.write_debt(&tree).is_err());
    let report = gate.check(&tree)?;
    assert!(report.to_string().contains("evidence=pattern"), "{report}");
    assert!(!report.is_clean());
    gate.write_debt(&tree)?;
    assert!(gate.check(&tree)?.is_clean());
    std::fs::write(root.join("src/lib.rs"), "")?;
    assert!(!gate.check(&tree)?.is_clean());
    gate.write_debt(&tree)?;
    assert!(gate.check(&tree)?.is_clean());
    let active = std::fs::read(root.join("raf-deps.ttl"))?;
    let evidence = std::fs::read(root.join("raf-deps-snapshot.ttl"))?;
    std::fs::write(root.join("raf-deps.ttl"), policy("", ""))?;
    let retired = DependencyGate::load(&tree, &BTreeMap::new(), false)?;
    std::fs::write(
        root.join("raf-deps-snapshot.ttl"),
        snapshot(&retired, &tree, CLEAN, &BTreeMap::new())?,
    )?;
    retired.write_debt(&tree)?;
    assert!(retired.check(&tree)?.is_clean());
    std::fs::write(root.join("raf-deps.ttl"), active)?;
    std::fs::write(root.join("raf-deps-snapshot.ttl"), evidence)?;
    std::fs::write(root.join("src/lib.rs"), COPY)?;
    assert!(gate.write_debt(&tree).is_err());
    assert!(!gate.check(&tree)?.is_clean());
    Ok(())
}
