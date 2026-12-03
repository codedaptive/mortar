use crate::fixture::{repo, tree};
use crate::support::raw_opts;
use std::{fs, panic::catch_unwind};
use testkit::raw_git;

#[test]
fn write_blob_stores_bytes_exactly() {
    let cases: [(&str, &[u8]); 4] = [
        ("nul", b"a\0b\n"),
        ("cr_lf", b"one\r\ntwo\r\n"),
        ("no_final_line_feed", b"last line"),
        ("empty", b""),
    ];
    let mut failed = Vec::new();
    for (name, bytes) in cases {
        let result = catch_unwind(|| {
            let r = repo();
            let checked_out = tree(&r.git, &[("file", b"x\n")]);
            raw_git(&r.git.repo, &["read-tree", checked_out.as_str()], &raw_opts());
            let index = r.git.repo.join(".git/index");
            let before = fs::read(&index).unwrap();
            let id = r.git.write_blob(bytes).unwrap();
            assert_eq!(r.git.object_bytes(std::slice::from_ref(&id)).unwrap(), vec![bytes.to_vec()], "{name}");
            if name == "empty" {
                assert_eq!(id.as_str(), "e69de29bb2d1d6434b8b29ae775ad8c2e48c5391", "{name}");
            }
            assert_eq!(fs::read(&index).unwrap(), before, "{name}: index changed");
        });
        if result.is_err() { failed.push(name); }
        else { eprintln!("PASS row: {name}"); }
    }
    assert!(failed.is_empty(), "failed rows: {}", failed.join(", "));
}
