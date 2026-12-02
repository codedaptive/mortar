//! The real git version read wired by shell/run.rs into the floor check, through the built ccwuji binary.
//! They run the built binary as a child process.

use crate::support::OwnDir;
use std::fs;
use std::process::{Command, Output};
use testkit::{path_with_first, write_git_path_shim};

fn ccwuji_with_git_version(version: &str, words: &[&str]) -> Output {
    let temp = OwnDir::new();
    let root = &temp.0;
    // The child's TMPDIR, outside `root` so ccvcslib's git-slots folder never lands in it.
    let tmp = OwnDir::new();
    let bin = root.join("bin");
    let work = root.join("work");
    fs::create_dir(&bin).unwrap();
    fs::create_dir(&work).unwrap();
    // The shim answers `version` or `--version` after leading `-c <name>=<value>` or `-C <dir>` pairs and
    // one-word global options; ccvcslib asks `git -c diff.autoRefreshIndex=false version`. A global option
    // with a separate value other than -c/-C (`--git-dir <path>`, `--work-tree <path>`) is not skipped, and
    // such a call goes to real git.
    write_git_path_shim(
        &bin,
        format!(
            r#"skip=
for a in "$@"; do
  if [ -n "$skip" ]; then skip=; continue; fi
  case "$a" in
    --version|version) printf 'git version {version}\n'; exit 0 ;;
    -c|-C) skip=1 ;;
    -*) ;;
    *) break ;;
  esac
done
exec "$real_git" "$@"
"#
        )
        .as_bytes(),
    )
    .unwrap();
    Command::new(env!("CARGO_BIN_EXE_ccwuji"))
        .args(words)
        .current_dir(work)
        .env_clear()
        .env("PATH", path_with_first(&bin))
        .env("HOME", root).env("USERPROFILE", root)
        .env("TMPDIR", &tmp.0)
        .env("GIT_CEILING_DIRECTORIES", root)
        .output()
        .expect("could not run the built ccwuji binary")
}

#[test]
fn ccwuji_log_floor_refusal_precedes_the_rename_move() {
    let f = crate::rename_runs::old_layout::OldLayout::new();
    let bin = f.root.0.join("floor-bin");
    fs::create_dir(&bin).unwrap();
    write_git_path_shim(&bin, b"case \"$*\" in *version*) printf 'git version 2.45.2\\n'; exit 0;; esac\nexec \"$real_git\" \"$@\"\n").unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_ccwuji"))
        .args(["--json", "log"]).current_dir(&f.repo).env_clear()
        .envs(crate::support::CHILD_ENV).env("PATH", path_with_first(&bin))
        .env("HOME", &f.root.0).env("USERPROFILE", &f.root.0).env("TMPDIR", &f.tmp.0)
        .env("GIT_CEILING_DIRECTORIES", &f.root.0).output().unwrap();
    assert_eq!(out.status.code(), Some(3), "{out:?}");
    assert!(String::from_utf8_lossy(&out.stdout).contains("git 2.45.2 found"));
    assert!(f.common.join("mortar").is_dir());
    assert!(!f.common.join("wuji").exists());
}

#[test]
fn ccwuji_join_with_git_2_45_is_refused_by_the_floor_before_any_folder_read() {
    let output = ccwuji_with_git_version("2.45.2", &["join", "--json"]);
    assert_eq!(output.status.code(), Some(3));
    let stdout = String::from_utf8(output.stdout).unwrap();
    assert_eq!(stdout, "{\"verb\":\"join\",\"ok\":false,\"outcome\":\"refused\",\"exit\":3,\"next\":\"install git 2.46 or newer, then run ccwuji join again\",\"lines\":[\"git 2.45.2 found; ccwuji needs git 2.46 or newer\"],\"owner\":\"this machine's git\"}\n");
    assert!(!stdout.contains("not-a-repository"));
}

#[test]
fn ccwuji_join_with_git_2_46_outside_a_repository_is_usage_not_a_repository() {
    for words in [vec!["join", "--json"], vec!["join"]] {
        let output = ccwuji_with_git_version("2.46.0", &words);
        assert_eq!(output.status.code(), Some(2), "{words:?}: {output:?}");
        let stdout = String::from_utf8(output.stdout).unwrap();
        if words.contains(&"--json") { assert!(stdout.contains("\"outcome\":\"not-a-repository\""), "{stdout}"); }
        assert!(stdout.contains("run ccwuji join inside the git repository"), "{stdout}");
        assert!(!stdout.contains("ccwuji needs git"));
    }
}

#[test]
fn ccwuji_log_outside_a_repository_is_usage_not_a_repository() {
    for words in [vec!["log", "--json"], vec!["log"]] {
        let output = ccwuji_with_git_version("2.46.0", &words);
        assert_eq!(output.status.code(), Some(2), "{words:?}: {output:?}");
        let stdout = String::from_utf8(output.stdout).unwrap();
        if words.contains(&"--json") { assert!(stdout.contains("\"outcome\":\"not-a-repository\""), "{stdout}"); }
        assert!(stdout.contains("whoever sets up Wuji in this repository"), "{stdout}");
        assert!(stdout.contains("run ccwuji log inside the git repository"), "{stdout}");
    }
}
