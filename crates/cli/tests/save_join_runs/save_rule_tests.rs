use crate::{json::Value, support::*};
use std::fs;

fn item(path: &str, key: &str, value: &str) -> Value {
    Value::Object(vec![("path".into(), Value::Text(path.into())), (key.into(), Value::Text(value.into()))])
}

#[test]
fn save_refuses_outside_paths_and_describes_the_remedies() {
    let f = Fixture::new();
    f.write("new-root", b"root\n"); f.write("other-root", b"outside\n");
    let head = f.head();
    let plain = f.app(&["save", "Save work"]);
    assert_eq!(plain.status.code(), Some(3));
    let text = String::from_utf8(plain.stdout).unwrap();
    for path in ["new-root", "other-root"] {
        assert!(text.lines().any(|line| line.contains(path) && line.contains("outside the request's paths")), "{text}");
    }
    let report = f.report(&["--json", "save", "Save work"], "save", 3, "refused");
    assert_eq!(report.items("refused_paths"), &[
        item("new-root", "why", "outside the request's paths"), item("other-root", "why", "outside the request's paths")]);
    for token in ["ccwuji need <path>", "ccwuji save \"<sentence>\" --path <path>", "folder"] {
        assert!(report.text("next").contains(token), "{}", report.text("next"));
    }
    assert_eq!(f.head(), head);
}

#[test]
fn save_default_refuse_rules_and_named_paths() {
    for (path, why) in [("src/.env", "matches **/.env"), ("src/x.pem", "matches **/*.pem")] {
        let f = Fixture::new(); f.write(path, b"secret\n"); let head = f.head();
        let refused = f.report(&["--json", "save", "Save work"], "save", 3, "refused");
        assert_eq!(refused.items("refused_paths"), &[item(path, "why", why)], "{path}");
        assert_eq!(f.head(), head);
        f.report(&["--json", "save", "Save work", "--path", path], "save", 0, "saved");
        assert_eq!(f.blob(&f.head(), path), b"secret\n");
    }
    let f = Fixture::new(); f.write("src/.env.example", b"example\n");
    f.report(&["--json", "save", "Save example"], "save", 0, "saved");
    assert_eq!(f.blob(&f.head(), "src/.env.example"), b"example\n");
    let f = Fixture::new(); f.write("outside", b"named root file\n");
    f.report(&["--json", "save", "Save root file", "--path", "outside"], "save", 0, "saved");
    assert_eq!(f.blob(&f.head(), "outside"), b"named root file\n");
}

#[test]
fn save_allows_a_needed_path() {
    let f = Fixture::new();
    let folder = f.root.join("needed-request");
    oplog::recover(&f.git, &f.common).unwrap();
    folders::make_request_folder(&setup(&f.git, &folder), "core", "needed", &["src".into()]).unwrap();
    crate::json::check(f.command(&folder, &["--json", "need", "sub"]).output().unwrap(), "need", 0, "needed");
    write(&folder, "sub/keep", b"needed work\n");
    crate::json::check(f.command(&folder, &["--json", "save", "Save needed"]).output().unwrap(), "save", 0, "saved");
    let head = f.git.read_ref("refs/heads/req/core/needed").unwrap().unwrap();
    assert_eq!(f.blob(&head, "sub/keep"), b"needed work\n");
}

#[test]
fn save_reports_added_modified_deleted_in_path_order() {
    let f = Fixture::new();
    f.write("src/a-new", b"added\n"); f.write("src/file", b"modified\n");
    fs::remove_file(f.request.join("sub/keep")).unwrap();
    let report = f.report(&["--json", "save", "Save changes"], "save", 0, "saved");
    assert_eq!(report.items("saved"), &[
        item("src/a-new", "change", "added"), item("src/file", "change", "modified"), item("sub/keep", "change", "deleted")]);
    let lines = report.strings("lines");
    let commit = lines.iter().position(|line| line.contains(report.text("commit"))).unwrap();
    assert_eq!(&lines[commit + 1..commit + 4], ["added src/a-new", "modified src/file", "deleted sub/keep"]);
}

#[test]
fn save_configured_refuse_list_replaces_defaults() {
    let f = Fixture::new();
    let output = f.command(&f.request, &["--json", "--actor", "harness", "init", "--", "--replace", "--origin", "main", "--integration", "integration", "--remote", "origin", "--zone", "core=src,sub", "--save-refuse", "**/*.txt"]).output().unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    f.write("src/note.txt", b"refused\n"); f.write("src/.env", b"allowed\n");
    let report = f.report(&["--json", "save", "Save configured"], "save", 3, "refused");
    assert_eq!(report.items("refused_paths"), &[item("src/note.txt", "why", "matches **/*.txt")]);
    fs::remove_file(f.request.join("src/note.txt")).unwrap();
    f.report(&["--json", "save", "Save env"], "save", 0, "saved");
    assert_eq!(f.blob(&f.head(), "src/.env"), b"allowed\n");
}

#[test]
fn join_refuses_unsaved_outside_paths_without_moving_branches() {
    let f = Fixture::new(); f.write("outside", b"work\n");
    let head = f.head(); let zone = f.git.read_ref(ZONE).unwrap();
    let plain = f.app(&["join"]); assert_eq!(plain.status.code(), Some(3));
    let text = String::from_utf8(plain.stdout).unwrap();
    assert!(text.lines().any(|line| line.contains("outside") && line.contains("outside the request's paths")), "{text}");
    let report = f.report(&["--json", "join"], "join", 3, "refused");
    assert_eq!(report.items("refused_paths"), &[item("outside", "why", "outside the request's paths")]);
    assert!(report.text("next").contains("ccwuji save \"<sentence>\" --path <path>"));
    assert_eq!(f.head(), head); assert_eq!(f.git.read_ref(ZONE).unwrap(), zone);
}
