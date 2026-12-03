//! on_install_map: the binary, harness skill files and the folders on their way are on the map; anything else, a
//! kind that does not match its path, or a path of an install from before the rename (SPEC-cli 07 item 1), is not. The test HOME is `/h`; a local skill sits under
//! the project `/p`.

use std::path::{Path, PathBuf};

use super::{on_install_map, RecordItem};

fn file(path: &str) -> RecordItem {
    RecordItem::File { path: PathBuf::from(path), hash: "aaaa".to_string() }
}

fn dir(path: &str) -> RecordItem {
    RecordItem::Dir { path: PathBuf::from(path) }
}

/// The placed binary: `ccwuji`, `ccwuji.exe` on Windows (SPEC-cli 07). plan_uninstall_tests uses it too.
pub(super) fn bin() -> String {
    format!("/h/.local/bin/ccwuji{}", std::env::consts::EXE_SUFFIX)
}

fn on(item: &RecordItem) -> bool {
    on_install_map(item, Path::new("/h"))
}

#[test]
fn the_placed_binary_is_on_the_map() {
    assert!(on(&file(&bin())));
}

#[test]
fn each_harness_skill_file_global_or_local_is_on_the_map() {
    for path in [
        "/h/.claude/skills/ccwuji/SKILL.md",
        "/p/.claude/skills/ccwuji/SKILL.md",
        "/h/.agents/skills/ccwuji/SKILL.md",
        "/p/.agents/skills/ccwuji/SKILL.md",
        "/h/.cursor/skills/ccwuji/SKILL.md",
        "/p/.cursor/skills/ccwuji/SKILL.md",
    ] {
        assert!(on(&file(path)), "{path}");
    }
}

#[test]
fn each_folder_install_may_create_is_on_the_map() {
    for path in [
        "/h/.local",
        "/h/.local/bin",
        "/h/.local/state",
        "/h/.local/state/ccwuji",
        "/h/.claude",
        "/h/.claude/skills",
        "/h/.claude/skills/ccwuji",
        "/p/.claude/skills/ccwuji",
        "/h/.agents",
        "/h/.agents/skills",
        "/h/.agents/skills/ccwuji",
        "/p/.agents",
        "/h/.cursor",
        "/h/.cursor/skills",
        "/h/.cursor/skills/ccwuji",
        "/p/.cursor/skills",
    ] {
        assert!(on(&dir(path)), "{path}");
    }
}

#[test]
fn a_kind_that_does_not_match_its_path_is_off_the_map() {
    assert!(!on(&dir(&bin())));
    assert!(!on(&dir("/h/.claude/skills/ccwuji/SKILL.md")));
}

#[test]
fn near_misses_are_off_the_map() {
    for item in [
        file("/h/.local/bin/other"),
        file("/x/.claude/skills/other/SKILL.md"),
        file("/h/.codex/skills/ccwuji/SKILL.md"),
        file("/h/notes.txt"),
        file("/x/.local/bin/ccwuji"),
        dir("/h"),
        dir("/"),
        dir("/h/.local/share"),
        dir("/h/keep"),
        dir("/x/.local/bin"),
        dir("/h/.local/state/ccwuji/install.json"),
    ] {
        assert!(!on(&item), "{item:?}");
    }
}

#[test]
fn a_pre_rename_install_is_off_the_map() {
    for item in [
        file("/h/.local/bin/mortar"),
        file("/h/.local/bin/mr"),
        file("/h/.claude/skills/mortar/SKILL.md"),
        file("/p/.agents/skills/mortar/SKILL.md"),
        dir("/h/.local/state/mortar"),
        dir("/h/.claude/skills/mortar"),
    ] {
        assert!(!on(&item), "{item:?}");
    }
}

#[test]
fn home_itself_is_never_on_the_map_even_when_shaped_like_a_skill_folder() {
    assert!(!on_install_map(&dir("/u/.claude"), Path::new("/u/.claude")));
}
