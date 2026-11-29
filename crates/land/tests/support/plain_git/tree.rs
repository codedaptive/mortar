//! tree: a tree made with plain git.

use super::oid_out::oid_out;
use gitio::{Git, Oid};

/// A tree holding exactly `files` (name, content), each at the top level.
pub fn tree(git: &Git, files: &[(&str, &str)]) -> Oid {
    let mut listing = String::new();
    for (name, content) in files {
        let blob = oid_out(git, &["hash-object", "-w", "--stdin"], content.as_bytes());
        listing.push_str(&format!("100644 blob {blob}\t{name}\n"));
    }
    oid_out(git, &["mktree"], listing.as_bytes())
}
