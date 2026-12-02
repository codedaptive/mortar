//! rewrite_old_hooks_in: replace each guard hook in one hooks folder that holds the script written before the
//! rename. It does file I/O, so it has no unit test; tests/guard_zit/rewrite.rs covers it through
//! rewrite_old_guard_hooks and tests/guard_zit/install.rs through guard_install.

use std::path::{Path, PathBuf};

use super::guard_hook_names::GUARD_HOOK_NAMES;
use super::guard_hook_script::guard_hook_script;
use super::hook_mode::HOOK_MODE;
use super::old_guard_hook_script::old_guard_hook_script;
use super::read_optional::read_optional;
use super::write_replacing::write_replacing;
use super::GuardError;

/// For each name in GUARD_HOOK_NAMES, in that order: when `hooks_dir/<name>` holds exactly old_guard_hook_script's
/// text, writes guard_hook_script's text over it with HOOK_MODE and answers its path. Any other file, or none, is
/// left untouched.
pub(crate) fn rewrite_old_hooks_in(hooks_dir: &Path) -> Result<Vec<PathBuf>, GuardError> {
    let mut rewritten = Vec::new();
    for name in GUARD_HOOK_NAMES {
        let path = hooks_dir.join(name);
        if read_optional(&path)?.is_some_and(|bytes| bytes == old_guard_hook_script(name).as_bytes()) {
            write_replacing(&path, guard_hook_script(name).as_bytes(), Some(HOOK_MODE))?;
            rewritten.push(path);
        }
    }
    Ok(rewritten)
}
