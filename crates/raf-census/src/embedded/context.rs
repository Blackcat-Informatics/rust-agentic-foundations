// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! Join actual Source module declarations and body files into prelude policy.
//!
//! Every source file is parsed once. A file is collected after the files that declare one
//! of its module paths, and each declaration leaves its policy for the file that it names.
//! The other module paths of the file must agree when all files are collected.
//!
//! The declared configuration decides each module path on its own: a path is left out with
//! the declaration that names it or with the path that holds the declaration. A file whose
//! paths are all left out is not collected.

use std::cmp::Ordering;

use raf_source::{Reach, RelPath, SourceFile, StandardMacros, Workspace};

use super::analysis::SourceFailure;
use super::attributes::Presence;
use super::collect::{Failure, Span};
use super::prelude::Prelude;
use super::resource::{Meter, Refusal};
use super::scopes::{FilePolicy, possible_exports};
use super::workspace::LeftOut;

fn located(file: &RelPath, byte: usize, cause: Refusal) -> SourceFailure<'_> {
    SourceFailure::Located {
        file,
        cause: Failure { byte, cause },
    }
}

/// Source identifies an outline declaration by its file and the first byte of its name.
/// This holds also for modules in blocks, which have no item in a module namespace.
type Declaration<'source> = (&'source RelPath, usize);

fn at_declaration((file, byte): Declaration<'_>, cause: Refusal) -> SourceFailure<'_> {
    located(file, byte, cause)
}

/// One entry per distinct declaration in a file, sorted by the name offset.
pub(super) struct Site {
    byte: usize,
    policy: Policy,
}

/// What the place of a declaration decides about the file that it names.
#[derive(Clone, Copy)]
pub(super) enum Policy {
    Pending,
    /// The prelude profile, and what the code around the declaration decides about the bodies.
    Selected(Prelude, Presence),
    LeftOut,
}

impl Site {
    fn find(sites: &[Self], meter: &Meter, byte: usize) -> Result<Option<usize>, Refusal> {
        search(sites, |site| {
            meter.work(1)?;
            Ok(site.byte.cmp(&byte))
        })
    }

    /// Whether an item holds an actual file module declaration.
    pub(super) fn within(sites: &[Self], meter: &Meter, span: Span) -> Result<bool, Refusal> {
        Ok(search(sites, |site| {
            meter.work(1)?;
            Ok(if site.byte < span.start {
                Ordering::Less
            } else if site.byte >= span.end {
                Ordering::Greater
            } else {
                Ordering::Equal
            })
        })?
        .is_some())
    }

    /// A syntactic declaration can have no actual body file in this workspace.
    pub(super) fn record(
        sites: &mut [Self],
        meter: &Meter,
        byte: usize,
        policy: Policy,
    ) -> Result<(), Refusal> {
        if let Some(at) = Self::find(sites, meter, byte)? {
            sites[at].policy = policy;
        }
        Ok(())
    }
}

/// What the configuration decides about one module path of a file.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Decision {
    Open,
    Selected,
    LeftOut,
}

enum State {
    /// Not collected: no selected module path is known.
    Waiting,
    Collected {
        profile: Prelude,
        own: FilePolicy,
        left_out: std::ops::Range<usize>,
    },
}

struct Entry<'source> {
    file: &'source SourceFile,
    /// The place of its first module path in the list of decisions.
    first_reach: usize,
    state: State,
    sites: Vec<Site>,
}

/// One module path of a file: the indexes of the file and of its reach.
#[derive(Clone, Copy)]
struct Step {
    file: usize,
    reach: usize,
}

/// The files of one workspace in the order that parents come first, and the policies
/// that the collected files declare.
pub(super) struct Ancestry<'source> {
    workspace: &'source Workspace,
    /// Every file in path order.
    files: Vec<Entry<'source>>,
    /// The decision for each module path of each file, in file order.
    decisions: Vec<Decision>,
    /// Exported macros are visible at the crate root even outside their textual scope.
    exports: Vec<(raf_source::TargetId, StandardMacros)>,
    /// The left-out items of each file are consecutive and ordered by position.
    left_out: Vec<LeftOut<'source>>,
    /// The module path from a requested file towards its crate root. Each step declares the
    /// step before it, so its module path is shorter and the walk ends at a root.
    open: Vec<Step>,
    /// The first module path that no traversal has requested yet.
    requested: Step,
}

/// The declarations and omitted code that collection fills for a ready file.
pub(super) struct Records<'borrow, 'source> {
    pub(super) sites: &'borrow mut [Site],
    pub(super) left_out: &'borrow mut Vec<LeftOut<'source>>,
}

/// One file that is ready to collect.
pub(super) struct Ready<'source> {
    step: Step,
    first_left_out: usize,
    pub(super) file: &'source SourceFile,
    pub(super) profile: Prelude,
    /// What the code around the declaration decides about every body of the file.
    pub(super) enclosing: Presence,
}

impl<'source> Ancestry<'source> {
    pub(super) fn new(
        workspace: &'source Workspace,
        meter: &Meter,
    ) -> Result<Self, SourceFailure<'source>> {
        let mut ancestry = Self {
            workspace,
            files: Vec::new(),
            decisions: Vec::new(),
            exports: Vec::new(),
            left_out: Vec::new(),
            open: Vec::new(),
            requested: Step { file: 0, reach: 0 },
        };
        for file in workspace.files() {
            let entry = Entry {
                file,
                first_reach: ancestry.decisions.len(),
                state: State::Waiting,
                sites: Vec::new(),
            };
            let at_file = |cause| located(&file.path, 0, cause);
            meter
                .push_retained(&mut ancestry.files, entry)
                .map_err(at_file)?;
            let mask = possible_exports(&file.text, meter).map_err(at_file)?;
            for reach in &file.reached {
                if !mask.is_empty() {
                    meter
                        .push_retained(&mut ancestry.exports, (reach.target, mask))
                        .map_err(at_file)?;
                }
                meter
                    .push_retained(&mut ancestry.decisions, Decision::Open)
                    .map_err(at_file)?;
            }
        }
        for file in workspace.files() {
            for reach in &file.reached {
                let Some((path, byte)) = reach.declaration() else {
                    continue;
                };
                let at_site = |cause| located(path, byte, cause);
                let index = ancestry.file_index(path, meter).map_err(at_site)?;
                meter
                    .push_retained(
                        &mut ancestry.files[index].sites,
                        Site {
                            byte,
                            policy: Policy::Pending,
                        },
                    )
                    .map_err(at_site)?;
            }
        }
        for entry in &mut ancestry.files {
            let at_file = |cause| located(&entry.file.path, 0, cause);
            meter
                .sort(&mut entry.sites, |a, b| Ok(a.byte.cmp(&b.byte)))
                .map_err(at_file)?;
            meter.work(entry.sites.len()).map_err(at_file)?;
            entry.sites.dedup_by_key(|site| site.byte);
        }
        Ok(ancestry)
    }

    /// A selected module path of one target has one body file.
    fn one_body_file_for_each_module(&self, meter: &Meter) -> Result<(), SourceFailure<'source>> {
        let mut bodies: Vec<(&'source SourceFile, &'source Reach)> = Vec::new();
        for entry in &self.files {
            for (index, reach) in entry.file.reached.iter().enumerate() {
                meter
                    .work(1)
                    .map_err(|cause| located(&entry.file.path, 0, cause))?;
                if self.decisions[entry.first_reach + index] != Decision::Selected {
                    continue;
                }
                meter
                    .push_retained(&mut bodies, (entry.file, reach))
                    .map_err(|cause| located(&entry.file.path, 0, cause))?;
            }
        }
        let order = |(_, a): &(_, &Reach), (_, b): &(_, &Reach)| {
            meter.work(a.module_path.len().max(b.module_path.len()))?;
            Ok((a.target, a.module_path.as_str()).cmp(&(b.target, b.module_path.as_str())))
        };
        if let Some((first, _)) = bodies.first().copied() {
            meter
                .sort(&mut bodies, order)
                .map_err(|cause| located(&first.path, 0, cause))?;
        }
        for pair in bodies.windows(2) {
            let [first, second] = pair else { continue };
            let at_file = |cause| located(&second.0.path, 0, cause);
            if order(first, second).map_err(at_file)? == Ordering::Equal
                && !std::ptr::eq(first.0, second.0)
            {
                return Err(at_file(Refusal::Unsupported(
                    "a module has multiple actual body files",
                )));
            }
        }
        meter.release_buffer(bodies);
        Ok(())
    }

    /// The next file with a module path whose declaration is collected, and the policy that
    /// it inherits through that path. The end is reached only when every path agrees.
    ///
    /// Files can declare each other through different targets, so a file does not wait for
    /// all of its module paths. The chain of one path is always finite.
    pub(super) fn next(
        &mut self,
        meter: &Meter,
    ) -> Result<Option<Ready<'source>>, SourceFailure<'source>> {
        loop {
            let Some(&step) = self.open.last() else {
                let Some(entry) = self.files.get(self.requested.file) else {
                    self.finish(meter)?;
                    return Ok(None);
                };
                let at_file = |cause| located(&entry.file.path, 0, cause);
                if self.requested.reach == entry.file.reached.len() {
                    if entry.file.reached.is_empty() {
                        return Err(at_file(Refusal::Invariant(
                            "source file has no actual reach",
                        )));
                    }
                    self.requested = Step {
                        file: self.requested.file + 1,
                        reach: 0,
                    };
                    continue;
                }
                meter
                    .push_retained(&mut self.open, self.requested)
                    .map_err(at_file)?;
                self.requested.reach += 1;
                continue;
            };
            let Entry { file, state, .. } = &self.files[step.file];
            let file = *file;
            let waiting = matches!(state, State::Waiting);
            let at_file = |cause| located(&file.path, 0, cause);
            meter.work(1).map_err(at_file)?;
            if self.decision(step) != Decision::Open {
                self.open.pop();
                continue;
            }
            let reach = &file.reached[step.reach];
            let declaration = self.declaration(reach, meter).map_err(at_file)?;
            let decision = if let Some(declaration) = declaration {
                let parent = self
                    .declaring_step(reach, declaration, meter)
                    .map_err(|cause| at_declaration(declaration, cause))?;
                match self.decision(parent) {
                    Decision::Open => {
                        meter
                            .push_retained(&mut self.open, parent)
                            .map_err(|cause| at_declaration(declaration, cause))?;
                        continue;
                    }
                    Decision::LeftOut => Decision::LeftOut,
                    Decision::Selected => self
                        .declared(parent, declaration, meter)
                        .map_err(|cause| at_declaration(declaration, cause))?,
                }
            } else {
                Decision::Selected
            };
            self.open.pop();
            let at = self.files[step.file].first_reach + step.reach;
            self.decisions[at] = decision;
            if decision != Decision::Selected {
                continue;
            }
            if reach.predicate.is_some() {
                return Err(at_file(Refusal::Unsupported(
                    "a module file named by a conditional path has no admitted selection",
                )));
            }
            if waiting {
                let (profile, enclosing) = self.inherited(file, declaration, meter)?;
                return Ok(Some(Ready {
                    step,
                    first_left_out: self.left_out.len(),
                    file,
                    profile,
                    enclosing,
                }));
            }
        }
    }

    fn decision(&self, step: Step) -> Decision {
        self.decisions[self.files[step.file].first_reach + step.reach]
    }

    /// Whether the collected file of `parent` keeps this declaration.
    fn declared(
        &self,
        parent: Step,
        declaration: Declaration<'_>,
        meter: &Meter,
    ) -> Result<Decision, Refusal> {
        let State::Collected { left_out, .. } = &self.files[parent.file].state else {
            return Err(Refusal::Invariant(
                "a module was read before the file that declares it",
            ));
        };
        let removed = search(&self.left_out[left_out.clone()], |removed| {
            meter.work(1)?;
            Ok(if removed.span.end <= declaration.1 {
                Ordering::Less
            } else if removed.span.start > declaration.1 {
                Ordering::Greater
            } else {
                Ordering::Equal
            })
        })?;
        if removed.is_some() {
            return Ok(Decision::LeftOut);
        }
        match self.policy(declaration, meter)? {
            Policy::Selected(..) => Ok(Decision::Selected),
            Policy::LeftOut => Ok(Decision::LeftOut),
            Policy::Pending => Err(Refusal::Invariant(
                "a selected reach has no parsed module policy",
            )),
        }
    }

    pub(super) fn records(&mut self, ready: &Ready<'source>) -> Records<'_, 'source> {
        Records {
            sites: &mut self.files[ready.step.file].sites,
            left_out: &mut self.left_out,
        }
    }

    /// Record the file's own attributes and the range of items they leave out.
    pub(super) fn collected(&mut self, ready: &Ready<'source>, own: FilePolicy) {
        self.files[ready.step.file].state = State::Collected {
            profile: ready.profile.closed_by(own.closed),
            own,
            left_out: ready.first_left_out..self.left_out.len(),
        };
    }

    /// Release the traversal and keep the list of left-out code.
    pub(super) fn release(mut self, meter: &Meter) -> Vec<LeftOut<'source>> {
        for entry in &mut self.files {
            meter.release_buffer(std::mem::take(&mut entry.sites));
        }
        meter.release_buffer(self.files);
        meter.release_buffer(self.decisions);
        meter.release_buffer(self.exports);
        meter.release_buffer(self.open);
        self.left_out
    }

    /// Check the selected module paths together, and record each file that none selects.
    fn finish(&mut self, meter: &Meter) -> Result<(), SourceFailure<'source>> {
        self.one_body_file_for_each_module(meter)?;
        self.agree(meter)?;
        for Entry { file, state, .. } in &self.files {
            let at_file = |cause| located(&file.path, 0, cause);
            meter.work(1).map_err(at_file)?;
            if matches!(state, State::Waiting) {
                let span = Span {
                    start: 0,
                    end: file.text.len(),
                };
                meter
                    .push_retained(&mut self.left_out, LeftOut { file, span })
                    .map_err(at_file)?;
            }
        }
        if let Some(first) = self.left_out.first().copied() {
            meter
                .sort(&mut self.left_out, |a, b| {
                    let (left, right) = (&a.file.path, &b.file.path);
                    meter.work(left.as_str().len().max(right.as_str().len()))?;
                    Ok((left, a.span).cmp(&(right, b.span)))
                })
                .map_err(|cause| located(&first.file.path, first.span.start, cause))?;
        }
        Ok(())
    }

    /// The file that holds `declaration`, on the reach that the walk read it under.
    fn declaring_step(
        &self,
        reach: &Reach,
        declaration: Declaration<'_>,
        meter: &Meter,
    ) -> Result<Step, Refusal> {
        let file = self.file_index(declaration.0, meter)?;
        meter.work(1)?;
        let reach = reach
            .declaring_reach()
            .filter(|index| *index < self.files[file].file.reached.len())
            .ok_or(Refusal::Invariant(
                "a declared source file has no reach that declares it",
            ))?;
        Ok(Step { file, reach })
    }

    /// The outline declaration that led to a file, or nothing for a crate root.
    fn declaration(
        &self,
        reach: &'source Reach,
        meter: &Meter,
    ) -> Result<Option<Declaration<'source>>, Refusal> {
        let target = self
            .workspace
            .target(reach.target)
            .ok_or(Refusal::Invariant("source reach lost its target"))?;
        let Some((file, byte)) = reach.declaration() else {
            meter.work(reach.module_path.len().max(target.crate_path.len()))?;
            return if reach.module_path.as_str() == target.crate_path {
                Ok(None)
            } else {
                Err(Refusal::Invariant(
                    "root declaration and actual reach disagree",
                ))
            };
        };
        Ok(Some((file, byte)))
    }

    fn file_index(&self, path: &RelPath, meter: &Meter) -> Result<usize, Refusal> {
        search(&self.files, |entry| {
            let known = &entry.file.path;
            meter.work(
                known
                    .as_str()
                    .len()
                    .max(path.as_str().len())
                    .saturating_add(1),
            )?;
            Ok(known.cmp(path))
        })?
        .ok_or(Refusal::Invariant(
            "a module declaration has no loaded source",
        ))
    }

    /// Every actual reach is evaluated independently. Shared source must agree on
    /// its complete effective profile; the flag of one declaration never applies to another.
    fn agree(&self, meter: &Meter) -> Result<(), SourceFailure<'source>> {
        for Entry {
            file,
            first_reach,
            state,
            ..
        } in &self.files
        {
            let at_file = |cause| located(&file.path, 0, cause);
            meter.work(1).map_err(at_file)?;
            let State::Collected { profile, own, .. } = state else {
                continue;
            };
            // One module path is the path that the collection used, and an absent file has
            // no code that a policy could change.
            if own.absent || file.reached.len() == 1 {
                continue;
            }
            for (index, reach) in file.reached.iter().enumerate() {
                if self.decisions[first_reach + index] != Decision::Selected {
                    continue;
                }
                let declaration = self.declaration(reach, meter).map_err(at_file)?;
                if own.root_only && declaration.is_some() {
                    return Err(at_file(Refusal::Unsupported(
                        "a file with a crate-root attribute is also a selected module",
                    )));
                }
                let (inherited, _) = self.inherited(file, declaration, meter)?;
                if inherited.closed_by(own.closed) != *profile {
                    return Err(at_file(Refusal::Unsupported(
                        "source reaches disagree on their effective prelude policy",
                    )));
                }
            }
        }
        Ok(())
    }

    /// The policy that a file inherits through one declaration, or as a crate root.
    fn inherited(
        &self,
        file: &'source SourceFile,
        declaration: Option<Declaration<'source>>,
        meter: &Meter,
    ) -> Result<(Prelude, Presence), SourceFailure<'source>> {
        let mut declared = Prelude::declared_for_file(self.workspace, file, meter)
            .map_err(|cause| located(&file.path, 0, cause))?;
        // Collection starts at the first selected path. Another parent may
        // still be waiting for this file to declare it, so its textual macros
        // are unknown. Keep all calls conservative on every path without
        // weakening the separate agreement on edition and prelude flags.
        if file.reached.len() > 1 {
            declared.hidden = StandardMacros::ALL;
        }
        let Some(declaration) = declaration else {
            for &(target, mask) in &self.exports {
                meter
                    .work(file.reached.len())
                    .map_err(|cause| located(&file.path, 0, cause))?;
                if file.reached.iter().any(|reach| reach.target == target) {
                    declared.hidden = declared.hidden.union(mask);
                }
            }
            return Ok((declared, Presence::Present));
        };
        let Policy::Selected(profile, enclosing) = self
            .policy(declaration, meter)
            .map_err(|cause| at_declaration(declaration, cause))?
        else {
            return Err(at_declaration(
                declaration,
                Refusal::Invariant("selected reach lost its prelude"),
            ));
        };
        declared.hidden = declared.hidden.union(profile.hidden);
        let (disabled, no_std) = profile.flags();
        Ok((declared.with_flags(disabled, no_std), enclosing))
    }

    fn policy(&self, (file, byte): Declaration<'_>, meter: &Meter) -> Result<Policy, Refusal> {
        let parent = self.file_index(file, meter)?;
        let sites = &self.files[parent].sites;
        Site::find(sites, meter, byte)?
            .map(|at| sites[at].policy)
            .ok_or(Refusal::Invariant(
                "module declaration has no recorded site",
            ))
    }
}

/// The position of an equal value in ordered values. The order charges each probe.
fn search<T>(
    values: &[T],
    mut order: impl FnMut(&T) -> Result<Ordering, Refusal>,
) -> Result<Option<usize>, Refusal> {
    let mut range = 0..values.len();
    while !range.is_empty() {
        let middle = range.start.midpoint(range.end);
        match order(&values[middle])? {
            Ordering::Less => range.start = middle + 1,
            Ordering::Equal => return Ok(Some(middle)),
            Ordering::Greater => range.end = middle,
        }
    }
    Ok(None)
}

#[cfg(test)]
#[path = "context_tests.rs"]
mod tests;
