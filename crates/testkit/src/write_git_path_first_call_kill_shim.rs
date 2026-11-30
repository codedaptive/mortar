//! A `git` on a worker's PATH that kills the worker at its first git call after a gate file
//! matches a pattern, paired with run_with_kill_gate. Covered by tests/path_first_call_kill_shim.rs.

use crate::{write_git_path_shim, KillPoint};
use std::fs;
use std::io;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

/// Writes into `folder` a write_git_path_shim `git`, a file holding the gate's path, a file holding
/// `pattern`, and an empty call counter; returns the shim's path. The caller puts `folder` first on
/// the worker's PATH (path_with_first). The gate opens once a line of the file at `gate` matches `pattern`, a grep basic regular
/// expression (`"kind":"join-rebase".*"phase":"done"` opens on an op log's done record of that
/// kind); a missing file is closed. While the gate is closed every call execs real git. The first
/// call once it is open, whatever its verb and arguments, kills the shim's parent (the worker)
/// before or after running that call, then holds the kill gate until run_with_kill_gate has
/// reaped the worker; every later call execs real git, so a git that the selected call's own
/// hooks run is not killed. `pattern` must be one line; otherwise the error is InvalidInput.
pub fn write_git_path_first_call_kill_shim(
    folder: &Path,
    gate: &Path,
    pattern: &str,
    point: KillPoint,
) -> io::Result<PathBuf> {
    // grep -f reads each line of its file as a pattern of its own, so a second line would also open the gate.
    if pattern.contains('\n') {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "pattern must be one line"));
    }
    // The kernel runs the script by the path PATH lookup found, so $0 names the shim in `folder`.
    // The gate's path and the pattern are read from files beside it, so neither needs shell quoting.
    let mut body = br#"# The worker is our parent; save it before anything can change it.
worker=$PPID
shim_dir=${0%/*}
gate=$(cat "$shim_dir/git-path-first-call-kill-shim.gate")
grep -qs -f "$shim_dir/git-path-first-call-kill-shim.pattern" -- "$gate" || exec "$real_git" "$@"
counter="$shim_dir/git-path-first-call-kill-shim.count"
printf 'x\n' >> "$counter"
# Arithmetic expansion drops the padding some wc implementations print.
count=$(($(wc -l < "$counter")))
[ "$count" -eq 1 ] || exec "$real_git" "$@"
"#
    .to_vec();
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
    fs::write(folder.join("git-path-first-call-kill-shim.gate"), gate.as_os_str().as_bytes())?;
    fs::write(folder.join("git-path-first-call-kill-shim.pattern"), format!("{pattern}\n"))?;
    fs::write(folder.join("git-path-first-call-kill-shim.count"), b"")?;
    write_git_path_shim(folder, &body)
}
