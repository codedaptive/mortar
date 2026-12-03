//! count_need_stats: requests from done folder-branch ops creating req/<zone>/ branches (each distinct
//! <zone>/<request> once, so a remade branch counts once), needs, gaps and the requests that needed a path per
//! listed zone, their total, the ten paths needed most and the unreadable count. Unit test: oplog's OpRecord and
//! RefMove, folders' NeedLog and NeedRecord and gitio's Oid are plain data.

use folders::{NeedLog, NeedRecord};
use gitio::Oid;
use oplog::{OpPhase, OpRecord, RefMove};

use super::{count_need_stats, NeedStats, ZoneCounts};

fn op(kind: &str, phase: OpPhase, refname: &str, old: Option<char>) -> OpRecord {
    let oid = |c: char| Oid::parse(&c.to_string().repeat(40)).expect("a valid oid");
    OpRecord {
        op_id: "op".to_string(),
        key: "k".to_string(),
        kind: kind.to_string(),
        actor: "bob".to_string(),
        reason: "r".to_string(),
        at: 1,
        phase,
        moves: vec![RefMove { refname: refname.to_string(), old: old.map(oid), new: oid('b') }],
        result: None,
    }
}

fn need(zone: &str, request: Option<&str>, path: &str, gap: bool) -> NeedRecord {
    NeedRecord {
        time: 1,
        zone: zone.to_string(),
        request: request.map(ToString::to_string),
        path: path.to_string(),
        gap,
        actor: "agent".to_string(),
    }
}

fn counts(requests: u64, needs: u64, gaps: u64, requests_that_needed: u64) -> ZoneCounts {
    ZoneCounts { requests, needs, gaps, requests_that_needed }
}

fn paths(rows: &[(&str, u64)]) -> Vec<(String, u64)> {
    rows.iter().map(|(path, count)| (path.to_string(), *count)).collect()
}

#[test]
fn count_need_stats_counts_the_listed_zones() {
    let done = OpPhase::Done;
    let ops = vec![
        op("folder-branch", done, "refs/heads/req/core/r1", None),
        op("folder-branch", OpPhase::Intent, "refs/heads/req/core/r2", None),
        op("folder-branch", OpPhase::Failed, "refs/heads/req/core/r3", None),
        // r1 made again: a remade branch or a reused name counts once (SPEC-cli 05 stats row).
        op("folder-branch", done, "refs/heads/req/core/r1", None),
        op("folder-branch", done, "refs/heads/try/core/r1/1", None),
        op("folder-branch", done, "refs/heads/req/core/r4", Some('a')),
        op("save", done, "refs/heads/req/core/r9", None),
        op("folder-branch", done, "refs/heads/req/core2/x", None),
        op("folder-branch", done, "refs/heads/req/web/w1", None),
        op("folder-branch", done, "refs/heads/req/other/o1", None),
    ];
    let mixed = NeedLog {
        records: vec![
            need("core", Some("r1"), "a", false),
            need("core", Some("r1"), "b", true),
            need("core", None, "a", false),
            need("core", Some("r5"), "a", true),
            need("web", Some("w1"), "b", false),
            need("other", Some("o1"), "a", true),
        ],
        unreadable: 2,
    };
    let twelve = NeedLog {
        records: ["p10", "p09", "p08", "p07", "p06", "p05", "p04", "p03", "p02", "p01", "p00", "z", "z"]
            .iter()
            .map(|path| need("core", Some("r1"), path, false))
            .collect(),
        unreadable: 0,
    };
    let rows: [(&str, &NeedLog, &[&str], NeedStats); 3] = [
        (
            "two zones, other zone ignored, remade r1 counted once",
            &mixed,
            &["core", "web"],
            NeedStats {
                zones: vec![("core".to_string(), counts(1, 4, 2, 2)), ("web".to_string(), counts(1, 1, 0, 1))],
                total: counts(2, 5, 2, 3),
                unreadable: 2,
                top_paths: paths(&[("a", 3), ("b", 2)]),
            },
        ),
        (
            "one zone",
            &mixed,
            &["web"],
            NeedStats {
                zones: vec![("web".to_string(), counts(1, 1, 0, 1))],
                total: counts(1, 1, 0, 1),
                unreadable: 2,
                top_paths: paths(&[("b", 1)]),
            },
        ),
        (
            "twelve paths cut to ten, ties by path",
            &twelve,
            &["core"],
            NeedStats {
                zones: vec![("core".to_string(), counts(1, 13, 0, 1))],
                total: counts(1, 13, 0, 1),
                unreadable: 0,
                top_paths: paths(&[
                    ("z", 2),
                    ("p00", 1),
                    ("p01", 1),
                    ("p02", 1),
                    ("p03", 1),
                    ("p04", 1),
                    ("p05", 1),
                    ("p06", 1),
                    ("p07", 1),
                    ("p08", 1),
                ]),
            },
        ),
    ];
    for (name, log, zones, expected) in rows {
        let zones: Vec<String> = zones.iter().map(ToString::to_string).collect();
        assert_eq!(count_need_stats(&ops, log, &zones), expected, "{name}");
    }
}
