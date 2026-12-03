//! The report of `ccwuji stats`: its lines and --json members from what count_need_stats counted.
//! Pure; tested by stats_report_tests.

use oplog::write_json_string;

use super::{NeedStats, ZoneCounts};
use crate::report::{ExitCode, OutValue, Report};

/// Exit Done, outcome "counted", no owner. Lines: one per zone, then the total, then one `<count> <path>` per path
/// needed most, then `unreadable need lines: N` only when the needs log had lines it could not read (SPEC-cli 05:
/// those widenings are missing from the counts). --json: "zones", "total", "unreadable" (always), "top_paths".
/// The next step is the operator's (SPEC-cli 05: a read-only upkeep verb aims no next at an agent).
pub fn stats_report(stats: &NeedStats) -> Report {
    let mut lines: Vec<String> = stats.zones.iter().map(|(zone, counts)| counts_line(zone, counts)).collect();
    lines.push(counts_line("total", &stats.total));
    lines.extend(stats.top_paths.iter().map(|(path, count)| format!("{count} {path}")));
    if stats.unreadable > 0 {
        lines.push(format!("unreadable need lines: {}", stats.unreadable));
    }
    Report {
        verb: "stats".to_string(),
        exit: ExitCode::Done,
        outcome: "counted".to_string(),
        lines,
        owner: None,
        next: "ccwuji stats --zone <zone> for one zone".to_string(),
        fields: vec![
            (
                "zones".to_string(),
                OutValue::Raw(stats.zones.iter().map(|(zone, counts)| zone_json(zone, counts)).collect()),
            ),
            ("total".to_string(), OutValue::Object(counts_members(&stats.total))),
            ("unreadable".to_string(), OutValue::Number(stats.unreadable)),
            (
                "top_paths".to_string(),
                OutValue::Raw(stats.top_paths.iter().map(|(path, count)| path_json(path, *count)).collect()),
            ),
        ],
    }
}

fn counts_line(name: &str, counts: &ZoneCounts) -> String {
    format!(
        "{name}: requests {}, needs {}, gaps {}, requests that needed paths {}",
        counts.requests, counts.needs, counts.gaps, counts.requests_that_needed
    )
}

fn counts_members(counts: &ZoneCounts) -> Vec<(String, OutValue)> {
    vec![
        ("requests".to_string(), OutValue::Number(counts.requests)),
        ("needs".to_string(), OutValue::Number(counts.needs)),
        ("gaps".to_string(), OutValue::Number(counts.gaps)),
        ("requests_that_needed".to_string(), OutValue::Number(counts.requests_that_needed)),
    ]
}

fn zone_json(zone: &str, counts: &ZoneCounts) -> String {
    let mut out = String::from("{\"zone\":");
    write_json_string(&mut out, zone);
    out.push_str(&format!(
        ",\"requests\":{},\"needs\":{},\"gaps\":{},\"requests_that_needed\":{}}}",
        counts.requests, counts.needs, counts.gaps, counts.requests_that_needed
    ));
    out
}

fn path_json(path: &str, count: u64) -> String {
    let mut out = String::from("{\"path\":");
    write_json_string(&mut out, path);
    out.push_str(&format!(",\"count\":{count}}}"));
    out
}
