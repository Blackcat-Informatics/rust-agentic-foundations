// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! Injective fragment names, using the shared RFC 3986 percent encoder.
use purrdf_lex::percent;

fn component(bytes: &[u8]) -> Option<usize> {
    bytes
        .iter()
        .position(|byte| !byte.is_ascii_alphanumeric() && !b"-._~!$&'()*+,;=:".contains(byte))
}
pub(crate) fn part(text: &str) -> String {
    percent::encode(text, component).into_owned()
}

pub(crate) fn part_with_memory<'a, S: purrdf_lex::allocation::Admission + ?Sized>(
    text: &'a str,
    memory: &mut purrdf_lex::allocation::Memory<'_, S>,
) -> Result<std::borrow::Cow<'a, str>, purrdf_lex::allocation::StorageError> {
    memory.admission_mut().checkpoint(text.len() as u64)?;
    percent::encode_with_memory(text, component, memory)
}
fn place(kind: &str, symbol: &str, file: &str, line: usize, start: usize) -> String {
    format!(
        "#{kind}/{}@{}:{line}:{start}",
        part(symbol),
        percent::encode(file, percent::PATH)
    )
}
pub(super) fn unit(symbol: &str, file: &str, line: usize, start: usize) -> String {
    place("unit", symbol, file, line, start)
}
/// The name of a source item or module that has no unit.
pub(super) fn item(symbol: &str, file: &str, line: usize, start: usize) -> String {
    place("item", symbol, file, line, start)
}
pub(super) fn site(rule: &str, key: &str, file: &str) -> String {
    format!(
        "#site/{}/{key}@{}",
        part(rule),
        percent::encode(file, percent::PATH)
    )
}
pub(crate) fn job(id: &str) -> String {
    format!("#job/{}", part(id))
}
/// The name of the match of job `id` at `target`, or `None` when `target` names
/// neither a unit nor a source item. A percent-encoded symbol holds no slash, so
/// the `item/` of a source item cannot start the name of a unit.
pub(super) fn reifier(id: &str, target: &str) -> Option<String> {
    let place = target.strip_prefix("#unit/").or_else(|| {
        target
            .strip_prefix('#')
            .filter(|rest| rest.starts_with("item/"))
    })?;
    Some(format!("#match/{}/{place}", part(id)))
}
/// The name of one finding of job `id` in the source item `item`, or `None` when
/// `item` names no source item.
pub(super) fn finding(id: &str, rule: &str, line: usize, item: &str) -> Option<String> {
    let place = item.strip_prefix("#item/")?;
    Some(format!(
        "#finding/{}/{}/{line}/{place}",
        part(id),
        part(rule)
    ))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fragments_are_injective_over_their_separators() {
        assert_ne!(unit("a@b", "c", 1, 0), unit("a", "b@c", 1, 0));
        assert_ne!(unit("a", "c", 1, 0), unit("a", "c", 1, 2));
        assert_ne!(job("a/b"), job("a%2Fb"));
    }
    #[test]
    fn fragments_are_ascii_and_percent_encode_reserved_bytes() {
        assert_eq!(part("é@/#?%"), "%C3%A9%40%2F%23%3F%25");
        assert!(unit("é", "a b/#%", 1, 0).is_ascii());
    }
}
