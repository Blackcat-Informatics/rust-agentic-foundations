// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! Host adapter for the dependency policy and externally captured observations.

use crate::command::stdout;
use clap::{Subcommand, ValueEnum};
use raf_census::{DependencyGate, DependencyReport, Error, ReportError};
use raf_source::{DiskTree, LoadOptions, PinnedGitTree, RelPath, Tree, git::Repository};
use std::{
    collections::BTreeMap,
    io::Write,
    path::{Path, PathBuf},
};

#[derive(clap::Args)]
pub(crate) struct Args {
    /// Grant an external provider location as NAME=PATH.
    #[arg(long, global = true)]
    source: Vec<String>,
    /// Permit internal provider definitions for a private release.
    #[arg(long, global = true)]
    internal: bool,
    #[command(subcommand)]
    command: Action,
}
#[derive(Clone, Copy, ValueEnum)]
enum Format {
    Text,
    Turtle,
    JsonLd,
}

#[derive(Subcommand)]
enum Action {
    /// Suggest replacements without requiring a lock or snapshot.
    Scan {
        /// Supply standalone provider lists instead of repository policy.
        #[arg(long)]
        catalog: Vec<PathBuf>,
        /// Read a provider repository at PATH@COMMIT.
        #[arg(long)]
        provider_repo: Vec<String>,
        #[arg(long, value_enum, default_value = "text")]
        format: Format,
    },
    /// Check the working files or the exact committed tree.
    Check {
        #[arg(long)]
        commit: Option<String>,
        #[arg(long, value_enum, default_value = "text")]
        format: Format,
    },
    /// Check packaged definitions against the public library surface.
    ValidateProvider,
    /// Print the resolution input digest before external capture.
    InputId,
    /// List resolution inputs and Git observations as tab-separated fields.
    Inputs,
    /// Print the validated snapshot timestamp in UTC seconds.
    Captured,
    /// Seal successful external Cargo dry runs as a snapshot on stdout.
    Snapshot {
        #[arg(long)]
        input_id: String,
        #[arg(long)]
        captured: u64,
        /// One ROOT=FILE per workspace.
        #[arg(long, required = true)]
        cargo: Vec<String>,
        /// One REPOSITORY=BRANCH@HASH per tracked Git source.
        #[arg(long)]
        git: Vec<String>,
    },
    /// Adopt or shrink ratcheted dependency findings.
    Debt {
        #[arg(long, required = true)]
        write: bool,
    },
}

pub(crate) fn pairs<T>(
    args: &[String],
    mut convert: impl FnMut(&str) -> Result<T, Error>,
) -> Result<BTreeMap<String, T>, Error> {
    let mut result = BTreeMap::new();
    for (index, arg) in args.iter().enumerate() {
        let (key, value) = arg
            .split_once('=')
            .filter(|(k, v)| !k.is_empty() && !v.is_empty())
            .ok_or_else(|| Error::Options("expected KEY=VALUE".into()))?;
        if result.insert(key.into(), convert(value)?).is_some() {
            // The key can be a URL with a credential, so the message gives its position.
            return Err(Error::Options(format!(
                "duplicate input: KEY=VALUE number {} repeats an earlier key",
                index + 1
            )));
        }
    }
    Ok(result)
}

fn input(file: &Path) -> Result<String, Error> {
    let parent = file
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let name = file
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or_else(|| Error::Options("expected UTF-8 filename".into()))?;
    let path = RelPath::new(name).map_err(|e| Error::Options(e.to_string()))?;
    DiskTree::new(parent)
        .and_then(|tree| tree.read(&path, 8 * 1024 * 1024))
        .map_err(|source| Error::Tree {
            file: file.display().to_string(),
            source,
        })
}

fn report(output: &mut dyn Write, format: Format, result: &DependencyReport) -> Result<u8, Error> {
    use purrdf_rdf::{
        NativeRdfFormat, SerializeGraph, SerializeOptions, StatementLayer, serialize_dataset_with,
    };
    match format {
        Format::Text => write!(output, "{result}").map_err(stdout)?,
        Format::Turtle => output
            .write_all(
                result
                    .graph()?
                    .to_text_bounded(raf_rdf::Format::Turtle, raf_census::MAX_INDEX_BYTES)
                    .map_err(ReportError::Ground)?
                    .as_bytes(),
            )
            .map_err(stdout)?,
        Format::JsonLd => {
            let rendered = serialize_dataset_with(
                result.graph()?.dataset(),
                NativeRdfFormat::JsonLd,
                None,
                &SerializeOptions {
                    selection: SerializeGraph::Dataset,
                    statement_layer: StatementLayer::Emit,
                    jsonld_options: None,
                },
            )
            .map_err(|e| stdout(std::io::Error::other(e)))?;
            if rendered.statement_rows_dropped != 0
                || rendered.directional_literals_dropped != 0
                || rendered.named_graph_rows_dropped != 0
            {
                return Err(Error::Options("incomplete JSON-LD report".into()));
            }
            output.write_all(&rendered.bytes).map_err(stdout)?;
        }
    }
    Ok(u8::from(!result.is_clean()))
}

pub(crate) fn run(root: &Path, args: &Args, out: &mut dyn Write) -> Result<u8, Error> {
    let locations = pairs(&args.source, |s| Ok(PathBuf::from(s)))?;
    let load = |tree: &dyn Tree| DependencyGate::load(tree, &locations, args.internal);
    if let Action::Check {
        commit: Some(reference),
        format,
    } = &args.command
    {
        let hash = Repository::open(root)
            .and_then(|repo| repo.resolve_commit(reference))
            .map_err(|e| Error::Options(e.to_string()))?;
        let tree = PinnedGitTree::open(root, &hash, &LoadOptions::default())?;
        return report(out, *format, &load(&tree)?.check(&tree)?);
    }
    let tree = DiskTree::new(root).map_err(|source| Error::Tree {
        file: root.display().to_string(),
        source,
    })?;
    match &args.command {
        Action::ValidateProvider => DependencyGate::default().providers(&tree, &RelPath::root())?,
        Action::Scan {
            catalog,
            provider_repo,
            format,
        } => {
            let mut gate = if catalog.is_empty() && provider_repo.is_empty() {
                load(&tree)?
            } else {
                DependencyGate::for_scan(args.internal)
            };
            for file in catalog {
                gate.catalog(&input(file)?)?;
            }
            for repo in provider_repo {
                let (dir, hash) = repo
                    .rsplit_once('@')
                    .ok_or_else(|| Error::Options("expected PATH@COMMIT".into()))?;
                let pinned = PinnedGitTree::open(dir, hash, &LoadOptions::default())?;
                gate.providers(&pinned, &RelPath::root())?;
            }
            return report(out, *format, &gate.scan(&tree)?);
        }
        Action::Check { format, .. } => return report(out, *format, &load(&tree)?.check(&tree)?),
        Action::Inputs => {
            let gate = load(&tree)?;
            for file in gate.input_files(&tree)? {
                if file.as_str().chars().any(char::is_control) {
                    return Err(Error::Options("invalid input filename".into()));
                }
                writeln!(out, "file\t{file}").map_err(stdout)?;
            }
            for (repo, reference) in gate.git_refs(&tree)? {
                writeln!(out, "git\t{repo}\t{reference}").map_err(stdout)?;
            }
        }
        Action::InputId => writeln!(out, "{}", load(&tree)?.input_id(&tree)?).map_err(stdout)?,
        Action::Captured => writeln!(out, "{}", load(&tree)?.captured(&tree)?).map_err(stdout)?,
        Action::Snapshot {
            input_id,
            captured,
            cargo,
            git,
        } => {
            let captures = pairs(cargo, |file| input(Path::new(file)))?;
            let refs = pairs(git, |value| Ok(value.to_owned()))?;
            let text = load(&tree)?.snapshot(&tree, input_id, *captured, &captures, &refs)?;
            out.write_all(text.as_bytes()).map_err(stdout)?;
        }
        Action::Debt { write: _ } => load(&tree)?.write_debt(&tree)?,
    }
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::pairs;

    // A key can be a repository URL with a credential. A repeated key is refused by its
    // position, and two different keys are accepted.
    #[test]
    fn a_repeated_input_is_refused_without_its_key() {
        let keep = |value: &str| Ok(value.to_owned());
        let url = "https://user:hunter2@host.test/x=HEAD@1".to_owned();
        let accepted = pairs(
            &[url.clone(), "https://host.test/x=HEAD@1".to_owned()],
            keep,
        );
        assert!(accepted.is_ok_and(|inputs| inputs.len() == 2));
        let refusal = pairs(&[url.clone(), url], keep)
            .err()
            .map(|e| e.to_string());
        assert!(
            refusal
                .as_deref()
                .is_some_and(|text| text.contains("number 2") && !text.contains("hunter2")),
            "{refusal:?}"
        );
    }
}
