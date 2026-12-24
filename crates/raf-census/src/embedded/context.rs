// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! Join actual Source module declarations and body files into prelude policy.
//!
//! Every source file is parsed once. A file is collected after the files that declare one
//! of its module paths, and each declaration leaves its policy for the file that it names.
//! The other module paths of the file must agree when all files are collected.

use std::cmp::Ordering;
use std::ops::Range;

use raf_source::{Item, Reach, RelPath, SourceFile, SymbolKind, TargetId, Workspace};

use super::analysis::SourceFailure;
use super::collect::{Failure, Span};
use super::prelude::Prelude;
use super::resource::{Meter, Refusal};

fn located(file: &RelPath, byte: usize, cause: Refusal) -> SourceFailure<'_> {
    SourceFailure::Located {
        file,
        cause: Failure { byte, cause },
    }
}

fn at_declaration(declaration: &Item, cause: Refusal) -> SourceFailure<'_> {
    located(&declaration.file, declaration.span.start_byte, cause)
}

/// The prelude policy that one outline declaration passes to its body file.
#[derive(Clone, Copy)]
pub(super) struct Policy {
    pub(super) declaration: Span,
    pub(super) profile: Prelude,
}

enum State {
    Waiting,
    /// Collected under its effective profile, with the range of its declarations in the
    /// policy list.
    Collected {
        profile: Prelude,
        /// The file disables its own prelude, whatever it inherits.
        closed: bool,
        policies: Range<usize>,
    },
}

struct Entry<'source> {
    file: &'source SourceFile,
    state: State,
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
    /// Every module declaration, ordered by target and path.
    modules: Vec<&'source Item>,
    /// The policies of each file are consecutive and ordered by position.
    policies: Vec<Policy>,
    /// The module path from a requested file towards its crate root. Each step declares the
    /// step before it, so its module path is shorter and the walk ends at a root.
    open: Vec<Step>,
    /// The first file that no traversal has requested yet.
    requested: usize,
}

/// One file that is ready to collect.
pub(super) struct Ready<'source> {
    step: Step,
    first_policy: usize,
    pub(super) file: &'source SourceFile,
    pub(super) profile: Prelude,
}

impl<'source> Ancestry<'source> {
    pub(super) fn new(
        workspace: &'source Workspace,
        meter: &Meter,
    ) -> Result<Self, SourceFailure<'source>> {
        let mut ancestry = Self {
            workspace,
            files: Vec::new(),
            modules: Vec::new(),
            policies: Vec::new(),
            open: Vec::new(),
            requested: 0,
        };
        for file in workspace.files() {
            let entry = Entry {
                file,
                state: State::Waiting,
            };
            meter
                .push_retained(&mut ancestry.files, entry)
                .map_err(|cause| located(&file.path, 0, cause))?;
        }
        for item in workspace.items() {
            let at_item = |cause| located(&item.file, item.span.start_byte, cause);
            meter.work(1).map_err(at_item)?;
            if item.kind == SymbolKind::Mod {
                meter
                    .push_retained(&mut ancestry.modules, item)
                    .map_err(at_item)?;
            }
        }
        if let Some(first) = ancestry.modules.first().copied() {
            meter
                .sort(&mut ancestry.modules, |a, b| {
                    meter.work(a.path.len().max(b.path.len()))?;
                    Ok((a.target, a.path.as_str()).cmp(&(b.target, b.path.as_str())))
                })
                .map_err(|cause| located(&first.file, first.span.start_byte, cause))?;
        }
        ancestry.one_body_file_for_each_module(meter)?;
        Ok(ancestry)
    }

    /// A module path of one target selects one body file.
    fn one_body_file_for_each_module(&self, meter: &Meter) -> Result<(), SourceFailure<'source>> {
        let mut bodies: Vec<(&'source SourceFile, &'source Reach)> = Vec::new();
        for entry in &self.files {
            for reach in &entry.file.reached {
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
                let Some(entry) = self.files.get(self.requested) else {
                    self.agree(meter)?;
                    return Ok(None);
                };
                let first = Step {
                    file: self.requested,
                    reach: 0,
                };
                meter
                    .push_retained(&mut self.open, first)
                    .map_err(|cause| located(&entry.file.path, 0, cause))?;
                self.requested += 1;
                continue;
            };
            let Entry { file, state } = &self.files[step.file];
            let file = *file;
            let at_file = |cause| located(&file.path, 0, cause);
            meter.work(1).map_err(at_file)?;
            if matches!(state, State::Collected { .. }) {
                self.open.pop();
                continue;
            }
            let reach = file
                .reached
                .get(step.reach)
                .ok_or_else(|| at_file(Refusal::Invariant("source file has no actual reach")))?;
            let declaration = self.declaration(file, reach, meter).map_err(at_file)?;
            if let Some(declaration) = declaration {
                let parent = self
                    .declaring_step(reach, declaration, meter)
                    .map_err(|cause| at_declaration(declaration, cause))?;
                if matches!(self.files[parent.file].state, State::Waiting) {
                    meter
                        .push_retained(&mut self.open, parent)
                        .map_err(|cause| at_declaration(declaration, cause))?;
                    continue;
                }
            }
            let profile = self.inherited(file, declaration, meter)?;
            self.open.pop();
            return Ok(Some(Ready {
                step,
                first_policy: self.policies.len(),
                file,
                profile,
            }));
        }
    }

    /// The list that the collection of a ready file extends in source order.
    pub(super) const fn policies(&mut self) -> &mut Vec<Policy> {
        &mut self.policies
    }

    /// Close the policy range of a file after its collection succeeded. `closed` is true for
    /// a file whose own attributes disable its prelude.
    pub(super) fn collected(&mut self, ready: &Ready<'source>, closed: bool) {
        self.files[ready.step.file].state = State::Collected {
            profile: ready.profile.closed_by(closed),
            closed,
            policies: ready.first_policy..self.policies.len(),
        };
    }

    pub(super) fn release(self, meter: &Meter) {
        meter.release_buffer(self.files);
        meter.release_buffer(self.modules);
        meter.release_buffer(self.policies);
        meter.release_buffer(self.open);
    }

    /// The file that holds `declaration`, on the module path that `reach` continues.
    fn declaring_step(
        &self,
        reach: &Reach,
        declaration: &Item,
        meter: &Meter,
    ) -> Result<Step, Refusal> {
        let file = self.file_index(&declaration.file, meter)?;
        for (index, parent) in self.files[file].file.reached.iter().enumerate() {
            meter.work(parent.module_path.len().saturating_add(1))?;
            if parent.target == reach.target
                && reach
                    .module_path
                    .strip_prefix(parent.module_path.as_str())
                    .is_some_and(|rest| rest.starts_with("::"))
            {
                return Ok(Step { file, reach: index });
            }
        }
        Err(Refusal::Invariant(
            "a declaring source file is not on the module path that it declares",
        ))
    }

    /// The outline declaration that reaches `file`, or nothing for a crate root.
    fn declaration(
        &self,
        file: &SourceFile,
        reach: &Reach,
        meter: &Meter,
    ) -> Result<Option<&'source Item>, Refusal> {
        if reach.predicate.is_some() {
            return Err(Refusal::Unsupported(
                "a conditional source reach needs admitted active selection",
            ));
        }
        let target = self
            .workspace
            .target(reach.target)
            .ok_or(Refusal::Invariant("source reach lost its target"))?;
        let module = self.module(reach.target, &reach.module_path, meter)?;
        meter.work(reach.module_path.len().max(target.crate_path.len()))?;
        if reach.module_path.as_str() == target.crate_path {
            meter.work(module.file.as_str().len())?;
            return if module.file == file.path {
                Ok(None)
            } else {
                Err(Refusal::Invariant(
                    "root declaration and actual reach disagree",
                ))
            };
        }
        if module.body.is_some() {
            return Err(Refusal::Invariant(
                "an inline module declaration reaches a separate source file",
            ));
        }
        Ok(Some(module))
    }

    fn module(
        &self,
        target: TargetId,
        path: &str,
        meter: &Meter,
    ) -> Result<&'source Item, Refusal> {
        let order = |module: &Item| {
            meter.work(path.len().max(module.path.len()).saturating_add(1))?;
            Ok((module.target, module.path.as_str()).cmp(&(target, path)))
        };
        let at = search(&self.modules, |module| order(module))?.ok_or(Refusal::Invariant(
            "an actual module reach has no indexed declaration",
        ))?;
        for neighbour in [at.checked_sub(1), at.checked_add(1)].into_iter().flatten() {
            if let Some(module) = self.modules.get(neighbour)
                && order(module)? == Ordering::Equal
            {
                return Err(Refusal::Unsupported(
                    "a module has multiple actual declarations; select an unambiguous context",
                ));
            }
        }
        Ok(self.modules[at])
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
        for Entry { file, state } in &self.files {
            let at_file = |cause| located(&file.path, 0, cause);
            meter.work(1).map_err(at_file)?;
            let State::Collected {
                profile, closed, ..
            } = state
            else {
                return Err(at_file(Refusal::Invariant(
                    "the module traversal lost a source file",
                )));
            };
            // One module path is the path that the collection used.
            if file.reached.len() == 1 {
                continue;
            }
            for reach in &file.reached {
                let declaration = self.declaration(file, reach, meter).map_err(at_file)?;
                let inherited = self.inherited(file, declaration, meter)?;
                if inherited.closed_by(*closed) != *profile {
                    return Err(at_file(Refusal::Unsupported(
                        "source reaches disagree on their effective prelude policy",
                    )));
                }
            }
        }
        Ok(())
    }

    /// The profile that a file inherits through one declaration, or as a crate root.
    fn inherited(
        &self,
        file: &'source SourceFile,
        declaration: Option<&'source Item>,
        meter: &Meter,
    ) -> Result<Prelude, SourceFailure<'source>> {
        let declared = Prelude::declared_for_file(self.workspace, file, meter)
            .map_err(|cause| located(&file.path, 0, cause))?;
        let Some(declaration) = declaration else {
            return Ok(declared);
        };
        let (disabled, no_std) = self
            .policy(declaration, meter)
            .map_err(|cause| at_declaration(declaration, cause))?
            .flags();
        Ok(declared.with_flags(disabled, no_std))
    }

    /// The policy that the parsed declaration with this exact indexed span left.
    fn policy(&self, declaration: &Item, meter: &Meter) -> Result<Prelude, Refusal> {
        let parent = self.file_index(&declaration.file, meter)?;
        let State::Collected { policies, .. } = &self.files[parent].state else {
            return Err(Refusal::Invariant(
                "a module was read before the file that declares it",
            ));
        };
        let policies = &self.policies[policies.clone()];
        search(policies, |policy| {
            meter.work(1)?;
            Ok(policy.declaration.start.cmp(&declaration.span.start_byte))
        })?
        .map(|at| policies[at])
        .filter(|policy| policy.declaration.end == declaration.span.end_byte)
        .map(|policy| policy.profile)
        .ok_or(Refusal::Invariant(
            "parsed module and indexed declaration spans disagree",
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
