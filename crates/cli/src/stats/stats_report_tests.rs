//! stats_report: the zone lines, the total line, the top paths, the unreadable line only when there are unreadable
//! lines and last, and the --json members in order. Unit test: NeedStats is plain data.

use super::{stats_report, NeedStats, ZoneCounts};
use crate::report::{ExitCode, OutValue, Report};

fn counts(requests: u64, needs: u64, gaps: u64, requests_that_needed: u64) -> ZoneCounts {
    ZoneCounts { requests, needs, gaps, requests_that_needed }
}

fn number(name: &str, value: u64) -> (String, OutValue) {
    (name.to_string(), OutValue::Number(value))
}

fn report(lines: &[&str], fields: Vec<(String, OutValue)>) -> Report {
    Report {
        verb: "stats".to_string(),
        exit: ExitCode::Done,
        outcome: "counted".to_string(),
        lines: lines.iter().map(ToString::to_string).collect(),
        owner: None,
        next: "ccwuji stats --zone <zone> for one zone".to_string(),
        fields,
    }
}

#[test]
fn stats_report_lines_and_members() {
    let rows = vec![
        (
            "two zones, two paths, nothing unreadable",
            NeedStats {
                zones: vec![("core".to_string(), counts(2, 3, 1, 2)), ("web".to_string(), counts(1, 1, 0, 1))],
                total: counts(3, 4, 1, 3),
                unreadable: 0,
                top_paths: vec![("sub".to_string(), 3), ("a \"q\"".to_string(), 1)],
            },
            report(
                &[
                    "core: requests 2, needs 3, gaps 1, requests that needed paths 2",
                    "web: requests 1, needs 1, gaps 0, requests that needed paths 1",
                    "total: requests 3, needs 4, gaps 1, requests that needed paths 3",
                    "3 sub",
                    "1 a \"q\"",
                ],
                vec![
                    (
                        "zones".to_string(),
                        OutValue::Raw(vec![
                            r#"{"zone":"core","requests":2,"needs":3,"gaps":1,"requests_that_needed":2}"#.to_string(),
                            r#"{"zone":"web","requests":1,"needs":1,"gaps":0,"requests_that_needed":1}"#.to_string(),
                        ]),
                    ),
                    (
                        "total".to_string(),
                        OutValue::Object(vec![
                            number("requests", 3),
                            number("needs", 4),
                            number("gaps", 1),
                            number("requests_that_needed", 3),
                        ]),
                    ),
                    number("unreadable", 0),
                    (
                        "top_paths".to_string(),
                        OutValue::Raw(vec![
                            r#"{"path":"sub","count":3}"#.to_string(),
                            r#"{"path":"a \"q\"","count":1}"#.to_string(),
                        ]),
                    ),
                ],
            ),
        ),
        (
            "one zone, no paths, unreadable lines",
            NeedStats {
                zones: vec![("core".to_string(), counts(1, 0, 0, 0))],
                total: counts(1, 0, 0, 0),
                unreadable: 3,
                top_paths: Vec::new(),
            },
            report(
                &[
                    "core: requests 1, needs 0, gaps 0, requests that needed paths 0",
                    "total: requests 1, needs 0, gaps 0, requests that needed paths 0",
                    "unreadable need lines: 3",
                ],
                vec![
                    (
                        "zones".to_string(),
                        OutValue::Raw(vec![
                            r#"{"zone":"core","requests":1,"needs":0,"gaps":0,"requests_that_needed":0}"#.to_string(),
                        ]),
                    ),
                    (
                        "total".to_string(),
                        OutValue::Object(vec![
                            number("requests", 1),
                            number("needs", 0),
                            number("gaps", 0),
                            number("requests_that_needed", 0),
                        ]),
                    ),
                    number("unreadable", 3),
                    ("top_paths".to_string(), OutValue::Raw(Vec::new())),
                ],
            ),
        ),
    ];
    for (name, stats, expected) in rows {
        assert_eq!(stats_report(&stats), expected, "{name}");
    }
}
