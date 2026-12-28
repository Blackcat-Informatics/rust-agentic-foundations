// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! The one pattern set for issue and pull request numbers and for
//! development-process wording.
//!
//! The patterns are a small hand-made matcher, so no pattern-matching crate
//! is needed. [`banned_in_line`] judges one line of text. The repository
//! gates and the `issue-reference` rule of [`Workplan::check`](crate::Workplan::check)
//! both call it, so there is a single definition of what such a reference is.
//!
//! Split the phrases that match their own source across literals and join
//! them at compile time.

use std::fmt;

use raf_okf::Location;

use crate::Finding;
use crate::finding::kind;

/// Why a line is banned.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum Banned {
    /// An issue or pull request number or link.
    IssueNumber,
    /// Wording that refers to the development process that produced a file.
    ProcessWording,
}

impl Banned {
    /// The reason, as a phrase.
    #[must_use]
    pub fn description(self) -> &'static str {
        match self {
            Self::IssueNumber => "issue or pull request number",
            Self::ProcessWording => "development-process wording",
        }
    }
}

impl fmt::Display for Banned {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.description())
    }
}

/// Phrases that mark development-process wording (matched case-insensitively).
const PROCESS_PHRASES: [&str; 3] = [
    concat!("this", " issue"),
    concat!("per the", " plan"),
    concat!("this", " branch"),
];

fn is_word(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

/// The character before byte offset `index`, if any.
fn char_before(line: &str, index: usize) -> Option<char> {
    line.get(..index).and_then(|s| s.chars().next_back())
}

/// The prefix and its following digit are ASCII. Case folding for issue
/// numbers must preserve offsets into the original line.
fn numbered_form_hit(line: &str, prefix: &str, word_start: bool) -> bool {
    line.match_indices(prefix).any(|(index, _)| {
        (!word_start || !char_before(line, index).is_some_and(is_word))
            && line
                .as_bytes()
                .get(index + prefix.len())
                .is_some_and(u8::is_ascii_digit)
    })
}

fn issue_number(line: &str, lower: &str) -> bool {
    if hash_number(line)
        || pull_request_label(line)
        || ["/issues/", "/pull/", "CHANGE-"]
            .iter()
            .any(|prefix| numbered_form_hit(line, prefix, false))
    {
        return true;
    }
    let folded;
    let ascii = if line.is_ascii() {
        lower
    } else {
        folded = line.to_ascii_lowercase();
        &folded
    };
    ["issue ", "gh-", "pull request "]
        .iter()
        .any(|prefix| numbered_form_hit(ascii, prefix, true))
}

/// A `PR` label followed by a number, with or without a space or hash, and
/// with a non-word character before `PR`.
fn pull_request_label(line: &str) -> bool {
    line.match_indices("PR").any(|(index, _)| {
        if char_before(line, index).is_some_and(is_word) {
            return false;
        }
        let rest = line.get(index + 2..).unwrap_or_default();
        let rest = rest.strip_prefix(' ').unwrap_or(rest);
        let rest = rest.strip_prefix('#').unwrap_or(rest);
        rest.chars().next().is_some_and(|c| c.is_ascii_digit())
    })
}

/// An acceptance-criterion label: `AC` and digits, delimited by non-word text.
fn acceptance_label(lower: &str) -> bool {
    lower.match_indices("ac").any(|(index, _)| {
        let rest = lower.get(index + 2..).unwrap_or_default();
        let digits = rest.chars().take_while(char::is_ascii_digit).count();
        digits > 0
            && !char_before(lower, index).is_some_and(is_word)
            && !rest.chars().nth(digits).is_some_and(is_word)
    })
}

/// "the plan" followed by any one character and `s` (a possessive).
fn plan_possessive(lower: &str) -> bool {
    let needle = "the plan";
    lower.match_indices(needle).any(|(index, _)| {
        let mut rest = lower
            .get(index + needle.len()..)
            .unwrap_or_default()
            .chars();
        rest.next().is_some() && rest.next() == Some('s')
    })
}

/// A `#` followed by one to five decimal digits that reads as a reference.
///
/// The character before `#` must not be `&` or `#`; a word character before
/// it (a cross-repository reference, or a keyword with no space) does not
/// spare the token. The run of word characters after `#` must be one to five
/// digits, so a letter a-f (a hex colour such as `#1f2`) or a longer run
/// (`#123456`) is spared. A three- or four-digit token is also spared when it
/// directly follows `"` or `'`, which is how a colour attribute value is
/// written in markup. After `:` or a space only a token with a hex letter is
/// spared, so an all-digit token after a keyword and a colon, or an all-digit
/// CSS colour, fails closed; write such a colour with letters or as `#112233`.
fn hash_number(line: &str) -> bool {
    line.match_indices('#').any(|(index, _)| {
        let before = char_before(line, index);
        if before.is_some_and(|c| c == '&' || c == '#') {
            return false;
        }
        let rest = line.get(index + 1..).unwrap_or_default();
        let mut digits = 0;
        for c in rest.chars().take_while(|c| is_word(*c)) {
            if !c.is_ascii_digit() || digits == 5 {
                return false;
            }
            digits += 1;
        }
        let colour_context = matches!(before, Some('"' | '\''));
        digits > 0 && !((3..=4).contains(&digits) && colour_context)
    })
}

fn has_digit(bytes: &[u8]) -> bool {
    // A fixed-width reduction lets the compiler compare a whole block
    // with SIMD. The tail uses the same predicate on individual bytes.
    let (blocks, tail) = bytes.as_chunks::<16>();
    blocks.iter().any(|block| {
        block
            .iter()
            .fold(false, |found, byte| found | byte.is_ascii_digit())
    }) || tail.iter().any(u8::is_ascii_digit)
}

/// Why a line is banned, or `None` when it is clean.
///
/// A line is banned when it holds an issue or pull request number (a hash and
/// up to five digits, an issue or pull request label with a number, a tracker
/// link) or wording that refers to the development process (a task number, an
/// acceptance label, a reference to a plan or a branch). A colour written as a
/// hexadecimal triple and numbers in prose are not references.
#[must_use]
pub fn banned_in_line(line: &str) -> Option<Banned> {
    let digits = has_digit(line.as_bytes());
    if !digits && !line.contains(' ') {
        return None;
    }
    let lower = line.to_lowercase();
    if digits && issue_number(line, &lower) {
        return Some(Banned::IssueNumber);
    }
    let process = PROCESS_PHRASES.iter().any(|phrase| lower.contains(phrase))
        || plan_possessive(&lower)
        || (digits && (numbered_form_hit(&lower, "task ", false) || acceptance_label(&lower)));
    process.then_some(Banned::ProcessWording)
}

/// The `issue-reference` findings of the text of the file `file`: one for each
/// line [`banned_in_line`] bans.
pub(crate) fn scan(file: &str, text: &str, out: &mut Vec<Finding>) {
    for (index, line) in text.lines().enumerate() {
        if let Some(banned) = banned_in_line(line) {
            out.push(Finding::new(
                kind::ISSUE_REFERENCE,
                file,
                Location::Line(index + 1),
                format!("{banned} is banned"),
                "describe the system, not the tracker or the process that produced the file; remove the reference",
            ));
        }
    }
}
