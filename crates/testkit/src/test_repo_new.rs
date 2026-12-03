//! TestRepo::new performs real setup I/O; tests/support.rs covers init, the config identity and drop.

use crate::{raw_git_output, strip_verbatim_prefix, RawGitOpts, TestRepo};
use std::io;
use std::path::Path;

impl TestRepo {
    /// Makes a SHA-1 repository on branch main, independent of a caller's git-hook environment, whose own config
    /// holds the identity `Wuji Test <test@example.invalid>` so commits in it need no user or global config.
    /// `path` is the folder's canonical path: symlinks (macOS `/var` to `/private/var`) and Windows 8.3 short names
    /// resolved, and no `\\?\` verbatim prefix, so it compares equal as a Path (by component) to git's
    /// `--show-toplevel` answer, which Git for Windows prints with forward slashes.
    pub fn new() -> io::Result<Self> {
        let directory = tempfile::Builder::new().prefix("wuji-test-").tempdir()?;
        let path = strip_verbatim_prefix(&directory.path().canonicalize()?);
        setup_git(&path, &["init", "-b", "main", "--object-format=sha1"])?;
        setup_git(&path, &["config", "--local", "user.name", "Wuji Test"])?;
        setup_git(&path, &["config", "--local", "user.email", "test@example.invalid"])?;
        Ok(Self { path, directory })
    }
}

/// Runs one setup git command in `path` through raw_git_output with the user's and the system's config shut out;
/// a non-zero exit becomes an error carrying git's stderr.
fn setup_git(path: &Path, args: &[&str]) -> io::Result<()> {
    let opts = RawGitOpts {
        env: vec![("GIT_CONFIG_NOSYSTEM".into(), "1".into()), ("GIT_CONFIG_GLOBAL".into(), "/dev/null".into())],
        ..Default::default()
    };
    let output = raw_git_output(path, args, &opts);
    if !output.status.success() {
        return Err(io::Error::other(format!(
            "git {} in {}: {}: {}", args.join(" "), path.display(), output.status,
            String::from_utf8_lossy(&output.stderr)
        )));
    }
    Ok(())
}
