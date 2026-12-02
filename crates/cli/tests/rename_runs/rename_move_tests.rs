use super::old_layout::OldLayout;
use std::fs;

fn hooks(f: &OldLayout) -> Vec<Vec<u8>> {
    OldLayout::HOOKS.iter().map(|name| fs::read(f.common.join("hooks").join(name)).unwrap()).collect()
}

fn assert_new_hooks_and_refs(f: &OldLayout) {
    for name in OldLayout::HOOKS {
        let text = fs::read_to_string(f.common.join("hooks").join(name)).unwrap();
        assert_eq!(text, format!("#!/bin/sh\nexec ccwuji guard-hook {name} \"$@\"\n"));
    }
    assert_eq!(f.refs(), format!("refs/wuji-backup/saved {0}\nrefs/wuji/snap/one {0}\n", f.oid));
}

#[test]
fn log_moves_the_old_layout_in_order() {
    let f = OldLayout::new();
    let out = f.run(&["--json", "log"]);
    assert!(f.common.join("wuji").is_dir(), "old store was not moved: {out:?}");
    assert!(!f.common.join("mortar").exists());
    for dir in [&f.common, &f.worktree_git] {
        for (old, new) in OldLayout::FILES {
            assert!(!dir.join(old).exists());
            assert_eq!(fs::read_to_string(dir.join(new)).unwrap(), format!("old {old}\n"));
        }
    }
    assert_new_hooks_and_refs(&f);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(text.contains("\"kind\":\"rename-refs\",\"actor\":\"ccwuji\""), "{text}");
    assert!(text.contains("\"phase\":\"done\""), "{text}");
}

#[test]
fn log_finishes_after_the_folder_step_without_mortar_on_path() {
    let f = OldLayout::new();
    // The folder moved, old hooks and refs left; built by hand, as a kill after step 1 would leave it.
    fs::rename(f.common.join("mortar"), f.common.join("wuji")).unwrap();
    for dir in [&f.common, &f.worktree_git] {
        for (old, new) in OldLayout::FILES { fs::rename(dir.join(old), dir.join(new)).unwrap(); }
    }
    let out = f.run(&["--json", "log"]);
    assert_new_hooks_and_refs(&f);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
}

#[test]
fn log_refuses_both_folders_without_changing_anything() {
    let f = OldLayout::new();
    fs::create_dir(f.common.join("wuji")).unwrap();
    fs::write(f.common.join("wuji/marker"), b"new store").unwrap();
    let old_config = fs::read(f.common.join("mortar/config.json")).unwrap();
    let old_guard = fs::read(f.common.join("mortar/guard.json")).unwrap();
    let old_hooks = hooks(&f);
    let old_refs = f.refs();
    let out = f.run(&["--json", "log"]);
    assert_eq!(out.status.code(), Some(3), "{out:?}");
    let text = String::from_utf8(out.stdout).unwrap();
    assert!(text.contains("\"exit\":3"), "{text}");
    assert!(text.contains("\"outcome\":\"refused\""), "{text}");
    for folder in ["mortar", "wuji"] { assert!(text.contains(f.common.join(folder).to_str().unwrap()), "{text}"); }
    assert!(text.contains("by hand"), "{text}");
    assert_eq!(fs::read(f.common.join("mortar/config.json")).unwrap(), old_config);
    assert_eq!(fs::read(f.common.join("mortar/guard.json")).unwrap(), old_guard);
    assert_eq!(fs::read(f.common.join("wuji/marker")).unwrap(), b"new store");
    assert_eq!(hooks(&f), old_hooks);
    assert_eq!(f.refs(), old_refs);
    for dir in [&f.common, &f.worktree_git] {
        for (old, new) in OldLayout::FILES {
            assert_eq!(fs::read_to_string(dir.join(old)).unwrap(), format!("old {old}\n"));
            assert!(!dir.join(new).exists());
        }
    }
}

#[test]
fn log_reports_an_old_file_left_beside_a_new_file() {
    let f = OldLayout::new();
    let old = f.common.join("mortar-join.json");
    fs::write(f.common.join("wuji-join.json"), b"new join\n").unwrap();
    let out = f.run(&["--json", "log"]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert_new_hooks_and_refs(&f);
    let text = String::from_utf8(out.stdout).unwrap();
    let line = format!("left under its old name, beside a new-named one: {}", old.display());
    assert!(text.contains(&line), "old file not reported: {text}");
    assert_eq!(fs::read(old).unwrap(), b"old mortar-join.json\n");
    assert_eq!(fs::read(f.common.join("wuji-join.json")).unwrap(), b"new join\n");
}
