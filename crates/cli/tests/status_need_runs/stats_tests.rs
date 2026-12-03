use crate::{json::{self, Value}, observe::peer, support::*};
use std::{fs, io::Write};

fn field<'a>(object: &'a [(String, Value)], key: &str) -> &'a Value {
    &object.iter().find(|(name, _)| name == key).unwrap().1
}

fn counts(object: &[(String, Value)], requests: u64, needs: u64, gaps: u64, needed: u64) {
    for (key, value) in [("requests", requests), ("needs", needs), ("gaps", gaps), ("requests_that_needed", needed)] {
        assert_eq!(field(object, key), &Value::Number(value), "{key}");
    }
}

#[test]
fn stats_counts_real_needs_filters_and_reports_unreadable_without_writes() {
    let f = Fixture::new(); let other = peer(&f, "other", &["src".into()]);
    for (folder, path) in [(&other, "sub"), (&f.request, "sub"), (&f.request, "src")] {
        json::check(f.command(folder, &["--json", "need", path]).output().unwrap(), "need", 0, "needed");
    }
    let refs = raw(&f.git, &["for-each-ref", "--format=%(refname) %(objectname)"]); let log = f.log();
    for args in [vec!["--json", "stats"], vec!["--json", "stats", "--zone", "core"]] {
        let report = json::read(f.app(&args), "stats", 0);
        let zones = report.items("zones"); assert_eq!(zones.len(), 1);
        let Value::Object(zone) = &zones[0] else { panic!("{zones:?}") };
        assert_eq!(field(zone, "zone"), &Value::Text("core".into())); counts(zone, 2, 3, 1, 2);
        counts(report.object("total"), 2, 3, 1, 2); assert_eq!(report.number("unreadable"), 0);
        assert_eq!(report.items("top_paths"), &[
            Value::Object(vec![("path".into(), Value::Text("sub".into())), ("count".into(), Value::Number(2))]),
            Value::Object(vec![("path".into(), Value::Text("src".into())), ("count".into(), Value::Number(1))]),
        ]);
    }
    let plain = f.app(&["stats"]); assert_eq!(plain.status.code(), Some(0));
    let text = String::from_utf8(plain.stdout).unwrap();
    let expected = [
        "core: requests 2, needs 3, gaps 1, requests that needed paths 2",
        "total: requests 2, needs 3, gaps 1, requests that needed paths 2",
        "2 sub",
        "1 src",
    ];
    assert!(text.lines().collect::<Vec<_>>().windows(4).any(|run| run == expected), "{text}");
    assert!(!text.contains("unreadable need lines"));
    assert_eq!(raw(&f.git, &["for-each-ref", "--format=%(refname) %(objectname)"]), refs); assert_eq!(f.log(), log);
    let unknown = json::read(f.app(&["--json", "stats", "--zone", "not-a-zone"]), "stats", 3);
    assert_eq!(unknown.text("outcome"), "refused");
    fs::OpenOptions::new().append(true).open(f.common.join("wuji/needs.jsonl")).unwrap().write_all(b"garbage\n").unwrap();
    let plain = f.app(&["stats"]); assert_eq!(plain.status.code(), Some(0));
    let text = String::from_utf8(plain.stdout).unwrap();
    // The renderer's `next:` line always comes last; the unreadable line is the last line of the report's own.
    let body: Vec<_> = text.lines().filter(|line| !line.starts_with("next:")).collect();
    assert_eq!(body.last(), Some(&"unreadable need lines: 1"), "{text}");
    let report = json::read(f.app(&["--json", "stats"]), "stats", 0); assert_eq!(report.number("unreadable"), 1);
    assert_eq!(raw(&f.git, &["for-each-ref", "--format=%(refname) %(objectname)"]), refs); assert_eq!(f.log(), log);
}
