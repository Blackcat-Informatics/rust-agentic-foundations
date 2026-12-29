// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! Package-local generated bindings and the matching trusted Cargo observations.

use super::{ProductionInputs, file_error, includes};
use crate::Error;
use purrdf_core::ContentDigest;
use purrdf_lex::json::{
    self, Value,
    record::{DecodeError, FromJson, Record},
};
use raf_source::{
    DiskTree, LoadOptions, PackageId, RelPath, SourceFile, Target, TargetKind, Tree, Workspace,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::{Path, PathBuf},
};
use thin_rust_sha2::Sha256;

const DECLARATION: &str = "raf-lint-bindings.json";

#[derive(Debug, Default)]
pub(super) struct Bindings {
    packages: BTreeMap<PackageId, Binding>,
    sources: BTreeSet<RelPath>,
    verified: Option<ContentDigest>,
}

#[derive(Debug)]
struct Binding {
    manifest: RelPath,
    root: RelPath,
    kind: String,
    name: String,
    output: String,
    sha256: ContentDigest,
    inputs: BTreeSet<String>,
    used: bool,
}

pub(super) fn relative(name: &str) -> bool {
    !name.is_empty() && RelPath::is_canonical(name) && !name.split('/').any(|part| part == "..")
}

fn join(dir: &RelPath, name: &str) -> Result<RelPath, Error> {
    dir.join(name).map_err(|e| Error::Options(e.to_string()))
}

fn json_value(text: &str) -> Result<Value, Error> {
    json::read_slice(
        text.as_bytes(),
        json::Limits {
            max_depth: 32,
            max_values: 65_536,
            max_string_bytes: crate::MAX_LEDGER_BYTES,
            unique_members: true,
        },
    )
    .map_err(|e| Error::Options(format!("production binding JSON: {e}")))
}

impl Binding {
    /// `None` for a declaration whose fields decode and whose values are not admissible.
    fn decode(manifest: RelPath, value: &Value) -> Result<Option<Self>, DecodeError> {
        let mut row = Record::new(value, DECLARATION)?;
        let kind = row.required("kind")?;
        let name = row.required("target")?;
        let output: String = row.required("output")?;
        let sha256 = ContentDigest::from_hex(&row.required::<String>("sha256")?);
        let listed: Vec<String> = row.required("inputs")?;
        row.deny_unknown()?;
        let count = listed.len();
        let inputs: BTreeSet<_> = listed.into_iter().collect();
        let admissible = !inputs.is_empty()
            && inputs.len() == count
            && inputs.iter().all(|input| relative(input))
            && relative(&output)
            && Path::new(&output)
                .extension()
                .is_some_and(|extension| extension == "rs");
        Ok(sha256.filter(|_| admissible).map(|sha256| Self {
            manifest,
            root: RelPath::root(),
            kind,
            name,
            output,
            sha256,
            inputs,
            used: false,
        }))
    }

    /// Cargo reports a library under its crate name, where `-` is `_`, and a
    /// binary under its written name.
    fn matches(&self, target: &Target) -> bool {
        match target.kind {
            TargetKind::Lib => self.kind == "lib" && self.name == target.crate_path,
            TargetKind::Bin => self.kind == "bin" && self.name == target.name,
            _ => false,
        }
    }
}

impl Bindings {
    pub(super) fn read(
        tree: &impl Tree,
        workspace: &Workspace,
        options: &LoadOptions,
        files: &mut BTreeMap<RelPath, ContentDigest>,
    ) -> Result<Self, Error> {
        let mut result = Self::default();
        let mut remaining = options.max_total_bytes;
        for package in workspace.packages() {
            let path = join(&package.dir, DECLARATION)?;
            if tree
                .entry(&path)
                .map_err(|e| file_error(&path, e))?
                .is_none()
            {
                continue;
            }
            let text = tree
                .read(&path, options.max_file_bytes.min(remaining as u64))
                .map_err(|e| file_error(&path, e))?;
            remaining -= text.len();
            files.insert(path.clone(), ContentDigest::of(text.as_bytes()));
            let mut binding = Binding::decode(package.manifest.clone(), &json_value(&text)?)
                .map_err(|e| Error::Options(format!("{path}: {e}")))?
                .ok_or_else(|| {
                    Error::Options(format!(
                        "{path}: declare distinct canonical package inputs, an OUT_DIR .rs output and its SHA-256"
                    ))
                })?;
            let script = workspace
                .targets()
                .find(|target| {
                    target.kind == TargetKind::BuildScript
                        && workspace.package(target.package_id) == Some(package)
                })
                .ok_or_else(|| {
                    Error::Options(format!("{path}: expected a first-party build script"))
                })?;
            for input in &binding.inputs {
                let source = join(&package.dir, input)?;
                let bytes = tree
                    .read_bytes(&source, options.max_file_bytes.min(remaining as u64))
                    .map_err(|e| file_error(&source, e))?;
                remaining -= bytes.len();
                files.insert(source, ContentDigest::of(&bytes));
            }
            binding.root = workspace
                .targets()
                .find(|target| {
                    target.package_id == script.package_id
                        && binding.matches(target)
                })
                .ok_or_else(|| {
                    Error::Options(format!(
                        "{path}: no {} target is named {}; give the name that Cargo reports, with _ for - in a library",
                        binding.kind, binding.name
                    ))
                })?
                .root
                .clone();
            result.packages.insert(script.package_id, binding);
        }
        Ok(result)
    }

    pub(super) fn consume(
        &mut self,
        workspace: &Workspace,
        file: &SourceFile,
        output: &str,
    ) -> Result<(), Error> {
        let refuse = || {
            Error::Options(format!(
                "{}: undeclared generated input {output}; {DECLARATION} binds one output to one target of its package",
                file.path
            ))
        };
        for reach in file.reached.iter().filter(|reach| !reach.test) {
            let target = workspace.target(reach.target).ok_or_else(refuse)?;
            let binding = self
                .packages
                .get_mut(&target.package_id)
                .filter(|binding| binding.output == output && binding.matches(target))
                .ok_or_else(refuse)?;
            binding.used = true;
        }
        Ok(())
    }

    /// Keep the paths that the input digest records, to judge what the compiler read.
    pub(super) fn record(&mut self, files: &BTreeMap<RelPath, ContentDigest>) {
        if !self.is_empty() {
            self.sources = files.keys().cloned().collect();
        }
    }

    pub(super) fn check_used(&self) -> Result<(), Error> {
        if let Some(binding) = self.packages.values().find(|b| !b.used) {
            return Err(Error::Options(format!(
                "{}: {} has no direct generated inclusion of {}",
                binding.manifest, binding.name, binding.output
            )));
        }
        Ok(())
    }

    pub(super) fn is_empty(&self) -> bool {
        self.packages.is_empty()
    }
    pub(super) fn declared(&self, package: PackageId) -> bool {
        self.packages.contains_key(&package)
    }
    pub(super) fn verified(&self, messages: &str) -> bool {
        self.verified == Some(ContentDigest::of(messages.as_bytes()))
    }
}

/// One run of a build script, as Cargo reports it.
struct Script {
    out: String,
    env: Value,
    /// The search paths that Cargo gives the compiler for this package.
    paths: Vec<String>,
}

struct Artifact {
    package: String,
    file: String,
}

/// The compiler writes its dependency record beside the metadata of the artifact.
fn artifact_file(files: &Value) -> Result<String, Error> {
    let files = Vec::<String>::from_json(files)
        .map_err(|e| Error::Options(format!("Cargo artifact files: {e}")))?;
    let metadata = |file: &&String| Path::new(file).extension().is_some_and(|e| e == "rmeta");
    files
        .iter()
        .find(metadata)
        .or(files.first())
        .cloned()
        .ok_or_else(|| Error::Options("Cargo reported an artifact without a file".into()))
}

#[derive(Default)]
struct Messages {
    scripts: BTreeMap<String, Vec<Script>>,
    artifacts: BTreeMap<(String, String, String, String), Vec<Artifact>>,
}

fn field<'a>(value: &'a Value, key: &str) -> Result<&'a Value, Error> {
    value
        .as_object()
        .and_then(|object| object.get(key))
        .ok_or_else(|| Error::Options(format!("Cargo binding evidence lacks {key}")))
}

fn string(value: &Value, key: &str) -> Result<String, Error> {
    field(value, key)?
        .as_str()
        .map(str::to_owned)
        .ok_or_else(|| Error::Options(format!("Cargo binding evidence needs a string {key}")))
}

/// Cargo gives the compiler each value of a build script as an argument of its own. The
/// compiler replaces one that starts with `@` with the lines of the file it names, and
/// Clippy reads one that starts with `-` as an option. Either can change the lint levels.
fn plain_argument(package: &str, argument: &str) -> Result<(), Error> {
    if argument.starts_with(['@', '-']) {
        return Err(Error::Options(format!(
            "{package}: the build script gives the compiler {argument}, which it can read as an option or a file of options; print a plain value, such as native=PATH for a search path"
        )));
    }
    Ok(())
}

impl Script {
    /// The search paths of a dependency reach the compiler of the package that uses it,
    /// so the values of every script must be plain.
    fn read(message: &Value) -> Result<Self, Error> {
        let package = string(message, "package_id")?;
        let values = |key| {
            let values = Vec::<String>::from_json(field(message, key)?)
                .map_err(|e| Error::Options(format!("Cargo script {key}: {e}")))?;
            for value in &values {
                plain_argument(&package, value)?;
            }
            Ok::<_, Error>(values)
        };
        values("cfgs")?;
        values("linked_libs")?;
        Ok(Self {
            out: string(message, "out_dir")?,
            env: field(message, "env")?.clone(),
            paths: values("linked_paths")?,
        })
    }
}

fn compiled_kind(kinds: &[Value]) -> Result<Option<&'static str>, Error> {
    let mut seen = BTreeSet::new();
    let mut selected = None;
    for kind in kinds {
        let kind = kind
            .as_str()
            .ok_or_else(|| Error::Options("invalid Cargo target kind".into()))?;
        let family = match kind {
            "bin" => Some("bin"),
            "lib" | "rlib" | "dylib" | "cdylib" | "staticlib" | "proc-macro" => Some("lib"),
            "custom-build" => Some("custom-build"),
            _ => None,
        };
        if (!seen.is_empty() && selected != family) || !seen.insert(kind) {
            return Err(Error::Options(
                "mixed or duplicate Cargo target kinds".into(),
            ));
        }
        selected = family;
    }
    Ok(selected)
}

impl Messages {
    fn read(text: &str) -> Result<Self, Error> {
        let mut result = Self::default();
        for line in text
            .lines()
            .filter(|line| line.starts_with(r#"{"reason":"#))
        {
            let value = json_value(line)?;
            match string(&value, "reason")?.as_str() {
                "build-script-executed" => result
                    .scripts
                    .entry(string(&value, "package_id")?)
                    .or_default()
                    .push(Script::read(&value)?),
                "compiler-artifact" => {
                    let target = field(&value, "target")?;
                    let Value::Array(kinds) = field(target, "kind")? else {
                        return Err(Error::Options("invalid Cargo target kind".into()));
                    };
                    if let Some(kind) = compiled_kind(kinds)? {
                        result
                            .artifacts
                            .entry((
                                string(&value, "manifest_path")?,
                                kind.to_owned(),
                                string(target, "name")?,
                                string(target, "src_path")?,
                            ))
                            .or_default()
                            .push(Artifact {
                                package: string(&value, "package_id")?,
                                file: artifact_file(field(&value, "filenames")?)?,
                            });
                    }
                }
                _ => {}
            }
        }
        Ok(result)
    }

    /// Cargo can build a target for the host as well as for the selected target,
    /// each from its own run of the build script. Every one of them must hold.
    fn verify(&self, binding: &Binding, build: &mut Build<'_>) -> Result<(), Error> {
        let target = (
            build.absolute(&binding.manifest),
            binding.kind.clone(),
            binding.name.clone(),
            build.absolute(&binding.root),
        );
        let missing = || {
            Error::Options(format!(
                "{}: Cargo reported no matching Cargo target and build script for {}",
                binding.manifest, binding.name
            ))
        };
        let artifacts = self.artifacts.get(&target).ok_or_else(missing)?;
        for artifact in artifacts {
            let scripts = self.scripts.get(&artifact.package).ok_or_else(missing)?;
            let mut outputs = BTreeSet::new();
            for script in scripts {
                binding.check_script(&script.env)?;
                build.check_arguments(binding, script)?;
                outputs.insert(build.output(binding, &script.out)?);
            }
            if !build.check_reads(binding, artifact, &outputs)? {
                return Err(Error::Options(format!(
                    "{}: the compiler did not read the generated {} for {}",
                    artifact.file, binding.output, binding.name
                )));
            }
        }
        // The declaration covers the build script of the package, which is compiled
        // too, and each target of the package can read what that script writes.
        let others = self
            .artifacts
            .iter()
            .filter(|(other, _)| other.0 == target.0 && **other != target);
        for artifact in others.flat_map(|(_, artifacts)| artifacts) {
            build.check_reads(binding, artifact, &BTreeSet::new())?;
        }
        Ok(())
    }
}

/// The caller's build directory, read within one byte allowance.
struct Build<'a> {
    root: &'a Path,
    dir: &'a Path,
    tree: DiskTree,
    /// Where the disk keeps each recorded source. Several paths can lead to one file.
    sources: BTreeSet<PathBuf>,
    remaining: usize,
}

impl Build<'_> {
    fn absolute(&self, path: &RelPath) -> String {
        self.root.join(path.as_str()).display().to_string()
    }

    fn read(&mut self, path: &Path) -> Result<(RelPath, String), Error> {
        let (path, bytes) = self.read_bytes(path)?;
        let text = String::from_utf8(bytes)
            .map_err(|e| Error::Options(format!("{path}: expected UTF-8 build evidence: {e}")))?;
        Ok((path, text))
    }

    fn read_bytes(&mut self, path: &Path) -> Result<(RelPath, Vec<u8>), Error> {
        let path = path
            .strip_prefix(self.dir)
            .ok()
            .and_then(Path::to_str)
            .filter(|path| relative(path))
            .ok_or_else(|| {
                Error::Options(format!(
                    "{}: Cargo wrote build evidence outside {}",
                    path.display(),
                    self.dir.display()
                ))
            })?;
        let path = join(&RelPath::root(), path)?;
        let limit = LoadOptions::default()
            .max_file_bytes
            .min(self.remaining as u64);
        let bytes = self
            .tree
            .read_bytes(&path, limit)
            .map_err(|e| file_error(&path, e))?;
        self.remaining -= bytes.len();
        Ok((path, bytes))
    }

    /// The compiler looks for crates in a search path unless its kind is `native` or
    /// `framework`, and its dependency record does not name a crate that it finds there.
    ///
    /// Cargo reports each value that it gives the compiler except the expected
    /// configurations, which only its copy of the script output holds: `run/stdout`
    /// beside the output directory, or `output` in its earlier layout. A script can write
    /// the other file. Cargo skips a line that is not UTF-8.
    fn check_arguments(&mut self, binding: &Binding, script: &Script) -> Result<(), Error> {
        let libraries = |path: &&String| {
            !["native=", "framework="]
                .iter()
                .any(|kind| path.starts_with(kind))
        };
        if let Some(path) = script.paths.iter().find(libraries) {
            return Err(Error::Options(format!(
                "{}: the build script gives the compiler the search path {path}, where it can find a crate that no input records; print native=PATH or framework=PATH",
                binding.manifest
            )));
        }
        let run = Path::new(&script.out).with_file_name("run").join("stdout");
        let earlier = Path::new(&script.out).with_file_name("output");
        let mut printed = if self.present(&run)? {
            self.read_bytes(&run)?.1
        } else {
            Vec::new()
        };
        if printed.is_empty() || self.present(&earlier)? {
            printed.push(b'\n');
            printed.extend(self.read_bytes(&earlier)?.1);
        }
        printed
            .split(|byte| *byte == b'\n')
            .filter_map(|line| {
                let line = std::str::from_utf8(line).ok()?.trim();
                line.strip_prefix("cargo::")
                    .or_else(|| line.strip_prefix("cargo:"))?
                    .strip_prefix("rustc-check-cfg=")
            })
            .try_for_each(|expected| plain_argument(binding.manifest.as_str(), expected))
    }

    /// Whether the build directory holds `path`.
    fn present(&self, path: &Path) -> Result<bool, Error> {
        let Some(path) = path
            .strip_prefix(self.dir)
            .ok()
            .and_then(Path::to_str)
            .filter(|path| relative(path))
        else {
            return Ok(false);
        };
        let path = join(&RelPath::root(), path)?;
        let entry = self.tree.entry(&path).map_err(|e| file_error(&path, e))?;
        Ok(entry.is_some())
    }

    /// The absolute path of a generated file that has the declared contents.
    fn output(&mut self, binding: &Binding, out: &str) -> Result<PathBuf, Error> {
        let output = Path::new(out).join(&binding.output);
        let (path, text) = self.read(&output)?;
        let mut hash = Sha256::new();
        hash.update(text.as_bytes());
        let digest = ContentDigest::from_raw(hash.finalize());
        if digest != binding.sha256 {
            return Err(Error::Options(format!(
                "{path}: generated SHA-256 {} differs from {DECLARATION}",
                digest.to_hex()
            )));
        }
        includes::check_binding(&path, &text)?;
        Ok(output)
    }

    /// The spelling of an inclusion does not prove the file that it opens: a macro
    /// in scope can replace `env!` or `concat!`. The compiler's own record does. The
    /// result is whether the compiler read one of `outputs`.
    fn check_reads(
        &mut self,
        binding: &Binding,
        artifact: &Artifact,
        outputs: &BTreeSet<PathBuf>,
    ) -> Result<bool, Error> {
        let file = Path::new(&artifact.file);
        let stem = file
            .file_stem()
            .and_then(std::ffi::OsStr::to_str)
            .unwrap_or_default();
        let name = stem.strip_prefix("lib").unwrap_or(stem);
        let record = file.with_file_name(format!("{name}.d"));
        // The earlier layout of Cargo links a build script to a name without the hash
        // that its directory ends with.
        let hash = file
            .parent()
            .and_then(Path::file_name)
            .and_then(std::ffi::OsStr::to_str)
            .and_then(|directory| directory.rsplit_once('-'))
            .map_or("", |(_, hash)| hash);
        let hashed = file.with_file_name(format!("{}-{hash}.d", name.replace('-', "_")));
        let earlier = !self.present(&record)? && self.present(&hashed)?;
        let (_, text) = self.read(if earlier { &hashed } else { &record })?;
        let mut included = false;
        for read in dependencies(&text) {
            let read = Path::new(&read);
            if outputs.contains(read) {
                included = true;
            } else if !self.recorded(binding, read) {
                return Err(Error::Options(format!(
                    "{}: the compiler read {}, which the production inputs do not record for this target; use recorded sources and include {} only in {}, with the standard include!, concat! and env! macros",
                    binding.manifest,
                    read.display(),
                    binding.output,
                    binding.name
                )));
            }
        }
        Ok(included)
    }

    /// Cargo runs the compiler in the workspace root. The compiler keeps the `..` of a
    /// module path, and a directory or a file can be a symlink, so only the disk decides
    /// which file a path names. Clippy also names the configuration that it finds in a
    /// directory above the package.
    fn recorded(&self, binding: &Binding, read: &Path) -> bool {
        let read = self.root.join(read);
        read.canonicalize()
            .is_ok_and(|read| self.sources.contains(&read))
            || (["clippy.toml", ".clippy.toml"]
                .iter()
                .any(|name| read.ends_with(name))
                && read
                    .parent()
                    .is_some_and(|dir| self.root.join(binding.manifest.as_str()).starts_with(dir)))
    }
}

/// Cargo gives a variable of a build script to the compiler process, where it
/// could replace the lint arguments or the configuration that a receipt states.
fn steers_compiler(name: &str) -> bool {
    ["CLIPPY_", "CARGO", "RUST", "LD_", "DYLD_"]
        .iter()
        .any(|prefix| name.starts_with(prefix))
        || matches!(name, "SYSROOT" | "PATH" | "HOME" | "TMPDIR")
}

/// The files of a compiler dependency record. It repeats each one as a rule
/// without prerequisites and escapes the spaces of a name.
fn dependencies(text: &str) -> impl Iterator<Item = String> + '_ {
    text.lines()
        .filter(|line| !line.starts_with("# "))
        .filter_map(|line| line.strip_suffix(':'))
        .map(|name| name.replace(r"\ ", " "))
}

impl Binding {
    fn check_script(&self, env: &Value) -> Result<(), Error> {
        let variables = Vec::<Vec<String>>::from_json(env)
            .map_err(|e| Error::Options(format!("Cargo script environment: {e}")))?;
        let mut declaration = None;
        for pair in &variables {
            let [name, value] = pair.as_slice() else {
                return Err(Error::Options(
                    "invalid Cargo build script environment pair".into(),
                ));
            };
            if name == "OUT_DIR" {
                return Err(Error::Options(
                    "the build script cannot override OUT_DIR".into(),
                ));
            }
            if steers_compiler(name) {
                return Err(Error::Options(format!(
                    "{}: the build script sets {name}, a name that Cargo, the compiler or Clippy can read; use another name",
                    self.manifest
                )));
            }
            if name == "RAF_LINT_INPUTS" && declaration.replace(value).is_some() {
                return Err(Error::Options(
                    "duplicate RAF_LINT_INPUTS declaration".into(),
                ));
            }
        }
        let Some(inputs) = declaration else {
            return Err(Error::Options(format!(
                "{}: emit exactly one cargo::rustc-env=RAF_LINT_INPUTS with a JSON array of input paths",
                self.manifest
            )));
        };
        let inputs = Vec::<String>::from_json(&json_value(inputs)?)
            .map_err(|e| Error::Options(format!("RAF_LINT_INPUTS: {e}")))?;
        if inputs.len() != self.inputs.len()
            || inputs.into_iter().collect::<BTreeSet<_>>() != self.inputs
        {
            return Err(Error::Options(format!(
                "{}: build script RAF_LINT_INPUTS differ from declared inputs {:?}",
                self.manifest, self.inputs
            )));
        }
        Ok(())
    }
}

impl ProductionInputs {
    /// Validate the trusted Clippy messages and generated files against the
    /// caller's canonical workspace and explicitly selected Cargo build directory.
    /// This reads only build data and never executes the inspected workspace.
    ///
    /// # Errors
    /// Refuses a missing or mismatched package, target, set of generator inputs or
    /// generated output, a file that the compiler read and the inputs do not
    /// record, and invalid or oversized build evidence.
    pub fn verify_bindings(
        &mut self,
        root: &Path,
        build: &Path,
        messages: &str,
    ) -> Result<(), Error> {
        self.bindings.verified = None;
        if messages.len() > crate::MAX_LEDGER_BYTES || !root.is_absolute() || !build.is_absolute() {
            return Err(Error::Options(
                "generated bindings require bounded Cargo output and absolute roots".into(),
            ));
        }
        let tree = DiskTree::new(build).map_err(|source| Error::Tree {
            file: build.display().to_string(),
            source,
        })?;
        let records = Messages::read(messages)?;
        let sources = self.bindings.sources.iter().map(|source| {
            root.join(source.as_str()).canonicalize().map_err(|e| {
                Error::Options(format!("{source}: cannot resolve a production input: {e}"))
            })
        });
        let sources = sources.collect::<Result<_, _>>()?;
        let mut build = Build {
            root,
            dir: build,
            tree,
            sources,
            remaining: LoadOptions::default().max_total_bytes,
        };
        for binding in self.bindings.packages.values() {
            records.verify(binding, &mut build)?;
        }
        self.bindings.verified = Some(ContentDigest::of(messages.as_bytes()));
        Ok(())
    }
}
