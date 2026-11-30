//! A `git` on a worker's PATH that kills the worker at its nth call of one git verb, paired with
//! run_with_kill_gate. Covered by tests/path_kill_shim.rs.

use crate::{write_git_path_shim, KillPoint};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Writes a write_git_path_shim `git` and its call counter into `folder` (read_git_path_verb_kill_count
/// reads it); returns the shim's path. The caller puts `folder` first on the worker's PATH
/// (path_with_first). A call's verb is its first non-option argument: `-C`, `-c`, `--git-dir` and `--work-tree` take the next
/// word as their value, and any other word starting with `-` is a flag on its own. Every call
/// whose verb is `verb` is counted; the nth kills the shim's parent (the worker) before or after
/// running that call, then holds the kill gate until run_with_kill_gate has reaped the worker.
/// Every other call, including one with no verb, execs real git uncounted. `verb` must be
/// non-empty ASCII letters, digits and `-`, not starting with `-`, and `nth` counts from 1;
/// otherwise the error is InvalidInput.
pub fn write_git_path_verb_kill_shim(
    folder: &Path,
    verb: &str,
    nth: usize,
    point: KillPoint,
) -> io::Result<PathBuf> {
    if nth == 0 {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "nth verb call counts from 1"));
    }
    // The verb is written into the script unquoted, so only a plain git verb word is accepted.
    if verb.is_empty()
        || verb.starts_with('-')
        || !verb.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
    {
        return Err(io::Error::new(io::ErrorKind::InvalidInput, "verb must be a plain git verb"));
    }
    // The kernel runs the script by the path PATH lookup found, so $0 names the shim in `folder`.
    let mut body = br#"# The worker is our parent; save it before anything can change it.
worker=$PPID
# is_verb <want> "$@": true when the first non-option argument of "$@" is <want>.
is_verb() {
  want=$1
  shift
  while [ "$#" -gt 0 ]; do
    case $1 in
      -C|-c|--git-dir|--work-tree)
        [ "$#" -ge 2 ] || return 1
        shift 2
        ;;
      -*) shift ;;
      *)
        if [ "$1" = "$want" ]; then return 0; fi
        return 1
        ;;
    esac
  done
  return 1
}
"#
    .to_vec();
    body.extend(format!("is_verb {verb} \"$@\" || exec \"$real_git\" \"$@\"\n").as_bytes());
    body.extend(br#"counter="${0%/*}/git-path-verb-kill-shim.count"
printf 'x\n' >> "$counter"
# Arithmetic expansion drops the padding some wc implementations print.
count=$(($(wc -l < "$counter")))
"#);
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
    fs::write(folder.join("git-path-verb-kill-shim.count"), b"")?;
    write_git_path_shim(folder, &body)
}
