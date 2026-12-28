// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! Agent-facing discovery and explicit installation through the real command parser.

use raf_fixtures::registry;
use std::{ffi::OsString, fs, path::Path, process::ExitCode};
use thin_rust_testkit::TempDir;

type Test = Result<(), Box<dyn std::error::Error>>;
const SKILL: &str = "---\nname: codec-batching\ndescription: Batch small records with the codec.\n---\nUse encode_into.\n";
const GUIDE: &str =
    "# Tuning\n\nRead for allocation overhead in loops.\n\nDetailed measurements.\n";

fn run(root: &Path, args: &[&str], success: bool) -> Result<String, Box<dyn std::error::Error>> {
    let mut output = Vec::new();
    let mut errors = Vec::new();
    let invocation = [
        OsString::from("cargo-raf-census"),
        "discovery-skills".into(),
        "--workspace".into(),
        root.into(),
        "--cache".into(),
        root.join("cache").into_os_string(),
    ];
    let status = cargo_raf_census::run(
        invocation
            .into_iter()
            .chain(args.iter().map(OsString::from)),
        None::<fn(raf_census::Gate) -> raf_census::Gate>,
        &mut output,
        &mut errors,
    );
    let errors = String::from_utf8(errors)?;
    assert_eq!(status == ExitCode::SUCCESS, success, "{args:?} {errors}");
    if success {
        Ok(String::from_utf8(output)?)
    } else {
        assert_eq!(output, [] as [u8; 0]);
        Ok(errors)
    }
}

fn consumer() -> Result<TempDir, Box<dyn std::error::Error>> {
    let scratch = TempDir::new_in(env!("CARGO_TARGET_TMPDIR"))?;
    let root = scratch.path();
    let archive = registry::crate_archive(
        "codec",
        "1.0.0",
        &[
            ("Cargo.toml", "[package]\nname='codec'\nversion='1.0.0'"),
            ("src/lib.rs", ""),
            ("OPTIMIZATION.md", GUIDE),
            ("skills/codec-batching/SKILL.md", SKILL),
            (
                "skills/codec-batching/references/batch.md",
                "Use a shared buffer.",
            ),
            (
                "skills/codec-batching/scripts/demo",
                "never execute or install this",
            ),
        ],
    );
    registry::place(&root.join("cache"), "index", "codec", "1.0.0", &archive);
    fs::write(
        root.join("Cargo.toml"),
        "[workspace]\n[package]\nname='app'\nversion='1.0.0'\n[workspace.dependencies]\nwire={package='codec',version='1'}\n[dependencies]\nwire.workspace=true",
    )?;
    fs::write(
        root.join("Cargo.lock"),
        format!(
            "version=4\n[[package]]\nname='app'\nversion='1.0.0'\ndependencies=['codec']\n[[package]]\nname='codec'\nversion='1.0.0'\nsource='registry+https://github.com/rust-lang/crates.io-index'\nchecksum='{}'\n",
            registry::checksum(&archive)
        ),
    )?;
    fs::write(root.join("draft.rs"), "fn incomplete() {{ wire::")?;
    Ok(scratch)
}

fn first_id(output: &str) -> Result<&str, Box<dyn std::error::Error>> {
    output
        .split_once("--open ")
        .and_then(|(_, s)| s.split_whitespace().next())
        .ok_or_else(|| "no document command".into())
}

// Ranking works on incomplete Rust. Only locked Markdown is opened, even for references.
#[test]
fn locked_guidance_is_ranked_and_opened_on_demand() -> Test {
    let fixture = consumer()?;
    let root = fixture.path();
    let inventory = run(root, &[], true)?;
    assert!(
        inventory.contains("codec-batching")
            && inventory.contains("--dependency codec --open")
            && !inventory.contains("encode_into")
            && !inventory.contains("Detailed measurements")
    );
    let perf = run(
        root,
        &["--file", "draft.rs", "--task", "allocation overhead"],
        true,
    )?;
    assert!(
        perf.contains("file mentions wire") && perf.contains("performance guidance"),
        "{perf}"
    );
    assert_eq!(run(root, &["--open", first_id(&perf)?], true)?, GUIDE);
    let records = run(root, &["--task", "batch small records"], true)?;
    let id = first_id(&records)?;
    assert_eq!(run(root, &["--open", id], true)?, SKILL);
    assert_eq!(
        run(
            root,
            &["--open", id, "--reference", "references/batch.md"],
            true
        )?,
        "Use a shared buffer."
    );
    run(root, &["--open", id, "--reference", "../Cargo.toml"], false)?;
    fs::write(root.join("cache/index/codec-1.0.0.crate"), "changed")?;
    assert!(run(root, &[], false)?.contains("checksum"));
    Ok(())
}

// A repeatable bootstrap installs only reviewed Markdown and preserves edits and unrelated files.
#[cfg(target_os = "linux")]
#[test]
fn sync_binds_approvals_and_preserves_other_skills() -> Test {
    let fixture = consumer()?;
    let root = fixture.path();
    let inventory = run(root, &["--task", "batch records"], true)?;
    let id = first_id(&inventory)?;
    let setup = ["--sync"];
    let policy = root.join("raf-skills.ttl");
    let skill = root.join(".agents/skills/codec-batching/SKILL.md");
    let other = root.join(".claude/skills/codec-batching/SKILL.md");
    run(root, &setup, true)?;
    assert!(root.join(".agents/skills/raf-discovery/SKILL.md").is_file() && !skill.exists());
    let approve = |digest: &str| {
        fs::write(
            &policy,
            format!(
                r#"VERSION "1.2"
PREFIX raf: <https://blackcatinformatics.ca/raf/report/1#>
<> raf:schema "raf-skills-1" ; raf:target ".agents/skills", ".claude/skills" .
<#codec-batching> raf:package "codec" ; raf:digest "{digest}" ."#
            ),
        )
    };
    approve("wrong")?;
    assert!(run(root, &setup, false)?.contains("stale approval"));
    approve(id)?;
    let manifest = root.join("Cargo.toml");
    let declared = fs::read_to_string(&manifest)?;
    fs::write(&manifest, declared.replace("wire.workspace=true", ""))?;
    assert!(run(root, &setup, false)?.contains("stale approval"));
    assert!(!skill.exists());
    fs::write(&manifest, declared)?;
    run(root, &setup, true)?;
    let body = fs::read_to_string(&skill)?;
    assert!(body.starts_with(SKILL) && !skill.with_file_name("scripts").exists());
    assert_eq!(fs::read_to_string(&other)?, body);
    assert!(!run(root, &setup, true)?.contains("installed"));
    fs::write(&skill, "personal")?;
    run(root, &setup, false)?;
    assert_eq!(fs::read_to_string(&skill)?, "personal");
    fs::write(&skill, &body)?;
    fs::remove_file(&policy)?;
    // An interrupted retirement must never overwrite a recovery copy.
    let detached = skill.with_file_name(".raf-skill.retiring");
    fs::write(&detached, "personal")?;
    assert!(run(root, &setup, false)?.contains(".raf-skill.retiring"));
    assert_eq!(fs::read_to_string(&skill)?, body);
    assert_eq!(fs::read_to_string(&detached)?, "personal");
    fs::remove_file(detached)?;
    run(root, &setup, true)?;
    assert!(!skill.exists() && !other.exists());
    std::os::unix::fs::symlink(root.join("draft.rs"), &skill)?;
    approve(id)?;
    run(root, &setup, false)?;
    assert!(skill.is_symlink());
    Ok(())
}
