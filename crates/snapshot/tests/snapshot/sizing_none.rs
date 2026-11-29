//! Metadata absence/directory outcomes on NEW candidates, not paths exempted by HEAD.
use crate::support::{blob, child_repo, fixture_target, shim_child, write, write_child_outcome, Fixture};
use gitio::{Git, Oid};
use snapshot::snapshot;
use std::fs;

#[test]
fn new_candidates_deleted_under_a_replaced_parent_or_now_plain_directories_do_not_become_size_refusals() {
    // Joins real snapshot_tree -> real changed-path output -> filesystem event -> file_size -> capped snapshot.
    // Git cannot list an empty plain directory by itself. After real diff lists a new file we preserve it in .git,
    // then make its metadata missing, under a regular-file parent, or an ordinary directory before the size probe.
    for kind in ["deleted", "under-file", "directory"] {
        let f = Fixture::new(&[]);
        let path = if kind == "under-file" { "probe/leaf" } else { "probe" };
        let bytes = vec![b'p'; 64];
        write(&f.repo.path, path, &bytes);
        let index = fs::read(f.common.join("index")).unwrap();
        let source = f.repo.path.join("probe");
        let backup = f.common.join("preserved-probe");
        let marker = f.common.join("probe-event-done");
        let outcome = shim_child(&f, b"if has_arg diff \"$@\" && mkdir \"$MORTAR_NONE_ONCE\" 2>/dev/null; then\n  \"$real_git\" \"$@\"\n  mv \"$MORTAR_NONE_SOURCE\" \"$MORTAR_NONE_BACKUP\"\n  case \"$MORTAR_NONE_KIND\" in\n    under-file) printf 'replacement parent\\n' >\"$MORTAR_NONE_SOURCE\";;\n    directory) mkdir \"$MORTAR_NONE_SOURCE\";;\n    deleted) :;;\n    *) exit 97;;\n  esac\n  printf 'done\\n' >\"$MORTAR_NONE_MARKER\"\n  exit 0\nfi\nexec \"$real_git\" \"$@\"\n",
            "sizing_none::zero_cap_snapshot_child", &[
            ("MORTAR_NONE_ONCE", f.common.join("probe-once").into_os_string()),
            ("MORTAR_NONE_SOURCE", source.clone().into_os_string()),
            ("MORTAR_NONE_BACKUP", backup.clone().into_os_string()),
            ("MORTAR_NONE_MARKER", marker.clone().into_os_string()),
            ("MORTAR_NONE_KIND", kind.into()),
        ]);
        let [written, tree, refused] = outcome.splitn(3, ' ').collect::<Vec<_>>()[..] else { panic!("{kind}: outcome {outcome:?}") };
        assert_eq!(written, "true", "{kind}");
        assert_eq!(refused, "[]", "{kind}");
        assert_eq!(blob(&f.git, &Oid::parse(tree).unwrap(), path), bytes, "the real full tree captured the original candidate before the metadata event");
        assert_eq!(fs::read(marker).unwrap(), b"done\n");
        assert_eq!(fs::read(if kind == "under-file" { backup.join("leaf") } else { backup }).unwrap(), bytes);
        assert_eq!(fs::read(f.common.join("index")).unwrap(), index);
        assert_eq!(f.git.rev_parse("HEAD").unwrap(), Some(f.head.clone()));
        match kind {
            "deleted" => assert!(!source.exists()),
            "under-file" => assert_eq!(fs::read(source).unwrap(), b"replacement parent\n"),
            "directory" => { assert!(source.is_dir()); assert!(!source.join(".git").exists()); }
            _ => unreachable!(),
        }
    }
    // Regular-file cap enforcement has separate positive controls in caps.rs. These candidates are not in HEAD,
    // so HEAD membership cannot mask a bogus refusal.
}

/// Child half of the test above: a zero-cap snapshot through the shim, answered as "<written> <tree> <refused>".
#[test]
#[ignore = "run only as a shim_child child"]
fn zero_cap_snapshot_child() {
    let saved = snapshot(&Git::new(child_repo()), &child_repo(), &fixture_target(), &[], 0).unwrap();
    write_child_outcome(&format!("{} {} {:?}", saved.written, saved.tree, saved.refused));
}
