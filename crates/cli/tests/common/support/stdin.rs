//! stdin: testkit RawGitOpts that feed bytes to git's stdin, for fixture commands such as hash-object and commit-tree.
use testkit::RawGitOpts;

pub fn stdin(bytes: &[u8]) -> RawGitOpts { RawGitOpts { stdin: Some(bytes.to_vec()), ..Default::default() } }
