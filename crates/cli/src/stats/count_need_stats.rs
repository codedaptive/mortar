//! The counting of `ccwuji stats`: request branches made, from the op log, and widenings, from the needs log.
//! Pure; tested by count_need_stats_tests.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

use folders::{NeedLog, NeedRecord};
use oplog::{OpPhase, OpRecord};

use super::{NeedStats, ZoneCounts};

/// How many paths the report lists (SPEC-cli 05: the paths needed most, up to ten).
const TOP_PATHS: usize = 10;

/// For each zone in `zones`, in that order: its requests (SPEC-cli 05 stats row: each distinct `<zone>/<request>`
/// whose `refs/heads/req/<zone>/<request>` branch the op log records being created, so a branch made again or a
/// name reused counts once; the code reads that record as a done "folder-branch" op), its widenings, their gaps, and the distinct requests that needed a path. The total
/// sums the zones listed; top_paths counts the listed zones' widenings per path, most first, ties by path, at most
/// ten. Records of other zones are ignored; unreadable is the needs log's.
pub fn count_need_stats(ops: &[OpRecord], log: &NeedLog, zones: &[String]) -> NeedStats {
    let mut stats = NeedStats { unreadable: count(log.unreadable), ..NeedStats::default() };
    let mut per_path: BTreeMap<&str, u64> = BTreeMap::new();
    for zone in zones {
        let needs: Vec<&NeedRecord> = log.records.iter().filter(|record| &record.zone == zone).collect();
        for record in &needs {
            *per_path.entry(record.path.as_str()).or_default() += 1;
        }
        let counts = ZoneCounts {
            requests: requests_made(ops, zone),
            needs: count(needs.len()),
            gaps: count(needs.iter().filter(|record| record.gap).count()),
            requests_that_needed: count(
                needs.iter().filter_map(|record| record.request.as_deref()).collect::<BTreeSet<_>>().len(),
            ),
        };
        stats.total.requests += counts.requests;
        stats.total.needs += counts.needs;
        stats.total.gaps += counts.gaps;
        stats.total.requests_that_needed += counts.requests_that_needed;
        stats.zones.push((zone.clone(), counts));
    }
    let mut top: Vec<(String, u64)> = per_path.into_iter().map(|(path, times)| (path.to_string(), times)).collect();
    // The map gives path order; a stable sort by count, most first, keeps it among equal counts.
    top.sort_by_key(|(_, times)| Reverse(*times));
    top.truncate(TOP_PATHS);
    stats.top_paths = top;
    stats
}

fn requests_made(ops: &[OpRecord], zone: &str) -> u64 {
    let prefix = format!("refs/heads/req/{zone}/");
    count(
        ops.iter()
            .filter(|op| op.phase == OpPhase::Done && op.kind == "folder-branch")
            .flat_map(|op| op.moves.iter())
            .filter(|refmove| refmove.old.is_none() && refmove.refname.starts_with(&prefix))
            .map(|refmove| refmove.refname.as_str())
            .collect::<BTreeSet<_>>()
            .len(),
    )
}

// A count past u64 cannot happen on a 64-bit or smaller usize; the cap keeps the conversion total without a cast.
fn count(n: usize) -> u64 {
    u64::try_from(n).unwrap_or(u64::MAX)
}
