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
    DiskTree, LoadOptions, PackageId, RelPath, SourceFile, TargetKind, Tree, Workspace,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
};
use thin_rust_sha2::Sha256;

const DECLARATION: &str = "raf-lint-bindings.json";

#[derive(Debug, Default)]
pub(super) struct Bindings {
    packages: BTreeMap<PackageId, Binding>,
    verified: Option<ContentDigest>,
}

#[derive(Debug)]
struct Binding {
    manifest: RelPath,
    root: RelPath,
    kind: String,
    name: String,
    output: String,
    sha256: String,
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
    fn decode(manifest: RelPath, value: &Value) -> Result<Self, DecodeError> {
        let mut row = Record::new(value, DECLARATION)?;
        let binding = Self {
            manifest,
            root: RelPath::root(),
            kind: row.required("kind")?,
            name: row.required("target")?,
            output: row.required("output")?,
            sha256: row.required("sha256")?,
            inputs: row.required::<Vec<String>>("inputs")?.into_iter().collect(),
            used: false,
        };
        row.deny_unknown()?;
        Ok(binding)
    }

    fn matches(&self, name: &str, kind: TargetKind) -> bool {
        self.name == name
            && matches!(
                (self.kind.as_str(), kind),
                ("lib", TargetKind::Lib) | ("bin", TargetKind::Bin)
            )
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
                .map_err(|e| Error::Options(format!("{path}: {e}")))?;
            if binding.inputs.is_empty()
                || !binding.inputs.iter().all(|input| relative(input))
                || !relative(&binding.output)
                || Path::new(&binding.output)
                    .extension()
                    .and_then(std::ffi::OsStr::to_str)
                    != Some("rs")
                || ContentDigest::from_hex(&binding.sha256).is_none()
            {
                return Err(Error::Options(format!(
                    "{path}: declare canonical package inputs, an OUT_DIR .rs output and its SHA-256"
                )));
            }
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
                        && binding.matches(&target.name, target.kind)
                })
                .ok_or_else(|| {
                    Error::Options(format!(
                        "{path}: expected a matching library or binary target"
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
                "{}: undeclared generated input {output}; declare it for this target in {DECLARATION}",
                file.path
            ))
        };
        for reach in file.reached.iter().filter(|reach| !reach.test) {
            let target = workspace.target(reach.target).ok_or_else(refuse)?;
            let binding = self
                .packages
                .get_mut(&target.package_id)
                .filter(|binding| {
                    binding.output == output && binding.matches(&target.name, target.kind)
                })
                .ok_or_else(refuse)?;
            binding.used = true;
        }
        Ok(())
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

#[derive(Default)]
struct Messages {
    scripts: BTreeMap<String, Vec<(String, Value)>>,
    artifacts: BTreeMap<(String, String, String, String), Vec<String>>,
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

fn shipping_kind(kinds: &[Value]) -> Result<Option<&'static str>, Error> {
    let mut seen = BTreeSet::new();
    let mut selected = None;
    for kind in kinds {
        let kind = kind
            .as_str()
            .ok_or_else(|| Error::Options("invalid Cargo target kind".into()))?;
        let family = match kind {
            "bin" => Some("bin"),
            "lib" | "rlib" | "dylib" | "cdylib" | "staticlib" | "proc-macro" => Some("lib"),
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
        for line in text.lines().filter(|line| line.starts_with('{')) {
            let value = json_value(line)?;
            match string(&value, "reason")?.as_str() {
                "build-script-executed" => result
                    .scripts
                    .entry(string(&value, "package_id")?)
                    .or_default()
                    .push((string(&value, "out_dir")?, field(&value, "env")?.clone())),
                "compiler-artifact" => {
                    let target = field(&value, "target")?;
                    let Value::Array(kinds) = field(target, "kind")? else {
                        return Err(Error::Options("invalid Cargo target kind".into()));
                    };
                    if let Some(kind) = shipping_kind(kinds)? {
                        result
                            .artifacts
                            .entry((
                                string(&value, "manifest_path")?,
                                kind.to_owned(),
                                string(target, "name")?,
                                string(target, "src_path")?,
                            ))
                            .or_default()
                            .push(string(&value, "package_id")?);
                    }
                }
                _ => {}
            }
        }
        Ok(result)
    }

    fn out_dir(&self, binding: &Binding, root: &Path, build: &Path) -> Result<RelPath, Error> {
        let manifest = root.join(binding.manifest.as_str()).display().to_string();
        let target = (
            manifest,
            binding.kind.clone(),
            binding.name.clone(),
            root.join(binding.root.as_str()).display().to_string(),
        );
        let refuse = || {
            Error::Options(format!(
                "{}: expected one matching Cargo target and build script with OUT_DIR under {}",
                binding.manifest,
                build.display()
            ))
        };
        let Some([package]) = self.artifacts.get(&target).map(Vec::as_slice) else {
            return Err(refuse());
        };
        let Some([(out, env)]) = self.scripts.get(package).map(Vec::as_slice) else {
            return Err(refuse());
        };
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
            if name == "RAF_LINT_INPUTS" && declaration.replace(value).is_some() {
                return Err(Error::Options(
                    "duplicate RAF_LINT_INPUTS declaration".into(),
                ));
            }
        }
        let Some(inputs) = declaration else {
            return Err(Error::Options(format!(
                "{}: emit exactly one cargo::rustc-env=RAF_LINT_INPUTS with a JSON array of input paths",
                binding.manifest
            )));
        };
        let inputs = Vec::<String>::from_json(&json_value(inputs)?)
            .map_err(|e| Error::Options(format!("RAF_LINT_INPUTS: {e}")))?;
        if inputs.len() != binding.inputs.len()
            || inputs.into_iter().collect::<BTreeSet<_>>() != binding.inputs
        {
            return Err(Error::Options(format!(
                "{}: build script RAF_LINT_INPUTS differ from declared inputs {:?}",
                binding.manifest, binding.inputs
            )));
        }
        let relative_dir = Path::new(out)
            .strip_prefix(build)
            .ok()
            .and_then(Path::to_str)
            .filter(|p| relative(p) && p.ends_with("/out"))
            .ok_or_else(refuse)?;
        join(&RelPath::root(), relative_dir)
    }
}

impl Binding {
    fn verify(&self, tree: &DiskTree, dir: &RelPath, remaining: &mut usize) -> Result<(), Error> {
        let output = join(dir, &self.output)?;
        let text = tree
            .read(
                &output,
                LoadOptions::default().max_file_bytes.min(*remaining as u64),
            )
            .map_err(|e| file_error(&output, e))?;
        *remaining -= text.len();
        let mut hash = Sha256::new();
        hash.update(text.as_bytes());
        let digest = thin_rust_hex::encode(&hash.finalize());
        if digest != self.sha256 {
            return Err(Error::Options(format!(
                "{output}: generated SHA-256 {digest} differs from {DECLARATION}"
            )));
        }
        includes::check_binding(&output, &text)
    }
}

impl ProductionInputs {
    /// Validate the trusted Clippy messages and generated files against the
    /// caller's canonical workspace and explicitly selected Cargo build directory.
    /// This reads only build data and never executes the inspected workspace.
    ///
    /// # Errors
    /// Refuses missing, ambiguous or mismatched package, target, generator inputs
    /// or generated output, and invalid or oversized build evidence.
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
        let mut remaining = LoadOptions::default().max_total_bytes;
        for binding in self.bindings.packages.values() {
            let dir = records.out_dir(binding, root, build)?;
            binding.verify(&tree, &dir, &mut remaining)?;
        }
        self.bindings.verified = Some(ContentDigest::of(messages.as_bytes()));
        Ok(())
    }
}
