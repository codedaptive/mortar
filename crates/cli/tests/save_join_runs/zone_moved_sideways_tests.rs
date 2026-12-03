//! A zone moved during the real join is protected and reported through the CLI as refused.
use crate::{json, support::{fixture_partners::Partners, oid, stdin, CHILD_ENV, REQUEST, ZONE}};
use std::{fs, process::{Command, Stdio}};

#[test]
fn zone_moved_sideways_reports_the_protected_join_refused() {
    let f = Partners::new();
    f.set();
    f.commit_request("src/core/c.txt", b"request work\n");
    let request = f.tip(REQUEST);
    let tree = f.git.commit_info(&f.base).unwrap().tree;
    let sideways = oid(&testkit::raw_git(&f.repo.path, &["commit-tree", tree.as_str(), "-p", f.base.as_str()], &stdin(b"sideways\n")).stdout);
    let common = f.git.common_dir().unwrap();
    let dir = common.join("sideways-git");
    fs::create_dir(&dir).unwrap();
    let marker = common.join("sideways-fired");
    let target = common.join("sideways-target");
    // The join's ancestor check of the request against its base moves the zone sideways first, once. A later
    // merge-base against that sideways tip records the commit join proposes to move the zone to: its last argument
    // that is neither an option nor the sideways tip.
    testkit::write_git_path_shim(&dir, br##"if has_arg merge-base "$@" && has_arg --is-ancestor "$@" && has_arg "$RACE_REQUEST" "$@" && has_arg "$RACE_BASE" "$@" && [ ! -e "$RACE_MARKER" ]; then
  : > "$RACE_MARKER"
  "$real_git" -C "$RACE_REPO" update-ref refs/heads/zone/core "$RACE_TIP"
fi
if has_arg merge-base "$@" && has_arg "$RACE_TIP" "$@"; then
  proposed=
  for arg in "$@"; do
    case $arg in
      -*|"$RACE_TIP") ;;
      *) proposed=$arg ;;
    esac
  done
  printf '%s' "$proposed" > "$RACE_TARGET"
fi
exec "$real_git" "$@"
"##).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_ccwuji"))
        .current_dir(&f.request).env_clear().envs(CHILD_ENV)
        .env("PATH", testkit::path_with_first(&dir)).env("HOME", &f.repo.path).env("USERPROFILE", &f.repo.path).env("TMPDIR", &f.tmp.0)
        .env("TMP", &f.tmp.0).env("TEMP", &f.tmp.0)
        .env("CODETEAM_SESSION", "harness")
        .env("RACE_REPO", &f.repo.path).env("RACE_REQUEST", request.as_str()).env("RACE_BASE", f.base.as_str())
        .env("RACE_TIP", sideways.as_str()).env("RACE_MARKER", &marker).env("RACE_TARGET", &target)
        .stdin(Stdio::null()).args(["--json", "join"]).output().unwrap();
    let r = json::check(out, "join", 3, "refused");
    assert!(marker.exists());
    let proposed = fs::read_to_string(target).unwrap();
    let lines = r.strings("lines");
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0], "the snapshot ref moved as the work was saved first");
    // Pins the line up to the ancestor clause; the tail after it is oplog's wording and is not pinned.
    assert!(lines[1].starts_with(&format!("join op log: ref refs/heads/zone/core is protected by join: moving it from {sideways} to {proposed} is not a fast-forward; nothing was changed; move it only to a commit that has {sideways} as an ancestor")), "{}", lines[1]);
    assert_eq!(r.text("owner"), "the zone's coordinator");
    assert_eq!(r.text("next"), "ask the zone's coordinator why refs/heads/zone/core moved, then ccwuji join");
    assert_eq!(f.tip(ZONE), sideways);
    assert_eq!(f.tip(REQUEST), request);
}
