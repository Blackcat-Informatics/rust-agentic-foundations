// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! Decide from text alone whether the packaged files are the release and what the registry still
//! lacks.
//!
//! The caller supplies Cargo's metadata, a `SHA256SUMS` text and the registry's index file of each
//! package. Nothing here starts a process or reads a file, the network or a clock.

use std::collections::BTreeMap;
use std::error::Error;

use purrdf_lex::json::{self, Object, Value};
use thin_rust_hex::Digest32;

type Outcome<T> = Result<T, Box<dyn Error>>;

/// The packages of one release, each with the digest of its packaged file.
#[derive(Debug)]
pub(crate) struct Release {
    version: String,
    files: BTreeMap<String, Digest32>,
}

/// What the registry holds of one package at the version of the release.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Published {
    /// The registry has no such version.
    Absent,
    /// The registry has this version with the bytes of the release.
    Same,
}

impl Release {
    /// Match the files that `sums` lists with the public packages of the workspace.
    ///
    /// # Errors
    /// Refuses packages with different versions, a file that is missing, repeated or not of this
    /// release, and text that is not of the stated form.
    pub(crate) fn collect(metadata: &str, sums: &str) -> Outcome<Self> {
        let (version, names) = packages(metadata)?;
        let mut listed = BTreeMap::new();
        for line in sums.lines() {
            let (digest, file) = line
                .split_once("  ")
                .or_else(|| line.split_once(" *"))
                .ok_or_else(|| format!("no digest and file name in the line {line:?}"))?;
            let digest = Digest32::from_hex(digest)
                .ok_or_else(|| format!("{file}: {digest:?} is no SHA-256 digest"))?;
            if listed.insert(file.to_owned(), digest).is_some() {
                return Err(format!("{file} is listed twice").into());
            }
        }
        let mut files = BTreeMap::new();
        for name in names {
            let file = format!("{name}-{version}.crate");
            let digest = listed
                .remove(&file)
                .ok_or_else(|| format!("{file} is missing from the packaged files"))?;
            files.insert(name, digest);
        }
        if let Some(file) = listed.keys().next() {
            return Err(format!("{file} is no file of release {version}").into());
        }
        Ok(Self { version, files })
    }

    /// The version that every package has.
    pub(crate) fn version(&self) -> &str {
        &self.version
    }

    /// The names of the public packages, in order.
    pub(crate) fn names(&self) -> impl Iterator<Item = &str> {
        self.files.keys().map(String::as_str)
    }

    /// Answer Cargo's credential request for the archive it is about to transmit.
    /// Cargo first probes for read access to the public index. That probe needs no
    /// secret. Neither response may be reused for another operation or package.
    pub(crate) fn credential(
        &self,
        request: &str,
        publish_token: impl FnOnce() -> Outcome<String>,
    ) -> String {
        let answer = match self.authorized_token(request, publish_token) {
            Ok(token) => Object::new().with(
                "Ok",
                Object::new()
                    .with("kind", "get")
                    .with("token", token)
                    .with("cache", "never")
                    .with("operation_independent", false),
            ),
            Err(error) => Object::new().with(
                "Err",
                Object::new()
                    .with("kind", "other")
                    .with("message", error.to_string()),
            ),
        };
        json::write_compact(&Value::from(answer))
    }

    fn authorized_token(
        &self,
        request: &str,
        publish_token: impl FnOnce() -> Outcome<String>,
    ) -> Outcome<String> {
        let request = json::read(request)?;
        if request.get("v").and_then(Value::as_u64) != Some(1) || text(&request, "kind")? != "get" {
            return Err("expected a Cargo credential get request at protocol version 1".into());
        }
        let registry = request.get("registry").ok_or("missing Cargo registry")?;
        if !matches!(
            text(registry, "index-url")?,
            "https://github.com/rust-lang/crates.io-index" | "sparse+https://index.crates.io/"
        ) {
            return Err("the release requires the crates.io index".into());
        }
        match text(&request, "operation")? {
            "read" => Ok(String::from("anonymous")),
            "publish" => {
                let name = text(&request, "name")?;
                let version = text(&request, "vers")?;
                let expected = self
                    .files
                    .get(name)
                    .ok_or("package absent from the release")?;
                if version != self.version
                    || Digest32::from_hex(text(&request, "cksum")?) != Some(*expected)
                {
                    return Err(format!(
                        "refusing upload of {name} {version}: check the final archive against the attested SHA256SUMS"
                    ).into());
                }
                let token = publish_token()?;
                if token.trim().is_empty() {
                    return Err("supply a nonempty publish token".into());
                }
                Ok(token)
            }
            _ => Err("the release permits only read and publish requests".into()),
        }
    }

    /// The packages that the registry lacks. `index` gives the registry's index file of a package,
    /// which is empty for a package that the registry does not know.
    ///
    /// # Errors
    /// Refuses a version that the registry holds with other bytes or has yanked, and an index file
    /// that does not have the registry's form.
    pub(crate) fn pending(
        &self,
        mut index: impl FnMut(&str) -> Outcome<String>,
    ) -> Outcome<Vec<&str>> {
        let mut absent = Vec::new();
        for (name, digest) in &self.files {
            let text = index(name)?;
            if published(name, &self.version, digest, &text)? == Published::Absent {
                absent.push(name.as_str());
            }
        }
        Ok(absent)
    }

    /// Require that the registry holds every package with the bytes of this release.
    ///
    /// # Errors
    /// Names the packages that the registry lacks, and refuses what [`Release::pending`] refuses.
    pub(crate) fn verify(&self, index: impl FnMut(&str) -> Outcome<String>) -> Outcome<()> {
        let absent = self.pending(index)?;
        if absent.is_empty() {
            return Ok(());
        }
        Err(format!(
            "the registry lacks {} at {}",
            absent.join(", "),
            self.version
        )
        .into())
    }
}

/// The one version and the names of the workspace packages that a registry can receive.
fn packages(metadata: &str) -> Outcome<(String, Vec<String>)> {
    let metadata = json::read(metadata)?;
    let members: Vec<_> = array(&metadata, "workspace_members")?
        .iter()
        .filter_map(Value::as_str)
        .collect();
    let mut shared: Option<String> = None;
    let mut names = Vec::new();
    for package in array(&metadata, "packages")? {
        // Cargo writes `null` for a package without a restriction and a list of registries
        // otherwise. The empty list is `publish = false`.
        let public = match package.get("publish") {
            Some(Value::Null) => true,
            Some(Value::Array(registries)) => !registries.is_empty(),
            _ => return Err("Cargo's metadata lacks the field publish".into()),
        };
        if !public || !members.contains(&text(package, "id")?) {
            continue;
        }
        let (name, version) = (text(package, "name")?, text(package, "version")?);
        if *shared.get_or_insert_with(|| version.to_owned()) != version {
            return Err(format!("{name} {version} has a version of its own").into());
        }
        names.push(name.to_owned());
    }
    let version = shared.ok_or("the workspace has no public package")?;
    Ok((version, names))
}

/// What the index file `index` says of `name` at `version`.
fn published(name: &str, version: &str, digest: &Digest32, index: &str) -> Outcome<Published> {
    let mut found = Published::Absent;
    for line in index.lines() {
        let entry = json::read(line)?;
        if text(&entry, "name")? != name {
            return Err(format!("the index file of {name} names another package").into());
        }
        if text(&entry, "vers")? != version {
            continue;
        }
        match entry.get("yanked") {
            Some(Value::Bool(false)) => {}
            Some(Value::Bool(true)) => {
                return Err(format!("{name} {version} is yanked; release a new version").into());
            }
            _ => return Err(format!("the index file of {name} lacks the field yanked").into()),
        }
        if Digest32::from_hex(text(&entry, "cksum")?) != Some(*digest) {
            return Err(format!(
                "the registry holds {name} {version} with other bytes; release a new version"
            )
            .into());
        }
        found = Published::Same;
    }
    Ok(found)
}

fn text<'a>(value: &'a Value, key: &str) -> Outcome<&'a str> {
    value
        .get(key)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("the JSON text lacks the field {key}").into())
}

fn array<'a>(value: &'a Value, key: &str) -> Outcome<&'a [Value]> {
    value
        .get(key)
        .and_then(Value::as_array)
        .map(Vec::as_slice)
        .ok_or_else(|| format!("the JSON text lacks the list {key}").into())
}
