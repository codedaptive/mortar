use crate::refused_paths::refused_paths;
use crate::{RefusedPath, SaveRule, SavedChange, SavedPath};
use std::path::PathBuf;

const OUTSIDE: &str = "outside the request's paths";

fn rule(allowed: &[&str], named: &[&str], refuse: &[&str]) -> SaveRule {
    SaveRule {
        allowed: allowed.iter().map(PathBuf::from).collect(),
        named: named.iter().map(PathBuf::from).collect(),
        refuse: refuse.iter().map(|p| p.to_string()).collect(),
    }
}

#[test]
fn refused_paths_gives_each_failing_path_with_its_why() {
    let env = ["**/.env", "**/.env.*", "!**/.env.example", "!**/.env.sample"];
    let rows: [(SaveRule, &str, SavedChange, Option<&str>); 11] = [
        (rule(&["src"], &[], &[]), "src/a", SavedChange::Added, None),
        (rule(&["src"], &[], &[]), "root-new", SavedChange::Added, Some(OUTSIDE)),
        (rule(&["src"], &[], &[]), "srcx/f", SavedChange::Modified, Some(OUTSIDE)),
        (rule(&["src"], &[], &[]), "old", SavedChange::Deleted, Some(OUTSIDE)),
        (rule(&[], &[], &[]), "new-root", SavedChange::Added, None),
        (rule(&[], &[], &env), ".env", SavedChange::Added, Some("matches **/.env")),
        (rule(&[], &[], &env), "src/.env.local", SavedChange::Modified, Some("matches **/.env.*")),
        (rule(&[], &[], &env), "src/.env.example", SavedChange::Added, None),
        (rule(&[], &[], &["**/*.pem"]), "src/k.pem", SavedChange::Deleted, None),
        (rule(&["src"], &[], &env), "x/.env", SavedChange::Added, Some(OUTSIDE)),
        (rule(&["src"], &["srcx", ".env"], &env), "srcx/.env.local", SavedChange::Added, None),
    ];
    for (rule, path, change, why) in rows {
        let saved = [SavedPath { path: PathBuf::from(path), change }];
        let expected: Vec<RefusedPath> =
            why.map(|why| RefusedPath { path: PathBuf::from(path), why: why.to_string() }).into_iter().collect();
        assert_eq!(refused_paths(&rule, &saved), expected, "rule {rule:?}, path {path:?}, change {change:?}");
    }
}

#[test]
fn refused_paths_keeps_the_saved_order() {
    let saved = [
        SavedPath { path: PathBuf::from("root-new"), change: SavedChange::Added },
        SavedPath { path: PathBuf::from("src/ok"), change: SavedChange::Added },
        SavedPath { path: PathBuf::from("srcx/f"), change: SavedChange::Added },
    ];
    assert_eq!(refused_paths(&rule(&["src"], &[], &[]), &saved), vec![
        RefusedPath { path: PathBuf::from("root-new"), why: OUTSIDE.to_string() },
        RefusedPath { path: PathBuf::from("srcx/f"), why: OUTSIDE.to_string() },
    ]);
}
