// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! Counted source observations and normative RDF are inert fixture data.

use super::*;
mod fixture;
use crate::embedded::{DebtRefusal, OutputFailureKind, RefusalKind, pairing, policy, workspace};
use fixture::{read, render, text};
use raf_rdf::{Builder, Format, Graph, TermValue as Term};
use raf_source::{LoadOptions, MemoryTree, RelPath, Workspace};

const MANIFEST: &str = "[package]\nname='fixture'\nversion='0.1.0'\nedition='2024'\n";
const CORE: &str = "let x = input + 1; let y = x * 3; sink(y, x, input, 7);";

#[cfg_attr(
    test,
    expect(
        clippy::unwrap_used,
        reason = "a failed fixture operation is a test failure at the point of use"
    )
)]
fn load(source: &str) -> Workspace {
    Workspace::load(
        &MemoryTree::from([("Cargo.toml", MANIFEST), ("src/lib.rs", source)]),
        &["."],
    )
    .unwrap()
}

#[cfg_attr(
    test,
    expect(
        clippy::unwrap_used,
        reason = "a failed fixture operation is a test failure at the point of use"
    )
)]
fn analyze(workspace: &Workspace) -> Matches<'_> {
    pairing::find(
        workspace::collect(workspace, 100_000_000, 10_000_000).unwrap(),
        policy::Limits::default(),
    )
    .unwrap()
}

fn in_run<'m>(record: &Record<'_>, matches: &'m Matches<'_>) -> Record<'m> {
    let text = text(record, Format::Turtle);
    read(&text, Format::Turtle, matches.analysis.meter())
}

fn repeated(count: usize) -> String {
    format!(
        "#![no_implicit_prelude]\nfn repeated(input:i32) {{ {} }}",
        format!("{{ {CORE} }}").repeat(count)
    )
}

#[test]
#[cfg_attr(
    test,
    expect(
        clippy::unwrap_used,
        reason = "a failed fixture operation is a test failure at the point of use"
    )
)]
fn adoption_preserves_line_shifts_counts_repetition_and_refuses_growth_after_exact_shrink() {
    public_run_preserves_verified_pairs_and_explicit_shrink();
    let original = load(&repeated(3));
    let observed = analyze(&original);
    let record = Record::adopt(&observed).unwrap();
    assert_eq!(
        record
            .entries
            .iter()
            .map(|(_, count)| count.get())
            .sum::<usize>(),
        3
    );
    assert_eq!(record.compare(&observed).unwrap(), Comparison::default());
    let shifted = load(&format!(
        "// Unrelated source heading.\n\n{}",
        repeated(3).replace(
            "fn repeated(input:i32) {",
            "fn repeated(input:i32) { let unrelated=9; emit(unrelated);"
        )
    ));
    let shifted = analyze(&shifted);
    assert_eq!(
        in_run(&record, &shifted).compare(&shifted).unwrap(),
        Comparison::default()
    );
    let smaller = load(&repeated(2));
    let smaller = analyze(&smaller);
    assert_eq!(
        in_run(&record, &smaller).compare(&smaller).unwrap(),
        Comparison {
            removed: 2,
            held: 0
        }
    );
    let shrunk = in_run(&record, &smaller)
        .rewrite_existing(&smaller)
        .unwrap();
    assert_eq!(shrunk.compare(&smaller).unwrap(), Comparison::default());
    assert!(matches!(
        in_run(&shrunk, &observed).compare(&observed),
        Err(Failure::Growth {
            recorded: 1,
            present: 3,
            ..
        })
    ));
    for changed in [repeated(4), repeated(3).replace("+ 1", "- 1")] {
        let changed = load(&changed);
        let changed = analyze(&changed);
        assert!(matches!(
            in_run(&record, &changed).compare(&changed),
            Err(Failure::Growth { .. })
        ));
        assert!(matches!(
            in_run(&record, &changed).rewrite_existing(&changed),
            Err(Failure::Growth { .. })
        ));
    }
    let empty = load("fn empty() {}");
    let empty = analyze(&empty);
    let zero = in_run(&shrunk, &empty).rewrite_existing(&empty).unwrap();
    assert_eq!(zero.compare(&empty).unwrap(), Comparison::default());
    assert!(matches!(
        in_run(&zero, &observed).compare(&observed),
        Err(Failure::Growth { recorded: 0, .. })
    ));
    for format in [Format::Turtle, Format::NTriples] {
        let text = text(&record, format);
        let imported = read(&text, format, observed.analysis.meter());
        assert_eq!(imported.compare(&observed).unwrap(), Comparison::default());
        assert_eq!(fixture::text(&imported, format), text);
        Record::from_text(
            &fixture::text(&zero, format),
            format,
            empty.analysis.meter(),
            &crate::embedded::derives::NONE,
            |outcome| assert!(outcome.is_ok()),
        );
    }
}

// The module path of a file that a block declares carries the byte of the block. An edit above
// the block moves that byte and nothing else, so the recorded allowance still holds.
#[test]
#[expect(
    clippy::unwrap_used,
    reason = "a failed fixture operation is a test failure at the point of use"
)]
fn a_line_above_a_block_keeps_the_allowance_of_the_file_that_the_block_declares() {
    let declared = |heading: &str, count: usize| {
        let root = format!("{heading}fn f() {{ #[path = \"child.rs\"] mod child; }}");
        let child = repeated(count).replace("#![no_implicit_prelude]\n", "");
        let tree = MemoryTree::from([
            ("Cargo.toml", MANIFEST),
            ("src/lib.rs", root.as_str()),
            ("src/child.rs", child.as_str()),
        ]);
        Workspace::load(&tree, &["."]).unwrap()
    };
    let original = declared("#![no_implicit_prelude]\n", 3);
    let observed = analyze(&original);
    let record = Record::adopt(&observed).unwrap();
    assert!(record.entries.iter().next().is_some());
    let shifted = declared("#![no_implicit_prelude]\n// An unrelated comment.\n", 3);
    let shifted = analyze(&shifted);
    assert_eq!(
        in_run(&record, &shifted).compare(&shifted).unwrap(),
        Comparison::default()
    );
    let grown = declared("#![no_implicit_prelude]\n", 4);
    let grown = analyze(&grown);
    assert!(matches!(
        in_run(&record, &grown).compare(&grown),
        Err(Failure::Growth { .. })
    ));
    // A type and a trait of the declared file are named after the block in the self type and
    // the trait of each method.
    let methods = |heading: &str| {
        use std::fmt::Write as _;
        let root = format!("{heading}fn f() {{ #[path = \"child.rs\"] mod child; }}");
        let mut child = String::from("pub trait Work { fn work(&self, input: i32); }");
        for name in ["One", "Two"] {
            write!(
                &mut child,
                "pub struct {name}; impl Work for {name} {{ fn work(&self, input: i32) {{ {CORE} }} }}"
            )
            .unwrap();
        }
        let tree = MemoryTree::from([
            ("Cargo.toml", MANIFEST),
            ("src/lib.rs", root.as_str()),
            ("src/child.rs", child.as_str()),
        ]);
        Workspace::load(&tree, &["."]).unwrap()
    };
    let original = methods("#![no_implicit_prelude]\n");
    let observed = analyze(&original);
    let record = Record::adopt(&observed).unwrap();
    assert!(record.entries.iter().next().is_some());
    let shifted = methods("#![no_implicit_prelude]\n// An unrelated comment.\n");
    let shifted = analyze(&shifted);
    assert_eq!(
        in_run(&record, &shifted).compare(&shifted).unwrap(),
        Comparison::default()
    );
}

// The shipped facade must reach the same source proof, independent RDF and
// shrink-only allowance path as the controlled production fixture above.
#[cfg_attr(
    test,
    expect(
        clippy::panic,
        clippy::unwrap_used,
        reason = "a failed prerequisite or unexpected observation must fail this test at the point of use"
    )
)]
fn public_run_preserves_verified_pairs_and_explicit_shrink() {
    use crate::embedded::{Comparison as PublicComparison, Error, Options, Run};
    let workspace = load(&repeated(3));
    let options = Options::default();
    let run = Run::analyze(&workspace, &options).unwrap();
    assert_eq!(run.witnesses().count(), 3);
    for witness in run.witnesses() {
        assert_eq!(witness.left().text(), witness.right().text());
        assert_eq!(witness.left().function().owners().len(), 1);
        assert!(std::ptr::eq(
            witness.left().function().workspace(),
            &raw const workspace
        ));
    }
    let evidence = run.report(|outcome| outcome.unwrap());
    let text_of = |evidence: &crate::embedded::Evidence<'_>| {
        let mut bytes = Vec::new();
        evidence
            .write(Format::Turtle, &mut bytes, |outcome| outcome.unwrap())
            .unwrap();
        String::from_utf8(bytes).unwrap()
    };
    let text = text_of(&evidence);
    let imported_evidence = run.import_evidence(&text, Format::Turtle, |outcome| outcome.unwrap());
    assert_eq!(text_of(&imported_evidence), text);
    let adopted = run.adopt_debt(|outcome| outcome.unwrap());
    run.compare_debt(&adopted, |outcome| {
        assert_eq!(outcome.unwrap(), PublicComparison::default());
    });
    let record = adopted.to_text(Format::Turtle, |outcome| outcome.unwrap());
    let smaller_workspace = load(&repeated(2));
    let smaller = Run::analyze(&smaller_workspace, &options).unwrap();
    smaller.compare_debt(&adopted, |outcome| {
        let Err(cause) = outcome else {
            panic!("another account must refuse")
        };
        assert_eq!(cause.debt_refusal(), Some(DebtRefusal::AccountMismatch));
        assert!(cause.refusal().is_none());
    });
    let imported = smaller.import_debt(record.as_str(), Format::Turtle, |outcome| outcome.unwrap());
    smaller.compare_debt(&imported, |outcome| {
        assert_eq!(
            outcome.unwrap(),
            PublicComparison {
                removed: 2,
                held: 0
            }
        );
    });
    let shrunk = smaller.shrink_debt(&imported, |outcome| outcome.unwrap());
    let shrunk_text = shrunk.to_text(Format::Turtle, |outcome| outcome.unwrap());
    smaller.compare_debt(&shrunk, |outcome| {
        assert_eq!(outcome.unwrap(), PublicComparison::default());
    });
    let allowance = run.import_debt(shrunk_text.as_str(), Format::Turtle, |outcome| {
        outcome.unwrap()
    });
    run.shrink_debt(&allowance, |outcome| {
        let Err(cause) = outcome else {
            panic!("an existing allowance cannot grow")
        };
        assert!(matches!(
            cause.debt_refusal(),
            Some(DebtRefusal::Growth {
                recorded: 1,
                present: 3,
                ..
            })
        ));
        assert!(cause.refusal().is_none());
    });
    run.import_debt(&text, Format::Turtle, |outcome| {
        let Err(cause) = outcome else {
            panic!("evidence cannot supply normative debt")
        };
        assert_eq!(cause.kind(), OutputFailureKind::Domain, "{cause}");
        assert!(cause.refusal().is_none(), "{cause}");
    });
    let mut refused = options;
    refused.max_verified_pairs = 0;
    assert!(matches!(
        Run::analyze(&workspace, &refused),
        Err(Error::Refused(_))
    ));
}

#[test]
#[cfg_attr(
    test,
    expect(
        clippy::unwrap_used,
        reason = "a failed fixture operation is a test failure at the point of use"
    )
)]
fn complete_owner_descriptors_separate_traits_generic_self_types_and_physical_aliases() {
    for (declarations, first, second) in [
        (
            "struct S; trait A {fn helper(input:i32);} trait B {fn helper(input:i32);}",
            "A for S",
            "B for S",
        ),
        ("struct S<const N:usize>;", "S<1>", "S<2>"),
    ] {
        let make = |implementation| {
            load(&format!(
                "#![no_implicit_prelude]\n{declarations}\nfn other(input:i32) {{ {CORE} }} impl {implementation} {{ fn helper(input:i32) {{ {CORE} }} }}"
            ))
        };
        let before = make(first);
        let after = make(second);
        let method = |workspace: &Workspace| {
            workspace
                .items()
                .find(|item| item.name.as_str() == "helper" && item.body.is_some())
                .unwrap()
                .path
                .to_string()
        };
        assert_eq!(
            method(&before),
            method(&after),
            "displayed paths alone cannot distinguish these owners"
        );
        let before = analyze(&before);
        let after = analyze(&after);
        let record = Record::adopt(&before).unwrap();
        assert!(matches!(
            in_run(&record, &after).compare(&after),
            Err(Failure::Growth { .. })
        ));
    }
    let source = format!("fn one(input:i32) {{ {CORE} }} fn two(input:i32) {{ {CORE} }}");
    let tree = MemoryTree::from([
        ("Cargo.toml", MANIFEST),
        (
            "src/lib.rs",
            "#![no_implicit_prelude]\n#[path=\"shared.rs\"] mod shared;",
        ),
        (
            "src/main.rs",
            "#![no_implicit_prelude]\n#[path=\"shared.rs\"] mod shared; fn main() {}",
        ),
        ("src/shared.rs", source.as_str()),
    ]);
    let workspace = Workspace::load(&tree, &["."]).unwrap();
    let observed = analyze(&workspace);
    let record = Record::adopt(&observed).unwrap();
    assert_eq!(
        record
            .entries
            .iter()
            .map(|(_, count)| count.get())
            .sum::<usize>(),
        1
    );
    let mut analysis = workspace::collect(&workspace, 100_000_000, 10_000_000).unwrap();
    analysis.functions.reverse();
    for function in &mut analysis.functions {
        if let crate::embedded::analysis::Origin::Source { owners, .. } = &mut function.origin {
            owners.reverse();
        }
    }
    let reordered = pairing::find(analysis, policy::Limits::default()).unwrap();
    assert_eq!(
        in_run(&record, &reordered).compare(&reordered).unwrap(),
        Comparison::default()
    );
    assert_eq!(
        text(&record, Format::Turtle),
        text(&Record::adopt(&reordered).unwrap(), Format::Turtle)
    );
}

/// Compare the record of `before` with `after`, and check that a shrink keeps exactly the
/// held pairs. The proof then returns: a held allowance covers its pairs, and a removed one
/// does not.
#[cfg_attr(
    test,
    expect(
        clippy::unwrap_used,
        reason = "a failed fixture operation is a test failure at the point of use"
    )
)]
fn settles(name: &str, before: &Workspace, after: &Workspace, removed: usize, held: usize) {
    let before = analyze(before);
    let after = analyze(after);
    let record = in_run(&Record::adopt(&before).unwrap(), &after);
    assert!(record.entries.iter().count() > 0, "{name}: no pair");
    assert_eq!(
        record.compare(&after).unwrap(),
        Comparison { removed, held },
        "{name}"
    );
    let rewritten = record.rewrite_existing(&after).unwrap();
    assert_eq!(
        rewritten.compare(&after).unwrap(),
        Comparison { removed: 0, held },
        "{name}"
    );
    let returned = in_run(&rewritten, &before).compare(&before);
    if removed == 0 {
        assert_eq!(returned.unwrap(), Comparison::default(), "{name}");
    } else {
        assert!(matches!(returned, Err(Failure::Growth { .. })), "{name}");
    }
}

/// The first function stays proved in its own module, so the second one alone decides.
fn beside(inner: &str) -> Workspace {
    load(&format!(
        "mod first {{ fn one(input:i32) {{ {CORE} }} }}\nmod inner {{ {inner} }}"
    ))
}

// A pair that is not found is gone only when no code can hide one of its functions.
#[test]
fn a_shrink_keeps_the_allowance_of_code_that_is_not_compared_and_removes_a_pair_that_is_gone() {
    let free = format!("fn two(input:i32) {{ {CORE} }}");
    let method = format!("struct S; impl S {{ {free} }}");
    let convert =
        format!("struct S; impl From<i32> for S {{ fn from(input:i32) -> Self {{ {CORE} S }} }}");
    let gone = "fn two(input:i32) { sink(input); }";
    for (name, before, after, removed, held) in [
        (
            "glob import",
            &free,
            format!("use outside::*; {free}"),
            0,
            1,
        ),
        (
            "glob import that hides the path of the trait",
            &convert,
            format!("use outside::*; {convert}"),
            0,
            1,
        ),
        (
            "unknown attribute",
            &free,
            format!("#[unknown] {free}"),
            0,
            1,
        ),
        ("left out", &free, format!("#[cfg(windows)] {free}"), 0, 1),
        (
            "left out beside a compared function of the same name",
            &free,
            format!("#[cfg(windows)] {free} #[cfg(unix)] {gone}"),
            0,
            1,
        ),
        (
            "in an item macro",
            &free,
            format!("wrap! {{ {free} }}"),
            0,
            1,
        ),
        (
            "in a macro of an impl",
            &method,
            format!("struct S; impl S {{ wrap! {{ {free} }} }}"),
            0,
            1,
        ),
        ("gone", &free, gone.to_owned(), 1, 0),
        (
            "gone beside open code",
            &free,
            format!("{gone} fn three() {{ unknown!(); }}"),
            1,
            0,
        ),
        (
            "gone beside a macro that names other code",
            &free,
            "wrap! { fn two_more() {} }".to_owned(),
            1,
            0,
        ),
    ] {
        settles(name, &beside(before), &beside(&after), removed, held);
    }
}

// A function can be in a block of a value, a type or a header, and comments can stand before
// its name. Each keeps the allowance. A call or a comment that has the name does not.
#[test]
fn a_shrink_keeps_the_allowance_of_a_function_in_a_value_or_behind_comments() {
    let free = format!("fn two(input:i32) {{ {CORE} }}");
    for (name, after, removed, held) in [
        (
            "in the value of a constant",
            format!("const _: () = {{ {free} }};"),
            0,
            1,
        ),
        (
            "in the value of an associated constant",
            format!("struct S; impl S {{ const A: () = {{ {free} }}; }}"),
            0,
            1,
        ),
        (
            "in an associated type",
            format!("struct S; impl Shape for S {{ type A = [u8; {{ {free} 1 }}]; }}"),
            0,
            1,
        ),
        (
            "in the signature of a method without a body",
            format!("trait Shape {{ fn draw(input: [u8; {{ {free} 1 }}]); }}"),
            0,
            1,
        ),
        (
            "in the signature of a function",
            format!("fn draw(input: [u8; {{ {free} 1 }}]) {{}}"),
            0,
            1,
        ),
        (
            "in the header of an impl",
            format!("struct S; impl Shape<{{ {free} 1 }}> for S {{}}"),
            0,
            1,
        ),
        (
            "behind comments after the keyword",
            format!(
                "#[cfg(windows)] {}",
                free.replacen("fn ", "fn // a /* b */\n /* c /* d */ */ ", 1)
            ),
            0,
            1,
        ),
        (
            "behind comments that hold the marks of others",
            format!(
                "#[cfg(windows)] {}",
                free.replacen("fn ", "fn /*/ a */ /* // */ // b\n ", 1)
            ),
            0,
            1,
        ),
        (
            "behind a line end after a text with slashes",
            format!(
                "#[cfg(windows)] mod other {{ const U: &str = \"a//b\"; {} }}",
                free.replacen("fn ", "fn\n", 1)
            ),
            0,
            1,
        ),
        (
            "in a macro in the body of another function",
            format!("fn three() {{ wrap! {{ {free} }} }}"),
            0,
            1,
        ),
        (
            "gone beside a macro in a body that calls its successor",
            "fn two(input:i32) {} fn three() { wrap! { two(1); } }".to_owned(),
            1,
            0,
        ),
        (
            "in doubt beside a comment that ends in the keyword",
            "#[cfg(windows)] fn three() { // fn\n two(2); }".to_owned(),
            0,
            1,
        ),
        (
            "gone beside comments that name it",
            "#[cfg(windows)] fn /* two */ three() { /* fn */ two(1); }".to_owned(),
            1,
            0,
        ),
        (
            "gone beside a value and a macro that call its successor",
            "fn two(input:i32) {} const A: () = two(1); wrap! { two(1); }".to_owned(),
            1,
            0,
        ),
    ] {
        settles(name, &beside(&free), &beside(&after), removed, held);
    }
}

// The recorded count stays when only some of the copies are found.
#[test]
fn a_shrink_keeps_the_count_of_copies_that_are_not_compared() {
    let part = load(&repeated(3).replacen("sink(", "unknown!(); sink(", 1));
    settles(
        "one of three copies is open",
        &load(&repeated(3)),
        &part,
        0,
        2,
    );
}

// A target can reach a file from another directory. The route of each target counts, so a
// module on the way from the library keeps the allowance although the first owner is a bench.
#[test]
#[cfg_attr(
    test,
    expect(
        clippy::unwrap_used,
        reason = "a failed fixture operation is a test failure at the point of use"
    )
)]
fn a_shrink_keeps_the_allowance_of_a_file_that_another_target_can_reach() {
    let load = |file: &str, library: &str, bench: &str| {
        let one = format!("fn one(input:i32) {{ {CORE} }}");
        let two = format!("fn two(input:i32) {{ {CORE} }}");
        let root = format!("mod first; {library}");
        let tree = MemoryTree::from([
            ("Cargo.toml", MANIFEST),
            ("src/lib.rs", root.as_str()),
            ("benches/early.rs", bench),
            ("src/first.rs", one.as_str()),
            ("src/outer.rs", "mod inner;"),
            (file, two.as_str()),
        ]);
        Workspace::load(&tree, &["."]).unwrap()
    };
    let (own, shared) = ("src/outer/inner.rs", "shared/inner/mod.rs");
    for (name, file, before, after, removed, held) in [
        (
            "on the route of the library",
            own,
            "mod outer;",
            "wrap! { mod outer; }",
            0,
            1,
        ),
        (
            "on no route",
            own,
            "mod outer;",
            "wrap! { mod others; }",
            1,
            0,
        ),
        (
            "outside each root",
            shared,
            "",
            "wrap! { mod inner; }",
            0,
            1,
        ),
        (
            "outside each root and gone",
            shared,
            "",
            "wrap! { mod others; }",
            1,
            0,
        ),
    ] {
        let bench = format!("#[path = \"../{file}\"] mod inner; fn main() {{}}");
        let before = load(file, before, &bench);
        settles(
            name,
            &before,
            &load(file, after, "fn main() {}"),
            removed,
            held,
        );
    }
}

// The file of a function can leave the run whole, for each target that reaches it.
#[test]
#[cfg_attr(
    test,
    expect(
        clippy::unwrap_used,
        reason = "a failed fixture operation is a test failure at the point of use"
    )
)]
fn a_shrink_keeps_the_allowance_of_a_module_file_that_the_run_does_not_compare() {
    let load = |declared: &str| {
        let root = format!("mod first; mod outer {{ {declared} }}");
        let main = format!("{root} fn main() {{}}");
        let one = format!("fn one(input:i32) {{ {CORE} }}");
        let two = format!("fn two(input:i32) {{ {CORE} }}");
        let tree = MemoryTree::from([
            ("Cargo.toml", MANIFEST),
            ("src/lib.rs", root.as_str()),
            ("src/main.rs", main.as_str()),
            ("src/first.rs", one.as_str()),
            ("src/outer/inner.rs", two.as_str()),
        ]);
        Workspace::load(&tree, &["."]).unwrap()
    };
    let before = load("mod inner;");
    for &(name, declared, removed, held) in MODULE_CASES {
        settles(name, &before, &load(declared), removed, held);
    }
}

const MODULE_CASES: &[(&str, &str, usize, usize)] = &[
    ("left out", "#[cfg(windows)] mod inner;", 0, 1),
    ("declared in an item macro", "wrap! { mod inner; }", 0, 1),
    (
        "left out under another module name",
        "#[cfg(windows)] #[path = \"inner.rs\"] mod logical;",
        0,
        1,
    ),
    ("not declared", "", 1, 0),
    (
        "raw path",
        r#"wrap! { # /* gap */ [r#path /* gap */ = "other.rs"] mod x; }"#,
        0,
        1,
    ),
    (
        "body macro",
        r#"fn f() { wrap! { #[path = "other.rs"] mod x; } }"#,
        0,
        1,
    ),
    ("body bracket", "fn f() { wrap! { [path = 1] } }", 1, 0),
    ("body module", "fn f() { wrap! { mod inner; } }", 0, 1),
    ("body reference", "fn f() { wrap! { inner::run(); } }", 1, 0),
    (
        "excluded body",
        r#"#[cfg(windows)] fn f() { wrap! { #[path = "x.rs"] mod q; } }"#,
        0,
        1,
    ),
    (
        "excluded bare input",
        r#"#[cfg(windows)] fn f() { wrap! { path = "x.rs" } }"#,
        1,
        0,
    ),
    (
        "constant",
        r#"const N: () = wrap! { #[path = "x.rs"] mod q; };"#,
        0,
        1,
    ),
    (
        "named definition",
        r#"macro_rules! m { () => { #[path = "x.rs"] mod q; }; }"#,
        0,
        1,
    ),
    ("bare input", r#"other::wrap! { path = "other.rs" }"#, 1, 0),
    ("bracket without hash", "wrap! { [path = 1] }", 1, 0),
    (
        "unrelated assignment",
        "wrap! { #[cfg_attr(unix, allow(dead_code))] let path = 1; }",
        1,
        0,
    ),
    (
        "nested conditional",
        r#"wrap! { #[cfg_attr(unix, cfg_attr(test, r#path = "x.rs"))] }"#,
        0,
        1,
    ),
    (
        "predicate and nested list",
        "wrap! { #[cfg_attr(path = 1, other(x, path = 2))] }",
        1,
        0,
    ),
    (
        "not declared beside a macro",
        "wrap! { mod others; include!(\"src/lib.rs\"); }",
        1,
        0,
    ),
    (
        "below a file that a macro can load by its path",
        "wrap! { #[path = \"other.rs\"] mod logical; }",
        0,
        1,
    ),
    (
        "below a file that a macro can load by a conditional path",
        "wrap! { #[cfg_attr(unix, path = \"other.rs\")] mod logical; }",
        0,
        1,
    ),
    (
        "not declared beside a macro with a variable of that name",
        "macro_rules! part { () => { let path = [path == other, call(path = 1)]; }; }",
        1,
        0,
    ),
    (
        "not declared beside left-out code",
        "#[cfg(windows)] fn call() { inner::run(); }",
        1,
        0,
    ),
];

#[cfg_attr(
    test,
    expect(
        clippy::unwrap_used,
        reason = "a failed fixture operation is a test failure at the point of use"
    )
)]
fn external_workspace(reverse: bool) -> Workspace {
    use raf_source::{LockedCatalog, LockedManifest, ReferencePackageRoots, ReferenceTree};
    let source = format!(
        "#![no_implicit_prelude]\nfn one(input:i32) {{ {CORE} }} fn two(input:i32) {{ {CORE} }}"
    );
    let first = MemoryTree::from([
        (
            "Cargo.toml",
            "[package]\nname='first'\nversion='0.1.0'\nedition='2024'\n",
        ),
        ("src/lib.rs", "fn first() {}"),
        (
            "Cargo.lock",
            "version=4\n[[package]]\nname='first'\nversion='0.1.0'\n[[package]]\nname='dependency'\nversion='1.0.0'\nsource='registry+https://registry.example.invalid/index'\n[[package]]\nname='other'\nversion='1.0.0'\nsource='registry+https://registry.example.invalid/index'\n",
        ),
    ]);
    let dependency = MemoryTree::from([
        (
            "Cargo.toml",
            "[package]\nname='dependency'\nversion='1.0.0'\nedition='2024'\n",
        ),
        ("src/lib.rs", source.as_str()),
    ]);
    let other = MemoryTree::from([
        (
            "Cargo.toml",
            "[package]\nname='other'\nversion='1.0.0'\nedition='2024'\n",
        ),
        ("src/lib.rs", "fn other() {}"),
    ]);
    let options = LoadOptions::default();
    let catalog =
        LockedCatalog::load(&first, &RelPath::new("Cargo.lock").unwrap(), &options).unwrap();
    let row = |name| {
        catalog
            .packages()
            .find(|row| row.name() == name)
            .unwrap()
            .id()
    };
    let local = [LockedManifest::new(
        row("first"),
        RelPath::new("Cargo.toml").unwrap(),
        &[],
    )];
    let dependency_rows = [LockedManifest::new(
        row("dependency"),
        RelPath::new("Cargo.toml").unwrap(),
        &[],
    )];
    let other_rows = [LockedManifest::new(
        row("other"),
        RelPath::new("Cargo.toml").unwrap(),
        &[],
    )];
    let mut sources = [
        ReferencePackageRoots::new(ReferenceTree::Opaque(&dependency), &dependency_rows),
        ReferencePackageRoots::new(ReferenceTree::Opaque(&other), &other_rows),
    ];
    if reverse {
        sources.reverse();
    }
    Workspace::load_reference_sources_under(
        &catalog,
        ReferenceTree::Opaque(&first),
        &[RelPath::root()],
        &local,
        &sources,
        &options,
    )
    .unwrap()
}

#[test]
#[cfg_attr(
    test,
    expect(
        clippy::unwrap_used,
        reason = "a failed fixture operation is a test failure at the point of use"
    )
)]
fn checked_external_sources_survive_catalog_reordering_while_unbound_roots_refuse() {
    let before = external_workspace(false);
    let after = external_workspace(true);
    let authority = |workspace: &Workspace| {
        workspace
            .packages()
            .iter()
            .find(|package| package.name == "dependency")
            .unwrap()
            .manifest
            .authority()
    };
    assert_ne!(authority(&before), authority(&after));
    let before = analyze(&before);
    let after = analyze(&after);
    let record = Record::adopt(&before).unwrap();
    assert_eq!(
        in_run(&record, &after).compare(&after).unwrap(),
        Comparison::default()
    );
    assert_eq!(
        text(&record, Format::NTriples),
        text(&Record::adopt(&after).unwrap(), Format::NTriples)
    );

    let source = repeated(2);
    let data = MemoryTree::from([("Cargo.toml", MANIFEST), ("src/lib.rs", source.as_str())]);
    let first = MemoryTree::default();
    let dependencies: [&dyn raf_source::Tree; 1] = [&data];
    let sources = raf_source::SourceTrees::new(&first, &dependencies);
    let external = sources.authorities().nth(1).unwrap();
    let unbound = Workspace::load_from(
        &sources,
        &[sources.root(external).unwrap()],
        &LoadOptions::default(),
    )
    .unwrap();
    assert!(
        matches!(Record::adopt(&analyze(&unbound)), Err(cause) if crate::embedded::OutputFailure::failure(&cause).kind() == OutputFailureKind::Domain && cause.to_string().contains("load-local external authority"))
    );
    assert!(Record::adopt(&analyze(&Workspace::load(&data, &["."]).unwrap())).is_ok());
}

#[test]
#[cfg_attr(
    test,
    expect(
        clippy::panic,
        clippy::unwrap_used,
        reason = "a failed prerequisite or unexpected observation must fail this test at the point of use"
    )
)]
fn imported_allowances_refuse_unknown_policy_zero_counts_orphans_and_total_overflow() {
    let original = load(&repeated(4));
    let observed = analyze(&original);
    let meter = observed.analysis.meter();
    let record = Record::adopt(&observed).unwrap();
    assert!(
        record.entries.iter().count() >= 2,
        "different maximal repeated regions retain independent allowances"
    );
    let text = text(&record, Format::Turtle);
    let graph = Graph::from_text(&text, Format::Turtle).unwrap();
    for refusal in ["policy", "zero", "overflow", "orphan", "unknown"] {
        let mut builder = Builder::from_graph(&graph);
        for mut triple in graph.assertions() {
            let property = triple.predicate.as_iri().unwrap();
            let changed = match refusal {
                "policy" if property.ends_with("#matchingProfile") => {
                    Some(Term::simple_literal("unknown"))
                }
                "zero" if property.ends_with("#pairs") => Some(crate::report::shape::integer(0)),
                "overflow" if property.ends_with("#pairs") => {
                    Some(crate::report::shape::integer(usize::MAX as u128))
                }
                _ => None,
            };
            if let Some(value) = changed {
                assert!(builder.remove(triple.clone()).unwrap());
                triple.object = value;
                builder.insert(triple).unwrap();
            }
        }
        if matches!(refusal, "orphan" | "unknown") {
            builder
                .insert(raf_rdf::Triple {
                    subject: Term::iri(if refusal == "orphan" { "#unused" } else { "" }),
                    predicate: Term::iri("urn:unrecognized:allowance"),
                    object: Term::boolean(true),
                })
                .unwrap();
        }
        let changed = builder.finish().unwrap();
        Record::from_text(
            &changed.to_text(Format::Turtle).unwrap(),
            Format::Turtle,
            meter,
            &crate::embedded::derives::NONE,
            |outcome| {
                let Err(cause) = outcome else {
                    panic!("{refusal} must refuse")
                };
                assert!(cause.refusal().is_none(), "{cause}");
                if refusal == "overflow" {
                    assert_eq!(cause.debt_refusal(), Some(DebtRefusal::Overflow));
                } else {
                    assert_eq!(cause.kind(), OutputFailureKind::Domain, "{cause}");
                }
            },
        );
        Record::from_text(
            &text,
            Format::Turtle,
            meter,
            &crate::embedded::derives::NONE,
            |outcome| {
                assert!(outcome.is_ok());
            },
        );
    }
    refuse_nested_descriptors(&record.entries.iter().next().unwrap().0.left, meter);
    let report = crate::embedded::report::tests::graph(&analyze(&original))
        .to_text(Format::Turtle)
        .unwrap();
    Record::from_text(
        &report,
        Format::Turtle,
        meter,
        &crate::embedded::derives::NONE,
        |outcome| {
            let Err(cause) = outcome else {
                panic!("evidence cannot supply normative debt")
            };
            assert_eq!(cause.kind(), OutputFailureKind::Domain, "{cause}");
            assert!(cause.refusal().is_none(), "{cause}");
        },
    );
    Record::from_text(
        &" ".repeat(crate::MAX_DEBT_BYTES + 1),
        Format::Turtle,
        meter,
        &crate::embedded::derives::NONE,
        |outcome| {
            let Err(cause) = outcome else {
                panic!("oversized debt must refuse")
            };
            assert_eq!(cause.kind(), OutputFailureKind::Domain, "{cause}");
            assert!(cause.refusal().is_none(), "{cause}");
            assert!(cause.to_string().contains("byte limit"));
        },
    );
}

#[cfg_attr(
    test,
    expect(
        clippy::unwrap_used,
        reason = "a failed fixture operation is a test failure at the point of use"
    )
)]
fn refuse_nested_descriptors(descriptor: &str, meter: &Meter) {
    // Outer framing stays canonical while nested records become malformed.
    // Exercise the production descriptor boundary without a stale RDF name.
    let decode = |text: &str| {
        text.split('/')
            .skip(1)
            .map(|part| purrdf_lex::percent::decode(part).unwrap().into_owned())
            .collect::<Vec<_>>()
    };
    let mut accepted = Vec::new();
    for refusal in [
        "owner",
        "target",
        "source",
        "escaping",
        "empty-trait",
        "duplicate-trait",
        "repository",
        "git-query",
        "git-fragment",
        "registry-fragment",
    ] {
        let mut endpoint = decode(descriptor);
        let mut owner = decode(&endpoint[4]);
        let mut target = decode(&owner[0]);
        match refusal {
            "owner" => endpoint[4] = String::from("#owner-v1/"),
            "target" => {
                owner[0] = String::from("#target-v1/");
                endpoint[4] = crate::embedded::report::tests::key("owner-v1", &owner);
            }
            "source" => {
                target[0] = String::from("#source-v1/");
                owner[0] = crate::embedded::report::tests::key("target-v1", &target);
                endpoint[4] = crate::embedded::report::tests::key("owner-v1", &owner);
            }
            "escaping" => {
                let altered = owner[0].replace("%2F", "%2f");
                assert_ne!(altered, owner[0]);
                owner[0] = altered;
                endpoint[4] = crate::embedded::report::tests::key("owner-v1", &owner);
            }
            "empty-trait" | "duplicate-trait" => {
                owner[1] = String::from("trait-impl-method");
                owner[3] = crate::embedded::report::tests::key("present", &[String::from("S")]);
                owner[4] =
                    crate::embedded::report::tests::key("present", &[String::from("WrittenTrait")]);
                let mut candidates = vec![String::from("WrittenTrait")];
                if refusal == "duplicate-trait" {
                    candidates.extend([String::from("some::Trait"), String::from("some::Trait")]);
                }
                owner[5] = crate::embedded::report::tests::key("unresolved", &candidates);
                endpoint[4] = crate::embedded::report::tests::key("owner-v1", &owner);
                let mut valid = owner.clone();
                valid[5] = crate::embedded::report::tests::key(
                    "unresolved",
                    &[String::from("WrittenTrait"), String::from("some::Trait")],
                );
                let mut neighbor = endpoint.clone();
                neighbor[4] = crate::embedded::report::tests::key("owner-v1", &valid);
                assert!(
                    identity::validate_endpoint(
                        &crate::embedded::report::tests::key("endpoint-v1", &neighbor),
                        meter
                    )
                    .is_ok()
                );
            }
            "repository" | "git-query" | "git-fragment" | "registry-fragment" => {
                corrupt_repository_descriptor(
                    refusal,
                    &mut target,
                    &mut owner,
                    &mut endpoint,
                    meter,
                );
            }
            _ => unreachable!(),
        }
        let malformed = crate::embedded::report::tests::key("endpoint-v1", &endpoint);
        if identity::validate_endpoint(&malformed, meter).is_ok() {
            accepted.push(refusal);
        }
        assert!(identity::validate_endpoint(descriptor, meter).is_ok());
    }
    assert!(
        accepted.is_empty(),
        "malformed nested policy keys were accepted: {accepted:?}"
    );
}

fn corrupt_repository_descriptor(
    refusal: &str,
    target: &mut [String],
    owner: &mut [String],
    endpoint: &mut [String],
    meter: &Meter,
) {
    let git = refusal.starts_with("git-");
    let repository = match refusal {
        "repository" => "relative/source",
        "git-query" => "https://example.invalid/repo?branch=other",
        _ => "https://example.invalid/repo#fragment",
    };
    let mut source = vec![
        String::from("structural-observation"),
        target[2].clone(),
        String::from("1.0.0"),
        String::from(if git { "git" } else { "registry" }),
        repository.into(),
        String::from(if git { "default-branch" } else { "absent" }),
        String::new(),
        String::from("absent"),
        String::new(),
    ];
    target[0] = crate::embedded::report::tests::key("source-v1", &source);
    owner[0] = crate::embedded::report::tests::key("target-v1", target);
    endpoint[4] = crate::embedded::report::tests::key("owner-v1", owner);
    source[4] = String::from("https://example.invalid/repo");
    let mut valid = target.to_vec();
    valid[0] = crate::embedded::report::tests::key("source-v1", &source);
    let mut valid_owner = owner.to_vec();
    valid_owner[0] = crate::embedded::report::tests::key("target-v1", &valid);
    let mut neighbor = endpoint.to_vec();
    neighbor[4] = crate::embedded::report::tests::key("owner-v1", &valid_owner);
    assert!(
        identity::validate_endpoint(
            &crate::embedded::report::tests::key("endpoint-v1", &neighbor),
            meter
        )
        .is_ok()
    );
}

#[test]
#[cfg_attr(
    test,
    expect(
        clippy::unwrap_used,
        reason = "a failed fixture operation is a test failure at the point of use"
    )
)]
fn descriptors_and_debt_tables_share_exact_grants_and_release_failed_projection_storage() {
    #[cfg_attr(
        test,
        expect(
            clippy::unwrap_used,
            reason = "a failed fixture operation is a test failure at the point of use"
        )
    )]
    fn project<'m>(
        meter: &'m Meter,
        lexical: &[&str],
    ) -> Result<(Entries<'m>, Text<'m>), RefusalKind> {
        let descriptor =
            Text::new(meter, "#endpoint-v1/component%2Fowner").map_err(RefusalKind::from)?;
        let mut entries = Entries::new(meter);
        assert!(
            entries
                .insert([1; 32], &descriptor, &descriptor, 2)
                .map_err(|cause| fixture::resource(&cause))?
        );
        assert!(
            !entries
                .insert([1; 32], &descriptor, &descriptor, 9)
                .map_err(|cause| fixture::resource(&cause))?
        );
        assert_eq!(
            entries
                .get(&[1; 32], &descriptor, &descriptor)?
                .unwrap()
                .get(),
            2
        );
        // The retained table stays live while native render scratch and the
        // canonical output borrow the same original run's aggregate account.
        let text = render(meter, lexical, Format::NTriples)?;
        Ok((entries, text))
    }
    const LEXICAL: &[&str] = &["shared prefix a", "shared prefix z", "é\n\0\"\\"];
    let mut builder = Builder::new();
    for &lexical in LEXICAL {
        builder
            .insert(raf_rdf::Triple {
                subject: Term::iri(""),
                predicate: Term::iri("urn:predicate"),
                object: Term::simple_literal(lexical),
            })
            .unwrap();
    }
    let graph = builder.finish().unwrap();
    let probe = Meter::new(usize::MAX, usize::MAX);
    let (entries, text) = project(&probe, LEXICAL).unwrap();
    assert_eq!(&*text, graph.to_text(Format::NTriples).unwrap());
    drop((entries, text));
    let (work, peak) = probe.usage();
    let exact = Meter::new(work, peak);
    drop(project(&exact, LEXICAL).unwrap());
    assert_eq!(exact.usage(), (work, peak));
    let short_work = Meter::new(work - 1, peak);
    assert!(matches!(
        project(&short_work, LEXICAL),
        Err(RefusalKind::Work { .. })
    ));
    let short_storage = Meter::new(usize::MAX, peak - 1);
    assert!(matches!(
        project(&short_storage, LEXICAL),
        Err(RefusalKind::Memory { .. })
    ));
    // Failure destroyed every partial descriptor/table before releasing grants.
    // The same original account can subsequently retain its small valid neighbour.
    let neighbour = Text::new(&short_storage, "valid").unwrap();
    drop(neighbour);
    drop(Text::new(&short_storage, "valid").unwrap());
    for _ in 0..2 {
        drop(render(&short_storage, &["valid"], Format::NTriples).unwrap());
    }
    // A surviving output must consume its original account during another
    // render; calibrating only whole-operation peaks cannot prove that lifetime.
    for format in [Format::Turtle, Format::NTriples] {
        let output_probe = Meter::new(usize::MAX, usize::MAX);
        drop(render(&output_probe, LEXICAL, format).unwrap());
        let (_, output_peak) = output_probe.usage();
        assert!(output_peak > 0);
        let output_account = Meter::new(usize::MAX, output_peak);
        let held = render(&output_account, LEXICAL, format).unwrap();
        assert!(matches!(
            render(&output_account, LEXICAL, format),
            Err(RefusalKind::Memory { .. })
        ));
        drop(held);
        drop(render(&output_account, LEXICAL, format).unwrap());
    }
}

#[test]
#[cfg_attr(
    test,
    expect(
        clippy::unwrap_used,
        reason = "a failed fixture operation is a test failure at the point of use"
    )
)]
fn debt_requires_the_selected_run_and_import_restores_exact_comparison() {
    let workspace = load(&repeated(2));
    let first = analyze(&workspace);
    let second = analyze(&workspace);
    let record = Record::adopt(&first).unwrap();
    assert!(matches!(
        record.compare(&second),
        Err(Failure::AccountMismatch)
    ));
    assert!(matches!(
        record.rewrite_existing(&second),
        Err(Failure::AccountMismatch)
    ));
    let imported = in_run(&record, &second);
    assert_eq!(imported.compare(&second).unwrap(), Comparison::default());
}

/// Generic self types that differ only in a const-argument binding are different owners, so a
/// copy that moves from one to the other is growth. The unchanged neighbour is accepted.
#[test]
#[cfg_attr(
    test,
    expect(
        clippy::unwrap_used,
        reason = "a failed fixture operation is a test failure at the point of use"
    )
)]
fn const_argument_bindings_keep_generic_self_types_apart() {
    let make = |value: u32| {
        load(&format!(
            "#![no_implicit_prelude]\nstruct F<const N:usize>;\nfn other(input:i32) {{ {CORE} }} impl F<{{ match 1usize {{ _n @ 1 => {value}, _ => 0 }} }}> {{ fn helper(input:i32) {{ {CORE} }} }}"
        ))
    };
    let (before_workspace, moved_workspace, unchanged_workspace) = (make(7), make(8), make(7));
    let before = analyze(&before_workspace);
    let record = Record::adopt(&before).unwrap();
    let moved = analyze(&moved_workspace);
    assert!(matches!(
        in_run(&record, &moved).compare(&moved),
        Err(Failure::Growth { .. })
    ));
    let unchanged = analyze(&unchanged_workspace);
    assert_eq!(
        in_run(&record, &unchanged).compare(&unchanged).unwrap(),
        Comparison::default()
    );
}
