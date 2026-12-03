use crate::fixture::{repo, tree};
use crate::support::raw_opts;
use gitio::Oid;
use std::{fs, panic::catch_unwind, path::Path};
use testkit::raw_git;

#[test]
fn tree_of_files_writes_exactly_the_files() {
    let cases = ["evidence_and_attachment", "no_files", "refused_path", "absent_blob"];
    let mut failed = Vec::new();
    for name in cases {
        let result = catch_unwind(|| {
            let r = repo();
            let checked_out = tree(&r.git, &[("file", b"x\n")]);
            raw_git(&r.git.repo, &["read-tree", checked_out.as_str()], &raw_opts());
            let index = r.git.repo.join(".git/index");
            let before = fs::read(&index).unwrap();
            match name {
                "evidence_and_attachment" => {
                    let evidence = r.git.write_blob(b"{\"ok\":true}\n").unwrap();
                    let attachment = r.git.write_blob(b"log\r\n").unwrap();
                    let files = [
                        ("evidence.json".to_string(), evidence.clone()),
                        ("logs/run/attachment".to_string(), attachment.clone()),
                    ];
                    let written = r.git.tree_of_files(&files).unwrap();
                    assert_eq!(r.git.tree_entry(&written, Path::new("evidence.json")).unwrap(), Some(evidence.clone()));
                    assert_eq!(r.git.tree_entry(&written, Path::new("logs/run/attachment")).unwrap(), Some(attachment.clone()));
                    let listed = raw_git(&r.git.repo, &["ls-tree", "-r", written.as_str()], &raw_opts());
                    assert_eq!(
                        String::from_utf8(listed.stdout).unwrap(),
                        format!("100644 blob {evidence}\tevidence.json\n100644 blob {attachment}\tlogs/run/attachment\n")
                    );
                }
                "no_files" => {
                    assert_eq!(r.git.tree_of_files(&[]).unwrap().as_str(), "4b825dc642cb6eb9a060e54bf8d69288fbee4904");
                }
                "refused_path" => {
                    let blob = r.git.write_blob(b"x").unwrap();
                    let answer = r.git.tree_of_files(&[("a/../b".to_string(), blob)]);
                    assert!(
                        matches!(&answer, Err(error) if error.code.is_none() && error.stderr.contains("a/../b")),
                        "{name}: {answer:?}"
                    );
                }
                "absent_blob" => {
                    let absent = Oid::parse(&"1".repeat(40)).unwrap();
                    let answer = r.git.tree_of_files(&[("evidence.json".to_string(), absent)]);
                    assert!(
                        matches!(&answer, Err(error) if error.code.is_some() && !error.stderr.is_empty()),
                        "{name}: {answer:?}"
                    );
                }
                _ => unreachable!(),
            }
            assert_eq!(fs::read(&index).unwrap(), before, "{name}: index changed");
        });
        if result.is_err() { failed.push(name); }
        else { eprintln!("PASS row: {name}"); }
    }
    assert!(failed.is_empty(), "failed rows: {}", failed.join(", "));
}
