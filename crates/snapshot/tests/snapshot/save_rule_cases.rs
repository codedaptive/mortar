//! Save rules and saved paths through real snapshots, commits and op logs.
use crate::support::{blob, run, tree_names, write, Fixture};
use oplog::read_op_log;
use snapshot::{
    save, save_from_snapshot, snapshot_folder, RefusedPath, SaveError, SaveRule, SavedChange, SavedPath,
    DEFAULT_SIZE_CAP,
};
use std::{fs, path::PathBuf};

#[test]
fn saved_paths_are_the_ordered_changes_in_the_commit() {
    let f = Fixture::new(&[("src/deleted", b"old"), ("src/modified", b"old")]);
    fs::remove_file(f.repo.path.join("src/deleted")).unwrap();
    write(&f.repo.path, "src/modified", b"new");
    write(&f.repo.path, "src/a.b", b"added");
    write(&f.repo.path, "src/a/b", b"added");

    let saved = save(&f.repo.path, &f.target, "Save changes", &[], DEFAULT_SIZE_CAP, &SaveRule::default()).unwrap();
    assert!(saved.written);
    assert_eq!(saved.saved, vec![
        SavedPath { path: PathBuf::from("src/a.b"), change: SavedChange::Added },
        SavedPath { path: PathBuf::from("src/a/b"), change: SavedChange::Added },
        SavedPath { path: PathBuf::from("src/deleted"), change: SavedChange::Deleted },
        SavedPath { path: PathBuf::from("src/modified"), change: SavedChange::Modified },
    ]);
}

#[test]
fn outside_paths_refuse_without_a_save_and_keep_the_snapshot() {
    let f = Fixture::new(&[]);
    write(&f.repo.path, "root-new", b"root work");
    write(&f.repo.path, "srcx/f", b"outside work");
    let snap = snapshot_folder(&f.repo.path, &f.target, &[], DEFAULT_SIZE_CAP).unwrap();
    let records_before = read_op_log(&f.common).unwrap().records.len();
    let index_before = run(&f.git, &["write-tree"]);
    let rule = SaveRule { allowed: vec!["src".into()], ..SaveRule::default() };

    let error = save(&f.repo.path, &f.target, "Refuse outside", &[], DEFAULT_SIZE_CAP, &rule).unwrap_err();
    match error {
        SaveError::PathsRefused { paths } => assert_eq!(paths, vec![
            RefusedPath { path: "root-new".into(), why: "outside the request's paths".into() },
            RefusedPath { path: "srcx/f".into(), why: "outside the request's paths".into() },
        ]),
        other => panic!("expected PathsRefused, got {other:?}"),
    }
    assert_eq!(f.git.read_ref("refs/heads/main").unwrap(), Some(f.head.clone()));
    assert_eq!(read_op_log(&f.common).unwrap().records.len(), records_before);
    assert_eq!(run(&f.git, &["write-tree"]), index_before);
    assert_eq!(f.git.read_ref(&f.refname).unwrap(), Some(snap.commit.clone()));
    let tree = f.git.commit_info(&snap.commit).unwrap().tree;
    assert_eq!(blob(&f.git, &tree, "root-new"), b"root work");
    assert_eq!(blob(&f.git, &tree, "srcx/f"), b"outside work");
}

#[test]
fn patterns_refuse_with_the_last_matching_pattern_and_keep_exceptions() {
    let f = Fixture::new(&[]);
    write(&f.repo.path, ".env", b"secret");
    write(&f.repo.path, "src/.env.local", b"secret");
    write(&f.repo.path, "src/.env.example", b"example");
    let rule = SaveRule {
        refuse: vec!["**/.env".into(), "**/.env.*".into(), "!**/.env.example".into(), "!**/.env.sample".into()],
        ..SaveRule::default()
    };
    match save(&f.repo.path, &f.target, "Refuse secrets", &[], DEFAULT_SIZE_CAP, &rule).unwrap_err() {
        SaveError::PathsRefused { paths } => assert_eq!(paths, vec![
            RefusedPath { path: ".env".into(), why: "matches **/.env".into() },
            RefusedPath { path: "src/.env.local".into(), why: "matches **/.env.*".into() },
        ]),
        other => panic!("expected PathsRefused, got {other:?}"),
    }
}

#[test]
fn named_file_and_folder_pass_both_checks() {
    let f = Fixture::new(&[]);
    write(&f.repo.path, ".env", b"named root secret");
    write(&f.repo.path, "srcx/f", b"named outside file");
    write(&f.repo.path, "srcx/.env.local", b"named nested secret");
    write(&f.repo.path, "srcx/.env.example", b"named example");
    let rule = SaveRule {
        allowed: vec!["src".into()], named: vec!["srcx".into(), ".env".into()],
        refuse: vec!["**/.env".into(), "**/.env.*".into(), "!**/.env.example".into(), "!**/.env.sample".into()],
    };
    let saved = save(&f.repo.path, &f.target, "Save named", &[], DEFAULT_SIZE_CAP, &rule).unwrap();
    assert!(saved.written);
    assert_eq!(saved.saved, vec![
        SavedPath { path: ".env".into(), change: SavedChange::Added },
        SavedPath { path: "srcx/.env.example".into(), change: SavedChange::Added },
        SavedPath { path: "srcx/.env.local".into(), change: SavedChange::Added },
        SavedPath { path: "srcx/f".into(), change: SavedChange::Added },
    ]);
}

#[test]
fn deleting_a_refused_pattern_is_saved() {
    let f = Fixture::new(&[("src/k.pem", b"old key")]);
    fs::remove_file(f.repo.path.join("src/k.pem")).unwrap();
    let rule = SaveRule { refuse: vec!["**/*.pem".into()], ..SaveRule::default() };
    let saved = save(&f.repo.path, &f.target, "Delete key", &[], DEFAULT_SIZE_CAP, &rule).unwrap();
    assert!(saved.written);
    assert_eq!(saved.saved, vec![SavedPath { path: "src/k.pem".into(), change: SavedChange::Deleted }]);
}

#[test]
fn empty_allowed_paths_permit_a_root_file() {
    let f = Fixture::new(&[]);
    write(&f.repo.path, "new-root", b"zone work");
    let saved = save(&f.repo.path, &f.target, "Save root", &[], DEFAULT_SIZE_CAP, &SaveRule::default()).unwrap();
    assert!(saved.written);
    assert_eq!(saved.saved, vec![SavedPath { path: "new-root".into(), change: SavedChange::Added }]);
}

#[test]
fn unchanged_save_has_no_saved_paths() {
    let f = Fixture::new(&[]);
    let saved = save(&f.repo.path, &f.target, "Nothing changed", &[], DEFAULT_SIZE_CAP, &SaveRule::default()).unwrap();
    assert!(!saved.written);
    assert_eq!(saved.saved, vec![]);
}

#[test]
fn refused_snapshot_takes_precedence_over_a_moved_branch() {
    let f = Fixture::new(&[]);
    write(&f.repo.path, "outside", b"captured work");
    let snap = snapshot_folder(&f.repo.path, &f.target, &[], DEFAULT_SIZE_CAP).unwrap();
    write(&f.repo.path, "foreign.txt", b"foreign work");
    run(&f.git, &["add", "foreign.txt"]);
    run(&f.git, &["commit", "-m", "Foreign commit"]);
    let foreign = f.git.rev_parse("HEAD").unwrap().unwrap();
    let rule = SaveRule { allowed: vec!["src".into()], ..SaveRule::default() };

    match save_from_snapshot(&f.repo.path, &f.target, "Save captured", &f.head, snap, &rule).unwrap_err() {
        SaveError::PathsRefused { paths } => assert_eq!(paths, vec![
            RefusedPath { path: "outside".into(), why: "outside the request's paths".into() },
        ]),
        other => panic!("expected PathsRefused before BranchMoved, got {other:?}"),
    }
    assert_eq!(f.git.rev_parse("HEAD").unwrap(), Some(foreign));
}

#[test]
fn save_named_new_file_outside_cone_is_saved_and_kept() {
    let f = Fixture::new(&[("keep/base", b"in cone\n"), ("outside/hidden", b"hidden original\n")]);
    let folder = f.repo.path.join("sparse-folder");
    f.git.worktree_add(&folder, &f.head, Some("request-branch")).unwrap();
    f.git.sparse_set(&folder, &["keep".into()]).unwrap();
    let git = gitio::Git::new(&folder);
    assert!(!folder.join("outside").exists());
    write(&folder, "outside/new", b"outside work\n");
    let rule = SaveRule { allowed: vec!["keep".into()], named: vec!["outside/new".into()], ..SaveRule::default() };

    let saved = save(&folder, &f.target, "Save named outside the cone", &[], DEFAULT_SIZE_CAP, &rule).unwrap();
    assert!(saved.written);
    assert_eq!(saved.saved, vec![SavedPath { path: "outside/new".into(), change: SavedChange::Added }]);
    let head = git.rev_parse("HEAD").unwrap().unwrap();
    let tree = git.commit_info(&head).unwrap().tree;
    assert_eq!(blob(&git, &tree, "outside/new"), b"outside work\n");
    assert_eq!(run(&git, &["ls-files", "-t", "--", "outside/new"]), b"H outside/new\n");
    assert_eq!(fs::read(folder.join("outside/new")).unwrap(), b"outside work\n");
    assert!(!folder.join("outside/hidden").exists());
}

#[test]
fn sparse_folder_refuses_a_new_file_outside_the_cone_and_keeps_it_in_the_snapshot() {
    let f = Fixture::new(&[("keep/base", b"in cone\n"), ("outside/hidden", b"hidden original\n")]);
    let folder = f.repo.path.join("sparse-folder");
    f.git.worktree_add(&folder, &f.head, Some("request-branch")).unwrap();
    f.git.sparse_set(&folder, &["keep".into()]).unwrap();
    let git = gitio::Git::new(&folder);
    assert!(!folder.join("outside").exists());
    write(&folder, "outside/new", b"outside work\n");
    let index_path = run(&git, &["rev-parse", "--path-format=absolute", "--git-path", "index"]);
    let index_path = PathBuf::from(std::str::from_utf8(&index_path).unwrap().trim_end());
    let index_before = fs::read(&index_path).unwrap();
    let stage_before = run(&git, &["ls-files", "--stage"]);
    let records_before = read_op_log(&f.common).unwrap().records.len();
    let rule = SaveRule { allowed: vec!["keep".into()], ..SaveRule::default() };

    match save(&folder, &f.target, "Refuse outside the cone", &[], DEFAULT_SIZE_CAP, &rule).unwrap_err() {
        SaveError::PathsRefused { paths } => assert_eq!(paths, vec![
            RefusedPath { path: "outside/new".into(), why: "outside the request's paths".into() },
        ]),
        other => panic!("expected PathsRefused, got {other:?}"),
    }
    assert_eq!(git.read_ref("refs/heads/request-branch").unwrap(), Some(f.head.clone()));
    assert_eq!(git.rev_parse("HEAD").unwrap(), Some(f.head.clone()));
    assert_eq!(fs::read(&index_path).unwrap(), index_before);
    assert_eq!(run(&git, &["ls-files", "--stage"]), stage_before);
    let records = read_op_log(&f.common).unwrap().records;
    assert_eq!(records.len(), records_before + 2);
    assert!(records[records_before..].iter().all(|record| record.kind == "snapshot"));
    let snap = f.git.read_ref(&f.refname).unwrap().unwrap();
    let tree = f.git.commit_info(&snap).unwrap().tree;
    assert_eq!(blob(&git, &tree, "outside/new"), b"outside work\n");
    assert_eq!(tree_names(&git, &tree), ["keep/base", "outside/hidden", "outside/new", "root.txt"]);
    assert_eq!(fs::read(folder.join("outside/new")).unwrap(), b"outside work\n");
    assert!(!folder.join("outside/hidden").exists());
}
