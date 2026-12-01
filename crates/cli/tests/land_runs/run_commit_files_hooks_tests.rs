//! Integration-folder commit-files runs hooks after a landing, except when the paths are already held.
use std::fs;
use crate::{json::check, support::{raw, write, write_hook, ZONE}};
use super::run_commit_files_tests::Setup;

const INTEGRATION: &str = "refs/heads/integration";

fn landed() -> Setup {
    let s = Setup::new();
    let zone = s.f.commit(&s.f.base, &[("src/file", b"zone work\n")], "zone work\n");
    raw(&s.f.git, &["update-ref", ZONE, zone.as_str()]);
    let squash = check(s.f.command(&s.f.git.repo, &["--json", "--actor", "integrator", "squash", "core"])
        .output().unwrap(), "squash", 0, "squashed");
    check(s.f.command(&s.f.git.repo, &["--json", "--actor", "integrator", "land", squash.text("commit")])
        .output().unwrap(), "land", 0, "landed");
    s
}

#[test]
fn commit_files_hook_refusals_leave_landing_unmoved() {
    let mut failed = Vec::new();
    for hook in ["pre-commit", "commit-msg"] {
        let result = std::panic::catch_unwind(|| {
            let s = landed(); write(&s.folder, "src/receipt", b"receipt\n");
            write_hook(&s.f.common, hook, b"#!/bin/sh\necho hook-out-token\necho hook-err-token >&2\nexit 7\n");
            let tip = s.f.git.read_ref(INTEGRATION).unwrap();
            let landing = fs::read(s.f.common.join("mortar/landing.json")).ok(); let log = s.f.log();
            let plain = s.f.command(&s.folder, &["--actor", "integrator", "commit-files", "src/receipt"]).output().unwrap();
            assert_eq!(plain.status.code(), Some(3), "{hook} plain: {plain:?}");
            let text = format!("{}{}", String::from_utf8_lossy(&plain.stdout), String::from_utf8_lossy(&plain.stderr));
            let lines = [format!("the {hook} hook refused the commit, exit 7"),
                "no commit was written; refs/heads/integration did not move and the folder's index is as it was".into(),
                "output: hook-out-token".into(), "output: hook-err-token".into()];
            let mut rest = text.as_str();
            for line in &lines { rest = rest.split_once(line.as_str()).unwrap_or_else(|| panic!("{hook}: missing or out of order {line}: {text}")).1; }
            assert_eq!(s.f.git.read_ref(INTEGRATION).unwrap(), tip);
            assert_eq!(fs::read(s.f.common.join("mortar/landing.json")).ok(), landing); assert_eq!(s.f.log(), log);
            let r = check(s.f.command(&s.folder, &["--json", "--actor", "integrator", "commit-files", "src/receipt"])
                .output().unwrap(), "commit-files", 3, "refused");
            assert_eq!(r.text("hook"), hook); assert_eq!(r.number("code"), 7);
            let output = r.text("output"); assert!(output.contains("hook-out-token") && output.contains("hook-err-token"), "{output}");
            assert_eq!(r.lines(), lines.join("\n"));
            assert_eq!(r.text("next"), format!("fix what the {hook} hook reports, then mr commit-files again"));
            assert_eq!(s.f.git.read_ref(INTEGRATION).unwrap(), tip);
            assert_eq!(fs::read(s.f.common.join("mortar/landing.json")).ok(), landing); assert_eq!(s.f.log(), log);
        });
        if result.is_err() { failed.push(hook); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[test]
fn commit_files_hook_rewrites_the_commit_message() {
    let s = landed(); write(&s.folder, "src/receipt", b"receipt\n");
    write_hook(&s.f.common, "commit-msg", b"#!/bin/sh\nprintf 'rewritten by hook\\n' > \"$1\"\n");
    check(s.f.command(&s.folder, &["--json", "--actor", "integrator", "commit-files", "src/receipt", "--message", "original"])
        .output().unwrap(), "commit-files", 0, "committed");
    let tip = s.f.git.read_ref(INTEGRATION).unwrap().unwrap();
    assert_eq!(raw(&s.f.git, &["show", "-s", "--format=%s", tip.as_str()]), b"rewritten by hook\n");
}

#[test]
fn commit_files_hook_is_not_run_when_paths_are_same() {
    let s = landed(); write(&s.folder, "src/file", b"zone work\n");
    let marker = s.f.root.join("hook-ran");
    write_hook(&s.f.common, "pre-commit", format!("#!/bin/sh\ntouch \"{}\"\nexit 1\n", marker.display()).as_bytes());
    let tip = s.f.git.read_ref(INTEGRATION).unwrap();
    let landing = fs::read(s.f.common.join("mortar/landing.json")).ok(); let log = s.f.log();
    let r = check(s.f.command(&s.folder, &["--json", "--actor", "integrator", "commit-files", "src/file"])
        .output().unwrap(), "commit-files", 0, "same");
    assert!(!r.flag("moved")); assert_eq!(s.f.git.read_ref(INTEGRATION).unwrap(), tip);
    assert_eq!(fs::read(s.f.common.join("mortar/landing.json")).ok(), landing); assert_eq!(s.f.log(), log);
    assert!(!marker.exists());
}
