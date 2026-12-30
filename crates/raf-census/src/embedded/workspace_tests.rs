// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! Controlled workspace source is data; none of its programs are executed.

use super::*;
use crate::embedded::collect::Span;
use crate::embedded::{proof, regions};
use raf_source::MemoryTree;

const MANIFEST: &str = "[package]\nname = \"fixture\"\nversion = \"0.1.0\"\nedition = \"2024\"\n";

#[cfg_attr(
    test,
    expect(
        clippy::string_slice,
        clippy::unwrap_used,
        reason = "a failed prerequisite or unexpected observation must fail this test at the point of use"
    )
)]
fn region<'a>(function: &'a Function<'a>, snippet: &str, meter: &Meter) -> proof::Region<'a> {
    let start = function.source.find(snippet).unwrap();
    let admitted = regions::admit(
        function.source,
        &function.facts,
        &function.tokens,
        Span {
            start,
            end: start + snippet.len(),
        },
        meter,
    )
    .unwrap()
    .unwrap();
    assert_eq!(
        &function.source[admitted.bytes.start..admitted.bytes.end],
        snippet
    );
    proof::Region {
        bytes: admitted.bytes.start..admitted.bytes.end,
        atoms: &function.tokens.atoms[admitted.atoms],
        declarations: &function.facts.declarations,
    }
}

/// INVARIANT: no declaration can be named `self`, so a receiver always binds, also in a
/// module whose names are open.
#[test]
#[expect(
    clippy::unwrap_used,
    reason = "fixture loading and collection must succeed"
)]
fn a_receiver_binds_in_a_module_whose_names_are_open() {
    for open in [
        "make_items!();",
        "use a::*;",
        "#[derive(Unknown)] struct T;",
    ] {
        let source = format!("{open} struct S; impl S {{ fn f(&self) {{ self.g(); }} }}");
        let tree = MemoryTree::from([("Cargo.toml", MANIFEST), ("src/lib.rs", source.as_str())]);
        let workspace = Workspace::load(&tree, &["."]).unwrap();
        let analysis = collect(&workspace, 100_000_000, 10_000_000).unwrap();
        let function = &analysis.functions()[0];
        assert!(function.facts.unproved.is_empty(), "{open}");
        let atoms = &function.tokens.atoms;
        let receiver = atoms.iter().find(|atom| atom.spelling == "self").unwrap();
        assert!(receiver.occurrence.is_some(), "{open}");
    }
}

/// An imported expression has no dynamic binding at the module boundary.
/// A derive that is unknown, or that an import can shadow even below the item, leaves open
/// the names of its own module. An unknown attribute on a module or a file refuses.
#[test]
#[expect(
    clippy::unwrap_used,
    reason = "fixture loading and collection must succeed"
)]
fn inert_items_preserve_fixed_imports_without_guessing_bindings_or_derive_expansion() {
    let accepted = "mod provider { pub const BINDINGS: usize = 2; }
        use provider::{BINDINGS as chosen};
        #[derive(Debug, Default,)] #[repr(C)] pub struct Handle { pub value: u32 }
        #[unsafe(no_mangle)] pub extern \"C\" fn api() -> usize { chosen }
        #[must_use] #[inline] fn other() -> usize { use provider::BINDINGS; let n = BINDINGS; n + 1 }";
    let tree = MemoryTree::from([("Cargo.toml", MANIFEST), ("src/lib.rs", accepted)]);
    let workspace = Workspace::load(&tree, &["."]).unwrap();
    let analysis = collect(&workspace, 100_000_000, 10_000_000).unwrap();
    assert_eq!(analysis.functions().len(), 2);
    assert!(
        analysis
            .functions()
            .iter()
            .all(|function| function.facts.unproved.is_empty())
    );
    // The derive can declare `n` beside its item, and nothing in another module.
    for items in [
        "#[derive(Debug)] struct S; use custom::{MyDebug as Debug};",
        "#[derive(Debug)] struct S; use custom::*;",
        "#[derive(custom::Debug)] struct S;",
        "#[derive(Debug, Unknown)] struct S;",
        "#![no_implicit_prelude]\n#[derive(Debug)] struct S;",
        "#[unknown] struct S;",
        "extern \"C\" { made!(); }",
    ] {
        let source =
            format!("{items} fn open() -> u8 {{ n }} mod beside {{ fn closed() -> u8 {{ n }} }}");
        let tree = MemoryTree::from([("Cargo.toml", MANIFEST), ("src/lib.rs", source.as_str())]);
        let workspace = Workspace::load(&tree, &["."]).unwrap();
        let analysis = collect(&workspace, 100_000_000, 10_000_000).unwrap();
        let unproved = analysis
            .functions()
            .iter()
            .map(|function| function.facts.unproved.len())
            .collect::<Vec<_>>();
        assert_eq!(unproved, [1, 0], "{source}");
    }
    for source in [
        "#[unknown] mod child { fn f() {} }",
        "#![unknown]\nfn f() {}",
        "#[unsafe(custom)] mod child {}",
    ] {
        let tree = MemoryTree::from([("Cargo.toml", MANIFEST), ("src/lib.rs", source)]);
        let workspace = Workspace::load(&tree, &["."]).unwrap();
        assert!(
            matches!(
                collect(&workspace, 100_000_000, 10_000_000),
                Err(SourceFailure::Located {
                    cause: Failure {
                        cause: Refusal::Unsupported(_),
                        ..
                    },
                    ..
                })
            ),
            "{source}"
        );
    }
}

/// INVARIANT: a derive leaves the names of its module proved only when its written path, or
/// the path of its import, is a built-in one or one that the caller declared.
#[test]
#[expect(
    clippy::unwrap_used,
    reason = "fixture loading and collection must succeed"
)]
fn a_derive_is_known_by_the_path_of_its_import_or_its_own() {
    let declared = ["serde::Serialize=serde".parse().unwrap()];
    for (items, declarations, proved) in [
        (
            "use core::hash::{Hash, Hasher}; #[derive(Hash)] struct S;",
            &[][..],
            true,
        ),
        (
            "use std::fmt::{self, Debug as D}; #[derive(D)] struct S;",
            &[],
            true,
        ),
        ("#[derive(std::fmt::Debug)] struct S;", &[], true),
        (
            "use other::hash::Hash; #[derive(Hash)] struct S;",
            &[],
            false,
        ),
        ("use std::Hash; #[derive(Hash)] struct S;", &[], false),
        (
            "use serde::Serialize; #[derive(Serialize)] struct S;",
            &[],
            false,
        ),
        (
            "use serde::Serialize; #[derive(Debug, Serialize)] #[serde(default)] struct S;",
            &declared,
            true,
        ),
        ("#[derive(::serde::Serialize)] struct S;", &declared, true),
        ("#[derive(Serialize)] struct S;", &declared, false),
        (
            "use other::Serialize; #[derive(Serialize)] struct S;",
            &declared,
            false,
        ),
        (
            "use serde::Serialize; use a::serde; #[derive(Serialize)] #[serde(default)] struct S;",
            &declared,
            false,
        ),
        // An attribute of an item and of the function itself.
        (
            "use serde::Serialize; #[Serialize] #[serde(a)] impl S {}",
            &declared,
            true,
        ),
        ("#[serde::Serialize] impl S {}", &declared, true),
        ("#[Serialize] impl S {}", &declared, false),
        (
            "use serde::Serialize; #[Serialize] #[serde(a)]",
            &declared,
            true,
        ),
        ("#[serde::Serialize]", &declared, true),
        ("#[Serialize]", &declared, false),
        ("macro_rules! serde { () => {} } #[serde]", &declared, false),
        ("use a::*; #[serde]", &declared, false),
        ("#[serde::Serialize]", &[], false),
        (
            "use serde::Serialize; use a::*; #[derive(Serialize)] struct S;",
            &declared,
            false,
        ),
    ] {
        assert_eq!(names_are_proved(items, declarations), proved, "{items}");
    }
    for text in ["Serialize", "serde::Serialize=", "serde::", "a::B=c-d", ""] {
        assert!(
            text.parse::<super::super::ImplementationsOnlyMacro>()
                .is_err(),
            "{text}"
        );
    }
}

/// What the census decides about the last use of `x` in the last function of a source.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Decided {
    /// A binding of the function.
    Local,
    /// Not a binding: the written name is compared.
    Written,
    /// The name is unproved, or it is in a place that is.
    Unproved,
    /// The whole body is unproved.
    Body,
    /// The configuration removes the function.
    LeftOut,
    /// The whole report refuses.
    Refused,
}

fn decided(source: &str) -> Decided {
    decided_among(source, &[("src/lib.rs", source)])
}

/// [`decided`] for the one function of these files, which `source` declares.
fn decided_among(source: &str, files: &[(&str, &str)]) -> Decided {
    let tree = [("Cargo.toml", MANIFEST)].iter().chain(files);
    decided_in(source, &tree.copied().collect())
}

#[expect(
    clippy::unwrap_used,
    clippy::panic,
    reason = "a fixture must load, and a resource or invariant failure must fail its test"
)]
fn decided_in(source: &str, tree: &MemoryTree) -> Decided {
    let workspace = Workspace::load(tree, &["."]).unwrap();
    let analysis = match collect(&workspace, 100_000_000, 10_000_000) {
        Ok(analysis) => analysis,
        Err(SourceFailure::Located {
            cause:
                Failure {
                    cause: Refusal::Unsupported(_),
                    ..
                },
            ..
        }) => return Decided::Refused,
        Err(failure) => panic!("{source}: {failure:?}"),
    };
    let Some(function) = analysis.functions().last() else {
        return Decided::LeftOut;
    };
    let facts = &function.facts;
    if facts.unproved.iter().any(|code| code.span == facts.body) {
        return Decided::Body;
    }
    let used = source.rfind("x)").unwrap();
    if facts
        .unproved
        .iter()
        .any(|code| code.span.start <= used && used < code.span.end)
    {
        return Decided::Unproved;
    }
    if facts
        .annotations
        .iter()
        .any(|name| !name.marker && name.span.start == used)
    {
        Decided::Local
    } else {
        Decided::Written
    }
}

/// INVARIANT: a call of a standard macro keeps the names of its scope only while nothing in
/// the source can give the name another meaning at the call.
#[test]
fn a_standard_macro_keeps_names_only_while_its_name_has_the_standard_meaning() {
    use Decided::{Local, Unproved};
    for (source, expected) in [
        ("fn f(x: u8) { assert_eq!(x, 1); s(x); }", Local),
        (
            "fn f(x: u8) { assert_eq!(x, { make!(); x }); s(x); }",
            Local,
        ),
        (
            "fn f(x: u8) { assert_eq!(x, 1); use other::assert_eq; s(x); }",
            Unproved,
        ),
        (
            "use other::assert_eq; fn f(x: u8) { assert_eq!(x, 1); s(x); }",
            Unproved,
        ),
        (
            "use other::*; fn f(x: u8) { assert_eq!(x, 1); s(x); }",
            Unproved,
        ),
        (
            "fn f(x: u8) { macro_rules! assert_eq { () => {} } assert_eq!(); s(x); }",
            Unproved,
        ),
        (
            "macro_rules! assert { () => {} } mod child { fn f(x: u8) { assert!(); s(x); } }",
            Unproved,
        ),
        (
            "#![no_implicit_prelude] fn f(x: u8) { assert!(true); s(x); }",
            Unproved,
        ),
        ("#![no_std] fn f(x: u8) { println!(); s(x); }", Unproved),
        (
            "#![no_std] fn f(x: u8) { debug_assert!(true); s(x); }",
            Local,
        ),
        ("fn f(x: u8) { assert!(true); m!(); s(x); }", Unproved),
        (
            "mod provider { #[macro_export] macro_rules! assert { () => {} } } fn f(x: u8) { assert!(); s(x); }",
            Unproved,
        ),
        (
            "fn install() { #[macro_export] macro_rules! assert_eq { ($x:ident) => { let $x = 1; } } } fn f(x: u8) { assert_eq!(x); s(x); }",
            Unproved,
        ),
        (
            "mod m { #[cfg_attr(all(), macro_export)] macro_rules! assert_eq { () => {} } } fn f(x: u8) { assert_eq!(); s(x); }",
            Unproved,
        ),
        (
            "mod m { #[macro_export] macro_rules! other { () => {} } } fn f(x: u8) { assert_eq!(x, 1); s(x); }",
            Local,
        ),
        (
            "#[macro_use] mod provider { macro_rules! assert { () => {} } } fn f(x: u8) { assert!(); s(x); }",
            Unproved,
        ),
    ] {
        assert_eq!(decided(source), expected, "{source}");
    }
}

/// INVARIANT: a call of a defined macro keeps the names of its scope only when every arm
/// establishes the effect of its output in the caller.
#[test]
fn a_macro_keeps_only_the_names_that_its_definition_proves() {
    use Decided::{Local, Unproved, Written};
    for (source, expected) in [
        (
            "macro_rules! trace { ($a:expr) => {{ let x = $a; }} } fn f(x: u8) { trace!(x); s(x); }",
            Local,
        ),
        (
            "macro_rules! trace { ($a:expr) => { if $a > 1 { let x = 2; go(x); } go($a); go($a); } } fn f(x: u8) { trace!(x); s(x); }",
            Local,
        ),
        (
            "macro_rules! trace { () => {}; ($a:expr) => {{ go($a); }} } fn f(x: u8) { trace!(x); s(x); }",
            Local,
        ),
        (
            "macro_rules! trace { ($a:expr) => { while let Some(y) = $a.next() { go(y); } } } fn f(x: u8) { trace!(x); s(x); }",
            Local,
        ),
        (
            "macro_rules! trace { ($a:expr) => { if !$a.is_empty() && $a != 1 { println!(\"{}\", $a); } println!(\"{}\", $a) } } fn f(x: u8) { trace!(x); s(x); }",
            Local,
        ),
        // The output calls the macro of this name in the scope of the call.
        (
            "use other::println; macro_rules! trace { ($a:expr) => { println!(\"{}\", $a) } } fn f(x: u8) { trace!(x); s(x); }",
            Unproved,
        ),
        (
            "macro_rules! trace { ($a:expr) => { helper!($a); go($a) } } fn f(x: u8) { trace!(x); s(x); }",
            Unproved,
        ),
        (
            "macro_rules! trace { ($a:expr) => { go($a); const x: u8 = 1; } } fn f(x: u8) { trace!(x); s(x); }",
            Unproved,
        ),
        // Any keyword can take the place of these captures.
        (
            "macro_rules! trace { ($k:ident $a:ident) => { $k $a = 1; } } fn f(x: u8) { trace!(let x); s(x); }",
            Unproved,
        ),
        (
            "macro_rules! trace { ($($t:tt)*) => { $($t)* } } fn f(x: u8) { trace!(let x = 1;); s(x); }",
            Unproved,
        ),
        (
            "macro_rules! trace { ($a:ident) => { let ($a); } } fn f(x: u8) { trace!(x); s(x); }",
            Unproved,
        ),
        (
            "macro_rules! trace { () => {}; ($a:ident) => { let $a = 1; } } fn f(x: u8) { trace!(x); s(x); }",
            Unproved,
        ),
        (
            "macro_rules! methods { ($t:ty) => { impl $t { fn foo() {} } } } methods!(S); fn f(x: u8) { s(x); }",
            Local,
        ),
        (
            "macro_rules! create { ($name:ident) => { fn $name() {} } } create!(x); fn f() { s(x); }",
            Written,
        ),
        (
            "macro_rules! create { () => { const x: u8 = 1; } } create!(); fn f() { let x = 1; s(x); }",
            Written,
        ),
        (
            "macro_rules! create { ($item:item) => { $item } } create!(fn g() {}); fn f(x: u8) { s(x); }",
            Unproved,
        ),
    ] {
        assert_eq!(decided(source), expected, "{source}");
    }
}

const TRACE: &str = "macro_rules! trace { ($a:expr) => { go($a); go($a); } }";
const BINDS: &str = "macro_rules! trace { ($a:ident) => { let $a = 1; } }";
const EXPORT: &str = "#[macro_export] macro_rules! trace { ($a:expr) => { go($a); go($a); } }";
const CALL: &str = "fn f(x: u8) { trace!(x); s(x); }";

fn imported(path: &str) -> String {
    format!("use {path}; {CALL}")
}

/// Decides `source` in the file of the module `a`, beside the module `m`.
fn decided_below(root: &str, provider: &str, source: &str) -> Decided {
    decided_among(
        source,
        &[
            ("src/lib.rs", root),
            ("src/a.rs", source),
            ("src/m.rs", provider),
        ],
    )
}

/// INVARIANT: a call of a macro that another file defines keeps the names of its scope only
/// when the source proves which definition it names. The order of the definitions, a
/// condition, a macro that can define another one and a second route each decide that.
#[test]
fn a_macro_of_another_file_keeps_names_when_its_definition_is_proved() {
    use Decided::{Local, Unproved};
    const LOCAL_USE: &str = "#[macro_use] mod m; mod a;";
    const EXPANDS: &str = "macro_rules! trace { ($a:expr) => { go($a); } } make!();";
    const TWO: &str =
        "mod p { #[path = \"../a.rs\"] mod a; } mod q { #[path = \"../a.rs\"] mod a; }";
    for (root, provider, expected) in [
        (format!("{TRACE} mod a;"), "", Local),
        (format!("mod a; {TRACE}"), "", Unproved),
        (format!("{TRACE} {BINDS} mod a;"), "", Unproved),
        (format!("{BINDS} {TRACE} mod a;"), "", Local),
        (format!("{TRACE} make!(); mod a;"), "", Unproved),
        (format!("make!(); {TRACE} mod a;"), "", Local),
        (format!("{TRACE} #[other] struct S; mod a;"), "", Unproved),
        (
            format!("{TRACE} #[derive(Debug)] struct S; mod a;"),
            "",
            Local,
        ),
        (
            format!("use other::Debug; {TRACE} #[derive(Debug)] struct S; mod a;"),
            "",
            Unproved,
        ),
        (
            format!("use other::test; #[test] {TRACE} mod a;"),
            "",
            Unproved,
        ),
        (format!("#[cfg(unix)] {TRACE} mod a;"), "", Unproved),
        // The definitions of a module stay in scope after it only with `macro_use`.
        (LOCAL_USE.into(), TRACE, Local),
        ("mod m; mod a;".into(), TRACE, Unproved),
        ("mod a; #[macro_use] mod m;".into(), TRACE, Unproved),
        (format!("#[cfg(unix)] {LOCAL_USE}"), TRACE, Unproved),
        (format!("{TRACE} {LOCAL_USE}"), BINDS, Unproved),
        (LOCAL_USE.into(), EXPANDS, Unproved),
        (
            format!("#[macro_use] mod n {{ {TRACE} }} mod a;"),
            "",
            Local,
        ),
        // One file has a different macro at each of its two paths.
        (
            TWO.replace("mod p {", &format!("mod p {{ {TRACE}"))
                .replace("mod q {", &format!("mod q {{ {BINDS}")),
            "",
            Unproved,
        ),
        (format!("{TRACE} {TWO}"), "", Local),
    ] {
        let actual = decided_below(&root, provider, CALL);
        assert_eq!(actual, expected, "{root} {provider}");
    }
}

/// INVARIANT: a path or an import keeps the names of the calling scope only when it leads to
/// one unconditional definition and no textual definition can take the name.
#[test]
fn a_path_or_an_import_of_a_macro_keeps_names_when_it_leads_to_one_definition() {
    use Decided::{Local, Unproved};
    const PATH_CALL: &str = "fn f(x: u8) { crate::trace!(x); s(x); }";
    const CONDITION: &str = "mod a; #[cfg(unix)] mod m;";
    let reexport = format!("{TRACE} pub(crate) use trace;");
    let above = format!("{BINDS} mod a; mod m;");
    let [exported, other, module, parent] = [
        "crate::trace",
        "other::trace",
        "crate::m::trace",
        "super::m::trace",
    ]
    .map(imported);
    for (root, provider, source, expected) in [
        // An exported macro has a path at the crate root, whatever the order.
        ("mod a; mod m;", EXPORT, PATH_CALL, Local),
        ("mod a; mod m;", TRACE, PATH_CALL, Unproved),
        (CONDITION, EXPORT, PATH_CALL, Unproved),
        ("mod a; mod m;", EXPORT, &exported, Local),
        ("mod a; mod m;", EXPORT, &other, Unproved),
        ("mod a; mod m;", &reexport, &module, Local),
        ("mod a; mod m;", &reexport, &parent, Local),
        (CONDITION, &reexport, &module, Unproved),
        // The definition above the file and the imported one differ.
        (&above, &reexport, &module, Unproved),
    ] {
        let actual = decided_below(root, provider, source);
        assert_eq!(actual, expected, "{root} {provider} {source}");
    }
}

/// INVARIANT: the output of a macro of another file is judged in the calling file, where it
/// can declare a function and where the macros that it calls are looked up.
#[test]
fn the_output_of_a_macro_of_another_file_is_judged_in_the_calling_file() {
    use Decided::{Local, Unproved, Written};
    const DECLARES: &str = "macro_rules! trace { ($n:ident) => { fn $n() {} } } mod a;";
    const PRINTS: &str = "macro_rules! trace { ($a:expr) => { println!(\"{}\", $a); } } mod a;";
    for (root, source, expected) in [
        (DECLARES, "trace!(x); fn f() { s(x); }", Written),
        (PRINTS, CALL, Local),
        (PRINTS, &imported("other::println"), Unproved),
    ] {
        let actual = decided_below(root, "", source);
        assert_eq!(actual, expected, "{root} {source}");
    }
}

/// INVARIANT: a definition is found through each file above the caller and in the library of
/// a dependency, and a doubt on any of these routes leaves the names open.
#[test]
fn a_macro_of_an_ancestor_file_or_a_dependency_keeps_names_when_its_route_is_proved() {
    use Decided::{Local, Unproved};
    const CONDITION: &str =
        "#[cfg(unix)] mod m { #[macro_export] macro_rules! trace { ($a:expr) => { go($a); } } }";
    const RENAMED: &str = "mod b; extern crate other as provider;";
    let manifest = format!("{MANIFEST}[dependencies]\nprovider = {{ path = '../provider' }}");
    let above = format!("{TRACE} mod b;");
    let dependency = imported("provider::trace");
    for (source, root, middle, provider, expected) in [
        (CALL, above.as_str(), "mod a;", "", Local),
        (CALL, &above, "make!(); mod a;", "", Unproved),
        (&dependency, "mod b;", "mod a;", EXPORT, Local),
        (&dependency, "mod b;", "mod a;", TRACE, Unproved),
        (&dependency, "mod b;", "mod a;", CONDITION, Unproved),
        (&dependency, RENAMED, "mod a;", EXPORT, Unproved),
    ] {
        let tree = MemoryTree::from([
            ("Cargo.toml", "[workspace]\nmembers=['app','provider']"),
            ("app/Cargo.toml", manifest.as_str()),
            ("app/src/lib.rs", root),
            ("app/src/b.rs", middle),
            ("app/src/b/a.rs", source),
            (
                "provider/Cargo.toml",
                "[package]\nname='provider'\nversion='0.1.0'\nedition='2024'",
            ),
            ("provider/src/lib.rs", provider),
        ]);
        assert_eq!(
            decided_in(source, &tree),
            expected,
            "{source} {root} {middle} {provider}"
        );
    }
}

/// INVARIANT: inside one file, a call names the nearest earlier definition of a module with
/// `macro_use`, of its own module or of an enclosing block.
#[test]
fn a_macro_of_the_same_file_keeps_names_when_the_nearest_definition_is_proved() {
    use Decided::{Local, Unproved};
    for (source, expected) in [
        (format!("#[macro_use] mod m {{ {TRACE} }} {CALL}"), Local),
        (format!("mod m {{ {TRACE} }} {CALL}"), Unproved),
        (format!("{CALL} #[macro_use] mod m {{ {TRACE} }}"), Unproved),
        (
            format!("{TRACE} #[cfg_attr(test, macro_use)] mod m {{ {BINDS} }} {CALL}"),
            Unproved,
        ),
        (
            format!("{TRACE} #[cfg_attr(all(), macro_use)] mod m {{ {BINDS} }} {CALL}"),
            Unproved,
        ),
        (format!("{TRACE} pub(crate) use trace; {CALL}"), Local),
        (
            format!("{TRACE} pub(crate) use other::trace; {CALL}"),
            Unproved,
        ),
        (
            format!("{TRACE} fn f(x: u8) {{ {{ {BINDS} trace!(x); }} s(x); }}"),
            Local,
        ),
        (
            format!("{TRACE} fn f(x: u8) {{ {BINDS} trace!(x); s(x); }}"),
            Unproved,
        ),
    ] {
        assert_eq!(decided(&source), expected, "{source}");
    }
}

/// INVARIANT: a `local_inner_macros` wrapper resolves its calls at the defining crate, so its
/// output names are not those of the caller's scope. The same wrapper without that argument
/// resolves them in the caller's scope and keeps the names proved.
#[test]
#[expect(clippy::unwrap_used, reason = "the fixture must load and collect")]
fn a_local_inner_macros_wrapper_leaves_its_caller_names_open() {
    const CALLER: &str = "fn f() { crate::wrap!(); s(injected); }";
    for (attribute, proved) in [
        ("#[macro_export(local_inner_macros)]", false),
        ("#[macro_export(r#local_inner_macros)]", false),
        (
            "#[cfg_attr(all(), macro_export(local_inner_macros))]",
            false,
        ),
        ("#[macro_export]", true),
    ] {
        let root = format!("mod a; {attribute} macro_rules! wrap {{ () => {{ println!(); }} }}");
        let tree = MemoryTree::from([
            ("Cargo.toml", MANIFEST),
            ("src/lib.rs", root.as_str()),
            ("src/a.rs", CALLER),
        ]);
        let workspace = Workspace::load(&tree, &["."]).unwrap();
        let analysis = collect(&workspace, 100_000_000, 10_000_000).unwrap();
        let function = analysis.functions().last().unwrap();
        assert_eq!(function.facts.unproved.is_empty(), proved, "{attribute}");
        // A call by bare name takes the definition from the tokens of its own file.
        let same = format!(
            "{attribute} macro_rules! wrap {{ () => {{ println!(); }} }} \
             fn f() {{ wrap!(); s(injected); }}"
        );
        let tree = MemoryTree::from([("Cargo.toml", MANIFEST), ("src/lib.rs", same.as_str())]);
        let workspace = Workspace::load(&tree, &["."]).unwrap();
        let analysis = collect(&workspace, 100_000_000, 10_000_000).unwrap();
        let function = analysis.functions().last().unwrap();
        assert_eq!(function.facts.unproved.is_empty(), proved, "{same}");
    }
}

/// INVARIANT: the only expansion at the root can forward its input to
/// another arm without changing the macros or values seen by the tests.
#[test]
#[expect(clippy::unwrap_used, reason = "the fixture must load and collect")]
fn only_a_proved_dependency_export_preserves_a_sibling_derive_import() {
    const PROVIDER: &str = r"
        mod exports {
            #[macro_export]
            macro_rules! make {
                ($t:ty) => { $crate::make!(@write $t); };
                (@write $t:ty) => { impl $t { fn generated() {} } };
            }
        }";
    let manifest = format!("{MANIFEST}[dependencies]\nlocal-provider = {{ path = '../provider' }}");
    let local_inner = PROVIDER.replace("macro_export]", "macro_export(local_inner_macros)]");
    let mixed = format!(
        "{MANIFEST}[target.'cfg(unix)'.dependencies]\nlocal-provider = {{ path = '../provider' }}\n[target.'cfg(windows)'.dependencies]\nprovider = '1'"
    );
    for (definition, call, proved, manifest) in [
        (PROVIDER, "provider::make!(S);", true),
        (PROVIDER, "provider::make!(m!());", false),
        (&local_inner, "provider::make!(S);", false),
        (
            "#[macro_export] macro_rules! make { ($t:ty) => { impl $t { fn f() { #[macro_export] macro_rules! assert_eq { () => {} } } } } }",
            "provider::make!(S);",
            false,
        ),
        (
            PROVIDER,
            "use other as provider; provider::make!(S);",
            false,
        ),
        (
            "#[macro_export] macro_rules! make { ($t:ty) => { impl $t {} fn added() {} } }",
            "provider::make!(S);",
            false,
        ),
        (
            "#[macro_export] macro_rules! make { ($t:ty) => { $crate::other!($t); }; () => { impl S {} } }",
            "provider::make!(S);",
            false,
        ),
    ].into_iter().map(|(definition,call,proved)| (definition,call,proved,manifest.as_str()))
        .chain([(PROVIDER,"provider::make!(S);",false,mixed.as_str())]) {
        let code = format!(
            "{call} struct S; impl S {{ methods!(); }}
            mod clause {{ #[derive(Debug)] pub struct Head; pub fn derive() {{}} }}
            #[cfg(test)] mod tests {{
                use crate::clause::{{Head, derive}};
                #[derive(Clone)] struct Input;
                fn run(x: u8) {{ assert_eq!(x, 1); sink(x); }}
            }}"
        );
        let tree = MemoryTree::from([
            ("Cargo.toml", "[workspace]\nmembers=['app','provider']"),
            ("app/Cargo.toml", manifest),
            ("app/src/lib.rs", code.as_str()),
            (
                "provider/Cargo.toml",
                "[package]\nname='local-provider'\nversion='0.1.0'\nedition='2024'\n[lib]\nname='provider'",
            ),
            ("provider/src/lib.rs", definition),
        ]);
        let workspace = Workspace::load(&tree, &["."]).unwrap();
        let analysis = collect(&workspace, 100_000_000, 10_000_000).unwrap();
        let function = analysis.functions().last().unwrap();
        assert_eq!(
            function.facts.unproved.is_empty(),
            proved,
            "{definition} {call}"
        );
    }
}

/// INVARIANT: each form that can declare a name in a body is a local, a fixed name or unproved,
/// and a form that the collector does not model leaves its body unproved.
#[test]
fn every_form_that_declares_a_name_has_a_decided_meaning() {
    use Decided::{Body, Local, Unproved, Written};
    for (source, expected) in [
        // Parameters.
        ("fn f(x: u8) { s(x); }", Local),
        ("fn f(mut x: u8) { s(x); }", Local),
        ("fn f((x, _): (u8, u8)) { s(x); }", Local),
        ("struct S; impl S { fn f(&self, x: u8) { s(x); } }", Local),
        ("trait T { fn f(&self, x: u8) { s(x); } }", Local),
        ("unsafe extern \"C\" fn f(x: ...) { s(x); }", Local),
        ("unsafe extern \"C\" fn f(_: ...) { s(x); }", Written),
        ("async fn f(x: u8) { s(x); }", Local),
        ("const fn f(x: u8) { s(x); }", Local),
        ("fn f<const x: u8>() { s(x); }", Written),
        ("impl<const x: u8> S<x> { fn f() { s(x); } }", Written),
        ("trait T<const x: u8> { fn f() { s(x); } }", Written),
        // Patterns.
        ("fn f() { let x = 1; s(x); }", Local),
        ("fn f() { let x: u8; s(x); }", Local),
        ("fn f() { let ref mut x = 1; s(x); }", Local),
        ("fn f() { let x @ 1 = 1; s(x); }", Local),
        (
            "fn f() { let Some(x) = g() else { return; }; s(x); }",
            Local,
        ),
        ("fn f() { let (Ok(x) | Err(x)) = g(); s(x); }", Local),
        ("fn f() { let S { x } = g(); s(x); }", Local),
        ("fn f() { let S { y: x, .. } = g(); s(x); }", Local),
        ("fn f() { let S { x: _ } = g(); s(x); }", Written),
        ("fn f() { let [x, ..] = g(); s(x); }", Local),
        (
            "fn f() { let S { x, #[cfg(windows)] .. } = g(); s(x); }",
            Unproved,
        ),
        (
            "fn f() { let S { x, #[allow(unused)] .. } = g(); s(x); }",
            Local,
        ),
        ("fn f() { let [x @ ..] = g(); s(x); }", Local),
        ("fn f() { let &x = g(); s(x); }", Local),
        ("fn f() { let m!(y) = g(); s(x); }", Unproved),
        ("fn f() { if let Some(x) = g() { s(x); } }", Local),
        ("fn f() { if g() && let Some(x) = g() { s(x); } }", Local),
        ("fn f() { while let Some(x) = g() { s(x); } }", Local),
        ("fn f() { for x in g() { s(x); } }", Local),
        ("fn f() { match g() { x => s(x), } }", Local),
        ("fn f() { match g() { x if s(x) => {} _ => {} } }", Local),
        (
            "fn f() { match g() { y if let Some(x) = y => s(x), _ => {} } }",
            Local,
        ),
        // Closures.
        ("fn f() { |x: u8| s(x); }", Local),
        ("fn f() { move |x| s(x); }", Local),
        ("fn f() { async |x: u8| s(x); }", Local),
        ("fn f() { for<'a> |x: &'a u8| -> u8 { s(x) }; }", Local),
        // Items, imports and macros of a block.
        ("fn f() { const x: u8 = 1; s(x); }", Written),
        ("fn f() { static x: u8 = 1; s(x); }", Written),
        ("fn f() { fn x() {} s(x); }", Written),
        ("fn f() { struct x; s(x); }", Written),
        ("fn f() { struct x(u8); s(x); }", Written),
        ("fn f() { mod x {} s(x); }", Written),
        ("fn f() { use a::x; s(x); }", Written),
        ("fn f() { use a::*; s(x); }", Unproved),
        ("fn f() { m!(); s(x); }", Unproved),
        ("fn f() { extern \"C\" { m!(); } s(x); }", Unproved),
        ("fn f() { extern \"C\" { fn x(); } s(x); }", Written),
        // A name of a label or a lifetime is no value.
        ("fn f<'x>() { 'x: loop { break 'x; } s(x); }", Written),
        // Syntax that the collector does not model.
        ("fn f() { yield 1; s(x); }", Body),
        ("fn f() { const |y: u8| y; s(x); }", Body),
        ("const async fn f() { s(x); }", Body),
    ] {
        assert_eq!(decided(source), expected, "{source}");
    }
}

/// INVARIANT: an attribute that is not expanded leaves unproved what it can change. Only a
/// module, a file and the crate-wide attributes refuse the report. A false condition removes
/// its own code.
#[test]
fn every_place_of_an_attribute_has_a_decided_meaning() {
    use Decided::{Body, LeftOut, Local, Refused, Unproved, Written};
    // The source around the attribute, and the result for an unknown one and for a false `cfg`.
    for (source, unknown, removed) in [
        ("A fn f(x: u8) { s(x); }", Body, LeftOut),
        (
            "struct S; impl S { A fn f(x: u8) { s(x); } }",
            Body,
            LeftOut,
        ),
        ("trait T { A fn f(x: u8) { s(x); } }", Body, LeftOut),
        (
            "struct S; A impl S { fn f(x: u8) { s(x); } }",
            Body,
            LeftOut,
        ),
        ("A trait T { fn f(x: u8) { s(x); } }", Body, LeftOut),
        ("A struct S; fn f() { s(x); }", Unproved, Written),
        ("A use a::b; fn f() { s(x); }", Unproved, Written),
        (
            "extern \"C\" { A fn g(); } fn f() { s(x); }",
            Unproved,
            Written,
        ),
        ("A mod m { fn f() { s(x); } }", Refused, LeftOut),
        // Only a derive or an attribute of the item itself reads these.
        ("struct S { A y: u8 } fn f() { s(x); }", Written, Written),
        ("enum E { A Y } fn f() { s(x); }", Written, Written),
        ("fn f(A y: u8, x: u8) { s(x); }", Body, Local),
        ("fn f(A x: u8) { s(x); }", Body, Written),
        (
            "struct S; impl S { fn f(A &self, x: u8) { s(x); } }",
            Body,
            Body,
        ),
        (
            "unsafe extern \"C\" fn f(A x: ...) { s(x); }",
            Body,
            Written,
        ),
        ("fn f<A T>(x: u8) { s(x); }", Body, Local),
        (
            "struct S; impl<A T> S { fn f(x: u8) { s(x); } }",
            Body,
            Local,
        ),
        ("trait T<A U> { fn f(x: u8) { s(x); } }", Body, Local),
        ("fn f() { |A x: u8| s(x); }", Unproved, Written),
        ("fn f(x: u8) { A let y = 1; s(x); }", Unproved, Local),
        ("fn f(x: u8) { A g(); s(x); }", Unproved, Local),
        ("fn f(x: u8) { A const Y: u8 = 1; s(x); }", Unproved, Local),
        (
            "fn f(x: u8) { match g() { A 1 => {} _ => s(x), } }",
            Local,
            Local,
        ),
        ("fn f(x: u8) { S { A y: 1, z: s(x) }; }", Local, Local),
        ("fn f() { let S { A x } = g(); s(x); }", Unproved, Written),
        ("fn f(x: u8) { g(A 1); s(x); }", Local, Local),
    ] {
        let unknown_attribute = source.replacen('A', "#[other]", 1);
        assert_eq!(decided(&unknown_attribute), unknown, "{unknown_attribute}");
        let condition = source.replacen('A', "#[cfg(windows)]", 1);
        assert_eq!(decided(&condition), removed, "{condition}");
    }
}

/// INVARIANT: only an attribute that can change a whole module or crate refuses the report, and
/// in a body it opens the names of its block.
#[test]
fn an_attribute_of_a_whole_module_refuses_only_outside_a_body() {
    use Decided::{Local, Refused, Unproved};
    for (source, expected) in [
        ("#![other] fn f(x: u8) { s(x); }", Refused),
        ("#[prelude_import] use a::b; fn f(x: u8) { s(x); }", Refused),
        (
            "#[macro_use] extern crate a; fn f(x: u8) { s(x); }",
            Refused,
        ),
        ("#[macro_use] mod m {} fn f(x: u8) { s(x); }", Local),
        ("fn f(x: u8) { #[other] mod m {} s(x); }", Unproved),
        (
            "fn f(x: u8) { #[prelude_import] use a::b; s(x); }",
            Unproved,
        ),
        (
            "fn f(x: u8) { #[macro_use] extern crate a; s(x); }",
            Unproved,
        ),
    ] {
        assert_eq!(decided(source), expected, "{source}");
    }
}

/// INVARIANT: a documentation comment in a body and a function in the value of a constant are
/// unproved. Neither refuses the report, and each other function is compared.
#[test]
#[expect(
    clippy::unwrap_used,
    reason = "fixture loading and collection must succeed"
)]
fn a_documentation_comment_and_a_function_in_a_constant_leave_the_rest_compared() {
    // The item before the compared function, and the number of its unproved places.
    for (item, unproved) in [
        ("fn g() { //! a\n 1; }", 1),
        ("fn g() { /// a\n let y = 1; }", 1),
        ("fn g() { /// a\n h(1); }", 1),
        ("fn g() { /// a\n 1 }", 1),
        ("fn g() { match 1 { /** a */ _ => {} } }", 1),
        ("fn g() { S { /// a\n y: 1 }; }", 1),
        ("fn g() { |/** a */ y: u8| y; }", 1),
        ("fn g() { /// a\n /// b\n let y = 1; }", 2),
        // Neither of these is a documentation comment of the body.
        ("fn g() { // a\n /* b */ let y = 1; }", 0),
        // The input of a macro is never compared.
        ("fn g() { m! { /// a\n } }", 0),
        ("/// a\n fn g() { let y = 1; }", 0),
        ("const _: () = { mod q { fn m() -> u8 { 1 } } };", 1),
        ("static A: () = { mod q { fn m() {} fn n() {} } };", 2),
        (
            "struct S; impl S { const A: () = { mod q { fn m() {} } }; }",
            1,
        ),
        ("trait T { const A: () = { mod q { fn m() {} } }; }", 1),
        // Unproved also where a condition removes the value, and not indexed without a module.
        (
            "struct S; impl S { #[cfg(windows)] const A: () = { mod q { fn m() {} } }; }",
            1,
        ),
        ("const _: () = { fn m() {} };", 0),
    ] {
        let source = format!("{item} fn f(x: u8) {{ s(x); }}");
        let tree = MemoryTree::from([("Cargo.toml", MANIFEST), ("src/lib.rs", source.as_str())]);
        let workspace = Workspace::load(&tree, &["."]).unwrap();
        let analysis = collect(&workspace, 100_000_000, 10_000_000)
            .map_err(|failure| format!("{source}: {failure:?}"))
            .unwrap();
        let places: usize = analysis
            .functions()
            .iter()
            .map(|function| function.facts.unproved.len())
            .sum();
        assert_eq!(places, unproved, "{source}");
        assert_eq!(decided(&source), Decided::Local, "{source}");
    }
}

/// INVARIANT: an attribute on a parameter is the caller's helper or leaves the body unproved.
/// It never refuses the report, because another function can still be compared.
#[test]
#[expect(
    clippy::unwrap_used,
    reason = "fixture loading and collection must succeed"
)]
fn an_unknown_attribute_on_a_parameter_leaves_only_its_body_unproved() {
    let helper = ["w::wasm=wasm".parse().unwrap()];
    let bare = ["w::wasm".parse().unwrap()];
    for (function, declarations, unproved) in [
        ("fn empty<#[unknown] T>() {}", &helper, 1),
        ("fn empty<#[unknown] 'a>() {}", &helper, 1),
        ("fn empty<#[allow(unused)] T>() {}", &helper, 0),
        ("#[wasm] fn f(#[wasm(x)] a: u32) { a; }", &helper, 0),
        ("#[wasm] fn f(#[other(x)] a: u32) { a; }", &helper, 1),
        ("#[wasm] fn f<#[other] const A: u32>() { A; }", &helper, 1),
        (
            "#[wasm] fn f(#[cfg(windows)] a: u32) { sink(1); }",
            &helper,
            0,
        ),
        (
            "#[wasm] impl<#[other] T> S<T> { fn f() { sink(1); } }",
            &helper,
            1,
        ),
        // The condition cannot be decided, so the parameter may exist or not.
        (
            "fn f(#[cfg(target(os = \"a\"))] a: u32) { sink(1); }",
            &helper,
            1,
        ),
        (
            "fn f<#[cfg(target(os = \"a\"))] T>() { sink(1); }",
            &helper,
            1,
        ),
        (
            "impl<#[cfg(target(os = \"a\"))] T> S<T> { fn f() { sink(1); } }",
            &helper,
            1,
        ),
        (
            "#[wasm] impl<#[wasm] T> S<T> { fn f() { sink(1); } }",
            &helper,
            0,
        ),
        // The field and the later use of the name that it can bind.
        ("fn f(s: S) { let S { #[other] a } = s; a; }", &helper, 2),
        ("fn f(s: S) { let S { a } = s; a; }", &helper, 0),
        (
            "#[wasm] unsafe extern \"C\" fn f(#[other] _: ...) { sink(1); }",
            &helper,
            1,
        ),
        (
            "#[wasm] unsafe extern \"C\" fn f(#[wasm] _: ...) { sink(1); }",
            &helper,
            0,
        ),
        // The parameter of a closure and the use of the name that it can bind.
        ("fn f() { (|#[other] a: u8| a)(7); }", &helper, 2),
        ("fn f() { (|#[wasm] a: u8| a)(7); }", &helper, 0),
        (
            "fn f() { (|#[cfg(windows)] a: u8, b: u8| b)(7); }",
            &helper,
            0,
        ),
        // A block can declare the tool, also after its use.
        (
            "fn f() { #[rustfmt::skip] const T: u8 = 1; let a = 2; }",
            &helper,
            0,
        ),
        (
            "fn f() { { #[rustfmt::skip] const T: u8 = 1; let a = 2; } use a::rustfmt; }",
            &helper,
            1,
        ),
        (
            "fn f() { #[rustfmt::skip] const T: u8 = 1; let a = 2; mod rustfmt {} }",
            &helper,
            1,
        ),
        // The path matches, and its import gives the helper the same name.
        ("#[wasm] fn f(#[wasm(x)] a: u32) { a; }", &bare, 0),
        ("#[wasm] fn f(#[wasm_x] a: u32) { a; }", &bare, 1),
    ] {
        let source = format!("use w::wasm; {function}");
        let tree = MemoryTree::from([("Cargo.toml", MANIFEST), ("src/lib.rs", source.as_str())]);
        let workspace = Workspace::load(&tree, &["."]).unwrap();
        let analysis = collect_with(
            &workspace,
            100_000_000,
            10_000_000,
            Derives::new(declarations),
        )
        .unwrap();
        let facts = &analysis.functions()[0].facts;
        assert_eq!(facts.unproved.len(), unproved, "{source}");
    }
}

/// INVARIANT: an import that brings in no value leaves a prelude constant of the name in
/// scope, so a pattern of that name compares and binds nothing.
#[test]
#[expect(
    clippy::unwrap_used,
    reason = "fixture loading and collection must succeed"
)]
fn a_type_import_does_not_hide_a_prelude_constant_from_a_pattern() {
    for (items, binds) in [
        ("", false),
        ("use self as None; use self as _;", false),
        ("use {self as None};", false),
        (
            "mod kinds { pub struct None { pub a: u8 } } use kinds::None;",
            false,
        ),
        (
            "mod kinds { pub mod None {} } use kinds::None::{self};",
            false,
        ),
        ("mod kinds { pub fn None() {} } use kinds::None;", true),
        (
            "#![no_implicit_prelude] mod kinds { pub struct None { pub a: u8 } } use kinds::None;",
            true,
        ),
    ] {
        let source = format!("{items} fn f() {{ match 1 {{ None => 1, _ => 2 }}; }}");
        let tree = MemoryTree::from([("Cargo.toml", MANIFEST), ("src/lib.rs", source.as_str())]);
        let workspace = Workspace::load(&tree, &["."]).unwrap();
        let analysis = collect(&workspace, 100_000_000, 10_000_000).unwrap();
        let facts = &analysis.functions().last().unwrap().facts;
        assert!(facts.unproved.is_empty(), "{source}");
        // The function itself is the first declaration.
        assert_eq!(facts.declarations.len() > 1, binds, "{source}");
    }
}

/// Whether every name is proved in a function of the crate root beside `items`.
#[expect(
    clippy::unwrap_used,
    reason = "fixture loading and collection must succeed"
)]
fn names_are_proved(items: &str, declarations: &[super::super::ImplementationsOnlyMacro]) -> bool {
    let source = format!("{items} fn f() -> u8 {{ n }}");
    let tree = MemoryTree::from([("Cargo.toml", MANIFEST), ("src/lib.rs", source.as_str())]);
    let workspace = Workspace::load(&tree, &["."]).unwrap();
    let derives = Derives::new(declarations);
    let analysis = collect_with(&workspace, 100_000_000, 10_000_000, derives).unwrap();
    let function = analysis.functions().last().unwrap();
    function.facts.unproved.is_empty()
}

/// INVARIANT: a macro is taken as a built-in one only when nothing in the source replaces its
/// name or the crate that its path starts at. A replaced one can declare names beside its item.
#[test]
#[expect(clippy::unwrap_used, reason = "the declaration must parse")]
fn a_replaced_built_in_macro_leaves_open_the_names_beside_its_item() {
    let test = ["other::test".parse().unwrap()];
    for (items, declarations, proved) in [
        // Another item can stand where the path of a built-in macro starts.
        (
            "mod core { pub mod hash { pub use evil::Hash; } } #[derive(core::hash::Hash)] struct S;",
            &[][..],
            false,
        ),
        (
            "mod core { pub mod hash { pub use evil::Hash; } } use core::hash::Hash; #[derive(Hash)] struct S;",
            &[],
            false,
        ),
        (
            "extern crate evil as core; #[derive(core::hash::Hash)] struct S;",
            &[],
            false,
        ),
        (
            "extern crate core; #[derive(core::hash::Hash)] struct S;",
            &[],
            true,
        ),
        (
            "mod rustfmt { pub use evil::skip; } #[rustfmt::skip] struct S;",
            &[],
            false,
        ),
        ("#[rustfmt::skip] struct S;", &[], true),
        // The attribute of a module is read around the module, not inside it.
        ("#[rustfmt::skip] mod t { pub mod rustfmt {} }", &[], true),
        // An import replaces a macro of the prelude for every item of its module.
        ("use other::test; #[test] fn a() {}", &[], false),
        ("use other::test; #[test] fn a() {}", &test, true),
        ("mod m { use other::test; } #[test] fn a() {}", &[], true),
        (
            "use other::test; #[cfg(windows)] #[test] fn a() {}",
            &[],
            true,
        ),
        (
            "use other::global_allocator; #[global_allocator] static A: u8 = 1;",
            &[],
            false,
        ),
        ("#[global_allocator] static A: u8 = 1;", &[], true),
        ("use other::derive; #[derive(Clone)] struct S;", &[], false),
        (
            "mod m { pub fn derive() {} } use m::derive; #[derive(Clone)] struct S;",
            &[],
            true,
        ),
        (
            "mod m { pub fn test() {} } use m::test; #[test] fn a() {}",
            &[],
            true,
        ),
        (
            "mod m { pub fn test() {} pub use external::test; } use m::test; #[test] fn a() {}",
            &[],
            false,
        ),
        (
            "mod m { pub fn derive() {} pub use external::derive; } use m::derive; #[derive(Clone)] struct S;",
            &[],
            false,
        ),
        // A macro of the crate root can supply another `std` where the compiler supplies none.
        (
            "#![no_std] #[derive(std::fmt::Debug)] struct S;",
            &[],
            false,
        ),
        (
            "#![no_std] use std::fmt::Debug; #[derive(Debug)] struct S;",
            &[],
            false,
        ),
        (
            "#![no_std] #[derive(core::fmt::Debug)] struct S;",
            &[],
            true,
        ),
        // Without the prelude, a bare name is no macro of it.
        ("#![no_implicit_prelude] #[test] fn a() {}", &[], false),
        (
            "#![no_implicit_prelude] #[rustfmt::skip] fn a() {}",
            &[],
            true,
        ),
    ] {
        assert_eq!(names_are_proved(items, declarations), proved, "{items}");
    }
    assert_eq!(
        decided(
            "mod clause { pub fn derive() {} } #[cfg(test)] mod tests { use crate::clause::derive; #[derive(Clone)] struct S; #[test] fn f(x: u8) { s(x) } }"
        ),
        Decided::Local
    );
}

/// Collect the last function of `items` and a body that holds `statements` before a proved
/// region.
#[expect(
    clippy::unwrap_used,
    clippy::string_slice,
    reason = "fixture loading and collection must succeed"
)]
fn only_these_names_are_unproved(
    items: &str,
    parameter: &str,
    statements: &str,
    unproved: &[&str],
) {
    const PROVED: &str = "sink(other + 1)";
    let source = format!("{items} fn f({parameter}other: u8) {{ {statements} {PROVED} }}");
    let tree = MemoryTree::from([("Cargo.toml", MANIFEST), ("src/lib.rs", source.as_str())]);
    let workspace = Workspace::load(&tree, &["."]).unwrap();
    let analysis = collect(&workspace, 100_000_000, 10_000_000).unwrap();
    let function = analysis.functions().last().unwrap();
    let names = function
        .facts
        .unproved
        .iter()
        .map(|name| &source[name.span.start..name.span.end])
        .collect::<Vec<_>>();
    assert_eq!(names, unproved, "{source}");
    let meter = Meter::new(1_000_000, 1_000_000);
    region(function, PROVED, &meter);
    let body = regions::admit(
        function.source,
        &function.facts,
        &function.tokens,
        function.facts.body,
        &meter,
    )
    .unwrap();
    // An unexpanded macro is opaque by itself, and no case here holds only a macro.
    assert_eq!(body.is_some(), unproved.is_empty(), "{source}");
}

/// INVARIANT: a name without a proved meaning stays out of every region, together with its
/// later uses, and a region beside it is still admitted.
#[test]
fn a_name_without_a_proved_meaning_refuses_only_the_regions_that_hold_it() {
    // Items, the parameter, the statements, and the names that are not proved.
    for (items, parameter, statements, unproved) in [
        ("use a::n;", "", "let n = 1; sink(n);", &["n", "n"][..]),
        ("use a::n; use b::n;", "", "sink(n);", &["n"]),
        ("use a::n; const n: u8 = 3;", "", "sink(n);", &["n"]),
        // The configuration leaves the import out, and nothing else declares the name.
        ("#[cfg(feature = \"x\")] use a::n;", "", "sink(n);", &[]),
        ("", "n: u8, ", "{ use a::n; sink(n) };", &["n"]),
        ("", "n: u8, ", "let _ = const { use a::n; n };", &["n"]),
        ("", "n: u8, ", "{ make!(); sink(n) };", &["sink", "n"]),
        ("", "n: u8, ", "{ use a::*; S { n } };", &["n"]),
        // One alternative can name a constant that the other one does not have.
        ("", "", "{ use a::*; if let A | B = 1 {} };", &["A", "B"]),
        // A control marker shares the first byte of a name that is not proved.
        ("", "", "{ make!(); [1; N] };", &["N"]),
        ("", "", "{ [1; N]; make!(); };", &["N"]),
        // A fixed name accepts none of these forms, so each one binds.
        ("use a::n;", "", "let mut n = 1; sink(n);", &[]),
        ("use a::n;", "", "let n @ 1 = 1; sink(n);", &[]),
        ("use a::n;", "", "let ref n = 1; sink(n);", &[]),
        // The newer binding hides the pattern name that is not proved.
        (
            "use a::n;",
            "",
            "let n = 1; let mut n = 2; sink(n);",
            &["n"],
        ),
        // A pattern macro can bind each name of its scope.
        (
            "",
            "",
            "if let m!(n) = 1 { sink(n) };",
            &["m!(n)", "sink", "n"],
        ),
        ("", "", "if let m!(n) | n = 1 {};", &["m!(n)", "n"]),
        ("", "", "if let Some(n) = 1 { sink(n) };", &[]),
    ] {
        only_these_names_are_unproved(items, parameter, statements, unproved);
    }
}

/// INVARIANT: the source index settles a pattern that has an imported name only when the text
/// of the item's home module proves every value of that name. A case has the items, the
/// statements, and the names that are not proved.
#[test]
fn an_imported_pattern_name_is_proved_only_by_a_home_module_that_shows_its_values() {
    for (items, statements, unproved) in [
        // The index settles an import whose home module shows all of its values.
        (
            "mod m { pub fn n() {} } use m::n;",
            "let n = 1; sink(n);",
            &[][..],
        ),
        (
            "mod m { pub mod n {} } use m::n;",
            "let n = 1; sink(n);",
            &[],
        ),
        ("mod m { pub struct n; } use m::n;", "if let n = 1 {};", &[]),
        (
            "mod m { #[derive(Debug)] pub struct S; pub const n: u8 = 1; } use m::n;",
            "if let n = 1 {};",
            &[],
        ),
        (
            "mod m { pub mod n {} } use m::n::{self};",
            "let n = 1;",
            &[],
        ),
        ("use a::n::{self as n};", "let n = 1;", &[]),
        (
            "#[cfg(unix)] mod m { pub fn n() {} } #[cfg(windows)] mod m {} use m::n;",
            "let n = 1;",
            &["n"],
        ),
        // Each of these can declare another value of the name, or none at all.
        (
            "mod m { pub fn n() {} make!(); } use m::n;",
            "let n = 1;",
            &["n"],
        ),
        (
            "mod m { pub fn n() {} use a::*; } use m::n;",
            "let n = 1;",
            &["n"],
        ),
        (
            "mod m { #[cfg(windows)] pub fn n() {} } use m::n;",
            "let n = 1;",
            &["n"],
        ),
        (
            "mod m { use other::test; #[test] fn a() {} pub fn n() {} } use m::n;",
            "let n = 1;",
            &["n"],
        ),
        (
            "mod m { use other::derive; #[derive(Debug)] struct S; pub fn n() {} } use m::n;",
            "let n = 1;",
            &["n"],
        ),
        (
            "mod m { mod core {} use core::fmt::Debug; #[derive(Debug)] struct S; pub fn n() {} } use m::n;",
            "let n = 1;",
            &["n"],
        ),
        (
            "mod m { #[test] fn a() {} pub fn n() {} } use m::n;",
            "let n = 1;",
            &[],
        ),
        (
            "mod m { #[derive(Other)] pub struct S; pub fn n() {} } use m::n;",
            "let n = 1;",
            &["n"],
        ),
        (
            "mod m { pub use k::n; pub mod k { pub fn n() {} } } use m::n;",
            "let n = 1;",
            &["n"],
        ),
        // The index has another item under the name of the block import.
        (
            "mod m { pub fn n() {} } mod k { pub const n: u8 = 1; } use m::n;",
            "use k::n; let n = 1;",
            &["n"],
        ),
    ] {
        only_these_names_are_unproved(items, "", statements, unproved);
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
fn actual_workspace_collection_keeps_every_reach_and_verifies_checked_embedded_regions() {
    let shared = "fn small(input: i32) { let x = input + 1; sink(x, x); }\nfn large(other: i32) { let earlier = 9; log(earlier); let renamed = other + 1; sink(renamed, renamed); tail(); }";
    let tree = MemoryTree::from([
        ("Cargo.toml", MANIFEST),
        (
            "src/lib.rs",
            "#![no_implicit_prelude]\n#[path = \"shared.rs\"] pub mod library;",
        ),
        (
            "src/main.rs",
            "#![no_implicit_prelude]\n#[path = \"shared.rs\"] mod binary; fn main() {}",
        ),
        ("src/shared.rs", shared),
    ]);
    let workspace = Workspace::load(&tree, &["."]).unwrap();
    let analysis = collect(&workspace, 100_000_000, 10_000_000).unwrap();
    assert_eq!(analysis.functions().len(), 3);
    let functions = analysis
        .functions()
        .iter()
        .filter(|function| function.origin.source().unwrap().0.path.as_str() == "src/shared.rs")
        .collect::<Vec<_>>();
    assert_eq!(functions.len(), 2);
    for function in &functions {
        let (file, owners) = function.origin.source().unwrap();
        assert!(std::ptr::eq(file, workspace.file(&file.path).unwrap()));
        assert!(std::ptr::eq(function.source, file.text.as_str()));
        assert_eq!(owners.len(), 2);
        assert_ne!(owners[0].target, owners[1].target);
        for owner in owners {
            assert!(std::ptr::eq(*owner, workspace.item(owner.id).unwrap()));
            assert_eq!(
                owner.body.as_ref().unwrap().start_byte,
                function.facts.body.start
            );
            assert_eq!(
                owner.body.as_ref().unwrap().end_byte,
                function.facts.body.end
            );
        }
    }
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
    let small = region(
        functions[0],
        "let x = input + 1; sink(x, x);",
        analysis.meter(),
    );
    let large = region(
        functions[1],
        "let renamed = other + 1; sink(renamed, renamed);",
        analysis.meter(),
    );
    assert!(proof::same(&small, &large, analysis.meter()).unwrap());

    assert!(matches!(
        regions::admit(
            functions[0].source,
            &functions[0].facts,
            &functions[0].tokens,
            Span { start: 0, end: 0 },
            analysis.meter(),
        ),
        Err(Refusal::Invariant(_))
    ));
    crate::embedded::coordinates::fixture::check();
    native_spans::fixture::check();

    verify_lexical_provenance_and_original_prefix_spans();
    verify_attributed_range_extent();
}

#[cfg_attr(
    test,
    expect(
        clippy::unwrap_used,
        reason = "a failed fixture operation is a test failure at the point of use"
    )
)]
fn verify_attributed_range_extent() {
    for (expression, semi) in [
        ("0..1", true),
        ("#[allow(unused)] 0..1", true),
        ("#[allow(unused)] ..=1", false),
        ("#[allow(unused)] 0..", false),
        ("|| { #[allow(unused)] 0..1 }", true),
        ("[0; { #[allow(unused)] 0..1 }]", true),
        ("0 as builtin # opaque()", true),
    ] {
        let ending = if semi { ";" } else { "" };
        let source = format!("#![no_implicit_prelude]\nfn helper() {{ {expression}{ending} }}");
        let tree = MemoryTree::from([("Cargo.toml", MANIFEST), ("src/lib.rs", source.as_str())]);
        let workspace = Workspace::load(&tree, &["."]).unwrap();
        let analysis = collect(&workspace, 100_000_000, 10_000_000).unwrap();
        let facts = &analysis.functions()[0].facts;
        assert!(
            facts
                .expressions
                .iter()
                .any(|span| { source.get(span.start..span.end) == Some(expression) }),
            "expression extent must cover original source: {expression}"
        );
        let statement = format!("{expression}{ending}");
        assert!(facts.statements.iter().any(|statement_span| {
            let span = statement_span.span;
            source.get(span.start..span.end) == Some(statement.as_str())
        }));
        let entry = if expression.starts_with("||") {
            Some(("closure", expression))
        } else if expression.starts_with("[0;") {
            Some(("repeat-length", "{ #[allow(unused)] 0..1 }"))
        } else {
            None
        };
        if let Some((opcode, expected)) = entry {
            assert!(facts.annotations.iter().any(|annotation| {
                annotation.marker
                    && annotation.occurrence.fixed == Some(opcode)
                    && source.get(annotation.anchor.start..annotation.anchor.end) == Some(expected)
            }));
        }
    }
}

#[cfg_attr(
    test,
    expect(
        clippy::panic,
        clippy::string_slice,
        clippy::unwrap_used,
        reason = "a failed prerequisite or unexpected observation must fail this test at the point of use"
    )
)]
fn verify_lexical_provenance_and_original_prefix_spans() {
    // Report provenance follows each actual lexical module, including methods
    // whose enclosing generic-value frame is above the module frame.
    let source = "#![no_std]\nfn root() {} mod inner { #![no_implicit_prelude] fn child() {} struct S; impl S { fn method(&self) {} } trait T { fn default() {} } }";
    let tree = MemoryTree::from([("Cargo.toml", MANIFEST), ("src/lib.rs", source)]);
    let workspace = Workspace::load(&tree, &["."]).unwrap();
    let analysis = collect(&workspace, 100_000_000, 10_000_000).unwrap();
    assert_eq!(analysis.functions().len(), 4);
    for function in analysis.functions() {
        let Origin::Source {
            workspace: actual,
            owners,
            profile,
            ..
        } = &function.origin
        else {
            panic!("workspace collection must retain actual source provenance")
        };
        assert!(std::ptr::eq(*actual, &raw const workspace));
        assert_eq!(profile.edition(), 2024);
        for owner in owners {
            assert_eq!(profile.flags(), (owner.name.as_str() != "root", true));
            assert!(std::ptr::eq(*owner, actual.item(owner.id).unwrap()));
            assert_eq!(actual.target_edition(owner.target), Some(profile.edition()));
        }
    }
    let mut refused = Vec::new();
    for prefix in [
        "\u{feff}",
        "#!fixture-data\n",
        "\u{feff}#! fixture données\r\n",
    ] {
        let source = format!(
            "{prefix}#![no_implicit_prelude]\nfn helper(input:i32) {{ let café=input+1; sink(café); }}"
        );
        let tree = MemoryTree::from([("Cargo.toml", MANIFEST), ("src/lib.rs", source.as_str())]);
        let workspace = Workspace::load(&tree, &["."]).unwrap();
        match collect(&workspace, 100_000_000, 10_000_000) {
            Ok(analysis) => {
                let function = &analysis.functions()[0];
                assert_eq!(
                    &source[function.facts.body.start..function.facts.body.end],
                    "{ let café=input+1; sink(café); }"
                );
                for (atom, span) in function.tokens.atoms.iter().zip(&function.tokens.spans) {
                    if !atom.spelling.is_empty() {
                        assert_eq!(source.get(span.start..span.end), Some(atom.spelling));
                    }
                }
            }
            Err(error) => refused.push(format!("{prefix:?}: {error}")),
        }
    }
    assert!(
        refused.is_empty(),
        "valid original source prefixes refused: {refused:?}"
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
fn actual_impl_and_trait_const_generics_remain_fixed_in_method_bodies() {
    let source = "#![no_implicit_prelude]\nstruct S<const N: usize> { values: [u8; N] }\nimpl<const N: usize> S<N> { fn helper(&self, input: usize) { let N = input; sink(self, N); } }\ntrait T<const M: usize> { fn default(&mut self, input: usize) { let M = input; sink(self, M); } }";
    let tree = MemoryTree::from([("Cargo.toml", MANIFEST), ("src/lib.rs", source)]);
    let workspace = Workspace::load(&tree, &["."]).unwrap();
    let analysis = collect(&workspace, 100_000_000, 10_000_000).unwrap();
    assert_eq!(analysis.functions().len(), 2);
    for (function, (name, kind)) in analysis.functions().iter().zip([
        ("N", SymbolKind::InherentMethod),
        ("M", SymbolKind::TraitDefaultMethod),
    ]) {
        let (_, owners) = function.origin.source().unwrap();
        assert!(owners.iter().all(|owner| owner.kind == kind));
        let fixed = function
            .tokens
            .atoms
            .iter()
            .filter(|atom| atom.spelling == name)
            .collect::<Vec<_>>();
        assert_eq!(fixed.len(), 2);
        assert!(fixed.iter().all(|atom| atom.occurrence.is_none()));
        let receiver = function
            .tokens
            .atoms
            .iter()
            .find(|atom| atom.spelling == "self")
            .unwrap()
            .occurrence
            .unwrap();
        let declaration = function.facts.declarations[receiver.binding];
        assert_eq!(declaration.family, proof::Family::Receiver);
        assert!(declaration.byte < function.facts.body.start);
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
fn empty_body_attributes_and_pruned_original_functions_cannot_become_accepted_owners() {
    for source in [
        "fn allowed<'a, T>() {}",
        "#[allow(unused)] fn allowed<#[allow(unused)] T>() {}",
        "async fn empty() {}",
        "const fn empty() {}",
        // The index holds the function of a block module; the body around it accounts for it.
        "fn outer() { mod inner { pub fn local(n: u8) -> u8 { n + 1 } } }",
    ] {
        let tree = MemoryTree::from([("Cargo.toml", MANIFEST), ("src/lib.rs", source)]);
        let workspace = Workspace::load(&tree, &["."]).unwrap();
        assert_eq!(
            collect(&workspace, 100_000_000, 10_000_000)
                .unwrap()
                .functions()
                .len(),
            1
        );
    }
    // The load prunes both functions. The census leaves the first out too, but keeps the
    // second, which then has no indexed owner.
    for (predicate, admitted) in [("feature = \"inactive\"", true), ("unix", false)] {
        let root = format!("#[cfg({predicate})] fn hidden() {{}}\nfn visible() {{}}");
        let tree = MemoryTree::from([("Cargo.toml", MANIFEST), ("src/lib.rs", root.as_str())]);
        let declared = raf_source::DeclaredConfiguration::new(
            raf_source::DeclaredCfg::complete("without-inactive-feature", &[]),
            &[],
            raf_source::TargetKind::Lib,
            "fixture",
        );
        let workspace = Workspace::load_configured_target(
            &tree,
            &raf_source::RelPath::new("Cargo.toml").unwrap(),
            declared,
            &raf_source::LoadOptions::default(),
        )
        .unwrap();
        assert!(!workspace.items().any(|item| item.name == "hidden"));
        assert!(workspace.files().next().unwrap().text.contains("fn hidden"));
        let result = collect(&workspace, 100_000_000, 10_000_000);
        if admitted {
            let analysis = result.unwrap();
            assert_eq!(
                (analysis.functions().len(), analysis.left_out.len()),
                (1, 1)
            );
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
}

/// INVARIANT: code that the configuration leaves out is recorded, binds no name and is in
/// no region. Code that an unexpanded attribute can replace is unproved, and the code
/// beside either one is still compared.
#[test]
#[expect(
    clippy::unwrap_used,
    clippy::string_slice,
    reason = "fixture loading and collection must succeed"
)]
fn code_in_a_body_is_kept_left_out_or_unproved_by_its_attributes() {
    const PROVED: &str = "sink(other + 1)";
    for (statements, left_out, unproved) in [
        (
            "#[cfg(all(test, target_os = \"linux\"))] let n = 1;",
            &[][..],
            &[][..],
        ),
        ("#[cfg_attr(any(), unknown)] let n = 1;", &[], &[]),
        ("#[cfg_attr(test, allow(unused))] let n = 1;", &[], &[]),
        (
            "#[cfg(any())] let other = 2;",
            &["#[cfg(any())] let other = 2;"],
            &[],
        ),
        (
            "#[cfg_attr(test, cfg(any()))] let other = 2;",
            &["#[cfg_attr(test, cfg(any()))] let other = 2;"],
            &[],
        ),
        // The parser holds the attribute on `n`, and the compiler removes the assignment.
        ("#[cfg(windows)] n = 3;", &["#[cfg(windows)] n = 3;"], &[]),
        // The names of a removed macro cannot open the block.
        (
            "#[cfg(not(test))] make!();",
            &["#[cfg(not(test))] make!();"],
            &[],
        ),
        ("#[cfg(any())] use a::*;", &["#[cfg(any())] use a::*;"], &[]),
        ("sink(#[cfg(any())] 1, 2);", &["#[cfg(any())] 1"], &[]),
        (
            "match 1 { #[cfg(any())] 1 => 2, _ => 3 };",
            &["#[cfg(any())] 1 => 2"],
            &[],
        ),
        (
            "S { #[cfg(any())] a: 1, b: 2 };",
            &["#[cfg(any())] a: 1"],
            &[],
        ),
        (
            "let S { #[cfg(any())] a, b } = 1;",
            &["#[cfg(any())] a"],
            &[],
        ),
        ("sink(#[unknown] 1, 2);", &[], &["#[unknown] 1"]),
        (
            "sink(#[cfg_attr(test, unknown)] 1);",
            &[],
            &["#[cfg_attr(test, unknown)] 1"],
        ),
        // Left out wins, as the compiler decides `cfg` before it expands an attribute.
        (
            "sink(#[unknown] #[cfg(any())] 1);",
            &["#[unknown] #[cfg(any())] 1"],
            &[],
        ),
    ] {
        let source = format!("fn f(other: u8) {{ {statements} {PROVED} }}");
        let tree = MemoryTree::from([("Cargo.toml", MANIFEST), ("src/lib.rs", source.as_str())]);
        let workspace = Workspace::load(&tree, &["."]).unwrap();
        let analysis = collect(&workspace, 100_000_000, 10_000_000).unwrap();
        let function = &analysis.functions()[0];
        let text = |span: Span| &source[span.start..span.end];
        let removed = function.facts.left_out.iter().map(|span| text(*span));
        assert_eq!(removed.collect::<Vec<_>>(), left_out, "{source}");
        let open = function.facts.unproved.iter().map(|code| text(code.span));
        assert_eq!(open.collect::<Vec<_>>(), unproved, "{source}");
        let meter = Meter::new(1_000_000, 1_000_000);
        region(function, PROVED, &meter);
        let body = regions::admit(
            function.source,
            &function.facts,
            &function.tokens,
            function.facts.body,
            &meter,
        )
        .unwrap();
        assert_eq!(
            body.is_some(),
            left_out.is_empty() && unproved.is_empty(),
            "{source}"
        );
    }
}

/// INVARIANT: `#[test]` keeps a body as written, unless an import can replace the built-in.
/// An unknown attribute on a method leaves only that body unproved.
#[test]
#[expect(
    clippy::unwrap_used,
    reason = "fixture loading and collection must succeed"
)]
fn an_attribute_of_a_function_decides_whether_its_body_is_compared() {
    for (source, unproved) in [
        ("#[test] #[ignore] #[should_panic] fn f() { sink(1) }", 0),
        ("use a::test; #[test] fn f() { sink(1) }", 1),
        ("use a::test; mod inner { #[test] fn f() { sink(1) } }", 0),
        (
            "struct S {} impl S { #[unknown] fn f() { sink(1) } fn g() {} }",
            1,
        ),
        ("trait T { #[unknown] fn f() { sink(1) } fn g() {} }", 1),
    ] {
        let tree = MemoryTree::from([("Cargo.toml", MANIFEST), ("src/lib.rs", source)]);
        let workspace = Workspace::load(&tree, &["."]).unwrap();
        let analysis = collect(&workspace, 100_000_000, 10_000_000).unwrap();
        let open = analysis
            .functions()
            .iter()
            .filter(|function| {
                let facts = &function.facts;
                let whole = facts.unproved.iter().any(|code| code.span == facts.body);
                assert_eq!(
                    whole,
                    facts.expressions.is_empty() && !facts.opaque.is_empty()
                );
                whole
            })
            .count();
        assert_eq!(open, unproved, "{source}");
    }
}
