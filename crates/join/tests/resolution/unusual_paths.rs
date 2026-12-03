use super::*;
use testkit::{raw_git, RawGitOpts};
#[cfg(unix)] // Windows lacks an exec-bit #!/bin/sh git on PATH: a git that refuses ls-tree
use testkit::{path_with_first, write_git_path_shim};

#[test]
fn resolve_reports_the_unwritable_join_state_temp_path() {
    let r = Paused::new("none");
    let temp = r.f.repo.path.join(".git/wuji-join.json.tmp");
    fs::create_dir(&temp).unwrap();
    let result = r.resolve(&r.caller_tree());
    assert!(matches!(&result, Err(JoinRunError::StateWrite { path, .. }) if path == &temp), "{result:?}");
}

#[test]
fn real_state_encoding_and_decoding_round_trip_escaped_unicode_and_control_paths_through_resolve() {
    // Port of the extracted codec roundtrip through PUBLIC join writes/resolve reads, for reachable real states.
    let controls: String = (1u32..0x20).map(|c| char::from_u32(c).unwrap()).collect();
    // Windows forbids `"` and 0x01-0x1f in a file name and reads `\` as a separator: these rows run on Unix only.
    let unix_rows = if cfg!(unix) { vec!["a\"b\\c\nd\te\rf\u{8}g\u{c}h".to_string(), controls] } else { Vec::new() };
    for name in unix_rows.into_iter().chain(["café/日本.txt".into(), "x,y]z".into()]) {
        let r = Paused::named(&name, "none");
        assert!(r.state_text().contains("\"files_written\":false"));
        r.first(); // The decoded name is used to write the actual file and is returned byte-for-byte.
        assert!(!r.f.repo.path.join(".git/wuji-join.json.tmp").exists());
        fs::write(r.f.repo.path.join(&name), b"resolved\n").unwrap();
        let to = rebased(r.resolve(&r.caller_tree()).unwrap(), &r.tip);
        let info = r.f.git.commit_info(&to).unwrap();
        assert_eq!(r.f.blob(&info.tree, &name), b"resolved\n");
        assert_one_rebase(&r, &to);
    }
}

#[test]
fn rename_rename_absent_original_is_skipped_then_deleted_without_reverting_unrelated_zone_work() {
    let f = Fixture::new();
    let payload: &[u8] = b"identical long original rename payload\n";
    let base_tree = f.tree(&[("original", payload), ("outside", b"old outside\n")]);
    let base = f.commit(&base_tree, &[], "base\n", &author("Base", "1700000000 +0000"));
    let zone_tree = f.tree(&[("ours", payload), ("outside", b"advanced zone work\n")]);
    let zone = f.commit(&zone_tree, std::slice::from_ref(&base), "zone rename\n", &author("Zone", "1700000100 +0000"));
    let request_tree = f.tree(&[("theirs", payload), ("outside", b"old outside\n")]);
    let tip = f.commit(&request_tree, std::slice::from_ref(&base), "request rename\n", &author("Topic", "1700000200 +0000"));
    join_refs(&f, &zone, &tip);
    let r = Paused { f, path: "original".into(), base, bad: tip.clone(), tip, zone, extras: vec![] };
    let answer = caller(&r.f.git, || join::join(&r.f.git, &r.f.repo.path, JOIN_ZONE, REQUEST_REF, ACTOR)).unwrap();
    assert!(matches!(answer, JoinAnswer::Conflicted { files, .. } if files.contains(&PathBuf::from("original"))));
    let caller_tree = r.f.tree(&[("ours", b"chosen rename resolution\n"), ("outside", b"stale caller outside\n")]);
    let first = r.resolve(&caller_tree).unwrap();
    assert!(matches!(first, JoinAnswer::FilesWritten { files, skipped, gitlinks, .. }
        if skipped == vec![PathBuf::from("original")] && files.contains(&PathBuf::from("ours")) && files.contains(&PathBuf::from("theirs")) && gitlinks.is_empty()));
    assert!(!r.f.repo.path.join("original").exists());
    fs::write(r.f.repo.path.join("ours"), b"chosen rename resolution\n").unwrap();
    fs::remove_file(r.f.repo.path.join("theirs")).unwrap();
    let to = rebased(r.resolve(&caller_tree).unwrap(), &r.tip);
    assert_eq!(r.f.git.commit_info(&to).unwrap().tree, r.f.tree(&[("ours", b"chosen rename resolution\n"), ("outside", b"advanced zone work\n")]));
    assert_one_rebase(&r, &to);
}

#[test]
fn conflicted_gitlink_is_listed_not_written_and_directory_markers_are_skipped_for_caller_tree_overlay() {
    let f = Fixture::new(); let empty = f.tree(&[]);
    let sub_base = f.commit(&empty, &[], "sub base\n", &author("Sub", "1700000000 +0000"));
    let sub_zone = f.commit(&empty, std::slice::from_ref(&sub_base), "sub zone\n", &author("Sub", "1700000100 +0000"));
    let sub_request = f.commit(&empty, std::slice::from_ref(&sub_base), "sub request\n", &author("Sub", "1700000200 +0000"));
    let sub_choice = f.commit(&empty, &[sub_zone.clone(), sub_request.clone()], "sub chosen\n", &author("Sub", "1700000300 +0000"));
    let base_tree = gitlink_tree(&f, &sub_base, b"old outside\n");
    let base = f.commit(&base_tree, &[], "base\n", &author("Base", "1700000000 +0000"));
    let zone_tree = gitlink_tree(&f, &sub_zone, b"advanced zone work\n");
    let zone = f.commit(&zone_tree, std::slice::from_ref(&base), "zone submodule\n", &author("Zone", "1700000100 +0000"));
    let request_tree = gitlink_tree(&f, &sub_request, b"old outside\n");
    let tip = f.commit(&request_tree, std::slice::from_ref(&base), "request submodule\n", &author("Topic", "1700000200 +0000"));
    join_refs(&f, &zone, &tip);
    let r = Paused { f, path: "module".into(), base, bad: tip.clone(), tip, zone, extras: vec![] };
    let answer = caller(&r.f.git, || join::join(&r.f.git, &r.f.repo.path, JOIN_ZONE, REQUEST_REF, ACTOR)).unwrap();
    assert!(matches!(answer, JoinAnswer::Conflicted { files, .. } if files == vec![PathBuf::from("module")]));
    fs::create_dir_all(r.f.repo.path.join("module")).unwrap();
    fs::write(r.f.repo.path.join("module/keep"), b"<<<<<<< nested submodule bytes stay\n").unwrap();
    let caller_tree = gitlink_tree(&r.f, &sub_choice, b"stale caller outside\n");
    let before = r.f.state();
    let answer = r.resolve(&caller_tree).unwrap();
    assert!(matches!(answer, JoinAnswer::FilesWritten { files, skipped, gitlinks, .. }
        if files.is_empty() && skipped.is_empty() && gitlinks == vec![PathBuf::from("module")]));
    r.f.assert_state(&before); assert!(r.log().is_empty());
    assert_eq!(fs::read(r.f.repo.path.join("module/keep")).unwrap(), b"<<<<<<< nested submodule bytes stay\n");
    let to = rebased(r.resolve(&caller_tree).unwrap(), &r.tip);
    let info = r.f.git.commit_info(&to).unwrap();
    assert_eq!(r.f.run(&["ls-tree", info.tree.as_str(), "--", "module"]), format!("160000 commit {sub_choice}\tmodule\n").as_bytes());
    assert_eq!(r.f.blob(&info.tree, "outside"), b"advanced zone work\n");
    assert_eq!(fs::read(r.f.repo.path.join("module/keep")).unwrap(), b"<<<<<<< nested submodule bytes stay\n");
    assert_one_rebase(&r, &to);
}

#[cfg(unix)] // Windows lacks an exec-bit #!/bin/sh git on PATH: a git that refuses ls-tree
#[test]
fn a_non_gitlink_git_error_is_not_swallowed_by_first_write_classification() {
    let r = Paused::new("none");
    let shim = r.f.repo.path.join(".git/refuse-tree");
    fs::create_dir_all(&shim).unwrap();
    write_git_path_shim(&shim, br#"if has_arg ls-tree "$@"; then printf 'fixture tree read failed\n' >&2; exit 67; fi
exec "$real_git" "$@"
"#).unwrap();
    let tree = r.caller_tree(); let before = r.f.state(); let text = r.state_text();
    let answer = r.f.repo.path.join(".git/refused-tree-answer");
    let mut command = testkit::test_child("resolution::unusual_paths::refused_tree_read_worker").unwrap();
    command.env("PATH", path_with_first(&shim)).env("WUJI_TEST_REPO", &r.f.repo.path).env("WUJI_TEST_TREE", tree.as_str())
        .env("WUJI_TEST_ANSWER", &answer);
    assert_child_ok(&mut command);
    // A missing answer file means the child ran no worker, so this read fails rather than passing vacuously.
    // The shim's refusal comes back as JoinRunError::Git carrying the shim's own exit 67 and stderr.
    let answer = fs::read_to_string(&answer).unwrap();
    assert!(answer.starts_with("Err(Git("), "{answer}");
    assert!(answer.contains("code: Some(67)") && answer.contains("fixture tree read failed"), "{answer}");
    r.f.assert_state(&before); assert_eq!(r.state_text(), text); assert!(r.log().is_empty());
}

#[cfg(unix)] // Windows lacks an exec-bit #!/bin/sh git on PATH: a git that refuses ls-tree
#[test]
#[ignore = "the caller's locked resolve in a child whose PATH git refuses ls-tree; started by its parent test, which reads its answer"]
fn refused_tree_read_worker() {
    let repo = PathBuf::from(std::env::var_os("WUJI_TEST_REPO").unwrap());
    let tree = Oid::parse(&std::env::var("WUJI_TEST_TREE").unwrap()).unwrap();
    let git = Git::new(&repo);
    let result = caller(&git, || join::resolve(&git, &repo, &tree, ACTOR));
    fs::write(std::env::var_os("WUJI_TEST_ANSWER").unwrap(), format!("{result:?}")).unwrap();
    // The shim's own exit 67 and stderr, passed on unchanged.
    assert!(matches!(&result, Err(JoinRunError::Git(error))
        if error.code == Some(67) && error.stderr.contains("fixture tree read failed")), "{result:?}");
}

fn gitlink_tree(f: &Fixture, sub: &Oid, outside: &[u8]) -> Oid {
    f.tree(&[("outside", outside), (".gitmodules", b"[submodule \"module\"]\n\tpath = module\n\turl = ./unused\n")]);
    let opts = RawGitOpts { env: vec![("GIT_INDEX_FILE".into(), f.repo.path.join(".git/oracle-index").into_os_string())], ..RawGitOpts::default() };
    raw_git(&f.repo.path, &["update-index", "--add", "--cacheinfo", "160000", sub.as_str(), "module"], &opts);
    oid(&raw_git(&f.repo.path, &["write-tree"], &opts).stdout)
}
