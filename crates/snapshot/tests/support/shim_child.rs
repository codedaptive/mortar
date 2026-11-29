use super::{real_git, Fixture};
use std::ffi::OsString;
use std::os::unix::ffi::OsStrExt;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::fs;
use testkit::{test_child, write_git_shim};

static NEXT: AtomicUsize = AtomicUsize::new(0);

/// Runs the ignored test `entry` in a child of this test binary with a `git` shim first on its PATH, so code that
/// finds git once per process finds the shim. The shim is the preamble below, then `body`: `$real_git` names the
/// real git (bodies end `exec "$real_git" "$@"` and never call bare `git`, which would find the shim), and
/// `has_arg <verb> "$@"` finds a verb anywhere in argv, wherever `-c` options put it. This process's PATH is never
/// changed. Returns what the child wrote with `write_child_outcome`.
pub fn shim_child(f: &Fixture, body: &[u8], entry: &str, env: &[(&str, OsString)]) -> String {
    let dir = f.common.join(format!("shim-child-{}", NEXT.fetch_add(1, Ordering::Relaxed)));
    fs::create_dir(&dir).unwrap();
    let mut script = b"#!/bin/sh\nset -eu\nreal_git=".to_vec();
    script.extend_from_slice(&sh_quote(&real_git()));
    script.extend_from_slice(b"\nhas_arg() {\n  want=$1\n  shift\n  for arg in \"$@\"; do\n    if [ \"$arg\" = \"$want\" ]; then return 0; fi\n  done\n  return 1\n}\n");
    script.extend_from_slice(body);
    write_git_shim(&dir.join("git"), &script).unwrap();
    let outcome = dir.join("outcome");
    let path = std::env::var_os("PATH").unwrap_or_default();
    let child_path = std::env::join_paths(std::iter::once(dir.clone()).chain(std::env::split_paths(&path))).unwrap();
    let output = test_child(entry).unwrap()
        .env("PATH", child_path)
        .env("MORTAR_CHILD_REPO", &f.repo.path)
        .env("MORTAR_CHILD_OUTCOME", &outcome)
        .envs(env.iter().map(|(name, value)| (name, value)))
        .output().unwrap();
    assert!(output.status.success(), "child {entry} failed: {}\nstdout:\n{}\nstderr:\n{}",
        output.status, String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
    fs::read_to_string(&outcome).unwrap_or_else(|e| panic!("child {entry} wrote no outcome at {outcome:?}: {e}"))
}

/// `path` as one single-quoted sh word: each `'` becomes `'\''`.
fn sh_quote(path: &Path) -> Vec<u8> {
    let mut quoted = b"'".to_vec();
    for &byte in path.as_os_str().as_bytes() {
        if byte == b'\'' { quoted.extend_from_slice(b"'\\''"); } else { quoted.push(byte); }
    }
    quoted.push(b'\'');
    quoted
}
