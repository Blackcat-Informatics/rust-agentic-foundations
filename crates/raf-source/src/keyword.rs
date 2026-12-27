// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! The keywords of the language, for the scanners that read every word of a
//! workspace.
//!
//! The words are byte-string patterns, which compile to a decision on the
//! length and the bytes without a call for each word. A search of a list calls
//! a comparison for each entry, and a build without optimization keeps every
//! one of those calls.

/// What a keyword is to a path.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Keyword {
    /// `crate`, `self` or `super`, which start a path.
    PathStart,
    /// `Self`, which starts a path read in its impl block or trait.
    SelfType,
    /// Strict or reserved from this edition on, and no segment of a path.
    Since(u16),
}

/// The keyword that `word` is in some edition, strict or reserved.
pub(crate) fn keyword(word: &str) -> Option<Keyword> {
    Some(match word.as_bytes() {
        b"crate" | b"self" | b"super" => Keyword::PathStart,
        b"Self" => Keyword::SelfType,
        b"abstract" | b"as" | b"become" | b"box" | b"break" | b"const" | b"continue" | b"do"
        | b"else" | b"enum" | b"extern" | b"false" | b"final" | b"fn" | b"for" | b"if"
        | b"impl" | b"in" | b"let" | b"loop" | b"macro" | b"match" | b"mod" | b"move" | b"mut"
        | b"override" | b"priv" | b"pub" | b"ref" | b"return" | b"static" | b"struct"
        | b"trait" | b"true" | b"type" | b"typeof" | b"unsafe" | b"unsized" | b"use"
        | b"virtual" | b"where" | b"while" | b"yield" => Keyword::Since(2015),
        b"async" | b"await" | b"dyn" | b"try" => Keyword::Since(2018),
        b"gen" => Keyword::Since(2024),
        _ => return None,
    })
}
