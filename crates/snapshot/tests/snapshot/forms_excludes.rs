use crate::support::{blob, tree_names, write, Fixture};
use gitio::Oid;
use snapshot::{folder_saved_state, snapshot_folder, RefusedFile};
use std::{fs, path::PathBuf};
// Unix only: these serve the test below; formatter_script writes the formatter with testkit's write_git_shim,
// which is cfg(unix) (it sets an exec bit), and Windows starts no #!/bin/sh script as a program.
#[cfg(unix)]
use {crate::support::formatter_script, snapshot::{snapshot_folder_formatted, FormatterResult}};

const CAP: u64 = 7;

fn exclusion_fixture() -> Fixture {
    let f = Fixture::new(&[("replace/child", b"old child\n")]);
    fs::remove_file(f.repo.path.join("replace/child")).unwrap();
    fs::remove_dir(f.repo.path.join("replace")).unwrap();
    for path in [
        "target/out", "a/b/target/out", "node_modules/out", "a/b/node_modules/out",
        ".build/out", "a/b/.build/out", "gen/out", "a/b/gen/out",
    ] {
        write(&f.repo.path, path, b"out");
    }
    for path in ["keep/gen", "keep/target", "targets/ok", "gen2/ok", "sub/big.bin", "big1.bin"] {
        write(&f.repo.path, path, b"keep");
    }
    for path in ["big.bin", "big[1].bin", "replace"] {
        write(&f.repo.path, path, b"12345678");
    }
    f
}

fn assert_exclusions(f: &Fixture, tree: &Oid, refused: &[RefusedFile]) {
    assert_eq!(refused, [
        RefusedFile { path: PathBuf::from("big.bin"), size: 8, cap: 7 },
        RefusedFile { path: PathBuf::from("big[1].bin"), size: 8, cap: 7 },
        RefusedFile { path: PathBuf::from("replace"), size: 8, cap: 7 },
    ]);
    assert_eq!(tree_names(&f.git, tree), [
        "big1.bin", "gen2/ok", "keep/gen", "keep/target", "root.txt", "sub/big.bin", "targets/ok",
    ]);
    for path in ["big1.bin", "gen2/ok", "keep/gen", "keep/target", "sub/big.bin", "targets/ok"] {
        assert_eq!(blob(&f.git, tree, path), b"keep", "{path}");
    }
}

#[test]
fn snapshot_folder_excludes_folder_names_and_exact_refused_paths_without_touching_index() {
    let f = exclusion_fixture();
    let before = fs::read(f.common.join("index")).unwrap();
    let outcome = snapshot_folder(&f.repo.path, &f.target, &["gen".into()], CAP).unwrap();
    assert!(outcome.written);
    assert_exclusions(&f, &outcome.tree, &outcome.refused);
    assert_eq!(fs::read(f.common.join("index")).unwrap(), before);
}

#[test]
fn folder_saved_state_uses_the_same_excludes_and_reports_refusals_before_and_after_snapshot() {
    let f = exclusion_fixture();
    let excludes = ["gen".into()];
    let before = folder_saved_state(&f.repo.path, &f.target, &excludes, CAP).unwrap();
    assert!(!before.saved);
    assert_exclusions(&f, &before.tree, &before.refused);
    let outcome = snapshot_folder(&f.repo.path, &f.target, &excludes, CAP).unwrap();
    let after = folder_saved_state(&f.repo.path, &f.target, &excludes, CAP).unwrap();
    assert!(after.saved);
    assert_eq!(before.tree, outcome.tree);
    assert_eq!(after.tree, outcome.tree);
    assert_exclusions(&f, &after.tree, &after.refused);
}

// Unix only: formatter_script writes the formatter with testkit's write_git_shim, which is cfg(unix) (it sets
// an exec bit), and Windows starts no #!/bin/sh script as a program.
#[cfg(unix)]
#[test]
fn snapshot_folder_formatted_formats_changes_but_not_excluded_folder_files() {
    let f = Fixture::new(&[]);
    write(&f.repo.path, "root.txt", b"change\n");
    write(&f.repo.path, "a/gen/secret", b"excluded\n");
    let (formatter, trace) = formatter_script(&f, b"for path in \"$@\"; do printf 'formatted\\n' >\"$path\"; done\n");
    let outcome = snapshot_folder_formatted(&f.repo.path, &f.target, &["gen".into()], 64, Some(&formatter)).unwrap();
    assert!(outcome.written);
    let formatted = outcome.formatted.unwrap();
    assert_eq!(formatted.result, FormatterResult::Formatted);
    assert_eq!(formatted.paths, vec![PathBuf::from("root.txt")]);
    assert_eq!(fs::read(trace).unwrap(), b"literal $(touch unexpected)\0--\0root.txt\0");
    assert_eq!(blob(&f.git, &outcome.tree, "root.txt"), b"formatted\n");
    assert_eq!(tree_names(&f.git, &outcome.tree), ["root.txt"]);
    assert_eq!(fs::read(f.repo.path.join("a/gen/secret")).unwrap(), b"excluded\n");
}
