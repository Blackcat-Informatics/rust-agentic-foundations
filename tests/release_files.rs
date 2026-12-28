// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! Which packaged files are a release, and when a repeated upload continues, ends or stops.

#[path = "../examples/support/release.rs"]
mod release;

use purrdf_lex::json;
use release::Release;

/// Cargo's metadata of two public packages, a private one and a public dependency.
const METADATA: &str = r#"{"packages": [
    {"id": "path+a", "name": "raf-a", "version": "0.2.0", "publish": null},
    {"id": "path+b", "name": "raf-b", "version": "0.2.0", "publish": ["crates-io"]},
    {"id": "path+c", "name": "raf-c", "version": "0.0.0", "publish": []},
    {"id": "registry+d", "name": "d", "version": "7.0.0", "publish": null}
], "workspace_members": ["path+a", "path+b", "path+c"]}"#;

fn digest(digit: char) -> String {
    digit.to_string().repeat(64)
}

fn sums(rows: &[(char, &str)]) -> String {
    rows.iter()
        .map(|(digit, file)| [digest(*digit).as_str(), "  ", file, "\n"].concat())
        .collect()
}

/// One line of the registry's index.
fn line(name: &str, version: &str, digit: char, yanked: bool) -> String {
    format!(
        "{{\"name\":\"{name}\",\"vers\":\"{version}\",\"cksum\":\"{}\",\"yanked\":{yanked}}}\n",
        digest(digit)
    )
}

fn refusal<T: std::fmt::Debug>(outcome: Result<T, Box<dyn std::error::Error>>) -> String {
    outcome.map_or_else(
        |error| error.to_string(),
        |value| format!("accepted {value:?}"),
    )
}

/// The set of files is exact: one file for each public package of the workspace, at the one
/// version. A package that kept its old version, a file that is absent and a file too many would
/// each publish something else than the release.
#[test]
#[expect(
    clippy::expect_used,
    reason = "a refused fixture is a test failure at the point of use"
)]
fn a_release_is_exactly_one_file_for_each_public_package_at_one_version() {
    let both = [('1', "raf-a-0.2.0.crate"), ('2', "raf-b-0.2.0.crate")];
    let release = Release::collect(METADATA, &sums(&both)).expect("the exact set is the release");
    assert_eq!(release.version(), "0.2.0");
    assert_eq!(release.names().collect::<Vec<_>>(), ["raf-a", "raf-b"]);
    let binary = sums(&both).replace("  ", " *");
    assert!(Release::collect(METADATA, &binary).is_ok());

    let refused = |rows: &[(char, &str)]| refusal(Release::collect(METADATA, &sums(rows)));
    assert_eq!(
        refused(&both[..1]),
        "raf-b-0.2.0.crate is missing from the packaged files"
    );
    assert_eq!(
        refused(&[both[0], both[1], ('3', "raf-c-0.0.0.crate")]),
        "raf-c-0.0.0.crate is no file of release 0.2.0"
    );
    assert_eq!(
        refused(&[both[0], both[1], both[0]]),
        "raf-a-0.2.0.crate is listed twice"
    );
    assert_eq!(
        refusal(Release::collect(
            METADATA,
            &sums(&both).replacen('1', "", 1)
        )),
        format!(
            "raf-a-0.2.0.crate: {:?} is no SHA-256 digest",
            "1".repeat(63)
        )
    );
    assert_eq!(
        refusal(Release::collect(METADATA, "raf-a-0.2.0.crate\n")),
        r#"no digest and file name in the line "raf-a-0.2.0.crate""#
    );
    let unstated = METADATA.replace(r#", "publish": []"#, "");
    assert_eq!(
        refusal(Release::collect(&unstated, &sums(&both))),
        "Cargo's metadata lacks the field publish"
    );
    let private = METADATA.replace(r#""path+a", "path+b", "#, "");
    assert_eq!(
        refusal(Release::collect(&private, &sums(&both))),
        "the workspace has no public package"
    );
    let mixed = METADATA.replace(
        r#""raf-b", "version": "0.2.0""#,
        r#""raf-b", "version": "0.1.0""#,
    );
    assert_eq!(
        refusal(Release::collect(&mixed, &sums(&both))),
        "raf-b 0.1.0 has a version of its own"
    );
}

/// A retry can change the packaged lockfile. Cargo must ask again for each final
/// archive, and only a match may access the publish token.
#[test]
fn only_the_attested_archive_gets_a_publish_token() -> Result<(), Box<dyn std::error::Error>> {
    let rows = [('1', "raf-a-0.2.0.crate"), ('2', "raf-b-0.2.0.crate")];
    let release = Release::collect(METADATA, &sums(&rows))?;
    let request = r#"{"v":1,"kind":"get","registry":{"index-url":"https://github.com/rust-lang/crates.io-index"},"operation":"publish","name":"raf-a","vers":"0.2.0","cksum":"DIGEST","args":[]}"#
        .replace("DIGEST", &digest('1'));
    let reply = release.credential(&request, || Ok("sample".into()));
    let expected =
        r#"{"Ok":{"kind":"get","token":"sample","cache":"never","operation_independent":false}}"#;
    assert_eq!(json::read(&reply)?, json::read(expected)?);

    let mut requested = false;
    let mut check = |request: &str| {
        release.credential(request, || {
            requested = true;
            Ok("sample".into())
        })
    };
    let read = r#"{"v":1,"kind":"get","registry":{"index-url":"sparse+https://index.crates.io/"},"operation":"read"}"#;
    assert_eq!(
        json::read(&check(read))?,
        json::read(&expected.replace("sample", "anonymous"))?
    );
    for invalid in [
        request.replace(&digest('1'), &digest('3')),
        request.replace("raf-a", "raf-b"),
        request.replace("raf-a", "raf-c"),
        request.replace("0.2.0", "0.2.1"),
        request.replace("github.com", "example.org"),
        request.replace("publish", "yank"),
        request.replace("cksum", "missing"),
    ] {
        let response = json::read(&check(&invalid))?;
        assert!(response.get("Err").is_some() && response.get("Ok").is_none());
    }
    assert!(!requested);
    let missing = release.credential(&request, || Ok(String::new()));
    assert!(json::read(&missing)?.get("Err").is_some());
    Ok(())
}

/// A repeated run uploads only what is missing and ends when nothing is. It stops where the
/// registry holds this version with other bytes, because no upload can correct that.
#[test]
#[expect(
    clippy::expect_used,
    reason = "a refused fixture is a test failure at the point of use"
)]
fn an_upload_continues_with_the_missing_packages_and_stops_at_other_bytes_or_a_yanked_version() {
    let rows = [('1', "raf-a-0.2.0.crate"), ('2', "raf-b-0.2.0.crate")];
    let release = Release::collect(METADATA, &sums(&rows)).expect("the exact set is the release");
    let index = |b: String| {
        move |name: &str| {
            Ok(match name {
                "raf-a" => line("raf-a", "0.1.0", '9', false) + &line("raf-a", "0.2.0", '1', false),
                _ => b.clone(),
            })
        }
    };
    let pending = |b: String| refusal(release.pending(index(b)));

    // An empty index file is a package that the registry does not know.
    for absent in [String::new(), line("raf-b", "0.1.0", '2', true)] {
        assert_eq!(pending(absent.clone()), r#"accepted ["raf-b"]"#);
        assert_eq!(
            refusal(release.verify(index(absent))),
            "the registry lacks raf-b at 0.2.0"
        );
    }
    let complete = line("raf-b", "0.2.0", '2', false);
    assert_eq!(pending(complete.clone()), "accepted []");
    assert_eq!(refusal(release.verify(index(complete))), "accepted ()");

    assert_eq!(
        pending(line("raf-b", "0.2.0", '3', false)),
        "the registry holds raf-b 0.2.0 with other bytes; release a new version"
    );
    assert_eq!(
        pending(line("raf-b", "0.2.0", '2', true)),
        "raf-b 0.2.0 is yanked; release a new version"
    );
    assert_eq!(
        pending(line("raf-a", "0.2.0", '2', false)),
        "the index file of raf-b names another package"
    );
    assert_eq!(
        pending(line("raf-b", "0.2.0", '2', false).replace(",\"yanked\":false", "")),
        "the index file of raf-b lacks the field yanked"
    );
}
