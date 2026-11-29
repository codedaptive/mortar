//! A `git` on a worker's PATH that kills the worker at its nth ref update, paired with
//! run_with_kill_gate. Covered by tests/path_kill_shim.rs.

use crate::{write_git_path_shim, KillPoint};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Writes a write_git_path_shim `git` and its private call counter into `folder`; returns the
/// shim's path. The caller puts `folder` first on the worker's PATH (path_with_first). Every call
/// whose arguments include `update-ref` is counted; the nth kills the shim's parent (the worker)
/// before or after running the update, then holds the kill gate until run_with_kill_gate has
/// reaped the worker. Every other call execs real git.
pub fn write_git_path_kill_shim(folder: &Path, nth: usize, point: KillPoint) -> io::Result<PathBuf> {
    if nth == 0 {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "nth ref update counts from 1"));
    }
    // The kernel runs the script by the path PATH lookup found, so $0 names the shim in `folder`.
    let mut body = br#"# The worker is our parent; save it before anything can change it.
worker=$PPID
has_arg update-ref "$@" || exec "$real_git" "$@"
counter="${0%/*}/git-path-kill-shim.count"
printf 'x\n' >> "$counter"
# Arithmetic expansion drops the padding some wc implementations print.
count=$(($(wc -l < "$counter")))
"#.to_vec();
    body.extend(format!("[ \"$count\" -eq {nth} ] || exec \"$real_git\" \"$@\"\n").as_bytes());
    if point == KillPoint::After {
        body.extend(b"\"$real_git\" \"$@\"\n");
    }
    body.extend(br#"printf 'armed\n' > "$TESTKIT_GATE_ARMED"
kill -KILL "$worker"
# Keep our output pipes open until the outer test has observed and reaped worker death.
IFS= read -r release < "$TESTKIT_GATE_RELEASE"
[ "$release" = release ] || exit 97
# A live worker or zombie still has a pid; only parent reaping removes it.
if kill -0 "$worker" 2>/dev/null; then
  printf 'not-reaped\n' > "$TESTKIT_GATE_ACK"
else
  printf 'reaped\n' > "$TESTKIT_GATE_ACK"
fi
"#);
    fs::write(folder.join("git-path-kill-shim.count"), b"")?;
    write_git_path_shim(folder, &body)
}
