// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! The parse stack that each shape family leaves at its largest admitted size.
//!
//! The recursion budget reserves half of `PARSE_STACK_BYTES`. A child process
//! runs the work of a parse worker for each family (lexing, parsing, reading
//! the facts and dropping the tree) on a thread of a chosen stack size, and an
//! overflow ends only the child. The smallest stack on which the child passes
//! is the high-water mark of the costliest family.

use std::env;
use std::process::Command;
use std::thread;

use super::{PARSE_STACK_BYTES, extract_head, parse_syntax};
use crate::LoadOptions;
use crate::meter::FactAllowance;
use crate::path::RelPath;

#[path = "../../../tests/support"]
mod support {
    #[expect(
        dead_code,
        reason = "the margin uses the families and not the other shapes of the file"
    )]
    pub(super) mod shapes;
}

use support::shapes;

/// The stack size in bytes for a child, and the family it runs, or every
/// family when no colon follows the size.
const STACK: &str = "RAF_SOURCE_PARSE_STACK";

/// Do what a parse worker does with one admitted text.
#[expect(
    clippy::expect_used,
    reason = "a family at its admitted size parses and yields its facts"
)]
fn work(file: &RelPath, text: &str) {
    let mut tree = parse_syntax(file, text).expect("the family parses");
    let allowance = FactAllowance {
        spent: 0,
        limit: LoadOptions::default().max_fact_bytes,
    };
    let head = extract_head(&mut tree, file, text, allowance, None);
    assert!(head.facts.is_ok(), "{file} yields its facts");
    drop(tree);
}

/// Run by the parent, or by hand with a stack size in the variable; an
/// ordinary run does nothing.
#[test]
#[expect(
    clippy::expect_used,
    clippy::print_stderr,
    reason = "a malformed size fails at the point of use, and the last name printed is the family that overflowed"
)]
fn every_family_on_the_requested_stack() {
    let Ok(request) = env::var(STACK) else {
        return;
    };
    let (bytes, only) = match request.split_once(':') {
        Some((bytes, family)) => (bytes, Some(family)),
        None => (request.as_str(), None),
    };
    let bytes: usize = bytes.parse().expect("a stack size in bytes");
    let mut ran = 0_usize;
    for family in shapes::families() {
        if only.is_some_and(|name| name != family.name) {
            continue;
        }
        eprintln!("{} on {bytes} bytes", family.name);
        let file = RelPath::new(&format!("{}.rs", family.name)).expect("a plain name");
        let text = (family.text)(family.at);
        thread::Builder::new()
            .name(family.name.to_owned())
            .stack_size(bytes)
            .spawn(move || work(&file, &text))
            .expect("start the worker")
            .join()
            .expect("the worker returns");
        ran += 1;
    }
    assert_ne!(ran, 0, "no family is named {only:?}");
}

/// A file at the recursion limit takes at most half of the parse stack, in the
/// profile this test is built in; a stack too small for any parse fails.
#[test]
#[expect(
    clippy::expect_used,
    reason = "a child that cannot start is a failed prerequisite"
)]
fn every_family_at_its_largest_admitted_size_leaves_half_the_parse_stack() {
    let child = |bytes: usize| {
        Command::new(env::current_exe().expect("the test binary has a path"))
            .args([
                "--exact",
                "parse::margin::every_family_on_the_requested_stack",
                "--nocapture",
                "--test-threads=1",
            ])
            .env(STACK, bytes.to_string())
            .output()
            .expect("start the child")
    };
    let half = child(PARSE_STACK_BYTES / 2);
    let stderr = String::from_utf8_lossy(&half.stderr);
    assert!(half.status.success(), "{stderr}");
    // The child ran every family rather than none.
    assert_eq!(
        stderr
            .lines()
            .filter(|line| line.contains(" bytes"))
            .count(),
        shapes::families().len(),
        "{stderr}"
    );
    let small = child(PARSE_STACK_BYTES / 64);
    assert!(!small.status.success());
    assert!(String::from_utf8_lossy(&small.stderr).contains("overflowed its stack"));
}
