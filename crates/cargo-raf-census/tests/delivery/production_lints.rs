// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

use raf_census::{Gate, PRODUCTION_CLIPPY_ARGS, ProductionInputs, ProductionLintRun};
use raf_source::DiskTree;
use std::fmt::Write as _;
use std::{fs, path::Path, process::Command};

use std::path::PathBuf;
const MANIFEST: &str = r#"
[workspace]
[package]
name = "demo"
version = "0.1.0"
edition = "2024"
[lints.rust]
unused = { level = "deny", priority = -1 }
dead_code = "deny"
unreachable_pub = "deny"
unused_crate_dependencies = "warn"
[lints.clippy]
all = { level = "deny", priority = -1 }
pedantic = { level = "warn", priority = -1 }
allow_attributes = "deny"
allow_attributes_without_reason = "deny"
used_underscore_binding = "deny"
dbg_macro = "deny"
todo = "deny"
unimplemented = "deny"
"#;

#[expect(
    clippy::unwrap_used,
    reason = "a failed fixture operation is a test failure at the point of use"
)]
fn capture(root: &Path, status: u8, message: &str) -> ProductionLintRun {
    let inputs = ProductionInputs::read(&DiskTree::new(root).unwrap()).unwrap();
    ProductionLintRun::capture(
        &inputs.digest().to_hex(),
        &inputs,
        PRODUCTION_CLIPPY_ARGS,
        "controlled compiler".to_owned(),
        status,
        message.to_owned(),
    )
    .unwrap()
}

fn check(root: &Path, receipt: Option<&Path>, options: &[&str]) -> std::process::Output {
    let mut command = Command::new(env!("CARGO_BIN_EXE_cargo-raf-census"));
    command
        .current_dir(root)
        .env_remove("RAF_CENSUS_LINT_EVIDENCE")
        .arg("check")
        .args(options);
    if let Some(path) = receipt {
        command.env("RAF_CENSUS_LINT_EVIDENCE", path);
    }
    super::alone(&mut command)
}

#[expect(
    clippy::unwrap_used,
    reason = "a failed fixture operation is a test failure at the point of use"
)]
fn assert_verdict(root: &Path, destination: &Path, run: &ProductionLintRun, finding: Option<&str>) {
    fs::write(destination, run.to_turtle().unwrap()).unwrap();
    let cli = check(root, Some(destination), &[]);
    let report = Gate::workspace(root)
        .with_production_lint_run(run.clone())
        .check()
        .unwrap();
    let cli_findings = String::from_utf8(cli.stdout).unwrap();
    assert_eq!(cli_findings.lines().collect::<Vec<_>>(), report.findings());
    assert_eq!(cli.status.success(), finding.is_none(), "{cli_findings}");
    assert_eq!(report.is_clean(), finding.is_none(), "{cli_findings}");
    if let Some(required) = finding {
        assert!(cli_findings.contains(required), "{cli_findings}");
    }
}

/// Trust and destination admission precede process launch. A completed build
/// supplies a usable receipt, while overflow and changed inputs publish none.
// Installed lint capture is implemented for Linux only in this version.
#[test]
#[cfg_attr(
    not(target_os = "linux"),
    ignore = "lint capture is available only on Linux in this version and refuses on other targets"
)]
#[expect(
    clippy::unwrap_used,
    reason = "fixture inputs and observations must hold at the point of use"
)]
fn installed_capture_requires_trust_and_writes_only_current_bounded_receipts() {
    use std::os::unix::fs::PermissionsExt as _;

    let scratch = thin_rust_testkit::TempDir::new_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    let root = scratch.path().join("demo");
    let tools = scratch.path().join("tools");
    let cargo_home = scratch.path().join("cargo-home");
    let cargo_bin = cargo_home.join("bin");
    let cache = scratch.path().join("cache");
    let observed = scratch.path().join("arguments");
    let launched = scratch.path().join("launched");
    fs::create_dir_all(root.join("src")).unwrap();
    let root = root.canonicalize().unwrap();
    fs::create_dir_all(&tools).unwrap();
    fs::create_dir_all(&cargo_bin).unwrap();
    fs::write(root.join("Cargo.toml"), MANIFEST).unwrap();
    fs::write(root.join("Cargo.lock"), "version = 4\n").unwrap();
    fs::write(root.join("src/lib.rs"), "pub fn home() -> u32 { 7 }").unwrap();
    super::write_ledger(&root, &[]);
    for (tool, script) in [
        (
            tools.join("rustc"),
            "#!/bin/sh\nprintf 'started\\n' > \"$RAF_TEST_LAUNCHED\"\nprintf '%s\\n' 'fixture rustc'\n",
        ),
        (cargo_bin.join("cargo-clippy"), FIXTURE_CLIPPY),
    ] {
        fs::write(&tool, script).unwrap();
        fs::set_permissions(&tool, fs::Permissions::from_mode(0o700)).unwrap();
    }
    let started = |target: &Path, trust: bool, outcome: &str, flags: Option<&str>| {
        let mut command = Command::new(env!("CARGO_BIN_EXE_cargo-raf-census"));
        command
            .current_dir(&root)
            .env_clear()
            .env("PATH", &tools)
            .env("CARGO_HOME", &cargo_home)
            .env(
                "CARGO_TARGET_DIR",
                if outcome == "relative" {
                    Path::new("cache")
                } else {
                    &cache
                },
            )
            .env("CARGO_ALIAS_CLIPPY", "test")
            .env("CARGO", "unexpected-cargo")
            .env("RAF_TEST_ARGS", &observed)
            .env("RAF_TEST_LAUNCHED", &launched)
            .env("RAF_TEST_OUTCOME", outcome)
            .env("RAF_TEST_RECEIPT", target)
            .arg("lint-capture");
        if let Some(name) = flags {
            command.env(name, "--cap-lints=allow");
        }
        if trust {
            command.arg("--trust-lints");
        }
        super::alone(command.arg("--out").arg(target))
    };
    let capture = |target: &Path, trust: bool, outcome: &str| started(target, trust, outcome, None);
    let receipt = scratch.path().join("production.ttl");
    let untrusted = capture(&receipt, false, "clean");
    assert_eq!(untrusted.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&untrusted.stderr).contains("--trust-lints"));
    for invalid in [
        root.join("inside.ttl"),
        PathBuf::from(format!("{}/", receipt.display())),
        receipt.join("."),
    ] {
        assert_eq!(capture(&invalid, true, "clean").status.code(), Some(1));
    }
    steered_captures(|name| started(&receipt, true, "clean", Some(name)));
    assert!(!launched.exists() && !receipt.exists());

    let clean = capture(&receipt, true, "clean");
    assert!(clean.status.success(), "{clean:?}");
    assert_eq!(clean.stdout, [] as [u8; 0]);
    let actual = fs::read_to_string(&observed).unwrap();
    let mut expected = vec![root.to_str().unwrap(), cache.to_str().unwrap()];
    expected.extend_from_slice(PRODUCTION_CLIPPY_ARGS);
    assert_eq!(actual.lines().collect::<Vec<_>>(), expected);
    assert!(check(&root, Some(&receipt), &[]).status.success());

    // A host tool and the flags of a profile that the run does not use add no argument to it.
    for name in [
        "CARGO_HOST_X86_64_UNKNOWN_LINUX_GNU_LINKER",
        "CARGO_PROFILE_RELEASE_BUILD_OVERRIDE_RUSTFLAGS",
    ] {
        let accepted = scratch.path().join(format!("{name}.ttl"));
        let output = started(&accepted, true, "clean", Some(name));
        assert!(output.status.success(), "{output:?}");
    }

    let occupied = scratch.path().join("occupied.ttl");
    assert_eq!(capture(&occupied, true, "occupied").status.code(), Some(1));
    assert_eq!(fs::read_to_string(occupied).unwrap(), "competing receipt\n");

    let failed_path = scratch.path().join("failed.ttl");
    let failed = capture(&failed_path, true, "failed");
    assert_eq!(failed.status.code(), Some(23));
    let failure_check = check(&root, Some(&failed_path), &[]);
    assert_eq!(failure_check.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&failure_check.stdout).contains("fixture compiler result"));

    unpublished_captures(scratch.path(), &capture);
    generated_bindings(&root, &cache, capture);
}

fn steered_captures(capture: impl Fn(&str) -> std::process::Output) {
    for name in [
        "RUSTFLAGS",
        "CARGO_ENCODED_RUSTFLAGS",
        "CARGO_BUILD_RUSTFLAGS",
        "CARGO_HOST_RUSTFLAGS",
        "CARGO_HOST_X86_64_UNKNOWN_LINUX_GNU_RUSTFLAGS",
        "CARGO_PROFILE_DEV_RUSTFLAGS",
        "CARGO_PROFILE_DEV_BUILD_OVERRIDE_RUSTFLAGS",
        "CARGO_PROFILE_DEV_PACKAGE_DEMO_RUSTFLAGS",
    ] {
        let steered = capture(name);
        assert!(
            String::from_utf8_lossy(&steered.stderr).contains(&format!("remove {name} from")),
            "{steered:?}"
        );
    }
}

fn unpublished_captures(
    receipts: &Path,
    capture: &impl Fn(&Path, bool, &str) -> std::process::Output,
) {
    for (mode, diagnostic) in [
        ("overflow", "production output exceeds"),
        ("changed", "production inputs changed"),
    ] {
        let path = receipts.join(format!("{mode}.ttl"));
        let refusal = capture(&path, true, mode);
        assert_eq!(refusal.status.code(), Some(1), "{refusal:?}");
        assert!(
            String::from_utf8_lossy(&refusal.stderr).contains(diagnostic),
            "{refusal:?}"
        );
        assert!(!path.exists());
    }
}

#[expect(
    clippy::unwrap_used,
    reason = "fixture inputs and observations must hold at the point of use"
)]
fn generated_bindings(
    root: &Path,
    cache: &Path,
    capture: impl Fn(&Path, bool, &str) -> std::process::Output,
) {
    // The receipt binds generated bytes to the package, consuming target and
    // the complete set of Cargo generator inputs, even without build artifacts.
    fs::create_dir_all(cache.join("build/out")).unwrap();
    for directory in ["run", "demo-0a1b", "earlier/out"] {
        fs::create_dir_all(cache.join("build").join(directory)).unwrap();
    }
    fs::write(root.join("build.rs"), "fn main() {}").unwrap();
    fs::write(
        root.join("src/lib.rs"),
        r#"include!(concat!(env!("OUT_DIR"), "/bindings.rs"));"#,
    )
    .unwrap();
    fs::write(root.join("schema"), "7").unwrap();
    let declaration = root.join("raf-lint-bindings.json");
    let bindings = r#"{"kind":"lib","target":"demo","output":"bindings.rs","inputs":["schema"],"sha256":"1c878e9edd89b312dd009a02e14541071c94588a97076dfde5e29372c8442159"}"#;
    fs::write(&declaration, bindings).unwrap();
    let output = cache.join("build/out/bindings.rs");
    let generated = cache.join("generated.ttl");
    for (mode, expected) in [
        ("generated", "bindings.rs"),
        ("wrong-package", "matching Cargo target"),
        ("wrong-target", "matching Cargo target"),
        ("undeclared", "differ from declared inputs"),
        ("silent", "emit exactly one"),
        ("repeated", "duplicate RAF_LINT_INPUTS"),
        ("override", "cannot override OUT_DIR"),
        ("arguments", "sets CLIPPY_ARGS, a name that"),
        ("configuration", "sets CARGO_MANIFEST_DIR, a name that"),
        // The compiler expands the first form to the lines of a file, and Clippy reads the
        // last one as its own option.
        (
            "argument-option",
            "gives the compiler --cap-lints=allow, which it can read",
        ),
        // The search paths of a dependency reach the compiler of this package.
        (
            "dependency-option",
            "dependency: the build script gives the compiler --cap-lints=allow",
        ),
        // The compiler can load an unrecorded crate from a path without a kind.
        (
            "library-path",
            "build/out, where it can find a crate that no input records",
        ),
        (
            "argument-file",
            "gives the compiler @args, which it can read",
        ),
        (
            "expected-argument-file",
            "gives the compiler @args, which it can read",
        ),
        ("duplicate", "duplicate Cargo target kinds"),
        ("outside", "build evidence outside"),
        ("relative", "absolute build-owned CARGO_TARGET_DIR"),
    ] {
        let result = capture(&generated, true, mode);
        assert!(!result.status.success() && !generated.exists());
        assert!(
            String::from_utf8_lossy(&result.stderr).contains(expected),
            "{result:?}"
        );
    }
    fs::write(&output, "pub fn home() -> u32 { 8 }").unwrap();
    let changed = capture(&generated, true, "generated");
    assert!(
        String::from_utf8_lossy(&changed.stderr).contains("generated SHA-256"),
        "{changed:?}"
    );
    fs::write(&output, r#"include!("other.rs");"#).unwrap();
    fs::write(
        &declaration,
        bindings.replace(
            "1c878e9edd89b312dd009a02e14541071c94588a97076dfde5e29372c8442159",
            "0b7f81c558b6d7abd23e0087fe601a9094d14411932ba9dd62359a3c73c5b08f",
        ),
    )
    .unwrap();
    let nested = capture(&generated, true, "generated");
    assert!(String::from_utf8_lossy(&nested.stderr).contains("self-contained"));
    fs::write(&declaration, bindings).unwrap();
    fs::write(&output, "pub fn home() -> u32 { 7 }").unwrap();
    compiler_reads(root, &generated, &capture);
    declared_targets(root, &generated, &capture);
    let result = capture(&generated, true, "generated");
    assert!(result.status.success(), "{result:?}");
    let run = ProductionLintRun::read_external(root, &generated).unwrap();
    fs::remove_file(output).unwrap();
    assert_verdict(root, &generated, &run, None);
    fs::write(root.join("schema"), "8").unwrap();
    assert_verdict(
        root,
        &generated,
        &run,
        Some("stale production lint evidence"),
    );
    fs::remove_file(root.join("schema")).unwrap();
    assert!(!check(root, Some(&generated), &[]).status.success());
    fs::remove_file(declaration).unwrap();
    let refusal = check(root, Some(&generated), &[]);
    assert!(String::from_utf8_lossy(&refusal.stderr).contains("undeclared generated input"));
}

// An inclusion names its file by macros that the source can replace, so the
// compiler's own record of the files that it read decides. Each build of the
// target counts, and a target has the name that Cargo reports.
#[expect(
    clippy::unwrap_used,
    reason = "fixture inputs and observations must hold at the point of use"
)]
fn compiler_reads(
    root: &Path,
    receipt: &Path,
    capture: &impl Fn(&Path, bool, &str) -> std::process::Output,
) {
    fs::write(root.join("src/main.rs"), "fn main() {}").unwrap();
    for (mode, expected) in [
        (
            "elsewhere",
            "elsewhere/bindings.rs, which the production inputs do not record",
        ),
        ("unread", "did not read the generated bindings.rs"),
        (
            "nested-configuration",
            "src/clippy.toml, which the production inputs do not record",
        ),
        // Another binary of the package can read what the build script writes.
        (
            "second-elsewhere",
            "elsewhere/bindings.rs, which the production inputs do not record",
        ),
        // The generated output belongs to the declared target alone.
        (
            "second-output",
            "out/bindings.rs, which the production inputs do not record for this target",
        ),
        // The build script is compiled too.
        (
            "script-elsewhere",
            "elsewhere/bindings.rs, which the production inputs do not record",
        ),
        (
            "host-elsewhere",
            "elsewhere/bindings.rs, which the production inputs do not record",
        ),
    ] {
        let result = capture(receipt, true, mode);
        assert!(!result.status.success() && !receipt.exists());
        assert!(
            String::from_utf8_lossy(&result.stderr).contains(expected),
            "{result:?}"
        );
    }
    let accept = |mode: &str| {
        let result = capture(receipt, true, mode);
        assert!(result.status.success(), "{result:?}");
        fs::remove_file(receipt).unwrap();
    };
    accept("host");
    accept("second");
    accept("script");
    // An earlier layout of Cargo keeps the output of the script and the record of
    // its compilation under other names.
    let build = receipt.with_file_name("build");
    fs::copy(
        build.join("out/bindings.rs"),
        build.join("earlier/out/bindings.rs"),
    )
    .unwrap();
    accept("earlier-script");
    // The script can write the file of the other layout.
    fs::create_dir(build.join("earlier/run")).unwrap();
    fs::write(build.join("earlier/run/stdout"), "cargo::warning=x\n").unwrap();
    let hidden = capture(receipt, true, "earlier-argument-file");
    assert!(
        String::from_utf8_lossy(&hidden.stderr).contains("gives the compiler @args"),
        "{hidden:?}"
    );
    fs::remove_file(root.join("src/main.rs")).unwrap();
    accept("printed");
    let library = root.join("src/lib.rs");
    let include = fs::read_to_string(&library).unwrap();
    fs::create_dir(root.join("shared")).unwrap();
    fs::write(root.join("shared/x.rs"), "").unwrap();
    fs::write(root.join("src/a b.rs"), "").unwrap();
    fs::write(
        &library,
        format!("{include} #[path = \"../shared/x.rs\"] mod x; #[path = \"a b.rs\"] mod b;"),
    )
    .unwrap();
    accept("spelled");
    // The index keeps one path of a file that several paths reach.
    #[cfg(unix)]
    {
        fs::write(root.join("common.rs"), "").unwrap();
        fs::remove_file(root.join("shared/x.rs")).unwrap();
        std::os::unix::fs::symlink("../common.rs", root.join("shared/x.rs")).unwrap();
        accept("spelled");
    }
    fs::write(&library, &include).unwrap();
    let unrecorded = capture(receipt, true, "spelled");
    assert!(
        String::from_utf8_lossy(&unrecorded.stderr).contains("shared/x.rs, which the production"),
        "{unrecorded:?}"
    );

    fs::remove_dir_all(root.join("shared")).unwrap();
}

// The declaration names one target by its Cargo name and admits only canonical
// distinct inputs and a Rust output.
#[expect(
    clippy::unwrap_used,
    reason = "fixture inputs and observations must hold at the point of use"
)]
fn declared_targets(
    root: &Path,
    receipt: &Path,
    capture: &impl Fn(&Path, bool, &str) -> std::process::Output,
) {
    let accept = |mode: &str| {
        let result = capture(receipt, true, mode);
        assert!(result.status.success(), "{result:?}");
        fs::remove_file(receipt).unwrap();
    };
    let library = root.join("src/lib.rs");
    let include = fs::read_to_string(&library).unwrap();
    let manifest = root.join("Cargo.toml");
    let declaration = root.join("raf-lint-bindings.json");
    let bindings = fs::read_to_string(&declaration).unwrap();
    let refused = |expected: &str| {
        let error = ProductionInputs::read(&DiskTree::new(root).unwrap())
            .unwrap_err()
            .to_string();
        assert!(error.contains(expected), "{error}");
    };
    fs::write(&manifest, MANIFEST.replace("\"demo\"", "\"demo-gen\"")).unwrap();
    fs::write(&declaration, bindings.replace("\"demo\"", "\"demo-gen\"")).unwrap();
    refused("with _ for - in a library");
    fs::write(&declaration, bindings.replace("\"demo\"", "\"demo_gen\"")).unwrap();
    accept("hyphen");
    fs::write(&manifest, MANIFEST).unwrap();

    for (written, invalid) in [
        (r#"["schema"]"#, "[]"),
        (r#"["schema"]"#, r#"["schema","schema"]"#),
        (r#"["schema"]"#, r#"["./schema"]"#),
        (r#"["schema"]"#, r#"["../schema"]"#),
        ("\"bindings.rs\"", "\"bindings.txt\""),
        ("1c878e9e", ""),
    ] {
        fs::write(&declaration, bindings.replace(written, invalid)).unwrap();
        refused("declare distinct canonical package inputs");
    }

    fs::write(&declaration, bindings.replace("\"lib\"", "\"bin\"")).unwrap();
    fs::write(
        root.join("src/main.rs"),
        format!("{include} fn main() {{}}"),
    )
    .unwrap();
    fs::write(&library, "").unwrap();
    accept("bin");
    fs::remove_file(root.join("src/main.rs")).unwrap();
    fs::write(&declaration, &bindings).unwrap();
    refused("no direct generated inclusion");
    fs::write(&library, include).unwrap();

    // A receipt sealed from saved output cannot show the build directory.
    let digest = ProductionInputs::read(&DiskTree::new(root).unwrap()).unwrap();
    let saved = root.join("schema");
    let mut seal = Command::new(env!("CARGO_BIN_EXE_cargo-raf-census"));
    seal.current_dir(root)
        .args([
            "lint-receipt",
            "--compiler",
            "controlled compiler",
            "--status",
            "0",
        ])
        .args(["--before", &digest.digest().to_hex(), "--diagnostics"])
        .arg(saved)
        .arg("--")
        .args(digest.clippy_args());
    let sealed = super::alone(&mut seal);
    assert!(
        !sealed.status.success()
            && String::from_utf8_lossy(&sealed.stderr).contains("with lint-capture"),
        "{sealed:?}"
    );
}

const FIXTURE_CLIPPY: &str = r#"#!/bin/sh
set -eu
if [ "$2" = --version ]; then
    printf '%s\n' 'fixture clippy'
    exit 0
fi
test -z "$CARGO_ENCODED_RUSTFLAGS"
test -z "${CARGO+x}"
printf '%s\n' "$PWD" "$CARGO_TARGET_DIR" "$@" > "$RAF_TEST_ARGS"
printf '%s\n' 'fixture compiler result' >&2
case "$RAF_TEST_OUTCOME" in
    generated|wrong-target|wrong-package|undeclared|silent|repeated|override|arguments|configuration|nested-configuration|argument-file|argument-option|dependency-option|library-path|expected-argument-file|spelled|printed|duplicate|outside|elsewhere|unread|host|host-elsewhere|second|second-elsewhere|second-output|script|earlier-script|earlier-argument-file|script-elsewhere|hyphen|bin)
        test "$2" = --message-format=json-render-diagnostics
        build="$CARGO_BUILD_BUILD_DIR/build"
        package=demo
        target=demo
        source=lib
        reads=''
        out="$build/out"
        read="$out/bindings.rs"
        kinds='"rlib","cdylib"'
        cfgs='"generated"'
        paths='"native=@args"'
        printed="$build/run/stdout"
        checked='cargo::rustc-check-cfg=cfg(generated)'
        script=build_script_build
        record="$script"
        inputs='["RAF_LINT_INPUTS","[\"schema\"]"]'
        case "$RAF_TEST_OUTCOME" in
            wrong-package) package=other ;;
            wrong-target) target=other ;;
            undeclared) inputs='["RAF_LINT_INPUTS","[\"schema\",\"extra\"]"]' ;;
            silent) inputs='' ;;
            repeated) inputs="$inputs,$inputs" ;;
            override) inputs="$inputs,[\"OUT_DIR\",\"elsewhere\"]" ;;
            arguments) inputs="$inputs,[\"CLIPPY_ARGS\",\"\"]" ;;
            configuration) inputs="$inputs,[\"CARGO_MANIFEST_DIR\",\"/usr\"]" ;;
            argument-file) cfgs='"@args"' ;;
            expected-argument-file) checked=' cargo:rustc-check-cfg=@args' ;;
            argument-option) paths='"--cap-lints=allow"' ;;
            library-path) paths="\"$out\"" ;;
            dependency-option) printf '%s\n' '{"reason":"build-script-executed","package_id":"dependency","linked_libs":[],"linked_paths":["--cap-lints=allow"],"cfgs":[],"out_dir":"","env":[]}' ;;
            earlier-script|earlier-argument-file)
                out="$build/earlier/out"
                read="$out/bindings.rs"
                printed="$build/earlier/output"
                script=build-script-build
                record=build_script_build-0a1b
                test "$RAF_TEST_OUTCOME" = earlier-script || checked='cargo::rustc-check-cfg=@args'
                ;;
            nested-configuration) reads="$PWD/src/clippy.toml:" ;;
            spelled) reads='src/../shared/x.rs:
src/a\ b.rs:
'"${PWD%/*}/clippy.toml:" ;;
            printed) printf '%s\n' '{ printed by a macro }'; inputs="$inputs,[\"SCHEMA_NAME\",\"schema\"]" ;;
            duplicate) kinds='"lib","lib"' ;;
            outside) out="$PWD/src" ;;
            elsewhere) read="$build/elsewhere/bindings.rs" ;;
            unread) read=src/lib.rs ;;
            hyphen) target=demo_gen ;;
            bin) source=main; kinds='"bin"' ;;
        esac
        # A tool that the script runs can print text of another encoding.
        printf '\351\n%s\n' "$checked" > "$printed"
        artifact() {
            printf '%s: src/%s.rs %s\n\nsrc/%s.rs:\n%s:\n\n%s\n\n# env-dep:OUT_DIR=%s\n' "$build/$1.d" "$source" "$2" "$source" "$2" "$reads" "$out" > "$build/$1.d"
            printf '{"reason":"build-script-executed","package_id":"%s","linked_libs":[],"linked_paths":[%s],"cfgs":[%s],"out_dir":"%s","env":[%s]}\n' "$package" "$paths" "$cfgs" "$out" "$inputs"
            printf '{"reason":"compiler-artifact","package_id":"demo","manifest_path":"%s/Cargo.toml","target":{"name":"%s","kind":[%s],"src_path":"%s/src/%s.rs"},"filenames":["%s/lib%s.rmeta"]}\n' "$PWD" "$target" "$kinds" "$PWD" "$source" "$build" "$1"
        }
        artifact demo "$read"
        case "$RAF_TEST_OUTCOME" in
            host) artifact host "$read" ;;
            host-elsewhere) artifact host "$build/elsewhere/bindings.rs" ;;
            second) source=main; kinds='"bin"'; artifact second src/main.rs ;;
            second-output) source=main; kinds='"bin"'; artifact second "$read" ;;
            script|script-elsewhere|earlier-script)
                # The directory of a build script ends with the hash of its record.
                reads=build.rs
                test "$RAF_TEST_OUTCOME" != script-elsewhere || reads="$build/elsewhere/bindings.rs"
                printf '%s:\n' "$reads" > "$build/demo-0a1b/$record.d"
                printf '{"reason":"compiler-artifact","package_id":"demo","manifest_path":"%s/Cargo.toml","target":{"name":"build-script-build","kind":["custom-build"],"src_path":"%s/build.rs"},"filenames":["%s/demo-0a1b/%s"]}\n' "$PWD" "$PWD" "$build" "$script"
                ;;
            second-elsewhere) source=main; kinds='"bin"'; artifact second "$build/elsewhere/bindings.rs" ;;
        esac
        ;;
    failed) exit 23 ;;
    overflow) printf '%1048577s' '' ;;
    changed) printf '%s\n' 'pub fn home() -> u32 { 8 }' > src/lib.rs ;;
    occupied) printf '%s\n' 'competing receipt' > "$RAF_TEST_RECEIPT" ;;
esac
"#;

#[test]
#[expect(
    clippy::unwrap_used,
    reason = "a failed fixture operation is a test failure at the point of use"
)]
fn default_checks_require_passing_production_evidence_for_the_current_sources_and_policy() {
    // Both entry points must require a clean verdict for exactly the inspected inputs.
    let scratch = thin_rust_testkit::TempDir::new_in(env!("CARGO_TARGET_TMPDIR")).unwrap();
    let root = scratch.path().join("demo");
    fs::create_dir_all(root.join("src")).unwrap();
    fs::write(root.join("Cargo.toml"), MANIFEST).unwrap();
    fs::write(root.join("Cargo.lock"), "version = 4\n").unwrap();
    fs::write(
        root.join("src/implementation.rs"),
        r#"
        pub struct Widget;
        impl Widget {
            #[cfg(test)] const DATA: &'static str = include_str!(concat!("test", ".txt"));
        }
        pub fn helper() {
            #[cfg(test)] let _data = include_bytes!(concat!("test", ".bin"));
        }"#,
    )
    .unwrap();
    fs::write(
        root.join("src/lib.rs"),
        r#"pub fn home() -> u32 { 7 } include!("implementation.rs",);
           #[cfg(test)] mod tests { const DATA: &str = include_str!(concat!("fixture", ".txt")); }"#,
    )
    .unwrap();
    super::write_ledger(&root, &[]);
    let receipt = scratch.path().join("run.ttl");
    let missing = check(&root, None, &[]);
    assert_eq!(missing.status.code(), Some(1));
    assert!(String::from_utf8_lossy(&missing.stdout).contains("missing production lint evidence"));
    let structural = check(&root, None, &["--no-production-lints"]);
    assert!(structural.status.success(), "{structural:?}");
    let clean = capture(&root, 0, "");
    locked_shipping_inputs(&root);
    assert_verdict(&root, &receipt, &clean, None);
    let inputs = ProductionInputs::read(&DiskTree::new(&root).unwrap()).unwrap();
    for (range, replacement) in [(2..4, "--all-targets"), (6..7, "aarch64-unknown-linux-gnu")] {
        let mut other_targets = PRODUCTION_CLIPPY_ARGS.to_vec();
        other_targets.splice(range, [replacement]);
        assert!(
            ProductionLintRun::capture(
                &inputs.digest().to_hex(),
                &inputs,
                &other_targets,
                "controlled compiler".to_owned(),
                0,
                String::new()
            )
            .is_err()
        );
    }
    fs::write(root.join("src/implementation.rs"), "fn helper() {}").unwrap();
    assert_verdict(
        &root,
        &receipt,
        &clean,
        Some("stale production lint evidence"),
    );
    let failed = capture(&root, 101, "dead_code: function helper is never used");
    assert_verdict(&root, &receipt, &failed, Some("dead_code"));
    fs::write(
        root.join("Cargo.toml"),
        MANIFEST.replace("dbg_macro = \"deny\"", "dbg_macro = \"allow\""),
    )
    .unwrap();
    let weak = capture(&root, 0, "");
    assert_verdict(&root, &receipt, &weak, Some("lints.clippy.dbg_macro"));
    fs::write(
        root.join("Cargo.toml"),
        format!("{MANIFEST}\nrestriction = {{ level = \"allow\", priority = 1 }}\n"),
    )
    .unwrap();
    let overridden = capture(&root, 0, "");
    assert_verdict(&root, &receipt, &overridden, Some("lints.clippy.dbg_macro"));
    fs::write(
        root.join("Cargo.toml"),
        format!("{MANIFEST}\ncorrectness = {{ level = \"allow\", priority = 1 }}\n"),
    )
    .unwrap();
    assert_verdict(
        &root,
        &receipt,
        &capture(&root, 0, ""),
        Some("lints.clippy.all"),
    );
    let oversized = capture(&root, 0, &"x".repeat(raf_census::MAX_LINT_BYTES));
    assert!(
        oversized
            .to_turtle()
            .unwrap_err()
            .to_string()
            .contains("byte limit")
    );
    member_configuration(&root, &receipt);
    unverified_inputs(&root, &receipt);
    macro_call_site(&root);
}

#[expect(
    clippy::unwrap_used,
    reason = "a failed fixture operation is a test failure at the point of use"
)]
fn locked_shipping_inputs(root: &Path) {
    let tree = DiskTree::new(root).unwrap();
    let expected = ProductionInputs::read(&tree).unwrap();
    fs::create_dir(root.join("tests")).unwrap();
    fs::write(root.join("tests/draft.rs"), "fn invalid( {").unwrap();
    assert_eq!(
        ProductionInputs::read(&tree).unwrap().digest(),
        expected.digest()
    );
    fs::remove_file(root.join("tests/draft.rs")).unwrap();
    fs::remove_file(root.join("Cargo.lock")).unwrap();
    let error = ProductionInputs::read(&tree).unwrap_err().to_string();
    assert!(error.contains("cargo generate-lockfile"), "{error}");
    fs::write(root.join("Cargo.lock"), "version = 4\n").unwrap();
}

#[expect(
    clippy::unwrap_used,
    reason = "a failed fixture operation is a test failure at the point of use"
)]
fn macro_call_site(root: &Path) {
    // Rust resolves a macro-emitted inclusion at its call site. A same-named
    // file beside the definition cannot attest the bytes the compiler reads.
    let tree = DiskTree::new(root).unwrap();
    fs::create_dir(root.join("src/helpers")).unwrap();
    fs::write(root.join("src/helpers/message.txt"), "ab").unwrap();
    fs::write(root.join("src/message.txt"), "a").unwrap();
    let defs = root.join("src/helpers/defs.rs");
    let main = root.join("src/lib.rs");
    fs::write(&main, r#"#[macro_use] #[path = "helpers/defs.rs"] mod defs; pub const DATA: &[u8; 1] = message!();"#).unwrap();
    fs::write(
        &defs,
        r#"macro_rules! message { () => {{ include_bytes!("message.txt") }} }"#,
    )
    .unwrap();
    let error = ProductionInputs::read(&tree).unwrap_err().to_string();
    assert!(
        error.contains("expansion call site of include_bytes!"),
        "{error}"
    );
    fs::write(
        &defs,
        r#"macro_rules! message { ($read:ident) => { $read!("message.txt") } }"#,
    )
    .unwrap();
    fs::write(&main, r#"#[macro_use] #[path = "helpers/defs.rs"] mod defs; pub const DATA: &[u8; 1] = message!(include_bytes);"#).unwrap();
    let error = ProductionInputs::read(&tree).unwrap_err().to_string();
    assert!(error.contains("forwarded include_bytes"), "{error}");
    fs::write(
        &main,
        r#"macro_rules! keep { ($include:expr) => { $include }; }
           pub const DATA: &[u8; 1] = keep!(include_bytes!("message.txt"));
           pub fn skip(include: bool, enabled: bool) -> bool { return !(include && enabled); }"#,
    )
    .unwrap();
    let direct = ProductionInputs::read(&tree).unwrap();
    fs::write(root.join("src/message.txt"), "b").unwrap();
    assert_ne!(
        ProductionInputs::read(&tree).unwrap().digest(),
        direct.digest()
    );
}

#[expect(
    clippy::unwrap_used,
    reason = "a failed fixture operation is a test failure at the point of use"
)]
fn member_configuration(root: &Path, receipt: &Path) {
    // A member can inherit its Clippy thresholds from an intermediate directory.
    let member = root.join("crates/member");
    fs::create_dir_all(member.join("src")).unwrap();
    fs::write(member.join("src/lib.rs"), "pub fn member() {}").unwrap();
    fs::write(
        member.join("Cargo.toml"),
        MANIFEST
            .replace("[workspace]", "")
            .replace("\"demo\"", "\"member\""),
    )
    .unwrap();
    fs::write(
        root.join("Cargo.toml"),
        MANIFEST.replace("[workspace]", "[workspace]\nmembers = ['crates/member']"),
    )
    .unwrap();
    let previous = capture(root, 0, "");
    assert_verdict(root, receipt, &previous, None);
    fs::write(
        root.join("crates/.clippy.toml"),
        "trivial-copy-size-limit = 12\n",
    )
    .unwrap();
    assert_verdict(
        root,
        receipt,
        &previous,
        Some("stale production lint evidence"),
    );
}

#[expect(
    clippy::unwrap_used,
    reason = "a failed fixture operation is a test failure at the point of use"
)]
fn unverified_inputs(root: &Path, receipt: &Path) {
    fs::write(root.join("Cargo.toml"), MANIFEST).unwrap();
    fs::write(root.join("build.rs"), "fn main() {}").unwrap();
    assert_verdict(
        root,
        receipt,
        &capture(root, 0, ""),
        Some("first-party build script"),
    );
    fs::remove_file(root.join("build.rs")).unwrap();
    fs::create_dir(root.join(".cargo")).unwrap();
    fs::write(
        root.join(".cargo/config.toml"),
        "[build]\nrustflags=['--cfg', 'test']\n",
    )
    .unwrap();
    let tree = DiskTree::new(root).unwrap();
    let error = ProductionInputs::read(&tree).unwrap_err().to_string();
    assert!(error.contains("build.rustflags"), "{error}");
    for (config, expected) in [
        ("env = ['RUSTFLAGS']\n", "env must be a table"),
        (
            "[target]\ninvalid = false\n",
            "target configuration must be a table",
        ),
    ] {
        fs::write(root.join(".cargo/config.toml"), config).unwrap();
        let error = ProductionInputs::read(&tree).unwrap_err().to_string();
        assert!(error.contains(expected), "{error}");
    }
    compiler_overrides(root, receipt);
    fs::write(root.join(".cargo/config"), "").unwrap();
    let effective = capture(root, 0, "");
    assert_verdict(root, receipt, &effective, None);
    fs::write(
        root.join(".cargo/config.toml"),
        "[build]\ntarget='ignored'\n",
    )
    .unwrap();
    assert_verdict(root, receipt, &effective, None);
    fs::remove_file(root.join(".cargo/config")).unwrap();
    fs::remove_file(root.join(".cargo/config.toml")).unwrap();
    let main = root.join("src/lib.rs");
    let source = fs::read_to_string(&main).unwrap();
    fs::write(&main, source.replace("#[cfg(test)]", "#[cfg(not(test))]")).unwrap();
    let error = ProductionInputs::read(&tree).unwrap_err().to_string();
    assert!(error.contains("dynamic include_str!"), "{error}");
    let rewritten = format!(
        "#[custom] mod rewritten {{ #[cfg(test)] const PATH: &str = include_str!(concat!(\"a\", \".rs\")); }}\n{source}"
    );
    fs::write(&main, rewritten).unwrap();
    let error = ProductionInputs::read(&tree).unwrap_err().to_string();
    assert!(error.contains("dynamic include_str!"), "{error}");
    fs::write(main, source).unwrap();
    fs::write(
        root.join("src/implementation.rs"),
        "use std::include as fragment; fragment!(\"nested.rs\");",
    )
    .unwrap();
    let error = ProductionInputs::read(&tree).unwrap_err().to_string();
    assert!(error.contains("aliased include!"), "{error}");
    fs::write(root.join("src/implementation.rs"), "mod generated;").unwrap();
    let error = ProductionInputs::read(&tree).unwrap_err().to_string();
    assert!(error.contains("file-backed module"), "{error}");
}

// Each of these settings adds arguments to a compiler run, and its neighbour with the same
// shape does not. A `cfg(...)` table replaces no build script, and the run uses only the
// `dev` profile.
#[expect(
    clippy::unwrap_used,
    reason = "a failed fixture operation is a test failure at the point of use"
)]
fn compiler_overrides(root: &Path, receipt: &Path) {
    let tree = DiskTree::new(root).unwrap();
    let configuration = root.join(".cargo/config.toml");
    let refused = |key: &str| {
        let error = ProductionInputs::read(&tree).unwrap_err().to_string();
        assert!(error.contains(&format!("{key} can change")), "{error}");
    };
    let flags = "['--cap-lints=allow']";
    for (table, setting, key) in [
        ("target.host.demo", "rustc-link-search", "target.host.demo"),
        (
            "target.'cfg(unix)'",
            "rustflags",
            "target.cfg(unix).rustflags",
        ),
        (
            "target.thumbv8m.main-none-eabi",
            "rustflags",
            "target.thumbv8m.main-none-eabi.rustflags",
        ),
        ("host", "rustflags", "host.rustflags"),
        ("host.demo", "rustc-link-search", "host.demo"),
        ("profile.dev", "rustflags", "profile.dev.rustflags"),
        (
            "profile.dev.build-override",
            "rustflags",
            "profile.dev.build-override.rustflags",
        ),
        (
            "profile.dev.package.demo",
            "rustflags",
            "profile.dev.package.demo.rustflags",
        ),
    ] {
        let text = format!("[{table}]\n{setting} = {flags}\n");
        fs::write(&configuration, &text).unwrap();
        refused(key);
        if table.starts_with("profile") {
            fs::write(&configuration, "").unwrap();
            fs::write(root.join("Cargo.toml"), format!("{MANIFEST}{text}")).unwrap();
            refused(key);
            fs::write(root.join("Cargo.toml"), MANIFEST).unwrap();
        }
    }
    // A table below `host` with a tool alone is refused by the name of that setting. The
    // `host` table itself accepts both tools, as the neighbours below show.
    for (settings, named) in [
        ("linker = 'cc'\n", Some("host.demo.linker")),
        ("runner = ['env']\n", Some("host.demo.runner")),
        ("linker = 'cc'\nrustflags = []\n", None),
    ] {
        fs::write(&configuration, format!("[host.demo]\n{settings}")).unwrap();
        let Some(named) = named else {
            refused("host.demo");
            continue;
        };
        let error = ProductionInputs::read(&tree).unwrap_err().to_string();
        assert!(
            error.contains(&format!("{named} selects a host tool")),
            "{error}"
        );
        assert!(!error.contains("compiler invocation"), "{error}");
    }
    fs::write(
        &configuration,
        "[target.host]\nlinker = 'cc'\nrunner = ['env']\n[target.'cfg(unix)'.demo]\nrustc-link-search = ['native=lib']\n[target.thumbv8m.main-none-eabi]\nrunner = 'run'\n[host]\nlinker = 'cc'\nrunner = ['env']\n[profile.dev.package.demo]\nopt-level = 1\n",
    )
    .unwrap();
    let profiles = format!(
        "cargo-features = ['profile-rustflags']\n{MANIFEST}[profile.dev]\ndebug = 1\n[profile.release]\nrustflags = {flags}\n"
    );
    fs::write(root.join("Cargo.toml"), profiles).unwrap();
    assert_verdict(root, receipt, &capture(root, 0, ""), None);
    fs::write(root.join("Cargo.toml"), MANIFEST).unwrap();
    fs::remove_file(configuration).unwrap();
}

/// The item limit also bounds the load of the production lint inputs, which reads every
/// member and not only the ledger roots. A refusal gives no part of the verdict.
#[test]
#[expect(
    clippy::unwrap_used,
    reason = "a failed fixture operation is a test failure at the point of use"
)]
fn the_item_limit_bounds_the_load_of_the_production_lint_inputs() {
    let target = Path::new(env!("CARGO_TARGET_TMPDIR"));
    let scratch = thin_rust_testkit::TempDir::new_in(target).unwrap();
    let root = scratch.path();
    super::source_fixture(root);
    let manifest = fs::read_to_string(root.join("Cargo.toml")).unwrap();
    fs::write(
        root.join("Cargo.toml"),
        manifest.replacen("[workspace]", "[workspace]\nmembers=['large']", 1),
    )
    .unwrap();
    fs::write(root.join("Cargo.lock"), "version = 4\n").unwrap();
    fs::write(root.join(raf_census::LEDGER_FILE), super::ledger(1)).unwrap();
    fs::create_dir_all(root.join("large/src")).unwrap();
    fs::write(
        root.join("large/Cargo.toml"),
        "[package]\nname='large'\nversion='1.0.0'\nedition='2024'\n",
    )
    .unwrap();
    let mut library = String::new();
    for index in 0..2000 {
        writeln!(library, "pub const LARGE_{index}: u32 = {index};").unwrap();
    }
    fs::write(root.join("large/src/lib.rs"), library).unwrap();
    let tree = DiskTree::new(root).unwrap();
    let charged = raf_source::Workspace::load(&tree, &["large"])
        .unwrap()
        .usage()
        .item_bytes
        .to_string();
    let sufficient = raf_source::Budget::ItemBytes.limit().to_string();
    for command in ["check", "lint-inputs"] {
        let run = |limit: &str| super::run(root, &[command, "--max-item-bytes", limit]);
        let refused = run(&charged);
        assert_eq!(refused.status.code(), Some(1), "{refused:?}");
        assert_eq!(refused.stdout, [] as [u8; 0], "{command}");
        let message = String::from_utf8_lossy(&refused.stderr);
        assert!(message.contains("raise --max-item-bytes"), "{message}");
        let accepted = run(&sufficient);
        assert_ne!(accepted.stdout, [] as [u8; 0], "{accepted:?}");
    }
}
