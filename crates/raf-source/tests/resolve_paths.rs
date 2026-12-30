// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! What `resolve` accepts as a canonical path, and what it answers for a path
//! whose lookups read a glob that names nothing.

use raf_source::{
    ImportedValue, MacroScope, MemoryTree, Namespace, RelPath, ResolveError, Workspace,
};

mod support;

use support::orders::{Read, ambiguous_between, in_every_order, read_as, resolved_as};

fn lib(text: &str) -> Workspace {
    lib_in("2021", text)
}

#[expect(
    clippy::panic,
    reason = "the assertion reports the unexpected outcome and terminates the test"
)]
fn lib_in(edition: &str, text: &str) -> Workspace {
    let manifest = format!(
        "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nedition = \"{edition}\"\n\
         [dependencies]\nserde = \"1\"\n"
    );
    let tree: MemoryTree = [("Cargo.toml", manifest.as_str()), ("src/lib.rs", text)]
        .into_iter()
        .collect();
    Workspace::load(&tree, &["."]).unwrap_or_else(|e| panic!("{e}"))
}

/// The answer in each name space, then in all of them.
fn answers(ws: &Workspace, path: &str) -> Vec<Result<String, ResolveError>> {
    let mut all: Vec<_> = Namespace::ALL
        .iter()
        .map(|ns| ws.resolve_in(path, *ns).map(|found| found.path))
        .collect();
    all.push(ws.resolve(path).map(|found| found.path));
    all
}

fn everywhere(answer: &ResolveError) -> Vec<Result<String, ResolveError>> {
    vec![Err(answer.clone()); 4]
}

#[expect(
    clippy::panic,
    reason = "the assertion reports the unexpected outcome and terminates the test"
)]
fn path_of(ws: &Workspace, path: &str) -> String {
    ws.resolve(path)
        .unwrap_or_else(|e| panic!("{path}: {e}"))
        .path
}

fn glob_error(path: &str, glob: &str, module: &str) -> ResolveError {
    ResolveError::UnresolvedGlob {
        path: path.to_owned(),
        glob: glob.to_owned(),
        module: module.to_owned(),
    }
}

#[test]
fn a_path_keyword_in_any_position_is_invalid_beside_the_canonical_path() {
    let ws = lib("pub mod a { pub fn x() {} pub struct S; }\npub fn x() {}\n");
    for bad in [
        "demo::crate::a::x",
        "demo::super::x",
        "demo::self::a::x",
        "demo::a::self",
        "demo::a::Self",
        "demo::a::S::Self",
        "demo::r#crate::a::x",
        "demo::r#super::x",
        "crate::a::x",
        "self::x",
        "super::x",
        "Self",
    ] {
        assert_eq!(
            ws.resolve(bad),
            Err(ResolveError::Invalid(bad.to_owned())),
            "{bad}"
        );
        for ns in Namespace::ALL {
            assert_eq!(
                ws.resolve_in(bad, ns),
                Err(ResolveError::Invalid(bad.to_owned())),
                "{bad} in {ns:?}"
            );
        }
    }
    assert_eq!(path_of(&ws, "demo::a::x"), "demo::a::x");
    assert_eq!(path_of(&ws, "demo::x"), "demo::x");
    assert_eq!(path_of(&ws, "demo::a::S"), "demo::a::S");
    // A name that only contains a keyword is a name.
    let ws = lib("pub mod crates { pub fn selfish() {} }\npub struct Selves;\n");
    assert_eq!(
        path_of(&ws, "demo::crates::selfish"),
        "demo::crates::selfish"
    );
    assert_eq!(path_of(&ws, "demo::Selves"), "demo::Selves");
}

#[test]
fn a_glob_of_a_missing_local_module_loads_and_fails_each_lookup_that_reads_it() {
    let ws = lib(concat!(
        "pub mod a {\n",
        "    pub use self::missing::*;\n",
        "    pub struct Here;\n",
        "    pub mod inner { pub fn deep() {} }\n",
        "}\n",
        "pub mod b { pub use crate::a::*; }\n",
        "pub mod c { pub use crate::a::gone::*; }\n",
        "pub mod d { pub use super::a::inner::nothing::*; pub fn f() {} }\n",
        "pub use self::a::gone as alias;\n",
        "pub struct Sibling;\n",
    ));
    // Each lookup that reads a glob whose path names nothing fails with the
    // glob, its module and the path asked for.
    for (path, glob, module) in [
        ("demo::a::gone", "self::missing", "demo::a"),
        ("demo::a::gone::deeper", "self::missing", "demo::a"),
        ("demo::b::gone", "self::missing", "demo::a"),
        ("demo::c::x", "crate::a::gone", "demo::c"),
        ("demo::d::x", "super::a::inner::nothing", "demo::d"),
        ("demo::alias", "self::missing", "demo::a"),
    ] {
        assert_eq!(
            ws.resolve(path),
            Err(glob_error(path, glob, module)),
            "{path}"
        );
    }
    // A name the module binds itself does not read its globs.
    assert_eq!(path_of(&ws, "demo::a::Here"), "demo::a::Here");
    assert_eq!(path_of(&ws, "demo::a::inner::deep"), "demo::a::inner::deep");
    assert_eq!(
        ws.resolve_in("demo::d::f", Namespace::Value)
            .map(|found| found.path),
        Ok("demo::d::f".to_owned())
    );
    // A sibling path that reads none of them resolves.
    assert_eq!(path_of(&ws, "demo::Sibling"), "demo::Sibling");
    assert_eq!(path_of(&ws, "demo::b"), "demo::b");
    // A name space whose lookup reads the glob fails, though another has the
    // name: the glob could bring in a type `f`.
    assert_eq!(
        ws.resolve("demo::d::f"),
        Err(glob_error(
            "demo::d::f",
            "super::a::inner::nothing",
            "demo::d"
        ))
    );
}

#[test]
fn a_glob_the_index_cannot_look_into_leaves_a_lookup_not_found() {
    let ws = lib(concat!(
        "pub mod a { pub use std::io::*; pub struct Here; }\n",
        "pub mod b { pub use serde::*; }\n",
        "pub mod d { pub use std::collections::*; }\n",
        "pub mod e { pub use crate::d::hash_map::*; }\n",
        "pub mod f { pub use serde::de; }\n",
        "pub mod g { pub use crate::f::de::*; }\n",
        "pub mod h { pub use crate::e::*; pub use crate::g::*; }\n",
        "pub mod k { pub use ::unknown::m::*; }\n",
    ));
    for path in [
        "demo::a::gone",
        "demo::b::gone",
        "demo::e::x",
        "demo::g::x",
        "demo::h::x",
        "demo::k::x",
    ] {
        assert_eq!(
            ws.resolve(path),
            Err(ResolveError::NotFound(path.to_owned())),
            "{path}"
        );
    }
    assert_eq!(path_of(&ws, "demo::a::Here"), "demo::a::Here");
}

#[test]
fn globs_of_dependencies_in_one_module_leave_a_missing_name_not_found() {
    let not_found = |path: &str| everywhere(&ResolveError::NotFound(path.to_owned()));
    // Each glob's first segment is a crate that only the other glob could
    // also bring in: neither waits on the other.
    for (edition, text) in [
        (
            "2021",
            "pub mod a { pub use ::*; pub struct Here; }\n\
             pub mod b { pub use crate::a::*; }\n",
        ),
        (
            "2021",
            "pub mod a { pub use std::io::*; pub use serde::*; pub struct Here; }\n\
             pub mod b { pub use crate::a::*; }\n",
        ),
        (
            "2021",
            "pub mod a { pub use std::io::*; pub use std::fmt::*; pub struct Here; }\n\
             pub mod b { pub use crate::a::*; }\n",
        ),
        (
            "2021",
            "pub mod a { pub use serde::*; pub use tokio::*; pub struct Here; }\n\
             pub mod b { pub use crate::a::*; }\n",
        ),
        (
            "2015",
            "pub mod a { pub use std::io::*; pub use std::fmt::*; pub struct Here; }\n\
             pub mod b { pub use a::*; }\n",
        ),
    ] {
        let ws = lib_in(edition, text);
        for path in ["demo::a::gone", "demo::b::gone"] {
            assert_eq!(
                answers(&ws, path),
                not_found(path),
                "{edition} {text}: {path}"
            );
        }
        for path in ["demo::a::Here", "demo::b::Here"] {
            assert_eq!(
                answers(&ws, path),
                [
                    Ok("demo::a::Here".to_owned()),
                    Ok("demo::a::Here".to_owned()),
                    Err(ResolveError::NotFound(path.to_owned())),
                    Ok("demo::a::Here".to_owned()),
                ],
                "{edition} {text}: {path}"
            );
        }
    }
    // The same at the crate root, in both editions.
    for edition in ["2015", "2021"] {
        let ws = lib_in(
            edition,
            "pub use std::io::*;\npub use std::fmt::*;\npub struct Top {}\n",
        );
        assert_eq!(
            answers(&ws, "demo::gone"),
            not_found("demo::gone"),
            "{edition}"
        );
        assert_eq!(path_of(&ws, "demo::Top"), "demo::Top", "{edition}");
    }
    // A glob of a dependency could bring in the module a glob beside it
    // names, so that glob is not known to name nothing; a glob of a local
    // module that does not have the name is.
    let ws = lib(concat!(
        "pub mod a { pub use std::io::*; pub use self::missing::*; }\n",
        "pub mod b { pub use std::io::*; pub use crate::other::missing::*; }\n",
        "pub mod other { pub struct There; }\n",
    ));
    assert_eq!(answers(&ws, "demo::a::gone"), not_found("demo::a::gone"));
    assert_eq!(
        answers(&ws, "demo::b::gone"),
        everywhere(&glob_error(
            "demo::b::gone",
            "crate::other::missing",
            "demo::b"
        ))
    );
    assert_eq!(path_of(&ws, "demo::other::There"), "demo::other::There");
}

#[test]
fn a_cycle_of_globs_stays_cyclic_beside_globs_that_resolve() {
    let ws = lib(concat!(
        "pub mod a { pub use crate::b::x::*; }\n",
        "pub mod b { pub use crate::a::*; }\n",
        "pub mod c { pub use crate::d::*; pub struct C; }\n",
        "pub mod d { pub use crate::c::*; }\n",
    ));
    for path in ["demo::a::gone", "demo::b::gone"] {
        assert_eq!(
            answers(&ws, path),
            everywhere(&ResolveError::Cyclic(path.to_owned())),
            "{path}"
        );
    }
    assert_eq!(path_of(&ws, "demo::d::C"), "demo::c::C");
    assert_eq!(
        answers(&ws, "demo::c::gone"),
        everywhere(&ResolveError::NotFound("demo::c::gone".to_owned()))
    );
}

#[test]
fn a_cycle_is_reported_before_a_glob_that_names_nothing() {
    // `gone` is bound by a cycle of imports in `c`, which the glob of `c`
    // reads, beside a glob of a missing module: the cycle decides.
    let ws = lib(concat!(
        "pub mod a { pub use self::missing::*; pub use crate::c::*; }\n",
        "pub mod c { pub use crate::d::gone; }\n",
        "pub mod d { pub use crate::c::gone; }\n",
    ));
    for path in ["demo::a::gone", "demo::c::gone"] {
        assert_eq!(
            answers(&ws, path),
            everywhere(&ResolveError::Cyclic(path.to_owned())),
            "{path}"
        );
    }
    // Two globs that bring in different items under one name are ambiguous
    // beside a glob of a missing module.
    let ws = lib(concat!(
        "pub mod a { pub use self::missing::*; pub use crate::c::*; pub use crate::d::*; }\n",
        "pub mod c { pub struct X {} }\n",
        "pub mod d { pub struct X {} }\n",
    ));
    assert!(
        matches!(
            ws.resolve_in("demo::a::X", Namespace::Type),
            Err(ResolveError::Ambiguous(ref ids)) if ids.len() == 2
        ),
        "{:?}",
        ws.resolve_in("demo::a::X", Namespace::Type)
    );
}

#[test]
fn a_name_found_through_a_glob_beside_a_glob_that_names_nothing_fails() {
    let ws = lib(concat!(
        "pub mod a { pub use self::missing::*; pub use crate::c::*; }\n",
        "pub mod c { pub struct C; pub mod inner { pub fn z() {} } }\n",
        "pub mod e { pub use self::m::missing::*; pub mod m {} }\n",
        "pub use crate::missing::*;\n",
        "pub struct Top {}\n",
    ));
    for (path, glob, module) in [
        ("demo::a::C", "self::missing", "demo::a"),
        ("demo::a::inner::z", "self::missing", "demo::a"),
        ("demo::e::gone", "self::m::missing", "demo::e"),
        ("demo::gone", "crate::missing", "demo"),
    ] {
        assert_eq!(
            answers(&ws, path),
            everywhere(&glob_error(path, glob, module)),
            "{path}"
        );
    }
    assert_eq!(path_of(&ws, "demo::c::C"), "demo::c::C");
    assert_eq!(path_of(&ws, "demo::c::inner::z"), "demo::c::inner::z");
    assert_eq!(
        ws.resolve_in("demo::Top", Namespace::Type)
            .map(|found| found.path),
        Ok("demo::Top".to_owned())
    );
}

/// The path the answer names, or the error.
fn from(ws: &Workspace, module: &str, path: &str) -> Result<String, ResolveError> {
    ws.resolve_from(module, path).map(|found| found.path)
}

#[test]
fn a_use_path_counts_only_what_the_reading_module_can_access() {
    let ws = lib(
        "mod a { pub fn open() {} fn closed() {} mod inner { pub fn deep() {} } }\n\
                  mod b { pub(crate) fn sibling() {} }\n",
    );
    // The neighbour that reads: the module itself, a child of it, and a
    // public item from a sibling.
    assert_eq!(
        from(&ws, "demo::a", "self::closed"),
        Ok("demo::a::closed".to_owned())
    );
    assert_eq!(
        from(&ws, "demo::a::inner", "super::closed"),
        Ok("demo::a::closed".to_owned())
    );
    assert_eq!(
        from(&ws, "demo::b", "crate::a::open"),
        Ok("demo::a::open".to_owned())
    );
    assert_eq!(
        from(&ws, "demo::a", "crate::b::sibling"),
        Ok("demo::b::sibling".to_owned())
    );
    // The refusals: a private item of a module read from outside it, and a
    // module that is private to the one that declares it.
    assert_eq!(
        from(&ws, "demo::b", "crate::a::closed"),
        Err(ResolveError::NotFound("crate::a::closed".to_owned()))
    );
    assert_eq!(
        from(&ws, "demo::b", "crate::a::inner::deep"),
        Err(ResolveError::NotFound("crate::a::inner::deep".to_owned()))
    );
}

#[test]
#[expect(
    clippy::expect_used,
    reason = "fixture prerequisites and required observations carry their assertion messages"
)]
fn a_use_path_is_read_in_one_name_space_or_in_each_in_turn() {
    let ws = lib("mod a { pub struct Both {} pub fn Both() {} pub fn only() {} }\nmod b {}\n");
    assert_eq!(
        ws.resolve_from_in("demo::b", "crate::a::Both", Namespace::Type)
            .map(|found| found.sites.len()),
        Ok(1)
    );
    let value = ws
        .resolve_from_in("demo::b", "crate::a::Both", Namespace::Value)
        .expect("the function");
    let ty = ws
        .resolve_from_in("demo::b", "crate::a::Both", Namespace::Type)
        .expect("the struct");
    assert_ne!(value.sites, ty.sites);
    assert_eq!(
        from(&ws, "demo::b", "crate::a::only"),
        Ok("demo::a::only".to_owned())
    );
}

#[test]
fn a_module_that_is_not_in_the_workspace_and_a_text_that_is_no_path_are_refused() {
    let ws = lib("mod a { pub fn go() {} }\n");
    assert_eq!(
        ws.resolve_from("demo::gone", "crate::a::go"),
        Err(ResolveError::UnknownModule("demo::gone".to_owned()))
    );
    assert_eq!(
        ws.resolve_from("demo::a", "crate::a::"),
        Err(ResolveError::Invalid("crate::a::".to_owned()))
    );
    assert_eq!(
        ws.resolve_from("demo::a", "super::super::go"),
        Err(ResolveError::Invalid("super::super::go".to_owned()))
    );
    // The neighbour: the same module reads a real path.
    assert_eq!(
        from(&ws, "demo::a", "self::go"),
        Ok("demo::a::go".to_owned())
    );
}

const TYPE: Namespace = Namespace::Type;
const VALUE: Namespace = Namespace::Value;

/// What each reader makes of its path, in every order of the declarations.
fn reads_in_every_order(
    others: &[&str],
    modules: &[(&str, &[&str])],
    reads: &[Read],
) -> (Vec<String>, usize) {
    in_every_order(lib, others, modules, |ws| {
        reads
            .iter()
            .map(|(module, path, ns)| read_as(ws, module, path, *ns))
            .collect()
    })
}

#[test]
fn a_path_that_starts_with_a_name_two_globs_bring_in_as_different_modules_is_ambiguous_in_every_order()
 {
    // `m` globs `p` publicly and `q` privately, and both hold a module `s`.
    // rustc refuses a path that starts with `s` (E0659, or E0432 and E0433
    // where the private glob is out of the reader's reach), also for a name
    // only one of the two modules has, in the type and the value name space,
    // in a `use` and in code, in every order and in both editions. The
    // readers are `m` itself, its child `k` that globs it, and the module `r`
    // that globs `m`.
    let reads: &[Read] = &[
        ("demo::m", "s::A", TYPE),
        ("demo::m", "s::A", VALUE),
        ("demo::m", "s::B", TYPE),
        ("demo::m::k", "s::A", TYPE),
        ("demo::m::k", "s::B", TYPE),
        ("demo::r", "s::A", TYPE),
        ("demo::r", "s::A", VALUE),
        ("demo::r", "s::B", TYPE),
        // The same names through `self` and `super` and with the full path
        // were refused before.
        ("demo::m", "self::s::A", TYPE),
        ("demo::m::k", "super::s::A", TYPE),
        ("demo::r", "crate::m::s::A", TYPE),
    ];
    let (found, loads) = reads_in_every_order(
        &[
            "pub mod p { pub mod s { pub struct A; } }",
            "pub mod q { pub mod s { pub struct B; } }",
            "pub mod r { use crate::m::*; }",
        ],
        &[(
            "pub mod m",
            &[
                "pub use crate::p::*;",
                "use crate::q::*;",
                "pub mod k { use super::*; }",
            ],
        )],
        reads,
    );
    assert_eq!(
        found,
        vec![ambiguous_between("demo::p::s", "demo::q::s"); reads.len()]
    );
    assert_eq!(loads, 144);
}

#[test]
fn a_path_that_starts_with_a_name_two_globs_bring_in_as_one_module_still_resolves_in_every_order() {
    // The neighbour: `b` re-exports the module `s` of `p`, so the two globs
    // of `m` bring in one module, and rustc accepts the paths that start
    // with it (in `m`, in its child and in the reader that globs it). So it
    // does for a module with the one glob and for a module of its own.
    let reads: &[Read] = &[
        ("demo::m", "s::A", TYPE),
        ("demo::m", "s::A", VALUE),
        ("demo::m::k", "s::A", TYPE),
        ("demo::r", "s::A", TYPE),
        ("demo::n", "s::A", TYPE),
        ("demo::n", "own::A", TYPE),
        ("demo::m", "s::B", TYPE),
    ];
    let (found, loads) = reads_in_every_order(
        &[
            "pub mod p { pub mod s { pub struct A; } }",
            "pub mod b { pub use crate::p::s; }",
            "pub mod r { use crate::m::*; }",
            "pub mod n { use crate::p::*; pub mod own { pub struct A; } use own::A as _a; }",
        ],
        &[(
            "pub mod m",
            &[
                "pub use crate::p::*;",
                "use crate::b::*;",
                "pub mod k { use super::*; }",
            ],
        )],
        reads,
    );
    assert_eq!(
        found,
        [
            "demo::p::s::A",
            "demo::p::s::A",
            "demo::p::s::A",
            "demo::p::s::A",
            "demo::p::s::A",
            "demo::n::own::A",
            "not found",
        ]
    );
    assert_eq!(loads, 720);
}

#[test]
fn an_import_that_starts_with_a_name_two_globs_bring_in_as_different_modules_is_refused_in_every_order()
 {
    // `r` imports `s::A` and `s::B` where `s` is ambiguous in `r`, and rustc
    // refuses both imports (E0659, or E0432 where it cannot tell): nothing
    // binds `X` or `Y`. `t` imports through a name that stands for one
    // module, and its imports bind.
    let paths = ["demo::r::X", "demo::r::Y", "demo::t::X"];
    let (found, loads) = in_every_order(
        lib,
        &[
            "pub mod p { pub mod s { pub struct A; } }",
            "pub mod q { pub mod s { pub struct B; } }",
            "pub mod t { use crate::p::*; pub use s::A as X; }",
        ],
        &[
            ("pub mod m", &["pub use crate::p::*;", "use crate::q::*;"]),
            (
                "pub mod r",
                &[
                    "use crate::m::*;",
                    "pub use s::A as X;",
                    "pub use s::B as Y;",
                ],
            ),
        ],
        |ws| paths.iter().map(|path| resolved_as(ws, path)).collect(),
    );
    let both = ambiguous_between("demo::p::s", "demo::q::s");
    assert_eq!(found, [both.clone(), both, "demo::p::s::A".to_owned()]);
    assert_eq!(loads, 120 * 2 * 6);
}

#[expect(
    clippy::panic,
    reason = "the assertion reports the unexpected outcome and terminates the test"
)]
fn two_libraries_sharing_a_crate_name() -> Workspace {
    let tree: MemoryTree = [
        (
            "Cargo.toml",
            "[workspace]\nmembers = [\"one\", \"two\", \"three\"]\n",
        ),
        (
            "one/Cargo.toml",
            "[package]\nname = \"p-one\"\nedition = \"2021\"\n\n[lib]\nname = \"shared\"\n",
        ),
        (
            "one/src/lib.rs",
            "pub mod m { pub struct X; pub fn only_one() {} }\n",
        ),
        (
            "two/Cargo.toml",
            "[package]\nname = \"p-two\"\nedition = \"2021\"\n\n[lib]\nname = \"shared\"\n",
        ),
        (
            "two/src/lib.rs",
            "pub mod m { pub struct X; pub fn y() {} }\n",
        ),
        (
            "three/Cargo.toml",
            "[package]\nname = \"p-three\"\nedition = \"2021\"\n\n[lib]\nname = \"alone\"\n",
        ),
        (
            "three/src/lib.rs",
            "pub mod m { pub fn go() {} pub struct X; }\npub mod n {}\n",
        ),
    ]
    .into_iter()
    .collect();
    Workspace::load(&tree, &["."]).unwrap_or_else(|e| panic!("{e}"))
}

#[test]
#[expect(
    clippy::expect_used,
    clippy::panic,
    reason = "a failed prerequisite or unexpected observation must fail this test at the point of use"
)]
fn a_module_of_a_crate_name_two_libraries_share_is_ambiguous_to_a_reader_as_to_a_resolve() {
    let ws = two_libraries_sharing_a_crate_name();
    let roots = |error: ResolveError| match error {
        ResolveError::Ambiguous(ids) => ids
            .iter()
            .map(|id| ws.item(*id).expect("item").file.to_string())
            .collect::<Vec<_>>(),
        other => panic!("{other:?}"),
    };
    let expected = ["one/src/lib.rs", "two/src/lib.rs"];
    // The canonical path, and the reads from a module of either crate, a
    // name that only one of them has included, answer with both crates.
    for path in ["shared::m::X", "shared::m::only_one", "shared::m::y"] {
        assert_eq!(roots(ws.resolve(path).expect_err(path)), expected, "{path}");
    }
    for (module, path) in [
        ("shared::m", "self::X"),
        ("shared::m", "self::only_one"),
        ("shared::m", "self::y"),
        ("shared::m", "crate::m::X"),
        ("shared", "self::m::X"),
        ("shared::gone", "self::X"),
    ] {
        assert_eq!(
            roots(ws.resolve_from(module, path).expect_err(path)),
            expected,
            "{module} {path}"
        );
        for ns in Namespace::ALL {
            assert_eq!(
                ws.resolve_from_in(module, path, ns),
                ws.resolve_from(module, path),
                "{module} {path} {ns:?}"
            );
        }
    }
    // The neighbours: a module of a crate no other library shares reads as
    // before, and a module that no crate has is unknown.
    assert_eq!(
        from(&ws, "alone::m", "self::go"),
        Ok("alone::m::go".to_owned())
    );
    assert_eq!(
        from(&ws, "alone::n", "crate::m::X"),
        Ok("alone::m::X".to_owned())
    );
    assert_eq!(
        ws.resolve_from("nothing::m", "self::X"),
        Err(ResolveError::UnknownModule("nothing::m".to_owned()))
    );
    assert_eq!(
        ws.resolve_from("alone::gone", "self::X"),
        Err(ResolveError::UnknownModule("alone::gone".to_owned()))
    );
    // The package names which crate is meant for a canonical path.
    assert_eq!(
        ws.resolve_in_package("p-two", "shared::m::y")
            .map(|found| found.path),
        Ok("shared::m::y".to_owned())
    );
}

#[test]
fn definitions_and_imports_of_one_name_under_cfg_are_alternatives_at_any_segment_of_a_path() {
    // A module, or an import of one, that exists twice under `cfg` is not an
    // ambiguity between globs: a path goes through every alternative, at the
    // start and in the middle, as a canonical path and as a `use` path.
    let ws = lib(concat!(
        "pub mod a {\n",
        "    #[cfg(unix)] pub mod sys { pub fn common() {} }\n",
        "    #[cfg(windows)] pub mod sys { pub fn common() {} pub fn extra() {} }\n",
        "}\n",
        "#[cfg(unix)] pub mod b { pub fn f() {} }\n",
        "#[cfg(windows)] pub mod b { pub fn f() {} }\n",
        "mod u { pub fn only_u() {} }\n",
        "mod w { pub fn only_w() {} }\n",
        "mod c {\n",
        "    #[cfg(unix)] use crate::u as sys;\n",
        "    #[cfg(windows)] use crate::w as sys;\n",
        "}\n",
    ));
    for (path, expected) in [
        ("demo::a::sys::common", 2),
        ("demo::a::sys::extra", 1),
        ("demo::b::f", 2),
    ] {
        assert_eq!(
            ws.resolve(path).map(|found| found.sites.len()),
            Ok(expected),
            "{path}"
        );
    }
    for (module, path, expected) in [
        ("demo::a", "sys::common", 2),
        ("demo", "a::sys::common", 2),
        ("demo", "crate::a::sys::extra", 1),
        ("demo", "b::f", 2),
        ("demo", "crate::b::f", 2),
        ("demo::c", "sys::only_u", 1),
        ("demo::c", "sys::only_w", 1),
    ] {
        assert_eq!(
            ws.resolve_from(module, path).map(|found| found.sites.len()),
            Ok(expected),
            "{module} {path}"
        );
    }
}

#[test]
fn the_cfg_alternatives_of_one_module_a_glob_brings_in_are_one_candidate_in_every_order() {
    // Two versions of the module `sys` under mutually exclusive `cfg`: the
    // index keeps both, as one symbol whose contents merge, and a glob
    // brings in both. rustc has only the active one, and accepts every one
    // of these paths in both editions and in every order of the declarations.
    // They are no ambiguity, at the first segment of a path (a `use` of
    // `sys::Fd` and the import it settles) and at a later one.
    let reads: &[Read] = &[
        ("demo::tests", "sys::Fd", TYPE),
        ("demo::tests", "sys::Fd", VALUE),
        ("demo::tests", "self::sys::Fd", TYPE),
        ("demo::tests", "crate::sys::Fd", TYPE),
        ("demo::b::deep", "sys::Fd", TYPE),
        ("demo::tests", "crate::b::sys::Fd", TYPE),
        ("demo::tests", "b::sys::Fd", TYPE),
    ];
    let (found, loads) = in_every_order(
        lib,
        &[
            "#[cfg(unix)] pub mod sys { pub struct Fd; }",
            "#[cfg(not(unix))] pub mod sys { pub struct Fd; }",
            "pub mod a { #[cfg(unix)] pub mod sys { pub struct Fd; } #[cfg(not(unix))] pub mod sys { pub struct Fd; } }",
        ],
        &[
            (
                "pub mod tests",
                &[
                    "use super::*;",
                    "use sys::Fd as Mine;",
                    "use b::sys::Fd as Far;",
                ],
            ),
            (
                "pub mod b",
                &["pub use crate::a::*;", "pub mod deep { use super::*; }"],
            ),
        ],
        |ws| {
            let mut all: Vec<String> = reads
                .iter()
                .map(|(module, path, ns)| read_as(ws, module, path, *ns))
                .collect();
            all.extend(
                ["demo::tests::Mine", "demo::tests::Far"]
                    .iter()
                    .map(|path| resolved_as(ws, path)),
            );
            all
        },
    );
    assert_eq!(
        found,
        [
            "demo::sys::Fd",
            "demo::sys::Fd",
            "demo::sys::Fd",
            "demo::sys::Fd",
            "demo::a::sys::Fd",
            "demo::a::sys::Fd",
            "demo::a::sys::Fd",
            "demo::sys::Fd",
            "demo::a::sys::Fd",
        ]
    );
    // 5 top-level blocks in every order, and the declarations of the two
    // modules in every order.
    assert_eq!(loads, 120 * 6 * 2);
}

#[test]
fn two_different_modules_of_one_name_stay_ambiguous_beside_the_cfg_alternatives_of_one() {
    // `p` has two `cfg` versions of `sys` and `q` has another module `sys`:
    // a glob of both brings in two modules, and rustc refuses the path
    // (E0659) at the first segment and at a later one.
    let reads: &[Read] = &[
        ("demo::m", "sys::Fd", TYPE),
        ("demo::m", "crate::m::sys::Fd", TYPE),
        ("demo::m", "self::sys::Fd", TYPE),
    ];
    let (found, loads) = reads_in_every_order(
        &[
            "pub mod p { #[cfg(unix)] pub mod sys { pub struct Fd; } #[cfg(not(unix))] pub mod sys { pub struct Fd; } }",
            "pub mod q { pub mod sys { pub struct Fd; } }",
        ],
        &[(
            "pub mod m",
            &["pub use crate::p::*;", "pub use crate::q::*;"],
        )],
        reads,
    );
    let both = "ambiguous [\"demo::p::sys\", \"demo::p::sys\", \"demo::q::sys\"]";
    assert_eq!(found, vec![both; reads.len()]);
    assert_eq!(loads, 6 * 2);
}

/// INVARIANT: a path starts at a crate of the toolchain only when nothing that the module can
/// see stands for its first name, whatever condition is on it.
#[test]
#[expect(
    clippy::unwrap_used,
    reason = "fixture loading must succeed and the crate must have one target"
)]
fn a_name_is_unclaimed_only_when_no_visible_item_import_or_crate_has_it() {
    for (edition, dependencies, root, unclaimed) in [
        ("2024", "", "mod m {}", true),
        ("2024", "", "extern crate core; mod m {}", true),
        ("2024", "", "mod m { use core::{self}; }", true),
        ("2024", "", "mod m { fn core() {} }", true),
        ("2024", "", "mod m { mod core {} }", false),
        ("2024", "", "mod m { #[cfg(windows)] mod core {} }", false),
        ("2024", "", "mod m { use a::core; }", false),
        ("2024", "", "mod m { use a::b as core; }", false),
        // The root of the crate is not in scope below it, apart from its extern crates.
        ("2024", "", "mod core {} mod m {}", true),
        ("2024", "", "extern crate a as core; mod m {}", false),
        // An import path of edition 2015 starts at the root, where a glob can bring in the name.
        ("2015", "", "mod core {} mod m {}", false),
        ("2015", "", "use a::*; mod m {}", false),
        ("2018", "", "use a::*; mod m {}", true),
        (
            "2024",
            "core = { package = \"a\", version = \"1\" }",
            "mod m {}",
            false,
        ),
        // The library of a loaded package can have another name than the dependency shows.
        ("2024", "a = { path = \"a\" }", "mod m {}", false),
        (
            "2024",
            "a = { path = \"b\", package = \"b\" }",
            "mod m {}",
            true,
        ),
    ] {
        let manifest = format!(
            "[package]\nname = \"x\"\nversion = \"0.1.0\"\nedition = \"{edition}\"\n[dependencies]\n{dependencies}\n[workspace]\n"
        );
        let tree = MemoryTree::from([
            ("Cargo.toml", manifest.as_str()),
            ("src/lib.rs", root),
            (
                "a/Cargo.toml",
                "[package]\nname = \"a\"\nversion = \"0.1.0\"\n[lib]\nname = \"core\"\n",
            ),
            ("a/src/lib.rs", ""),
            (
                "b/Cargo.toml",
                "[package]\nname = \"b\"\nversion = \"0.1.0\"\n",
            ),
            ("b/src/lib.rs", ""),
        ]);
        let workspace = Workspace::load(&tree, &["."]).unwrap();
        let target = workspace
            .target_ids()
            .find(|id| workspace.target(*id).unwrap().crate_path == "x")
            .unwrap();
        let found = workspace.name_is_unclaimed(target, "x::m", "core");
        assert_eq!(found, unclaimed, "{edition} {dependencies} {root}");
        assert!(!workspace.name_is_unclaimed(target, "x::absent", "core"));
    }
}

/// INVARIANT: a loaded library keeps its name from being a crate of the toolchain, also when a
/// patch or a path that leaves the tree and comes back leads to it.
#[test]
#[expect(
    clippy::unwrap_used,
    reason = "fixture loading must succeed and the crate must have one target"
)]
fn a_loaded_crate_claims_its_name_when_no_plain_path_leads_to_it() {
    for (dependency, library, unclaimed) in [
        (
            "a = \"0.1\"\n[patch.crates-io]\na = { path = \"a\" }",
            "core",
            false,
        ),
        ("a = { path = \"../fixture/a\" }", "core", false),
        (
            "a = \"0.1\"\n[patch.crates-io]\na = { path = \"a\" }",
            "other",
            true,
        ),
        // The package in the directory has another name, so a patch supplies the dependency.
        ("b = { path = \"c\" }", "core", false),
        ("c = { path = \"c\" }", "core", true),
        ("b = { path = \"c\", package = \"c\" }", "core", true),
        (
            "b.workspace = true\n[workspace.dependencies]\nb = { path = \"c\" }",
            "core",
            false,
        ),
        (
            "b.workspace = true\n[workspace.dependencies]\nb = { path = \"c\", package = \"c\" }",
            "core",
            true,
        ),
        // A target that depends on nothing cannot name the library.
        ("", "core", true),
    ] {
        let manifest = format!(
            "[package]\nname = \"x\"\nversion = \"0.1.0\"\nedition = \"2024\"\n[dependencies]\n{dependency}\n[workspace]\nmembers = [\"a\", \"c\"]\n"
        );
        let loaded = format!(
            "[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2024\"\n[lib]\nname = \"{library}\"\n"
        );
        let tree = MemoryTree::from([
            ("Cargo.toml", manifest.as_str()),
            ("src/lib.rs", "mod m {}"),
            ("a/Cargo.toml", loaded.as_str()),
            ("a/src/lib.rs", ""),
            (
                "c/Cargo.toml",
                "[package]\nname = \"c\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
            ),
            ("c/src/lib.rs", ""),
        ]);
        let workspace = Workspace::load(&tree, &["."]).unwrap();
        let target = workspace
            .target_ids()
            .find(|id| workspace.target(*id).unwrap().crate_path == "x")
            .unwrap();
        let found = workspace.name_is_unclaimed(target, "x::m", "core");
        assert_eq!(found, unclaimed, "{dependency} {library}");
    }
}

/// What `n` means in the library `x` with the root `root`, a module file `file` and a
/// dependency `a` that has a value `n` at its root and in its module `b`. The number is the
/// work of the query.
#[expect(
    clippy::unwrap_used,
    reason = "a failed fixture operation is a test failure at the point of use"
)]
fn imported_n(root: &str) -> (ImportedValue, usize) {
    let tree = MemoryTree::from([
        (
            "Cargo.toml",
            "[package]\nname = \"x\"\nversion = \"0.1.0\"\nedition = \"2024\"\n[dependencies]\na = { path = \"a\" }\n[workspace]\nmembers = [\"a\"]\n",
        ),
        ("src/lib.rs", root),
        ("src/file.rs", "pub fn n() {}"),
        (
            "a/Cargo.toml",
            "[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
        ),
        (
            "a/src/lib.rs",
            "pub const n: u8 = 1; pub mod b { pub const n: u8 = 1; }",
        ),
    ]);
    let workspace = Workspace::load(&tree, &["."]).unwrap();
    let target = workspace
        .target_ids()
        .find(|id| workspace.target(*id).unwrap().crate_path == "x")
        .unwrap();
    let (value, usage) = workspace.imported_value(target, "x", "n").unwrap();
    (value, usage.work)
}

/// INVARIANT: the query charges each attribute that it reads, and the text of a derive list, so
/// that its work limit bounds them. The attributes of the root file, of an `extern crate` and of
/// the items of the home module are read.
#[test]
fn an_import_query_charges_the_attributes_that_it_reads() {
    let allow = "#[allow(dead_code)] ".repeat(500);
    let derive = format!("#[derive(Clone{})] ", ", Clone".repeat(500));
    for (before, attributes, after, added) in [
        ("mod m { ", allow.as_str(), "pub fn n() {} } use m::n;", 500),
        (
            "mod m { pub fn n() {} ",
            allow.as_str(),
            "mod o {} } use m::n;",
            500,
        ),
        (
            "mod m { pub fn n() {} ",
            derive.as_str(),
            "struct S; } use m::n;",
            500 * 7,
        ),
        (
            "",
            allow.as_str(),
            "extern crate a; mod m { pub fn n() {} } use m::n;",
            500,
        ),
    ] {
        let (value, work) = imported_n(&format!("{before}{after}"));
        let (same, more) = imported_n(&format!("{before}{attributes}{after}"));
        assert_eq!(
            (value, same),
            (ImportedValue::Function, ImportedValue::Function),
            "{after}"
        );
        assert!(more >= work + added, "{work} {more} {after}");
    }
}

/// INVARIANT: an attribute that can replace a module leaves every value inside it open, also
/// the values of a module that is nested in it. A condition on a module of the written path
/// does the same, because the path can then name a crate; `a` is one here.
#[test]
fn an_imported_value_is_open_below_an_expanding_or_conditional_module() {
    for (root, value) in [
        (
            "pub mod a { pub mod b { pub fn n() {} } } use a::b::n;",
            ImportedValue::Function,
        ),
        (
            "#[doc(hidden)] pub mod a { pub mod b { pub fn n() {} } } use a::b::n;",
            ImportedValue::Function,
        ),
        (
            "#[other] pub mod a { pub mod b { pub fn n() {} } } use a::b::n;",
            ImportedValue::Open,
        ),
        (
            "pub mod a { #[other] pub mod b { pub fn n() {} } } use a::b::n;",
            ImportedValue::Open,
        ),
        (
            "#![other] pub mod a { pub mod b { pub fn n() {} } } use a::b::n;",
            ImportedValue::Open,
        ),
        (
            "#[cfg(any())] mod a { pub mod b { pub fn n() {} } } use a::b::n;",
            ImportedValue::Open,
        ),
        (
            "mod a { #[cfg(any())] pub mod b { pub fn n() {} } } use a::b::n;",
            ImportedValue::Open,
        ),
        ("#[cfg(any())] mod file; use file::n;", ImportedValue::Open),
        ("#[other] mod file; use file::n;", ImportedValue::Open),
        // The compiler refuses the built-in `test` on a module, so this is an imported macro.
        (
            "use a::test; #[test] mod m { pub fn n() {} } use m::n;",
            ImportedValue::Open,
        ),
        (
            "use a::test; #[test] mod file; use file::n;",
            ImportedValue::Open,
        ),
        // An attribute on the import itself.
        (
            "mod m { pub fn n() {} } #[other] use m::n;",
            ImportedValue::Open,
        ),
        (
            "mod m { pub fn n() {} } #[allow(unused_imports)] use m::n;",
            ImportedValue::Function,
        ),
        (
            "mod m { pub fn n() {} } #[other] use m::o; use m::n;",
            ImportedValue::Function,
        ),
        ("mod file; use file::n;", ImportedValue::Function),
        ("mod file; use crate::file::n;", ImportedValue::Function),
        ("mod file; use self::file::n;", ImportedValue::Function),
        // The manifests and Cargo decide what the name of a crate means.
        ("use a::n;", ImportedValue::Open),
        ("use ::a::n;", ImportedValue::Open),
        ("use a::b::n;", ImportedValue::Open),
        ("mod a {} use ::a::n;", ImportedValue::Open),
        (
            "mod file; #[cfg(any())] use self::file as a; use a::n;",
            ImportedValue::Open,
        ),
        (
            "mod file; use self::file as a; use a::n;",
            ImportedValue::Open,
        ),
        ("use a::*; use a::n;", ImportedValue::Open),
    ] {
        assert_eq!(imported_n(root).0, value, "{root}");
    }
}

/// INVARIANT: a value is settled only when no derive of its module can be replaced, when no
/// other name of the module can be the same name in the compiler's normalized form, and when
/// the `extern` block that declares it has no condition.
#[test]
fn an_imported_value_is_open_beside_a_replaced_derive_an_equal_name_or_a_conditional_block() {
    for (root, value) in [
        // A crate or an unstable feature can replace the built-in derives of every module.
        (
            "extern crate a; mod m { #[derive(Debug)] struct S; pub fn n() {} } use m::n;",
            ImportedValue::Function,
        ),
        (
            "#[macro_use] extern crate a; mod m { #[derive(Debug)] struct S; pub fn n() {} } use m::n;",
            ImportedValue::Open,
        ),
        (
            "#![feature(macro_derive)] mod m { #[derive(Debug)] struct S; pub fn n() {} } use m::n;",
            ImportedValue::Open,
        ),
        (
            "make!(); mod m { #[derive(Debug)] struct S; pub fn n() {} } use m::n;",
            ImportedValue::Open,
        ),
        (
            "struct T; impl T { methods!(); } mod m { #[derive(Debug)] struct S; trait V { methods!(); } pub fn n() {} } use m::n;",
            ImportedValue::Function,
        ),
        (
            "mod m { unsafe extern \"C\" { declarations!(); } pub fn n() {} } use m::n;",
            ImportedValue::Open,
        ),
        (
            "make!(); mod m { pub fn n() {} } use m::n;",
            ImportedValue::Function,
        ),
        // The compiler compares names in their normalized form; the two spellings are one name.
        (
            "mod m { pub struct \u{e9} {} pub const e\u{301}: u8 = 1; } use m::\u{e9} as n;",
            ImportedValue::Open,
        ),
        (
            "mod m { pub fn n() {} pub use self::n as \u{212a}; } use m::n;",
            ImportedValue::Open,
        ),
        (
            "mod m { pub fn n() {} } fn \u{e9}() {} use m::n;",
            ImportedValue::Open,
        ),
        (
            "mod m { pub fn n() {} mod o { fn \u{e9}() {} } } use m::n;",
            ImportedValue::Function,
        ),
        // The compiler refuses the built-in `test` on these three, so it is an imported macro.
        (
            "mod m { use a::test; struct S; #[test] impl S {} pub fn n() {} } use m::n;",
            ImportedValue::Open,
        ),
        (
            "mod m { use a::test; #[test] use core::fmt; pub fn n() {} } use m::n;",
            ImportedValue::Open,
        ),
        (
            "mod m { use a::test; #[test] unsafe extern \"C\" {} pub fn n() {} } use m::n;",
            ImportedValue::Open,
        ),
        (
            "mod m { struct S; #[allow(dead_code)] impl S {} pub fn n() {} } use m::n;",
            ImportedValue::Function,
        ),
        // The items of an `extern` block have its condition.
        (
            "mod m { #[cfg(windows)] unsafe extern \"C\" { pub fn n(); } pub struct n {} } use m::n;",
            ImportedValue::Open,
        ),
        (
            "mod m { unsafe extern \"C\" { pub fn n(); } } use m::n;",
            ImportedValue::Function,
        ),
    ] {
        assert_eq!(imported_n(root).0, value, "{root}");
    }
}

/// INVARIANT: the start of an import path is settled only in the forms that the loaded source
/// fixes in every edition. The index joins the names of two alternatives of a module, and a
/// bare name below the crate root means another module, or a crate, in another edition.
#[test]
#[expect(
    clippy::unwrap_used,
    reason = "a failed fixture operation is a test failure at the point of use"
)]
fn an_import_path_is_settled_only_when_it_starts_at_a_module_in_every_edition() {
    const TWO: &str = "#[cfg(windows)] #[path = \"p1.rs\"] mod p; #[cfg(unix)] mod p;";
    const ONE: &str = "#[path = \"p1.rs\"] mod other; mod p;";
    const BARE: &str = "mod a { pub fn n() {} } use a::n;";
    const HERE: &str = "mod a { pub fn n() {} } use self::a::n;";
    const ROOT: &str = "mod a { pub fn n() {} } mod p;";
    const REPLACED: &str = "mod a { pub fn n() {} } #[other] mod p;";
    const MODULE: &str = "mod a { pub mod n {} } mod p;";
    const MODULE_REPLACED: &str = "mod a { pub mod n {} } #[other] mod p;";
    const LISTED: &str = "use super::a::n::{self};";
    const TESTED: &str = "use a::test; mod m { pub fn n() {} } #[test] mod p;";
    const ALLOWED: &str = "mod a { pub fn n() {} } #[allow(dead_code)] mod p;";
    const FEATURE: &str = "#![cfg_attr(docsrs, feature(doc_cfg))] mod p;";
    for (edition, root, reader, value) in [
        ("2024", TWO, "use self::a::n;", ImportedValue::Open),
        ("2024", ONE, "use a::n;", ImportedValue::Open),
        ("2024", ONE, BARE, ImportedValue::Open),
        ("2024", ONE, HERE, ImportedValue::Function),
        ("2015", ONE, HERE, ImportedValue::Function),
        ("2015", ROOT, "use a::n;", ImportedValue::Open),
        ("2015", ROOT, "use crate::a::n;", ImportedValue::Function),
        ("2024", ROOT, "use super::a::n;", ImportedValue::Function),
        // An attribute on the declaration of the reading module can replace the module.
        ("2024", REPLACED, HERE, ImportedValue::Open),
        ("2024", REPLACED, "use super::a::n;", ImportedValue::Open),
        ("2024", TESTED, "use super::m::n;", ImportedValue::Open),
        // The same holds for an import that brings in no value as it is written.
        ("2024", MODULE, LISTED, ImportedValue::Absent),
        ("2024", MODULE_REPLACED, LISTED, ImportedValue::Open),
        ("2024", ALLOWED, HERE, ImportedValue::Function),
        // An attribute of the crate root replaces nothing on a stable compiler.
        ("2024", FEATURE, HERE, ImportedValue::Function),
    ] {
        let manifest = format!(
            "[package]\nname = \"x\"\nversion = \"0.1.0\"\nedition = \"{edition}\"\n[dependencies]\na = {{ path = \"a\" }}\n[workspace]\nmembers = [\"a\"]\n"
        );
        let tree = MemoryTree::from([
            ("Cargo.toml", manifest.as_str()),
            ("src/lib.rs", root),
            ("src/p.rs", reader),
            ("src/p1.rs", "pub mod a { pub fn n() {} }"),
            (
                "a/Cargo.toml",
                "[package]\nname = \"a\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
            ),
            ("a/src/lib.rs", "pub const n: u8 = 1;"),
        ]);
        let workspace = Workspace::load(&tree, &["."]).unwrap();
        let target = workspace
            .target_ids()
            .find(|id| workspace.target(*id).unwrap().crate_path == "x")
            .unwrap();
        let (found, _) = workspace.imported_value(target, "x::p", "n").unwrap();
        assert_eq!(found, value, "{edition} {root} {reader}");
    }
}

/// INVARIANT: an attribute on a `macro_use` module can replace the definitions inside it, so
/// a file below it gets no effect from them. The same module without it supplies the effect.
#[test]
#[expect(
    clippy::expect_used,
    reason = "a failed fixture operation is a test failure at the point of use"
)]
fn a_replaceable_macro_use_module_answers_no_call() {
    for (attribute, answered) in [("", true), ("#[other::swap]", false)] {
        let root = format!(
            "{attribute} #[macro_use] mod m {{ macro_rules! trace {{ () => {{}} }} }} mod a;"
        );
        let tree = MemoryTree::from([
            (
                "Cargo.toml",
                "[package]\nname = \"demo\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
            ),
            ("src/lib.rs", root.as_str()),
            ("src/a.rs", "fn f() {}"),
        ]);
        let ws = Workspace::load(&tree, &["."]).expect("load");
        let file = ws
            .file(&RelPath::new("src/a.rs").expect("path"))
            .expect("file");
        let (effect, _) = ws
            .called_macro(file, &file.reached[0], "trace", MacroScope::AboveFile)
            .expect("query");
        assert_eq!(effect.is_some(), answered, "{root}");
    }
}
