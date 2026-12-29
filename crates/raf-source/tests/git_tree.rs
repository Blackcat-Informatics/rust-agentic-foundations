// SPDX-FileCopyrightText: 2026 Blackcat Informatics® Inc. <paudley@blackcatinformatics.ca>
// SPDX-License-Identifier: MIT OR Apache-2.0 OR MulanPSL-2.0

//! Actual object bytes establish the snapshot; labels and backend identities do not.

use std::error::Error;

use raf_source::{
    CommittedGitTree, EntryKind, LoadErrorKind, LoadOptions, LockedCatalog, MemoryTree, Opened,
    PinnedGitTree, RelPath, Tree, TreeError, Workspace,
};

#[path = "support/git_objects.rs"]
mod git_objects;
mod support;
use git_objects::{GitObjectId, GitObjectKind, Objects, entry};

/// Remove only a fixture object, including Git's Windows read-only flag.
#[expect(
    clippy::expect_used,
    reason = "fixture prerequisites and required observations carry their assertion messages"
)]
fn remove_object(objects: &Objects, id: GitObjectId) {
    let path = objects.object_path(id);
    #[cfg(windows)]
    {
        let mut permissions = std::fs::metadata(&path)
            .expect("owned object")
            .permissions();
        permissions.set_readonly(false);
        std::fs::set_permissions(&path, permissions).expect("owned object permissions");
    }
    std::fs::remove_file(path).expect("remove only the owned loose object");
}

fn fixture() -> (Objects, GitObjectId, GitObjectId) {
    let mut objects = Objects::default();
    let manifest = objects.insert(
        GitObjectKind::Blob,
        b"[package]\nname='demo'\nversion='1.0.0'\n".to_vec(),
    );
    let lib = objects.insert(GitObjectKind::Blob, b"pub fn provided() {}\r\n".to_vec());
    let src = objects.insert(
        GitObjectKind::Tree,
        [
            entry("100644", "lib.rs", lib),
            entry("100644", "twin.rs", lib),
        ]
        .concat(),
    );
    let link = objects.insert(GitObjectKind::Blob, b"src".to_vec());
    let root = objects.insert(
        GitObjectKind::Tree,
        [
            entry("100644", "Cargo.toml", manifest),
            entry("120000", "link", link),
            entry("40000", "src", src),
        ]
        .concat(),
    );
    let commit = objects.commit(root);
    (objects, commit, lib)
}

#[expect(
    clippy::expect_used,
    reason = "fixture prerequisites and required observations carry their assertion messages"
)]
fn locked(commit: GitObjectId) -> LockedCatalog {
    let text = format!(
        "version=4\n[[package]]\nname='demo'\nversion='1.0.0'\nsource='git+https://example.test/source?rev={commit}#{commit}'\n"
    );
    LockedCatalog::load(
        &MemoryTree::from([("Cargo.lock", text.as_str())]),
        &RelPath::new("Cargo.lock").expect("path"),
        &LoadOptions::default(),
    )
    .expect("catalog")
}

#[test]
#[expect(
    clippy::expect_used,
    reason = "fixture prerequisites and required observations carry their assertion messages"
)]
fn checked_snapshot_serves_real_bytes_and_existing_loader_with_distinct_path_identity() {
    let (objects, commit, _) = fixture();
    let catalog = locked(commit);
    let id = catalog.packages().next().expect("row").id();
    let tree = CommittedGitTree::open(&catalog, id, objects.path(), &LoadOptions::default())
        .expect("verified snapshot");
    assert_eq!(tree.source().revision(), Some(commit.to_string().as_str()));
    let path = RelPath::new("src/lib.rs").expect("path");
    assert_eq!(
        tree.read(&path, 100).expect("blob"),
        "pub fn provided() {}\r\n"
    );
    assert!(matches!(
        tree.read(&path, 1),
        Err(TreeError::TooLarge { .. })
    ));
    assert_ne!(
        tree.identity(&path).expect("identity"),
        tree.identity(&RelPath::new("src/twin.rs").expect("path"))
            .expect("twin identity")
    );
    assert_eq!(
        tree.identity(&path).expect("identity"),
        tree.identity(&RelPath::new("src/../src/lib.rs").expect("path"))
            .expect("parent within source")
    );
    let listing = tree.list(&RelPath::root()).expect("complete listing");
    assert_eq!(
        listing
            .iter()
            .map(|entry| entry.name.as_str())
            .collect::<Vec<_>>(),
        ["Cargo.toml", "link", "src"]
    );
    assert_eq!(listing[1].kind, EntryKind::Symlink);
    assert!(
        tree.read(&RelPath::new("link/../src/lib.rs").expect("path"), 100)
            .is_err()
    );
    assert_eq!(
        tree.entry(&RelPath::new("absent.rs").expect("path"))
            .expect("checked absence"),
        None
    );
    // Untracked checkout files cannot appear: this Tree reads only committed objects.
    let ws = Workspace::load(&tree, &["."]).expect("ordinary source loader");
    assert_eq!(
        ws.resolve("demo::provided")
            .expect("actual definition")
            .path,
        "demo::provided"
    );
}

/// INVARIANT: a committed link outside every package is classified inside the commit as a
/// checkout classifies it, and a link still gives no access to a package or a file.
#[test]
#[expect(
    clippy::expect_used,
    clippy::panic,
    reason = "fixture prerequisites and required observations carry their assertion messages"
)]
fn a_committed_link_is_classified_in_its_listing_beside_a_package_path_that_refuses() {
    let load = |target: &str, library: &str| {
        let mut objects = Objects::default();
        let [workspace, manifest, text, link, through, back] = [
            "[workspace]\nmembers = ['demo']\n",
            "[package]\nname='demo'\nversion='1.0.0'\n",
            "pub fn provided() {}\n",
            target,
            "../deploy/shared",
            "loop",
        ]
        .map(|text| objects.insert(GitObjectKind::Blob, text.as_bytes().to_vec()));
        let source = objects.insert(GitObjectKind::Blob, library.as_bytes().to_vec());
        let mut tree = |entries: &[Vec<u8>]| objects.insert(GitObjectKind::Tree, entries.concat());
        // A library that names a path is that link, and any other one is source.
        let mode = if library.starts_with("..") {
            "120000"
        } else {
            "100644"
        };
        let src = tree(&[entry(mode, "lib.rs", source)]);
        let demo = tree(&[
            entry("100644", "Cargo.toml", manifest),
            entry("40000", "src", src),
        ]);
        let node = tree(&[entry("120000", "link", link)]);
        let shared = tree(&[entry("100644", "profile", text)]);
        let deploy = tree(&[
            entry("40000", "node", node),
            entry("40000", "shared", shared),
        ]);
        // Discovery skips a dot-directory, so these links are met through `link` alone.
        let links = tree(&[
            entry("120000", "loop", back),
            entry("120000", "through", through),
        ]);
        let root = tree(&[
            entry("40000", ".links", links),
            entry("100644", "Cargo.toml", workspace),
            entry("40000", "demo", demo),
            entry("40000", "deploy", deploy),
        ]);
        let commit = objects.commit(root).to_string();
        let tree = PinnedGitTree::open(objects.path(), &commit, &LoadOptions::default())
            .expect("pinned commit");
        let link = RelPath::new("deploy/node/link").expect("link");
        assert!(tree.read(&link, 100).is_err(), "{target}");
        Workspace::load(&tree, &["."]).map(|workspace| workspace.packages().len())
    };
    let source = "pub fn provided() {}\n";
    for target in ["../shared/profile", "../../.links/through/./profile"] {
        assert_eq!(load(target, source).expect(target), 1);
        assert!(
            load(target, "../../deploy/shared/profile").is_err(),
            "{target}"
        );
    }
    let directory = load("../shared", source).expect_err("directory link");
    assert!(matches!(directory.kind, LoadErrorKind::DirSymlink));
    for (target, refused) in [
        ("../../../outside", "OutsideRoot"),
        ("/etc/passwd", "OutsideRoot"),
        ("../shared/absent", "NotFound"),
        ("../shared/profile/more", "NotRegular"),
        ("../../.links/loop", "SymlinkLoop"),
    ] {
        let error = load(target, source).expect_err(target);
        let LoadErrorKind::Tree(cause) = &error.kind else {
            panic!("{target}: {error}")
        };
        assert!(
            format!("{cause:?}").starts_with(refused),
            "{target}: {cause:?}"
        );
    }
}

/// Both committed tree authorities return the authenticated bytes under the
/// same path and length rules, even when the working copy diverges.
#[test]
#[expect(
    clippy::expect_used,
    reason = "fixture prerequisites and required observations carry their assertion messages"
)]
fn pinned_and_locked_reads_return_binary_blobs_without_utf8_conversion() {
    let mut objects = Objects::default();
    let bytes = [0xff, 0, 0x80, b'\r', b'\n'];
    let blob = objects.insert(GitObjectKind::Blob, bytes.to_vec());
    let root = objects.insert(
        GitObjectKind::Tree,
        [
            entry("100644", "schema.bin", blob),
            entry("120000", "shortcut", blob),
        ]
        .concat(),
    );
    let commit = objects.commit(root);
    assert!(
        objects
            .command()
            .args(["read-tree", &commit.to_string()])
            .status()
            .expect("owned fixture index")
            .success()
    );
    std::fs::write(
        objects.path().join("schema.bin"),
        b"different working bytes",
    )
    .expect("edit owned working file");

    let options = LoadOptions::default();
    let catalog = locked(commit);
    let row = catalog.packages().next().expect("row").id();
    let exact = PinnedGitTree::open(objects.path(), &commit.to_string(), &options)
        .expect("pinned comparison");
    let locked =
        CommittedGitTree::open(&catalog, row, objects.path(), &options).expect("locked source");
    let path = RelPath::new("schema.bin").expect("artifact");
    let shortcut = RelPath::new("shortcut").expect("symlink");
    let absent = RelPath::new("absent").expect("missing file");
    for tree in [&exact as &dyn Tree, &locked] {
        assert_eq!(tree.read_bytes(&path, 5).expect("original bytes"), bytes);
        assert!(matches!(
            tree.read(&path, 5),
            Err(TreeError::GitSource { source, .. })
                if matches!(&source.kind, LoadErrorKind::Tree(error)
                    if matches!(error.as_ref(), TreeError::NotUtf8 { .. }))
        ));
        assert!(matches!(
            tree.read_bytes(&path, 4),
            Err(TreeError::TooLarge { limit: 4, .. })
        ));
        assert!(matches!(
            tree.read_bytes(&shortcut, 10),
            Err(TreeError::NotRegular { .. })
        ));
        assert!(matches!(
            tree.read_bytes(&absent, 10),
            Err(TreeError::NotFound { .. })
        ));
    }
}

#[test]
#[expect(
    clippy::expect_used,
    reason = "fixture prerequisites and required observations carry their assertion messages"
)]
fn missing_commit_repository_and_wrong_object_kind_refuse_beside_the_exact_commit() {
    let (objects, commit, blob) = fixture();
    let catalog = locked(commit);
    let row = catalog.packages().next().expect("row").id();
    CommittedGitTree::open(&catalog, row, objects.path(), &LoadOptions::default()).expect("valid");
    let absent = objects.path().join("not-a-repository");
    let error = CommittedGitTree::open(&catalog, row, &absent, &LoadOptions::default())
        .expect_err("missing repository");
    assert!(error.source().is_some(), "{error}");
    for id in [blob, GitObjectId([7; 20])] {
        let wrong = locked(id);
        let row = wrong.packages().next().expect("row").id();
        assert!(
            CommittedGitTree::open(&wrong, row, objects.path(), &LoadOptions::default()).is_err()
        );
    }
    CommittedGitTree::open(&catalog, row, objects.path(), &LoadOptions::default())
        .expect("valid neighbor");
}

#[test]
#[expect(
    clippy::expect_used,
    reason = "fixture prerequisites and required observations carry their assertion messages"
)]
fn commit_messages_refuse_invalid_utf8_and_other_encodings_without_replacement() {
    use raf_source::git::Repository;

    let (mut objects, commit, _) = fixture();
    let repository = Repository::open(objects.path()).expect("native repository");
    let tree = repository.commit(&commit.to_string()).expect("commit").tree;
    for (encoding, message, valid) in [
        ("", b"Caf\xc3\xa9\n".as_slice(), true),
        ("encoding UTF-8\n", b"Caf\xc3\xa9\n", true),
        ("encoding utf8\n", b"Caf\xc3\xa9\n", true),
        ("", b"Caf\xe9\n", false),
        ("encoding UTF-8\n", b"Caf\xe9\n", false),
        ("encoding ISO-8859-1\n", b"ASCII\n", false),
    ] {
        let mut body = format!("tree {tree}\nauthor Example <example@example.test> 0 +0000\ncommitter Example <example@example.test> 0 +0000\n{encoding}\n").into_bytes();
        body.extend_from_slice(message);
        let id = objects.insert(GitObjectKind::Commit, body);
        let result = repository.commit(&id.to_string());
        if valid {
            assert_eq!(result.expect("valid UTF-8 message").subject, "Café");
        } else {
            let error = result.expect_err("unsupported or malformed message");
            assert!(error.to_string().contains("UTF-8"), "{error}");
        }
    }
}

#[test]
#[expect(
    clippy::expect_used,
    reason = "fixture prerequisites and required observations carry their assertion messages"
)]
fn missing_or_substituted_blob_is_a_hard_failure_even_when_seen_would_skip_text() {
    let (mut objects, commit, blob) = fixture();
    let catalog = locked(commit);
    let row = catalog.packages().next().expect("row").id();
    let tree = CommittedGitTree::open(&catalog, row, objects.path(), &LoadOptions::default())
        .expect("valid");
    let path = RelPath::new("src/lib.rs").expect("path");
    tree.read(&path, 100).expect("valid neighbor");
    let alternate = objects.insert(GitObjectKind::Blob, b"pub fn invented() {}\r\n".to_vec());
    remove_object(&objects, blob);
    std::fs::copy(objects.object_path(alternate), objects.object_path(blob))
        .expect("substitute only an owned object");
    assert!(matches!(
        tree.read_bytes(&path, 100),
        Err(TreeError::GitSource { .. })
    ));
    let error = tree
        .read_unseen(&path, 100, &|_| true)
        .expect_err("different committed blob cannot become Seen");
    assert!(!matches!(error, TreeError::NotFound { .. }), "{error}");
    remove_object(&objects, blob);
    let error = tree
        .read_unseen(&path, 100, &|_| true)
        .expect_err("missing committed bytes cannot become Seen");
    assert!(!matches!(error, TreeError::NotFound { .. }), "{error}");
    assert!(error.source().is_some(), "{error}");
}

#[test]
#[expect(
    clippy::expect_used,
    reason = "fixture prerequisites and required observations carry their assertion messages"
)]
fn malformed_tree_and_submodule_refuse_with_an_ordinary_tree_neighbor() {
    let mut objects = Objects::default();
    let blob = objects.insert(GitObjectKind::Blob, b"hello\n".to_vec());
    let valid = objects.insert(GitObjectKind::Tree, entry("100644", "file", blob));
    let valid = objects.commit(valid);
    for body in [
        b"100644 broken".to_vec(),
        entry("160000", "submodule", valid),
        [entry("100644", "same", blob), entry("100644", "same", blob)].concat(),
    ] {
        let tree = objects.insert(GitObjectKind::Tree, body);
        let commit = objects.commit(tree);
        let catalog = locked(commit);
        let row = catalog.packages().next().expect("row").id();
        assert!(
            CommittedGitTree::open(&catalog, row, objects.path(), &LoadOptions::default()).is_err()
        );
    }
    let catalog = locked(valid);
    let row = catalog.packages().next().expect("row").id();
    let tree = CommittedGitTree::open(&catalog, row, objects.path(), &LoadOptions::default())
        .expect("valid neighbor");
    assert_eq!(
        tree.read(&RelPath::new("file").expect("path"), 6)
            .expect("exact"),
        "hello\n"
    );
    assert!(matches!(
        tree.read(&RelPath::new("file").expect("path"), 5),
        Err(TreeError::TooLarge { .. })
    ));
}

#[test]
#[expect(
    clippy::expect_used,
    reason = "fixture prerequisites and required observations carry their assertion messages"
)]
fn committed_bytes_ignore_worktree_edits_and_replacement_refs() {
    let (mut objects, commit, _) = fixture();
    let status = objects
        .command()
        .args(["read-tree", &commit.to_string()])
        .status()
        .expect("owned checkout");
    assert!(status.success());
    let status = objects
        .command()
        .args(["checkout-index", "--all"])
        .status()
        .expect("owned indexed checkout");
    assert!(status.success());
    std::fs::write(objects.path().join("src/lib.rs"), "forged checkout source")
        .expect("edit owned checkout");
    let other = objects.insert(GitObjectKind::Tree, Vec::new());
    let other = objects.commit(other);
    let status = objects
        .command()
        .args(["replace", &commit.to_string(), &other.to_string()])
        .status()
        .expect("owned Git");
    assert!(status.success());
    std::fs::write(objects.path().join("src.rs"), "forged untracked source")
        .expect("owned worktree neighbor");
    let catalog = locked(commit);
    let row = catalog.packages().next().expect("row").id();
    let tree = CommittedGitTree::open(&catalog, row, objects.path(), &LoadOptions::default())
        .expect("exact committed tree");
    assert_eq!(
        tree.read(&RelPath::new("src/lib.rs").expect("path"), 100)
            .expect("original"),
        "pub fn provided() {}\r\n"
    );
    assert_eq!(
        tree.entry(&RelPath::new("src.rs").expect("path"))
            .expect("absence"),
        None
    );
}

#[test]
#[expect(
    clippy::expect_used,
    reason = "fixture prerequisites and required observations carry their assertion messages"
)]
fn native_git_reads_do_not_require_an_installed_git() {
    const REPO: &str = "RAF_GIT_MISSING_TOOL_REPOSITORY";
    if let Some(repository) = std::env::var_os(REPO) {
        let commit = std::env::var("RAF_GIT_MISSING_TOOL_COMMIT").expect("parent commit");
        let text = format!(
            "version=4\n[[package]]\nname='demo'\nversion='1.0.0'\nsource='git+https://example.test/source#{commit}'\n"
        );
        let catalog = LockedCatalog::load(
            &MemoryTree::from([("Cargo.lock", text.as_str())]),
            &RelPath::new("Cargo.lock").expect("path"),
            &LoadOptions::default(),
        )
        .expect("catalog");
        let row = catalog.packages().next().expect("row").id();
        let tree = CommittedGitTree::open(&catalog, row, repository, &LoadOptions::default())
            .expect("native reader works without installed Git");
        assert_eq!(
            tree.read(&RelPath::new("src/lib.rs").expect("path"), 100)
                .expect("blob"),
            "pub fn provided() {}\r\n"
        );
        return;
    }
    let (objects, commit, _) = fixture();
    let empty = support::Scratch::new();
    let output = std::process::Command::new(std::env::current_exe().expect("test binary"))
        .args([
            "--exact",
            "native_git_reads_do_not_require_an_installed_git",
        ])
        .env(REPO, objects.path())
        .env("RAF_GIT_MISSING_TOOL_COMMIT", commit.to_string())
        .env("PATH", empty.base())
        .output()
        .expect("isolated no-tool child");
    assert!(output.status.success(), "{output:?}");
}

#[test]
#[expect(
    clippy::expect_used,
    clippy::unwrap_used,
    reason = "a failed prerequisite or unexpected observation must fail this test at the point of use"
)]
fn native_selected_index_is_read_only_and_committed_grants_remain_exact() {
    use raf_source::git::Repository;
    let (objects, commit, _) = fixture();
    assert!(
        objects
            .command()
            .args(["read-tree", &commit.to_string()])
            .status()
            .expect("fixture index")
            .success()
    );
    let selected = objects.path().join("selected-index");
    std::fs::copy(objects.path().join(".git/index"), &selected).expect("owned alternate index");
    let index = std::fs::read(&selected).expect("selected bytes");
    let config = std::fs::read(objects.path().join(".git/config")).expect("config bytes");
    let head = std::fs::read(objects.path().join(".git/HEAD")).expect("HEAD bytes");
    let repository =
        Repository::open_with_index(objects.path(), Some(&selected)).expect("selected repository");
    assert_eq!(
        repository
            .tracked_paths(16384)
            .expect("selected paths")
            .expect("worktree"),
        ["Cargo.toml", "link", "src/lib.rs", "src/twin.rs"]
    );
    assert!(repository.tracked_paths(1).is_err());
    #[cfg(unix)]
    {
        let parent = objects.path().join("index-parent");
        std::fs::create_dir(&parent).expect("owned index directory");
        let outside = parent.join("outside");
        std::os::unix::fs::symlink(&selected, &outside).expect("outside index link");
        let refused = Repository::open_with_index(objects.path(), Some(&outside)).unwrap();
        assert!(refused.tracked_paths(16384).is_err());
        let inside = parent.join("inside");
        std::fs::copy(&selected, &inside).expect("ordinary index neighbor");
        let admitted = Repository::open_with_index(objects.path(), Some(&inside)).unwrap();
        assert_eq!(
            admitted.tracked_paths(16384).unwrap(),
            repository.tracked_paths(16384).unwrap()
        );
    }
    let native_limit = Repository::open_with_allocation_limit(objects.path(), 1)
        .expect("explicit small native allocation grant");
    assert!(native_limit.resolve_commit(&commit.to_string()).is_err());
    assert_eq!(
        repository
            .resolve_commit(&commit.to_string())
            .expect("ordinary native allocation neighbor"),
        commit.to_string()
    );
    let missing =
        Repository::open_with_index(objects.path(), Some(&objects.path().join("missing-index")))
            .expect("selection");
    assert!(missing.tracked_paths(16384).is_err());
    assert_eq!(std::fs::read(&selected).expect("selected unchanged"), index);
    assert_eq!(
        std::fs::read(objects.path().join(".git/config")).expect("config unchanged"),
        config
    );
    assert_eq!(
        std::fs::read(objects.path().join(".git/HEAD")).expect("HEAD unchanged"),
        head
    );

    let catalog = locked(commit);
    let row = catalog.packages().next().expect("row").id();
    let normal = LoadOptions::default();
    let usage = CommittedGitTree::open(&catalog, row, objects.path(), &normal)
        .expect("normal grants")
        .usage();
    let mut exact = normal.clone();
    exact.max_item_bytes = usage.item_bytes;
    CommittedGitTree::open(&catalog, row, objects.path(), &exact).expect("exact item grant");
    let mut short = normal.clone();
    short.max_item_bytes = usage.item_bytes - 1;
    assert!(CommittedGitTree::open(&catalog, row, objects.path(), &short).is_err());
    let mut no_work = normal;
    no_work.max_work = 0;
    assert!(CommittedGitTree::open(&catalog, row, objects.path(), &no_work).is_err());
    an_object_above_the_item_limit_exhausts_that_budget_and_a_missing_one_does_not();
}

/// The reader refuses an object above the item limit before it allocates, and the
/// refusal is that budget with its limit. A missing object keeps its own cause
/// under the same limit, so the message never advises a larger one.
#[expect(
    clippy::expect_used,
    reason = "fixture prerequisites and required observations carry their assertion messages"
)]
fn an_object_above_the_item_limit_exhausts_that_budget_and_a_missing_one_does_not() {
    const LIMIT: usize = 64 * 1024;
    let mut objects = Objects::default();
    let root = objects.insert(GitObjectKind::Tree, Vec::new());
    let commit = |message: &str| {
        format!("tree {root}\nauthor Example <example@example.test> 0 +0000\ncommitter Example <example@example.test> 0 +0000\n\n{message}\n").into_bytes()
    };
    let large = objects.insert(GitObjectKind::Commit, commit(&"x".repeat(LIMIT)));
    let small = objects.insert(GitObjectKind::Commit, commit("fixture"));
    let missing = objects.insert(GitObjectKind::Commit, commit("removed"));
    remove_object(&objects, missing);
    let mut options = LoadOptions::default();
    options.max_item_bytes = LIMIT;
    let open = |id: GitObjectId| PinnedGitTree::open(objects.path(), &id.to_string(), &options);
    open(small).expect("a small object within the limit");
    let Err(refused) = open(large) else {
        unreachable!("an object above the limit is refused")
    };
    assert!(
        matches!(
            refused.kind,
            LoadErrorKind::Budget {
                budget: raf_source::Budget::ItemBytes,
                limit: LIMIT,
            }
        ),
        "{refused}"
    );
    let Err(absent) = open(missing) else {
        unreachable!("a missing object is refused")
    };
    assert!(
        matches!(absent.kind, LoadErrorKind::GitIo { .. }) && absent.budget().is_none(),
        "{absent}"
    );
}

#[test]
#[expect(
    clippy::expect_used,
    reason = "fixture prerequisites and required observations carry their assertion messages"
)]
fn pinned_tree_never_reads_or_size_checks_a_file_the_caller_already_holds() {
    let (objects, commit, blob) = fixture();
    let mut options = LoadOptions::default();
    options.max_file_bytes = 4;
    let tree =
        PinnedGitTree::open(objects.path(), &commit.to_string(), &options).expect("pinned commit");
    let path = RelPath::new("src/lib.rs").expect("path");
    assert!(matches!(
        tree.read_bytes(&path, 100),
        Err(TreeError::TooLarge { limit: 4, .. })
    ));
    assert!(matches!(
        tree.read_unseen(&path, 100, &|_| false),
        Err(TreeError::TooLarge { .. })
    ));
    remove_object(&objects, blob);
    assert!(matches!(
        tree.read_unseen(&path, 100, &|_| true),
        Ok(Opened::Seen(_))
    ));
}

/// A repository whose root holds `count` directories of two files each, plus
/// a directory `a` beside the siblings `a-b` and `ab`, whose names share its
/// prefix and sort on both sides of its children.
fn wide_fixture(count: usize) -> (Objects, GitObjectId) {
    let mut objects = Objects::default();
    let blob = objects.insert(GitObjectKind::Blob, b"x".to_vec());
    let pair = objects.insert(
        GitObjectKind::Tree,
        [entry("100644", "m.rs", blob), entry("100644", "n.rs", blob)].concat(),
    );
    let mut rows: Vec<(String, GitObjectId)> =
        (0..count).map(|i| (format!("d{i:05}"), pair)).collect();
    rows.extend(["a-b", "a", "ab"].map(|name| (name.to_owned(), pair)));
    rows.sort_by(|left, right| format!("{}/", left.0).cmp(&format!("{}/", right.0)));
    let root = objects.insert(
        GitObjectKind::Tree,
        rows.iter()
            .flat_map(|(name, id)| entry("40000", name, *id))
            .collect(),
    );
    let commit = objects.commit(root);
    (objects, commit)
}

/// A directory lists exactly its own children, never those of a sibling whose
/// name extends its own (`a` beside `a-b` and `ab`).
#[test]
#[expect(
    clippy::expect_used,
    reason = "fixture prerequisites and required observations carry their assertion messages"
)]
fn pinned_listing_of_a_directory_excludes_siblings_that_share_its_prefix() {
    let (objects, commit) = wide_fixture(3);
    let tree = PinnedGitTree::open(objects.path(), &commit.to_string(), &LoadOptions::default())
        .expect("pinned commit");
    let names = |path: &str| {
        tree.list(&RelPath::new(path).expect("path"))
            .expect("directory listing")
            .into_iter()
            .map(|entry| entry.name)
            .collect::<Vec<_>>()
    };
    assert_eq!(names("a"), ["m.rs", "n.rs"]);
    assert_eq!(names("a-b"), ["m.rs", "n.rs"]);
    assert_eq!(names("ab"), ["m.rs", "n.rs"]);
    assert_eq!(names("d00001"), ["m.rs", "n.rs"]);
}

/// Listing every directory of a tree charges work that grows with the number
/// of entries, not with directories times entries: doubling the tree must not
/// quadruple the listing work.
#[test]
#[expect(
    clippy::expect_used,
    reason = "fixture prerequisites and required observations carry their assertion messages"
)]
fn pinned_listing_work_grows_linearly_with_the_entry_count() {
    let listing_work = |count: usize| {
        let (objects, commit) = wide_fixture(count);
        let tree =
            PinnedGitTree::open(objects.path(), &commit.to_string(), &LoadOptions::default())
                .expect("pinned commit");
        let before = tree.usage().work;
        for entry in tree.list(&RelPath::root()).expect("root listing") {
            tree.list(&RelPath::new(&entry.name).expect("path"))
                .expect("directory listing");
        }
        tree.usage().work - before
    };
    let (small, large) = (listing_work(200), listing_work(400));
    // Linear with a logarithmic search is about 2.1x; the full scan is 4x.
    assert!(
        large < small * 3,
        "listing work for 2N entries ({large}) must stay under three times that for N ({small})"
    );
}
