//! save_rule_for: allowed is the record's work-order paths then its needed paths, named is as given, and refuse is
//! the config's list as given or, unset, SPEC-cli 02's default list (DEFAULT_SAVE_REFUSE) written out here in its
//! order. Unit tests: FolderRecord and SaveRule are bare types.

use std::path::PathBuf;

use folders::{FolderKind, FolderRecord};
use gitio::Oid;
use snapshot::SaveRule;

use super::save_rule_for;

fn record(work_order: &[&str], needed: &[&str]) -> FolderRecord {
    FolderRecord {
        kind: FolderKind::Request,
        zone: "core".to_string(),
        request: Some("fix-1".to_string()),
        base: Oid::parse("1111111111111111111111111111111111111111").unwrap(),
        work_order_paths: work_order.iter().map(|path| path.to_string()).collect(),
        needed_paths: needed.iter().map(|path| path.to_string()).collect(),
        parent: Some("zone/core".to_string()),
    }
}

fn paths(list: &[&str]) -> Vec<PathBuf> {
    list.iter().map(PathBuf::from).collect()
}

fn texts(list: &[&str]) -> Vec<String> {
    list.iter().map(|text| text.to_string()).collect()
}

/// SPEC-cli 02's default list, in its order.
const DEFAULTS: [&str; 26] = [
    "**/.env", "**/.env.*", "!**/.env.example", "!**/.env.sample", "**/*.pem", "**/*.key", "**/*.p12", "**/*.pfx",
    "**/*.keystore", "**/id_rsa", "**/id_dsa", "**/id_ecdsa", "**/id_ed25519", "**/.netrc", "**/.npmrc", "**/.pypirc",
    "**/credentials.json", "**/*.o", "**/*.a", "**/*.so", "**/*.dylib", "**/*.dll", "**/*.exe", "**/*.class",
    "**/*.pyc", "**/__pycache__/**",
];

#[test]
fn the_rule_is_the_records_paths_the_named_paths_and_the_refuse_list() {
    let configured = texts(&["**/*.txt", "!keep.txt"]);
    let rows = [
        (
            "unset list gives the defaults",
            record(&["src", "docs/a.md"], &["sub"]),
            None,
            paths(&["new-root"]),
            SaveRule { allowed: paths(&["src", "docs/a.md", "sub"]), named: paths(&["new-root"]), refuse: texts(&DEFAULTS) },
        ),
        (
            "a configured list replaces the defaults",
            record(&["src"], &[]),
            Some(configured.as_slice()),
            Vec::new(),
            SaveRule { allowed: paths(&["src"]), named: Vec::new(), refuse: texts(&["**/*.txt", "!keep.txt"]) },
        ),
        (
            "an empty configured list refuses nothing by pattern",
            record(&["src"], &["lib"]),
            Some(&[][..]),
            paths(&["a", "b/c"]),
            SaveRule { allowed: paths(&["src", "lib"]), named: paths(&["a", "b/c"]), refuse: Vec::new() },
        ),
        (
            "needed paths come after the work order's",
            record(&["b"], &["a"]),
            Some(&[][..]),
            Vec::new(),
            SaveRule { allowed: paths(&["b", "a"]), named: Vec::new(), refuse: Vec::new() },
        ),
    ];
    for (name, folder, save_refuse, named, expected) in rows {
        assert_eq!(save_rule_for(&folder, save_refuse, &named), expected, "{name}");
    }
}
