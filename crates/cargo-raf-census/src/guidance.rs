// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! Portable text interface for agents and repository bootstrap commands.

use crate::{command::stdout, deps::pairs};
use raf_census::{ArchiveCache, CrateGuidance, Error, GuidanceSources};
use raf_source::{DiskTree, RelPath};
use std::{
    io::Write,
    path::{Path, PathBuf},
};

#[derive(clap::Args)]
pub(crate) struct Args {
    /// Rank by workspace-relative source file and dependency aliases.
    #[arg(long,conflicts_with_all=["open","sync"])]
    file: Option<String>,
    /// Rank by a short task description.
    #[arg(long,conflicts_with_all=["open","sync"])]
    task: Option<String>,
    /// Include only this direct Cargo package.
    #[arg(long, conflicts_with = "sync")]
    dependency: Option<String>,
    /// Read one exact document digest from the inventory.
    #[arg(long, conflicts_with = "sync")]
    open: Option<String>,
    /// Read a listed Markdown reference belonging to the opened skill.
    #[arg(long, requires = "open")]
    reference: Option<String>,
    /// Sync repository discovery and explicitly trusted skills from raf-skills.ttl.
    #[arg(long)]
    sync: bool,
    /// Grant a Git URL=PATH, read at the locked commit.
    #[arg(long)]
    git: Vec<String>,
    /// Grant an external local PACKAGE=PATH.
    #[arg(long)]
    local: Vec<String>,
    /// Directory containing per-index registry cache directories.
    #[arg(long)]
    cache: Option<PathBuf>,
}

pub(crate) fn run(root: &Path, args: &Args, out: &mut dyn Write) -> Result<u8, Error> {
    let tree = DiskTree::new(root).map_err(|source| Error::Tree {
        file: root.display().to_string(),
        source,
    })?;
    let sources = GuidanceSources {
        cache: args.cache.as_ref().map(ArchiveCache::at),
        git: pairs(&args.git, |p| Ok(PathBuf::from(p)))?,
        local: pairs(&args.local, |p| Ok(PathBuf::from(p)))?,
    };
    if args.sync {
        for change in CrateGuidance::sync(&tree, &sources)? {
            writeln!(out, "{change}").map_err(stdout)?;
        }
        writeln!(out,"Repository instruction: Before Rust changes, run cargo raf-census discovery-skills --file PATH --task GOAL and open relevant guidance.").map_err(stdout)?;
        return Ok(0);
    }
    let guides = CrateGuidance::discover(&tree, &sources, args.dependency.as_deref())?;
    if let Some(id) = &args.open {
        out.write_all(guides.open(id, args.reference.as_deref())?.as_bytes())
            .map_err(stdout)?;
    } else {
        let file = args
            .file
            .as_deref()
            .map(RelPath::new)
            .transpose()
            .map_err(|e| Error::Options(e.to_string()))?;
        write!(
            out,
            "{}",
            guides.inventory(
                &tree,
                file.as_ref(),
                args.task.as_deref().unwrap_or_default()
            )?
        )
        .map_err(stdout)?;
    }
    Ok(0)
}
