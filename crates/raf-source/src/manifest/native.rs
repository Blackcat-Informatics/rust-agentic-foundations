// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! Cargo field selection and scalar policy over the supplied native TOML arena.

use purrdf_toml::{
    Bounds, Document, Float, Kind, Node, Profile, Scalar, SourceDocument, TomlError, Vocabulary,
};

#[expect(
    clippy::string_slice,
    reason = "native TOML scalar spans index UTF-8 boundaries of their original source"
)]
pub(crate) fn read(text: &str) -> Result<Document<'_>, TomlError> {
    let profile = Profile::new(
        "raf-cargo-toml",
        1,
        Vocabulary::standard()?,
        Bounds {
            max_source_bytes: text.len().max(1) as u64,
            max_depth: 128,
            ..Bounds::standard()
        },
    )?;
    let document = purrdf_toml::analyze(
        SourceDocument {
            id: "urn:raf:cargo-toml",
            bytes: text.as_bytes(),
        },
        &profile,
    )?;
    for node in document.nodes() {
        if matches!(
            node.kind,
            Kind::Scalar(Scalar::Float(Float::Infinity { .. }))
        ) && !["inf", "+inf", "-inf"].contains(&&text[node.span.clone()])
        {
            return Err(syntax(
                text,
                node.span.start,
                "Cargo floating-point number must not overflow; explicit inf is required",
            ));
        }
    }
    Ok(document)
}

#[expect(
    clippy::string_slice,
    reason = "the byte position comes from a native TOML node in this exact source"
)]
fn syntax(text: &str, byte: usize, expected: &'static str) -> TomlError {
    let prefix = &text[..byte];
    TomlError::Syntax {
        location: purrdf_toml::Location {
            byte,
            line: prefix.matches('\n').count() + 1,
            column: prefix
                .rsplit('\n')
                .next()
                .unwrap_or_default()
                .chars()
                .count()
                + 1,
        },
        expected,
    }
}

pub(crate) fn field<'a>(document: &'a Document<'_>, table: &Node, key: &str) -> Option<&'a Node> {
    table
        .children
        .iter()
        .map(|id| &document.nodes()[*id])
        .find(|node| node.key.as_ref().is_some_and(|name| name.decoded == key))
}

pub(crate) fn string(node: &Node) -> Option<&str> {
    match &node.kind {
        Kind::Scalar(Scalar::String(text)) => Some(text),
        _ => None,
    }
}

pub(crate) fn boolean(node: &Node) -> Option<bool> {
    match node.kind {
        Kind::Scalar(Scalar::Boolean(value)) => Some(value),
        _ => None,
    }
}

pub(crate) fn table(node: &Node) -> Option<&Node> {
    matches!(node.kind, Kind::Table(_)).then_some(node)
}

pub(crate) fn array(node: &Node) -> Option<&[usize]> {
    matches!(node.kind, Kind::Array | Kind::ArrayOfTables).then_some(node.children.as_slice())
}

pub(crate) fn entries<'a>(document: &'a Document<'_>, table: &Node) -> Vec<(&'a str, &'a Node)> {
    let mut entries: Vec<_> = table
        .children
        .iter()
        .map(|id| {
            let node = &document.nodes()[*id];
            #[expect(
                clippy::expect_used,
                reason = "native members of a validated TOML table always have keys"
            )]
            let key = node
                .key
                .as_ref()
                .expect("INVARIANT: a native TOML table member has a key");
            (key.decoded.as_str(), node)
        })
        .collect();
    // Cargo declarations previously used lexical key order. This is a schema
    // selection index, not another TOML value or assertion representation.
    purrdf_lex::walk::try_sort_unstable_by(&mut entries, |left, right| {
        Ok::<_, std::convert::Infallible>(left.0.cmp(right.0))
    })
    .unwrap_or_else(|never| match never {});
    entries
}

/// Cargo manifest lint settings, including the workspace inheritance switch.
/// The native TOML arena preserves dotted and inline tables alike.
#[derive(Debug)]
pub struct CargoLintManifest<'a>(Document<'a>);

impl<'a> CargoLintManifest<'a> {
    /// Parse one Cargo manifest with the source index's native Cargo profile.
    ///
    /// # Errors
    /// Returns the native syntax or resource refusal for this manifest.
    pub fn parse(text: &'a str) -> Result<Self, TomlError> {
        read(text).map(Self)
    }

    /// Parse Cargo configuration and admit the tables inspected for compiler overrides.
    ///
    /// # Errors
    /// Returns the native parse refusal or a located refusal for an expected table.
    pub fn parse_config(text: &'a str) -> Result<Self, TomlError> {
        let configuration = Self::parse(text)?;
        for (key, expected) in [
            ("alias", "Cargo configuration alias must be a table"),
            ("build", "Cargo configuration build must be a table"),
            ("env", "Cargo configuration env must be a table"),
            ("target", "Cargo configuration target must be a table"),
        ] {
            if let Some(node) = configuration.lookup(&[key])
                && table(node).is_none()
            {
                return Err(syntax(text, node.span.start, expected));
            }
        }
        if let Some(targets) = configuration.lookup(&["target"]) {
            for (_, target) in entries(&configuration.0, targets) {
                if table(target).is_none() {
                    return Err(syntax(
                        text,
                        target.span.start,
                        "each Cargo target configuration must be a table",
                    ));
                }
            }
        }
        Ok(configuration)
    }

    fn lookup(&self, keys: &[&str]) -> Option<&Node> {
        keys.iter()
            .try_fold(&self.0.nodes()[0], |at, key| field(&self.0, at, key))
    }

    /// Whether Cargo reads configuration from another file.
    #[must_use]
    pub fn has_include(&self) -> bool {
        self.lookup(&["include"]).is_some()
    }

    /// Read the replacement sources declared by `patch.crates-io`, including renamed packages.
    ///
    /// # Errors
    /// Refuses an invalid table or dependency specification.
    pub fn crates_io_patches(&self) -> Result<Vec<super::DependencySpec>, TomlError> {
        let Some(node) = self.lookup(&["patch", "crates-io"]) else {
            return Ok(Vec::new());
        };
        let text = std::str::from_utf8(self.0.source().bytes)
            .map_err(|_utf8| syntax("", 0, "expected UTF-8 Cargo manifest"))?;
        let patches = table(node)
            .ok_or_else(|| syntax(text, node.span.start, "patch.crates-io must be a table"))?;
        entries(&self.0, patches)
            .into_iter()
            .map(|(name, entry)| {
                let mut patch = super::dependency_spec(&self.0, entry, name)
                    .map_err(|_spec| syntax(text, entry.span.start, "invalid crates.io patch"))?;
                patch.package.get_or_insert_with(|| name.to_owned());
                Ok(patch)
            })
            .collect()
    }

    /// Whether this package inherits the workspace's lint tables.
    #[must_use]
    pub fn inherits(&self) -> bool {
        self.lookup(&["lints", "workspace"]).and_then(boolean) == Some(true)
    }

    /// The key of a local Cargo configuration directive that can change which compiler,
    /// arguments or additional configuration define the production lint run.
    /// This includes a `target.TRIPLE.LINKS` table, which replaces the build script of a
    /// package and supplies its compiler arguments. Cargo reads no such table below a
    /// `cfg(...)` selector, and a linker or a runner changes no lint argument. Every table
    /// below `host` is named, because `host.TRIPLE` and `host.LINKS` have one form.
    /// Ordinary cache, networking and registry settings do not change that selection.
    /// Read configuration through [`Self::parse_config`] before checking it.
    #[must_use]
    pub fn production_config_override(&self) -> Option<String> {
        for (name, keys) in [
            ("include", &["include"][..]),
            ("alias.clippy", &["alias", "clippy"]),
            ("build.rustflags", &["build", "rustflags"]),
            ("build.target", &["build", "target"]),
            ("build.rustc", &["build", "rustc"]),
            ("build.rustc-wrapper", &["build", "rustc-wrapper"]),
            (
                "build.rustc-workspace-wrapper",
                &["build", "rustc-workspace-wrapper"],
            ),
        ] {
            if self.lookup(keys).is_some() {
                return Some(name.to_owned());
            }
        }
        let host = || self.table_override("host", self.lookup(&["host"])?, true);
        if let Some(key) = self
            .target_override()
            .or_else(host)
            .or_else(|| self.profile_rustflags())
        {
            return Some(key);
        }
        self.lookup(&["env"]).and_then(table).and_then(|env| {
            entries(&self.0, env)
                .into_iter()
                .map(|(key, _)| key)
                .find(|key| {
                    matches!(
                        *key,
                        "RUSTFLAGS"
                            | "RUSTC"
                            | "RUSTC_WRAPPER"
                            | "RUSTC_WORKSPACE_WRAPPER"
                            | "CARGO_ENCODED_RUSTFLAGS"
                            | "CARGO_BUILD_RUSTFLAGS"
                            | "CARGO_BUILD_TARGET"
                            | "CLIPPY_ARGS"
                            | "CLIPPY_CONF_DIR"
                    ) || (key.starts_with("CARGO_TARGET_") && key.ends_with("_RUSTFLAGS"))
                })
                .map(str::to_owned)
        })
    }

    fn target_override(&self) -> Option<String> {
        let targets = self.lookup(&["target"]).and_then(table)?;
        entries(&self.0, targets)
            .into_iter()
            .find_map(|(selector, target)| {
                // Without quotes the dot of `thumbv8m.main-none-eabi` nests the target.
                if selector == "thumbv8m" {
                    return entries(&self.0, target)
                        .into_iter()
                        .filter(|(_, target)| table(target).is_some())
                        .find_map(|(rest, target)| {
                            self.table_override(&format!("target.{selector}.{rest}"), target, true)
                        });
                }
                let replaces = !selector.starts_with("cfg(");
                self.table_override(&format!("target.{selector}"), target, replaces)
            })
    }

    /// The first setting of a target or host table that gives the compiler arguments.
    fn table_override(&self, path: &str, settings: &Node, replaces: bool) -> Option<String> {
        entries(&self.0, settings)
            .into_iter()
            .find(|(key, value)| *key == "rustflags" || (replaces && table(value).is_some()))
            .map(|(key, _)| format!("{path}.{key}"))
    }

    /// The key of the first linker or runner in a table below `host` that holds no other
    /// setting. Such a table selects tools and adds no compiler argument when its name is a
    /// target triple. [`Self::production_config_override`] names the table as well, because
    /// the name can also be the `links` value of a package.
    #[must_use]
    pub fn host_tool_setting(&self) -> Option<String> {
        let host = self.lookup(&["host"]).and_then(table)?;
        entries(&self.0, host).into_iter().find_map(|(name, node)| {
            let settings = entries(&self.0, table(node)?);
            let (first, _) = settings.first()?;
            settings
                .iter()
                .all(|(key, _)| matches!(*key, "linker" | "runner"))
                .then(|| format!("host.{name}.{first}"))
        })
    }

    /// The key of the first `rustflags` of the `dev` profile, which the production lint run
    /// uses, of its build override or of one of its packages. Cargo adds these flags to
    /// those of the invocation, so they can change the lint levels.
    #[must_use]
    pub fn profile_rustflags(&self) -> Option<String> {
        let own = |path: String, settings: &Node| {
            field(&self.0, settings, "rustflags").map(|_| format!("{path}.rustflags"))
        };
        let profile = self.lookup(&["profile", "dev"])?;
        own("profile.dev".to_owned(), profile)
            .or_else(|| {
                let settings = field(&self.0, profile, "build-override")?;
                own("profile.dev.build-override".to_owned(), settings)
            })
            .or_else(|| {
                let packages = field(&self.0, profile, "package").and_then(table)?;
                entries(&self.0, packages)
                    .into_iter()
                    .find_map(|(package, settings)| {
                        own(format!("profile.dev.package.{package}"), settings)
                    })
            })
    }

    /// Look up the effective level and numeric Cargo priority as declared in
    /// the workspace or package table. A scalar level has priority zero.
    /// Missing settings and invalid level/priority shapes have no effective value.
    #[must_use]
    pub fn setting(&self, workspace: bool, tool: &str, name: &str) -> Option<(&str, i64)> {
        let entry = if workspace {
            self.lookup(&["workspace", "lints", tool, name])
        } else {
            self.lookup(&["lints", tool, name])
        }?;
        if let Some(level) = string(entry) {
            return Some((level, 0));
        }
        let level = string(field(&self.0, entry, "level")?)?;
        let priority = match field(&self.0, entry, "priority").map(|node| &node.kind) {
            None => 0,
            Some(Kind::Scalar(Scalar::Integer(value))) => *value,
            _ => return None,
        };
        Some((level, priority))
    }
}
