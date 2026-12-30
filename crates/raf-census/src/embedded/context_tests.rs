// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! Source text is controlled fixture data; no consumer program is executed.

use super::super::analysis::{Analysis, Function, Origin};
use super::super::workspace::collect;
use super::*;
use raf_source::MemoryTree;

const MANIFEST: &str = "[package]\nname = \"fixture\"\nversion = \"0.1.0\"\nedition = \"2024\"\n";

#[cfg_attr(
    test,
    expect(
        clippy::unwrap_used,
        reason = "a failed fixture operation is a test failure at the point of use"
    )
)]
fn in_file<'a, 'source>(
    analysis: &'a Analysis<'source>,
    path: &str,
) -> (&'a Function<'source>, Prelude) {
    let function = analysis
        .functions()
        .iter()
        .find(|function| function.origin.source().unwrap().0.path.as_str() == path)
        .unwrap();
    let Origin::Source { profile, .. } = &function.origin else {
        unreachable!("the function has a source")
    };
    (function, *profile)
}

fn collected(workspace: &Workspace) -> Result<Analysis<'_>, SourceFailure<'_>> {
    collect(workspace, 10_000_000, 1_000_000)
}

#[test]
#[cfg_attr(
    test,
    expect(
        clippy::unwrap_used,
        reason = "a failed prerequisite or unexpected observation must fail this test at the point of use"
    )
)]
fn actual_inline_outline_and_literal_path_ancestors_preserve_disabled_prelude_bindings() {
    for (root, child_path, disabled) in [
        (
            "#![no_implicit_prelude]\nmod inline { pub mod child; }",
            "src/inline/child.rs",
            true,
        ),
        (
            "mod inline { #![no_implicit_prelude]\npub mod child; }",
            "src/inline/child.rs",
            true,
        ),
        (
            "#![no_implicit_prelude]\nmod r#type { pub mod child; }",
            "src/type/child.rs",
            true,
        ),
        (
            "#[no_implicit_prelude]\n#[path = \"other.rs\"] mod child;",
            "src/other.rs",
            true,
        ),
        (
            "fn f() { #[path = \"block.rs\"] mod child; } fn sibling() {}",
            "src/block.rs",
            false,
        ),
        (
            "const _: () = { #[no_implicit_prelude] #[path = \"block.rs\"] mod child; };",
            "src/block.rs",
            true,
        ),
        (
            "#![no_implicit_prelude]\nstatic X: () = { #[path = \"block.rs\"] mod child; };",
            "src/block.rs",
            true,
        ),
        (
            "mod values { pub const None: i32 = 0; }\nuse values::*;\nmod child;",
            "src/child.rs",
            false,
        ),
    ] {
        let child = "fn helper(input: i32) { let None = input; sink(None); }";
        let tree = MemoryTree::from([
            ("Cargo.toml", MANIFEST),
            ("src/lib.rs", root),
            (child_path, child),
        ]);
        let workspace = Workspace::load(&tree, &["."]).unwrap();
        let analysis = collected(&workspace).unwrap();
        let (function, profile) = in_file(&analysis, child_path);
        assert_eq!(profile.flags(), (disabled, false));
        assert_eq!(profile.edition(), 2024);
        if root.starts_with("fn f()") {
            // The declaration does not remove its containing function or its sibling.
            assert_eq!(analysis.functions().len(), 3);
            assert!(
                analysis
                    .functions()
                    .iter()
                    .all(|f| f.facts.unproved.is_empty())
            );
        }
        if child_path == "src/other.rs" {
            let (work, bytes) = analysis.meter().usage();
            assert!(collect(&workspace, work, bytes).is_ok());
            assert!(matches!(
                collect(&workspace, work - 1, bytes),
                Err(SourceFailure::Located {
                    cause: Failure {
                        cause: Refusal::Work { .. },
                        ..
                    },
                    ..
                })
            ));
            assert!(matches!(
                collect(&workspace, work, bytes - 1),
                Err(SourceFailure::Located {
                    cause: Failure {
                        cause: Refusal::Memory { .. },
                        ..
                    },
                    ..
                })
            ));
        }
        let local = child.find("None =").unwrap();
        assert_eq!(
            function
                .facts
                .annotations
                .iter()
                .any(|annotation| annotation.span.start == local),
            disabled
        );
    }
}

/// INVARIANT: a function in the value of a constant has the prelude flags of the innermost
/// module that holds the constant.
#[test]
#[expect(
    clippy::unwrap_used,
    reason = "fixture loading and collection must succeed"
)]
fn a_function_in_a_constant_has_the_prelude_flags_of_the_module_of_the_constant() {
    const VALUE: &str = "const _: () = { mod q { fn m() {} } };";
    for (root, disabled) in [
        (VALUE.to_owned(), false),
        (format!("mod z {{ #![no_implicit_prelude] {VALUE} }}"), true),
        (
            format!("mod z {{ mod y {{ #![no_implicit_prelude] {VALUE} }} }}"),
            true,
        ),
        (
            format!("mod z {{ mod y {{ #![no_implicit_prelude] }} {VALUE} }}"),
            false,
        ),
        (
            format!("mod z {{ #![no_implicit_prelude] }} {VALUE}"),
            false,
        ),
    ] {
        let tree = MemoryTree::from([("Cargo.toml", MANIFEST), ("src/lib.rs", root.as_str())]);
        let workspace = Workspace::load(&tree, &["."]).unwrap();
        let analysis = collected(&workspace).unwrap();
        let (function, profile) = in_file(&analysis, "src/lib.rs");
        assert_eq!(profile.flags(), (disabled, false), "{root}");
        assert_eq!(function.facts.unproved.len(), 1, "{root}");
    }
}

/// A module file inherits the textual macros of its parents, so a definition
/// there can bind a name in the child that the standard macro would not.
#[test]
#[expect(clippy::unwrap_used, reason = "the fixtures must load and collect")]
fn a_textual_macro_of_a_parent_file_shadows_the_standard_macro_in_its_module_files() {
    const SHADOW: &str = "macro_rules! assert { ($x:ident) => { let $x = 1; } }";
    const OTHER: &str = "macro_rules! other { ($x:ident) => { let $x = 1; } }";
    for (root, sibling, proved) in [
        ("mod a;".to_owned(), "", true),
        (format!("{OTHER} mod a;"), "", true),
        (format!("{SHADOW} mod a;"), "", false),
        ("#[macro_use] mod m; mod a;".to_owned(), SHADOW, false),
        ("mod m; mod a;".to_owned(), SHADOW, true),
    ] {
        let tree = MemoryTree::from([
            ("Cargo.toml", MANIFEST),
            ("src/lib.rs", root.as_str()),
            ("src/m.rs", sibling),
            ("src/a.rs", "mod b; fn helper(x: u8) { assert!(x); x }"),
            ("src/a/b.rs", "fn helper(x: u8) { assert!(x); x }"),
        ]);
        let workspace = Workspace::load(&tree, &["."]).unwrap();
        let analysis = collected(&workspace).unwrap();
        for file in ["src/a.rs", "src/a/b.rs"] {
            let (function, _) = in_file(&analysis, file);
            assert_eq!(
                function.facts.unproved.is_empty(),
                proved,
                "{file} below {root} beside {sibling}"
            );
        }
    }
}

/// The textual macros of a block reach the file of a module that the block declares, and the
/// walk does not enter the names of a block. No call of a standard macro in that file, or in
/// a file below it, is proved.
#[test]
#[expect(clippy::unwrap_used, reason = "the fixtures must load and collect")]
fn a_file_declared_in_a_block_never_proves_a_standard_macro() {
    const SHADOW: &str = "macro_rules! assert { ($x:ident) => { let $x = 1; } }";
    const CHILD: &str = "#[path = \"a.rs\"] mod a;";
    const CALL: &str = "assert!(x);";
    for (root, call, proved) in [
        (CHILD.to_owned(), CALL, true),
        (format!("fn f() {{ {SHADOW} {CHILD} }}"), CALL, false),
        (
            format!("fn f() {{ {SHADOW} mod m {{ {CHILD} }} }}"),
            CALL,
            false,
        ),
        (format!("fn f() {{ {CHILD} }}"), CALL, false),
        (format!("fn f() {{ {SHADOW} {CHILD} }}"), "", true),
        (
            format!("fn f() {{ macro_rules! own {{ () => {{ 1 }} }} {CHILD} }}"),
            "own!();",
            false,
        ),
    ] {
        let text = format!("#[path = \"b.rs\"] mod b; fn helper(x: u8) {{ {call} x }}");
        let below = format!("fn helper(x: u8) {{ {call} x }}");
        let files = if root.contains("mod m") {
            ["src/m/a.rs", "src/m/b.rs"]
        } else {
            ["src/a.rs", "src/b.rs"]
        };
        let tree = MemoryTree::from([
            ("Cargo.toml", MANIFEST),
            ("src/lib.rs", root.as_str()),
            (files[0], text.as_str()),
            (files[1], below.as_str()),
        ]);
        let workspace = Workspace::load(&tree, &["."]).unwrap();
        let analysis = collected(&workspace).unwrap();
        for file in files {
            let (function, _) = in_file(&analysis, file);
            assert_eq!(
                function.facts.unproved.is_empty(),
                proved,
                "{file} below {root} with {call:?}"
            );
        }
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
fn shared_source_reaches_require_independent_agreement_instead_of_pooling_disabled_flags() {
    const CLOSED: &str = "#[no_implicit_prelude]";
    // A textual macro of one path leaves the call open on both. It does
    // not invalidate the common edition or the rest of the report.
    let tree = MemoryTree::from([
        ("Cargo.toml", MANIFEST),
        ("src/lib.rs", "mod shared;"),
        (
            "src/main.rs",
            "macro_rules! assert { ($x:ident) => { let $x = 1; } } mod shared; fn main() {}",
        ),
        ("src/shared.rs", "fn helper(x: u8) { assert!(x); x }"),
    ]);
    let workspace = Workspace::load(&tree, &["."]).unwrap();
    let analysis = collected(&workspace).unwrap();
    let (function, profile) = in_file(&analysis, "src/shared.rs");
    assert_eq!(profile.flags(), (false, false));
    assert_eq!(function.facts.unproved.len(), 1);

    for (first_flag, second_flag, own_flag, admitted) in [
        (CLOSED, "", "", false),
        ("", CLOSED, "", false),
        (CLOSED, CLOSED, "", true),
        // A file that disables its own prelude has one policy on every path.
        (CLOSED, "", "#![no_implicit_prelude]", true),
        ("", CLOSED, "#![no_implicit_prelude]", true),
    ] {
        let root = format!(
            "{first_flag}\n#[path = \"shared.rs\"] mod first;\n{second_flag}\n#[path = \"shared.rs\"] mod second;"
        );
        let shared = format!("{own_flag}\nfn helper() {{}}");
        let tree = MemoryTree::from([
            ("Cargo.toml", MANIFEST),
            ("src/lib.rs", root.as_str()),
            ("src/shared.rs", shared.as_str()),
        ]);
        let workspace = Workspace::load(&tree, &["."]).unwrap();
        let result = collected(&workspace);
        if admitted {
            let analysis = result.unwrap();
            assert_eq!(in_file(&analysis, "src/shared.rs").1.flags(), (true, false));
        } else {
            assert!(matches!(
                result,
                Err(SourceFailure::Located {
                    cause: Failure {
                        cause: Refusal::Unsupported(_),
                        ..
                    },
                    ..
                })
            ));
        }
    }
    let tree = MemoryTree::from([
        ("Cargo.toml", MANIFEST),
        (
            "src/lib.rs",
            "#![no_std]\n#[path = \"shared.rs\"] mod shared;",
        ),
        (
            "src/main.rs",
            "#[path = \"shared.rs\"] mod shared; fn main() {}",
        ),
        ("src/shared.rs", "fn helper() {}"),
    ]);
    let workspace = Workspace::load(&tree, &["."]).unwrap();
    assert!(matches!(
        collected(&workspace),
        Err(SourceFailure::Located {
            cause: Failure {
                cause: Refusal::Unsupported(_),
                ..
            },
            ..
        })
    ));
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
fn ancestor_expansion_conditionals_and_custom_preludes_refuse_beside_inert_documentation() {
    for (root, admitted) in [
        ("//! Crate documentation.\nmod child;", true),
        ("#![no_std]\nmod child;", true),
        // The macro can declare names in its own module only.
        ("#![no_implicit_prelude]\nmake_items!(); mod child;", true),
        ("#[unknown] struct Host; mod child;", true),
        ("#[derive(Unknown)] struct Host; mod child;", true),
        // An attribute on the module itself can replace it.
        ("#[unknown] mod child;", false),
        ("#[cfg_attr(test, unknown)] mod child;", false),
        (
            "fn f() { #[unknown] #[path = \"child.rs\"] mod child; }",
            false,
        ),
        ("#[cfg_attr(any(), unknown)] struct Host; mod child;", true),
        ("#![no_core]\nmod child;", false),
        ("#![path = \"other.rs\"]\nmod child;", false),
        ("#[macro_use] extern crate other; mod child;", false),
        ("#[prelude_import] use core::prelude::*; mod child;", false),
    ] {
        let tree = MemoryTree::from([
            ("Cargo.toml", MANIFEST),
            ("src/lib.rs", root),
            ("src/child.rs", "fn helper() {}"),
        ]);
        let workspace = Workspace::load(&tree, &["."]).unwrap();
        let result = collected(&workspace);
        if admitted {
            let analysis = result.unwrap();
            let (_, profile) = in_file(&analysis, "src/child.rs");
            assert_eq!(
                profile.flags(),
                (
                    root.starts_with("#![no_implicit_prelude]"),
                    root.starts_with("#![no_std]")
                )
            );
        } else {
            match result {
                Err(SourceFailure::Located {
                    file,
                    cause:
                        Failure {
                            cause: Refusal::Unsupported(_),
                            ..
                        },
                }) => assert_eq!(file.as_str(), "src/lib.rs"),
                _ => panic!("expected located ancestor refusal for {root}"),
            }
        }
    }
    // A conditional path still has no admitted selection inside a block.
    let tree = MemoryTree::from([
        ("Cargo.toml", MANIFEST),
        (
            "src/lib.rs",
            "fn f() { #[cfg_attr(test, path = \"child.rs\")] mod child; }",
        ),
        ("src/child.rs", "fn helper() {}"),
    ]);
    let workspace = Workspace::load(&tree, &["."]).unwrap();
    assert!(matches!(
        collected(&workspace),
        Err(SourceFailure::Located {
            cause: Failure {
                cause: Refusal::Unsupported(
                    "a module file named by a conditional path has no admitted selection"
                ),
                ..
            },
            ..
        })
    ));
    for (root, child_path, child) in [
        ("#[no_std] mod child;", "src/child.rs", "fn helper() {}"),
        ("mod child;", "src/child.rs", "#![no_std]\nfn helper() {}"),
        (
            "mod inline { #![no_std]\npub mod child; }",
            "src/inline/child.rs",
            "fn helper() {}",
        ),
    ] {
        let tree = MemoryTree::from([
            ("Cargo.toml", MANIFEST),
            ("src/lib.rs", root),
            (child_path, child),
        ]);
        let workspace = Workspace::load(&tree, &["."]).unwrap();
        assert!(matches!(
            collected(&workspace),
            Err(SourceFailure::Located {
                cause: Failure {
                    cause: Refusal::Unsupported(
                        "no_std is admitted only as an inner crate-root attribute"
                    ),
                    ..
                },
                ..
            })
        ));
    }
}

/// INVARIANT: a crate-root attribute is judged on the selected module paths of its file, and
/// a file that its own configuration removes has no other attribute to judge.
#[test]
#[expect(
    clippy::unwrap_used,
    reason = "a failed fixture operation is a test failure at the point of use"
)]
fn root_attributes_are_judged_only_on_selected_module_paths_of_present_files() {
    const ROOT: &str = "#![no_std]\nfn helper() {}";
    const UNUSED: &str = "#[cfg(any())] #[path = \"lib.rs\"] mod unused; fn main() {}";
    const USED: &str = "#[path = \"lib.rs\"] mod used; fn main() {}";
    const OTHER_PRELUDE: &str =
        "#![no_implicit_prelude]\n#[path = \"lib.rs\"] mod used; fn main() {}";
    for (library, binary, admitted) in [
        (ROOT, UNUSED, true),
        (ROOT, USED, false),
        ("#![feature(try_blocks)]\nfn helper() {}", UNUSED, true),
        ("#![feature(try_blocks)]\nfn helper() {}", USED, false),
        ("fn helper() {}", USED, true),
        ("#![cfg(any())]\n#![no_core]", "fn main() {}", true),
        ("#![cfg(any())]\n#![feature(other)]", "fn main() {}", true),
        ("#![cfg(all())]\n#![no_core]", "fn main() {}", false),
        ("#![cfg(any())]\nfn helper() {}", OTHER_PRELUDE, true),
        ("#![cfg(all())]\nfn helper() {}", OTHER_PRELUDE, false),
    ] {
        let tree = MemoryTree::from([
            ("Cargo.toml", MANIFEST),
            ("src/lib.rs", library),
            ("src/main.rs", binary),
        ]);
        let workspace = Workspace::load(&tree, &["."]).unwrap();
        let result = collected(&workspace);
        assert_eq!(result.is_ok(), admitted, "{library} {binary}");
        if library == ROOT && admitted {
            let analysis = result.unwrap();
            assert_eq!(in_file(&analysis, "src/lib.rs").1.flags(), (false, true));
        }
    }
}

/// INVARIANT: a file is parsed once however many modules it declares and however deep they
/// nest, and the functions keep the path order of their files.
#[test]
#[cfg_attr(
    test,
    expect(
        clippy::unwrap_used,
        reason = "a failed fixture operation is a test failure at the point of use"
    )
)]
fn a_parent_file_is_read_once_for_all_its_descendants_and_functions_keep_the_file_order() {
    // The parse of the parent text dominates every other charge of a small child.
    let ballast = "x".repeat(50_000);
    let work = |children: usize| {
        let declarations = (0..children).fold(String::new(), |text, child| {
            text + &format!("mod child{child};\n")
        });
        let root = format!("{declarations}//{ballast}\nfn root() {{}}\n");
        let files = (0..children)
            .map(|child| (format!("src/child{child}.rs"), "fn helper() {}"))
            .collect::<Vec<_>>();
        let tree = MemoryTree::from_iter(
            [("Cargo.toml", MANIFEST), ("src/lib.rs", root.as_str())]
                .into_iter()
                .chain(files.iter().map(|(path, text)| (path.as_str(), *text))),
        );
        let workspace = Workspace::load(&tree, &["."]).unwrap();
        let analysis = collect(&workspace, 100_000_000, 100_000_000).unwrap();
        assert_eq!(analysis.functions().len(), children + 1);
        analysis.meter().usage().0
    };
    let [alone, one, two] = [0, 1, 2].map(work);
    assert!(two - one < alone / 4, "{alone} {one} {two}");

    let tree = MemoryTree::from([
        ("Cargo.toml", MANIFEST),
        ("src/lib.rs", "mod outer; fn root() {}"),
        ("src/outer.rs", "mod inner; fn first() {} fn second() {}"),
        ("src/outer/inner.rs", "fn deepest() {}"),
    ]);
    let workspace = Workspace::load(&tree, &["."]).unwrap();
    let analysis = collected(&workspace).unwrap();
    let names = analysis
        .functions()
        .iter()
        .map(|function| function.origin.source().unwrap().1[0].name.as_str())
        .collect::<Vec<_>>();
    assert_eq!(names, ["root", "first", "second", "deepest"]);
}

/// INVARIANT: files that declare each other through different targets are collected, because
/// every module path is finite, and all their paths must still agree on the prelude policy.
#[test]
#[cfg_attr(
    test,
    expect(
        clippy::unwrap_used,
        reason = "a failed fixture operation is a test failure at the point of use"
    )
)]
fn files_that_declare_each_other_through_two_targets_are_collected_when_their_paths_agree() {
    let manifest = format!(
        "{MANIFEST}\n[[bin]]\nname = \"foo\"\npath = \"src/foo.rs\"\n\n[[bin]]\nname = \"bar\"\npath = \"src/bar.rs\"\n"
    );
    for (flag, admitted) in [("", true), ("#[no_implicit_prelude] ", false)] {
        // `foo` declares `bar`, which declares `src/bar/foo.rs`; `bar` declares `foo`, which
        // declares `src/foo/bar.rs`.
        let foo = format!("{flag}mod bar; fn main() {{}}");
        let tree = MemoryTree::from([
            ("Cargo.toml", manifest.as_str()),
            ("src/foo.rs", foo.as_str()),
            ("src/bar.rs", "mod foo; fn main() {}"),
            ("src/bar/foo.rs", "fn first() {}"),
            ("src/foo/bar.rs", "fn second() {}"),
        ]);
        let workspace = Workspace::load(&tree, &["."]).unwrap();
        let result = collected(&workspace);
        if admitted {
            assert_eq!(result.unwrap().functions().len(), 4);
        } else {
            assert!(matches!(
                result,
                Err(SourceFailure::Located {
                    cause: Failure {
                        cause: Refusal::Unsupported(
                            "source reaches disagree on their effective prelude policy"
                        ),
                        ..
                    },
                    ..
                })
            ));
        }
    }
}

/// INVARIANT: the configuration decides each module path on its own. A file is collected
/// when one path selects it, a path that is left out decides nothing about its policy, and
/// a file without a selected path is recorded whole, with everything below it.
#[test]
#[expect(
    clippy::unwrap_used,
    clippy::string_slice,
    reason = "fixture loading and collection must succeed"
)]
fn each_module_path_is_selected_or_left_out_on_its_own() {
    let root = "#[cfg(unix)] #[path = \"unix.rs\"] mod imp;
#[cfg(not(unix))] #[path = \"other.rs\"] mod imp;
#[cfg(any())] #[no_implicit_prelude] #[path = \"shared.rs\"] mod first;
#[path = \"shared.rs\"] mod second;
#[cfg(any())] mod gone { mod inner; }
mod closed;
fn f() { #[cfg(any())] #[path = \"removed.rs\"] mod removed; }";
    let tree = MemoryTree::from([
        ("Cargo.toml", MANIFEST),
        ("src/lib.rs", root),
        ("src/unix.rs", "fn unix() {}"),
        ("src/other.rs", "mod below; fn other() {}"),
        ("src/below.rs", "fn below() {}"),
        ("src/shared.rs", "fn shared() {}"),
        ("src/gone/inner.rs", "fn inner() {}"),
        (
            "src/closed.rs",
            "#![cfg(not(test))]\nmod under; fn closed() {}",
        ),
        ("src/closed/under.rs", "fn under() {}"),
        ("src/removed.rs", "fn removed() {}"),
    ]);
    let workspace = Workspace::load(&tree, &["."]).unwrap();
    let analysis = collected(&workspace).unwrap();
    let files = analysis
        .functions()
        .iter()
        .map(|function| function.origin.source().unwrap().0.path.as_str())
        .collect::<Vec<_>>();
    assert_eq!(files, ["src/lib.rs", "src/shared.rs", "src/unix.rs"]);
    assert_eq!(in_file(&analysis, "src/lib.rs").0.facts.unproved, []);
    assert_eq!(
        in_file(&analysis, "src/shared.rs").1.flags(),
        (false, false)
    );
    let left_out = analysis
        .left_out
        .iter()
        .map(|removed| {
            let text = removed.file.text.as_str();
            let whole = removed.span.start == 0 && removed.span.end == text.len();
            (
                removed.file.path.as_str(),
                if whole {
                    "whole"
                } else {
                    &text[removed.span.start..removed.span.end]
                },
            )
        })
        .collect::<Vec<_>>();
    assert_eq!(
        left_out,
        [
            ("src/below.rs", "whole"),
            ("src/closed.rs", "whole"),
            ("src/closed/under.rs", "whole"),
            ("src/gone/inner.rs", "whole"),
            (
                "src/lib.rs",
                "#[cfg(not(unix))] #[path = \"other.rs\"] mod imp;"
            ),
            (
                "src/lib.rs",
                "#[cfg(any())] #[no_implicit_prelude] #[path = \"shared.rs\"] mod first;"
            ),
            ("src/lib.rs", "#[cfg(any())] mod gone { mod inner; }"),
            ("src/other.rs", "whole"),
            ("src/removed.rs", "whole"),
        ]
    );
}

/// Whether the functions of a declared file are compared.
#[derive(Debug, Clone, Copy, PartialEq)]
enum File {
    Compared,
    Unproved,
    LeftOut,
}

/// Each root declares a file where `Q` stands. That file and the file below it have the expected
/// decision.
#[expect(clippy::unwrap_used, reason = "fixture loading must succeed")]
fn declared_files_are_decided(cases: &[(&str, File)]) {
    use File::{Compared, LeftOut, Unproved};
    const DECLARED: &str = "#[path = \"child.rs\"] mod child;";
    for &(root, expected) in cases {
        // A block in a named module of the declaring block reads another directory.
        let path = if root.contains("mod m {") {
            "src/m/child.rs"
        } else {
            "src/child.rs"
        };
        let text = root.replace('Q', DECLARED);
        let tree = MemoryTree::from([
            ("Cargo.toml", MANIFEST),
            ("src/lib.rs", text.as_str()),
            (path, "#[path = \"below.rs\"] mod below; fn helper() {}"),
            (
                if path == "src/child.rs" {
                    "src/below.rs"
                } else {
                    "src/m/below.rs"
                },
                "fn below() {}",
            ),
        ]);
        let workspace = Workspace::load(&tree, &["."]).unwrap();
        let analysis =
            collected(&workspace).unwrap_or_else(|_| unreachable!("the report refuses {root}"));
        // A file below the declared file has the same decision.
        for name in ["child.rs", "below.rs"] {
            let found = analysis
                .functions()
                .iter()
                .find(|f| f.origin.source().unwrap().0.path.as_str().ends_with(name));
            let actual = match found {
                None => LeftOut,
                Some(function) if function.facts.unproved.is_empty() => Compared,
                Some(_) => Unproved,
            };
            assert_eq!(actual, expected, "{name} {root}");
        }
    }
}

/// INVARIANT: the code around a declaration in a block decides about the file as it decides
/// about a body in the same place. A file is compared only when all of that code is compiled
/// as written, and code beside the declaration decides nothing about it.
#[test]
fn the_code_around_a_declaration_in_a_block_decides_whether_its_file_is_compared() {
    use File::{Compared, LeftOut, Unproved};
    declared_files_are_decided(&[
        // The parser keeps the attribute of a statement on its leftmost operand.
        ("fn f() { #[cfg(any())] x = { Q 1 }; }", LeftOut),
        ("fn f() { #[cfg(any())] x += { Q 1 }; }", LeftOut),
        ("fn f() { #[cfg(any())] x + { Q 1 }; }", LeftOut),
        ("fn f() { #[cfg(any())] ({ Q 1 }) as u8; }", LeftOut),
        ("fn f() { #[cfg(any())] let x = { Q 1 }; }", LeftOut),
        ("fn f() { #[cfg(all())] x = { Q 1 }; }", Compared),
        ("fn f() { x = { Q 1 }; #[cfg(any())] y = 1; }", Compared),
        (
            "fn f() { match x { #[cfg(any())] _ => { Q } _ => {} } }",
            LeftOut,
        ),
        ("#[unknown] fn f() { Q }", Unproved),
        ("fn f(#[unknown] x: u8) { Q }", Unproved),
        ("fn f<#[unknown] T>() { Q }", Unproved),
        ("fn f(#[cfg(any())] x: u8) { Q }", Compared),
        ("fn f() { #[unknown] { Q } }", Unproved),
        ("fn f() { #[unknown] x = { Q 1 }; }", Unproved),
        ("fn f() { #[unknown] fn g() { Q } }", Unproved),
        ("fn f() { #[unknown] #[cfg(any())] { Q } }", LeftOut),
        ("#[unknown] const X: () = { Q };", Unproved),
        ("struct S; #[unknown] impl S { fn f() { Q } }", Unproved),
        ("struct S; impl S { #[unknown] fn f() { Q } }", Unproved),
        ("struct S; impl S { fn f() { Q } }", Compared),
        ("trait T { #[unknown] fn f() { Q } }", Unproved),
        ("trait T { fn f() { Q } }", Compared),
        ("#[test] fn f() { Q }", Compared),
        ("use other::test; #[test] fn f() { Q }", Unproved),
        // A condition that cannot be decided counts only around the declaration.
        ("fn f() { #[cfg(version(\"1.90\"))] { Q } }", Unproved),
        (
            "fn f() { #[cfg(version(\"1.90\"))] x = 1; { Q } }",
            Compared,
        ),
        ("fn f() { #[unknown] mod n {} Q }", Compared),
        ("trait T { type A: B<{ Q 0 }>; }", Compared),
        ("trait T { #[cfg(any())] type A: B<{ Q 0 }>; }", LeftOut),
        ("struct S; impl B<{ Q 0 }> for S {}", Compared),
        // The value of an attribute declares no module.
        (
            "fn f() { #[cfg(any())] #[x = { mod other; 1 }] { } Q }",
            Compared,
        ),
    ]);
}

/// A block item, a module inside a block and a block inside a type or a pattern have the same
/// rule. Names are not looked up in a block, so an attribute that needs one is not proved.
#[test]
fn blocks_in_items_types_and_patterns_decide_the_file_that_they_declare() {
    use File::{Compared, LeftOut, Unproved};
    declared_files_are_decided(&[
        // A match guard and an array length hold blocks too.
        (
            "fn f() { match 1 { 1 if { Q true } => {} _ => {} } }",
            Compared,
        ),
        ("fn f() { let _x: [u8; { Q 1 }]; }", Compared),
        (
            "fn f() { match 1 { #[cfg(any())] 1 if { Q true } => {} _ => {} } }",
            LeftOut,
        ),
        ("fn f() { #[cfg(any())] let _x: [u8; { Q 1 }]; }", LeftOut),
        ("const X: [u8; { Q 1 }] = [0];", Compared),
        ("fn f() { mod m { #[test] fn g() { Q } } }", Unproved),
        ("fn f() { mod m { #[inline] fn g() { Q } } }", Compared),
        (
            "pub mod m {} fn f() { mod m { use other as rustfmt; #[rustfmt::skip] fn g() { Q } } }",
            Unproved,
        ),
        ("#[rustfmt::skip] fn f() { Q }", Compared),
        ("fn f() { #[rustfmt::skip] fn g() { Q } }", Unproved),
        ("fn f() { #[inline] fn g() { Q } }", Compared),
        // The attributes of a module in a block have the same rule as those of its other items.
        ("#[rustfmt::skip] Q", Compared),
        ("fn f() { #[rustfmt::skip] Q }", Unproved),
        (
            "fn f() { use other as rustfmt; #[rustfmt::skip] Q }",
            Unproved,
        ),
        ("fn f() { #[rustfmt::skip] mod m { Q } }", Unproved),
        ("fn f() { #[rustfmt::skip] #[cfg(any())] Q }", LeftOut),
        ("fn f() { #[allow(dead_code)] #[macro_use] Q }", Compared),
    ]);
}

/// Each root has the attribute of a parameter or of a pattern field where `@` stands, and a
/// declaration inside that position where `Q` stands.
const ATTRIBUTED: [&str; 8] = [
    "fn f(@ _x: [u8; { Q 1 }]) {}",
    "struct S; impl S { fn f(@ self: P<{ Q 1 }>) {} }",
    "trait T { fn f(@ _x: [u8; { Q 1 }]); }",
    "fn f() { fn g(@ _x: [u8; { Q 1 }]) {} }",
    "fn f() { let _c = |@ _x: [u8; { Q 1 }]| (); }",
    "fn f() { let _c: fn(@ [u8; { Q 1 }]) = g; }",
    "fn f() { match s { S { @ a: <[u8; { Q 1 }] as T>::C, b: _ } => {} } }",
    "unsafe extern \"C\" fn f(@ S { a: <[u8; { Q 1 }] as T>::C }: ...) {}",
];

/// INVARIANT: the attribute of a parameter, of an argument of a function pointer type or of a
/// field of a struct pattern decides about a file declared inside that position, and the
/// condition of the position beside it does not.
#[test]
fn an_attributed_parameter_or_pattern_field_decides_the_file_declared_inside_it() {
    use File::{Compared, LeftOut, Unproved};
    for position in ATTRIBUTED {
        for (attribute, expected) in [
            ("", Compared),
            ("#[cfg(all())]", Compared),
            ("#[cfg(any())]", LeftOut),
            ("#[unknown]", Unproved),
            ("#[unknown] #[cfg(any())]", LeftOut),
            ("#[cfg(version(\"1.90\"))]", Unproved),
        ] {
            declared_files_are_decided(&[(&position.replace('@', attribute), expected)]);
        }
    }
    declared_files_are_decided(&[
        ("fn f(#[cfg(any())] _y: u8, _x: [u8; { Q 1 }]) {}", Compared),
        (
            "fn f() { let _c = |#[cfg(any())] _y: u8, _x: [u8; { Q 1 }]| (); }",
            Compared,
        ),
        (
            "fn f() { let _c: fn(#[cfg(any())] u8, [u8; { Q 1 }]) = g; }",
            Compared,
        ),
        (
            "fn f() { match s { S { #[cfg(any())] b: _, a: <[u8; { Q 1 }] as T>::C } => {} } }",
            Compared,
        ),
        (
            "fn f() { match s { S { a: <[u8; { Q 1 }] as T>::C, #[cfg(any())] .. } => {} } }",
            Unproved,
        ),
        // The source index follows no declaration in a bound.
        ("fn f() where [u8; { Q 1 }]: Copy {}", LeftOut),
    ]);
}

/// INVARIANT: a conditional path of a module in a parameter or a pattern field refuses as it
/// does in a body, and a position that the configuration removes selects no path.
#[test]
#[expect(clippy::unwrap_used, reason = "fixture loading must succeed")]
fn a_conditional_path_in_a_parameter_or_pattern_field_refuses_only_when_it_is_present() {
    const REFUSED: &str = "a module file named by a conditional path has no admitted selection";
    for position in ATTRIBUTED {
        for (attribute, refused) in [("#[cfg(all())]", true), ("#[cfg(any())]", false)] {
            let root = position
                .replace('@', attribute)
                .replace('Q', "#[cfg_attr(test, path = \"child.rs\")] mod child;");
            let tree = MemoryTree::from([
                ("Cargo.toml", MANIFEST),
                ("src/lib.rs", root.as_str()),
                ("src/child.rs", "fn helper() {}"),
            ]);
            let workspace = Workspace::load(&tree, &["."]).unwrap();
            match collected(&workspace) {
                Ok(_) => assert!(!refused, "{root}"),
                Err(SourceFailure::Located { cause, .. }) => {
                    assert!(refused, "{root}");
                    assert_eq!(cause.cause, Refusal::Unsupported(REFUSED), "{root}");
                }
                Err(_) => unreachable!("the refusal has a place: {root}"),
            }
        }
    }
}

/// INVARIANT: an undecidable predicate on an associated type of an impl in a block refuses the
/// report as it does on an associated constant, and a decided predicate beside it is read.
#[test]
fn an_undecidable_predicate_on_an_associated_type_in_a_block_refuses_the_report() {
    // The impl member and the trait member are read by different visitors.
    for template in [
        "fn f() { trait U {} struct S; impl U for S { @ type C = [u8; { mod child; 1 }]; } }",
        "fn f() { trait U { @ type C = [u8; { mod child; 1 }]; } }",
    ] {
        for (attribute, refused) in [
            ("#[cfg(version(\"1.90\"))]", true),
            ("#[cfg(all())]", false),
        ] {
            let root = template.replace('@', attribute);
            let tree = MemoryTree::from([
                ("Cargo.toml", MANIFEST),
                ("src/lib.rs", root.as_str()),
                ("src/child.rs", "fn helper() {}"),
            ]);
            let refusal = match Workspace::load(&tree, &["."]) {
                Ok(workspace) => collected(&workspace).is_err(),
                Err(_) => true,
            };
            assert_eq!(refusal, refused, "{root}");
        }
    }
}

/// INVARIANT: a file on several module paths of one target gives each file below it the
/// decision of the nearest path, even when a shorter one that is left out also leads there.
#[test]
#[expect(
    clippy::unwrap_used,
    reason = "fixture loading and collection must succeed"
)]
fn a_file_below_a_shared_file_has_the_decision_of_its_nearest_module_path() {
    let tree = MemoryTree::from([
        ("Cargo.toml", MANIFEST),
        (
            "src/lib.rs",
            "#[cfg(any())] #[path = \"x.rs\"] mod a; #[path = \"w.rs\"] mod a;",
        ),
        ("src/w.rs", "#[path = \"x.rs\"] mod b;"),
        ("src/x.rs", "#[path = \"y.rs\"] mod c; fn x() {}"),
        ("src/y.rs", "fn y() {}"),
    ]);
    let workspace = Workspace::load(&tree, &["."]).unwrap();
    let analysis = collected(&workspace).unwrap();
    let files = analysis
        .functions()
        .iter()
        .map(|function| function.origin.source().unwrap().0.path.as_str())
        .collect::<Vec<_>>();
    assert_eq!(files, ["src/x.rs", "src/y.rs"]);
}

/// Two declarations can give one file the same module path. The files below it are there when
/// either declaration is selected, whichever comes first, and are left out when neither is.
#[test]
#[expect(
    clippy::unwrap_used,
    reason = "fixture loading and collection must succeed"
)]
fn a_file_below_two_declarations_of_one_path_is_there_when_either_is_selected() {
    const OUT: &str = "#[cfg(any())] #[path = \"x.rs\"] mod a;";
    const IN: &str = "#[path = \"x.rs\"] mod a;";
    for (root, expected) in [
        ([OUT, IN], &["src/x.rs", "src/y.rs"][..]),
        ([IN, OUT], &["src/x.rs", "src/y.rs"]),
        ([OUT, OUT], &[]),
    ] {
        let tree = MemoryTree::from([
            ("Cargo.toml", MANIFEST),
            ("src/lib.rs", root.concat().as_str()),
            ("src/x.rs", "#[path = \"y.rs\"] mod c; fn x() {}"),
            ("src/y.rs", "fn y() {}"),
        ]);
        let workspace = Workspace::load(&tree, &["."]).unwrap();
        let analysis = collected(&workspace).unwrap();
        let files = analysis
            .functions()
            .iter()
            .map(|function| function.origin.source().unwrap().0.path.as_str())
            .collect::<Vec<_>>();
        assert_eq!(files, expected, "{root:?}");
    }
}

/// A file declared inside an inline module of a shared file takes its decision from the reach that
/// declares it, not from the longest module path that leads to the shared file. The longer path
/// here is left out, and the file below the selected path is still compared.
#[test]
#[expect(
    clippy::unwrap_used,
    reason = "fixture loading and collection must succeed"
)]
fn a_file_declared_in_an_inline_module_follows_the_reach_that_declares_it() {
    let tree = MemoryTree::from([
        ("Cargo.toml", MANIFEST),
        (
            "src/lib.rs",
            "#[path = \"x.rs\"] pub mod a; #[cfg(any())] #[path = \"w.rs\"] pub mod a;",
        ),
        ("src/w.rs", "#[path = \"x.rs\"] pub mod b;"),
        ("src/x.rs", "pub mod b { pub mod c; } pub fn x() {}"),
        ("src/b/c.rs", "pub fn y() {}"),
    ]);
    let workspace = Workspace::load(&tree, &["."]).unwrap();
    let analysis = collected(&workspace).unwrap();
    let files = analysis
        .functions()
        .iter()
        .map(|function| function.origin.source().unwrap().0.path.as_str())
        .collect::<Vec<_>>();
    assert_eq!(files, ["src/b/c.rs", "src/x.rs"]);
}
