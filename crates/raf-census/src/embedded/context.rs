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
use std::ops::Range;

use raf_source::{Item, Reach, RelPath, SourceFile, StandardMacros, SymbolKind, Workspace};

use super::analysis::SourceFailure;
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

fn at_declaration(declaration: &Item, cause: Refusal) -> SourceFailure<'_> {
    located(&declaration.file, declaration.span.start_byte, cause)
}

/// The prelude policy that one outline declaration passes to its body file.
#[derive(Clone, Copy)]
pub(super) struct Policy {
    pub(super) declaration: Span,
    pub(super) profile: Prelude,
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
    /// Collected under its effective profile, with the range of its declarations in the
    /// policy list.
    Collected {
        profile: Prelude,
        own: FilePolicy,
        policies: Range<usize>,
        /// Its items in the list of left-out code.
        left_out: Range<usize>,
    },
}

struct Entry<'source> {
    file: &'source SourceFile,
    /// The place of its first module path in the list of decisions.
    first_reach: usize,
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
    /// The decision for each module path of each file, in file order.
    decisions: Vec<Decision>,
    /// Exported macros are visible at the crate root even outside their textual scope.
    exports: Vec<(raf_source::TargetId, StandardMacros)>,
    /// Every module declaration, ordered by file and position. Crate roots have none.
    modules: Vec<&'source Item>,
    /// The policies of each file are consecutive and ordered by position.
    policies: Vec<Policy>,
    /// The left-out items of each file are consecutive and ordered by position.
    left_out: Vec<LeftOut<'source>>,
    /// The module path from a requested file towards its crate root. Each step declares the
    /// step before it, so its module path is shorter and the walk ends at a root.
    open: Vec<Step>,
    /// The first module path that no traversal has requested yet.
    requested: Step,
}

/// The lists that the collection of a ready file extends in source order.
pub(super) struct Records<'borrow, 'source> {
    pub(super) policies: &'borrow mut Vec<Policy>,
    pub(super) left_out: &'borrow mut Vec<LeftOut<'source>>,
}

/// One file that is ready to collect.
pub(super) struct Ready<'source> {
    step: Step,
    first_policy: usize,
    first_left_out: usize,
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
            decisions: Vec::new(),
            exports: Vec::new(),
            modules: Vec::new(),
            policies: Vec::new(),
            left_out: Vec::new(),
            open: Vec::new(),
            requested: Step { file: 0, reach: 0 },
        };
        for file in workspace.files() {
            let entry = Entry {
                file,
                first_reach: ancestry.decisions.len(),
                state: State::Waiting,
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
        for item in workspace.items() {
            let at_item = |cause| located(&item.file, item.span.start_byte, cause);
            meter.work(1).map_err(at_item)?;
            if item.kind != SymbolKind::Mod {
                continue;
            }
            // The module of a crate root has no declaration and spans its whole file.
            let target = workspace
                .target(item.target)
                .ok_or_else(|| at_item(Refusal::Invariant("a module lost its actual target")))?;
            meter
                .work(item.path.len().max(target.crate_path.len()))
                .map_err(at_item)?;
            if item.path.as_str() != target.crate_path {
                meter
                    .push_retained(&mut ancestry.modules, item)
                    .map_err(at_item)?;
            }
        }
        if let Some(first) = ancestry.modules.first().copied() {
            meter
                .sort(&mut ancestry.modules, |a, b| {
                    meter.work(a.file.as_str().len().max(b.file.as_str().len()))?;
                    Ok((&a.file, a.span.start_byte).cmp(&(&b.file, b.span.start_byte)))
                })
                .map_err(|cause| located(&first.file, first.span.start_byte, cause))?;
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
                let profile = self.inherited(file, declaration, meter)?;
                return Ok(Some(Ready {
                    step,
                    first_policy: self.policies.len(),
                    first_left_out: self.left_out.len(),
                    file,
                    profile,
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
        declaration: &Item,
        meter: &Meter,
    ) -> Result<Decision, Refusal> {
        let State::Collected { left_out, .. } = &self.files[parent.file].state else {
            return Err(Refusal::Invariant(
                "a module was read before the file that declares it",
            ));
        };
        let removed = search(&self.left_out[left_out.clone()], |removed| {
            meter.work(1)?;
            Ok(if removed.span.end <= declaration.span.start_byte {
                Ordering::Less
            } else if removed.span.start > declaration.span.start_byte {
                Ordering::Greater
            } else {
                Ordering::Equal
            })
        })?;
        Ok(if removed.is_some() {
            Decision::LeftOut
        } else {
            Decision::Selected
        })
    }

    pub(super) const fn records(&mut self) -> Records<'_, 'source> {
        Records {
            policies: &mut self.policies,
            left_out: &mut self.left_out,
        }
    }

    /// Close the policy range of a file after its collection succeeded. `own` is what the
    /// attributes of the file decide.
    pub(super) fn collected(&mut self, ready: &Ready<'source>, own: FilePolicy) {
        self.files[ready.step.file].state = State::Collected {
            profile: ready.profile.closed_by(own.closed),
            own,
            policies: ready.first_policy..self.policies.len(),
            left_out: ready.first_left_out..self.left_out.len(),
        };
    }

    /// Release the traversal and keep the list of left-out code.
    pub(super) fn release(self, meter: &Meter) -> Vec<LeftOut<'source>> {
        meter.release_buffer(self.files);
        meter.release_buffer(self.decisions);
        meter.release_buffer(self.exports);
        meter.release_buffer(self.modules);
        meter.release_buffer(self.policies);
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

    /// The outline declaration that led to a file, or nothing for a crate root.
    fn declaration(&self, reach: &Reach, meter: &Meter) -> Result<Option<&'source Item>, Refusal> {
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
        // An outline declaration holds no other one, so the last start before the name is
        // its own. The same declaration can be indexed for several targets.
        let at = search(&self.modules, |module| {
            let known = module.file.as_str().len().max(file.as_str().len());
            meter.work(known.saturating_add(1))?;
            Ok(module.file.cmp(file).then_with(|| {
                if module.span.end_byte <= byte {
                    Ordering::Less
                } else if module.span.start_byte > byte {
                    Ordering::Greater
                } else if module.body.is_some() {
                    // An inline module around the declaration starts before it.
                    Ordering::Less
                } else {
                    Ordering::Equal
                }
            }))
        })?
        .ok_or(Refusal::Invariant(
            "an actual module reach has no indexed declaration",
        ))?;
        Ok(Some(self.modules[at]))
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
                let inherited = self.inherited(file, declaration, meter)?;
                if inherited.closed_by(own.closed) != *profile {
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
            return Ok(declared);
        };
        let inherited = self
            .policy(declaration, meter)
            .map_err(|cause| at_declaration(declaration, cause))?;
        declared.hidden = declared.hidden.union(inherited.hidden);
        let (disabled, no_std) = inherited.flags();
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
