use crate::fixture::repo;
use crate::support::raw_opts;
use std::{fs, panic::catch_unwind};
use testkit::raw_git;

#[test]
fn hooks_path_configured_preserves_git_config_answers() {
    let cases = [
        ("unset", None),
        ("empty", Some("")),
        ("relative", Some("myhooks")),
        ("tilde", Some("~/h")),
        ("broken", None),
    ];
    let mut failed = Vec::new();
    for (name, value) in cases {
        let result = catch_unwind(|| {
            let r = repo();
            if name == "broken" {
                fs::write(r.path.join(".git/config"), b"[broken\n").unwrap();
            } else if let Some(value) = value {
                raw_git(&r.git.repo, &["config", "core.hooksPath", value], &raw_opts());
            }
            let answer = r.git.hooks_path_configured();
            if name == "broken" {
                assert!(matches!(&answer, Err(error) if error.code.is_some()), "{name}: {answer:?}");
            } else {
                assert!(matches!(&answer, Ok(actual) if actual.as_deref() == value),
                    "{name}: expected Ok({value:?}), got {answer:?}");
            }
        });
        if result.is_err() { failed.push(name); }
        else { eprintln!("PASS row: {name}"); }
    }
    assert!(failed.is_empty(), "failed rows: {}", failed.join(", "));
}
