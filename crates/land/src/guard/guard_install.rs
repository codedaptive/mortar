//! guard_install: put the guard's config and both hooks in place. It runs git and does file I/O, so it has no sibling
//! unit test; its decisions are decide_hook_writes and decide_config_write, each with its _tests.
//! tests/land_rit/guard_installation.rs checks a fresh install's bytes of guard.json and both hooks and, on unix,
//! their exec bits, a repeat install changing nothing, ForeignHook refusing either hook with nothing written and an
//! install from a linked worktree. tests/land_rit/guard_codec.rs checks guard.json's bytes. tests/guard_zit/install.rs
//! checks old scripts replaced and a foreign hook beside an old script refused with nothing written.

use std::fs::{self, File};
use std::path::Path;

use gitio::Git;

use super::decide_config_write::decide_config_write;
use super::decide_hook_writes::decide_hook_writes;
use super::guard_config_path::guard_config_path;
use super::guard_config_text::guard_config_text;
use super::guard_hook_script::guard_hook_script;
use super::hook_mode::HOOK_MODE;
use super::read_hooks::read_hooks;
use super::read_optional::read_optional;
use super::rewrite_old_hooks_in::rewrite_old_hooks_in;
use super::set_exec_bits::set_exec_bits;
use super::write_replacing::write_replacing;
use super::GuardError;
use crate::LandRefs;

/// Installs the guard for `refs`: guard.json under the common dir, and the reference-transaction and pre-push hooks
/// in the folder git runs hooks from (core.hooksPath honoured). The caller must run check_hooks_path first: a relative
/// core.hooksPath gets hooks only where git looks from this worktree, leaving the other folders unguarded; only an
/// unset, absolute, `~`-led or `%(prefix)/`-led one is shared by all. A hook that is not Wuji's is refused as
/// ForeignHook, the first in GUARD_HOOK_NAMES order, before anything is written; the script written before the
/// rename counts as Wuji's own.
/// guard.json is rewritten only when its bytes differ, and written before the hooks so a hook never runs without its
/// config. Then each hook holding the script written before the rename is replaced with today's, missing hooks are
/// written, and Wuji's own get their mode set (on unix; Windows has none) and are otherwise left. Repeat-safe.
pub fn guard_install(git: &Git, refs: &LandRefs) -> Result<(), GuardError> {
    let hooks_dir = git.hooks_path().map_err(GuardError::Git)?;
    let common = git.common_dir().map_err(GuardError::Git)?;
    let hooks = read_hooks(&hooks_dir)?;
    let writes = decide_hook_writes(&hooks)?;
    let config = guard_config_path(&common);
    let text = guard_config_text(refs);
    if decide_config_write(read_optional(&config)?.as_deref(), &text) {
        if let Some(folder) = config.parent() {
            create_dir_all(folder)?;
        }
        write_replacing(&config, text.as_bytes(), None)?;
    }
    rewrite_old_hooks_in(&hooks_dir)?;
    // core.hooksPath may name a folder that does not exist yet.
    create_dir_all(&hooks_dir)?;
    for (path, name) in writes {
        match name {
            Some(name) => write_replacing(&path, guard_hook_script(name).as_bytes(), Some(HOOK_MODE))?,
            None => set_hook_mode(&path)?,
        }
    }
    Ok(())
}

/// Sets HOOK_MODE (on unix; Windows sets no mode) on the existing hook at `path` through an open handle, failing as
/// Io naming the hook.
fn set_hook_mode(path: &Path) -> Result<(), GuardError> {
    File::open(path)
        .and_then(|file| set_exec_bits(&file, HOOK_MODE))
        .map_err(|error| GuardError::Io { path: path.to_path_buf(), error })
}

/// fs::create_dir_all, failing as Io naming the folder.
fn create_dir_all(dir: &Path) -> Result<(), GuardError> {
    fs::create_dir_all(dir).map_err(|error| GuardError::Io { path: dir.to_path_buf(), error })
}
