//! What `ccwuji stats` counted, before it is reported.
//! Tested by need_stats_tests; count_need_stats_tests and stats_report_tests exercise it.

use super::ZoneCounts;

/// `zones`: each zone listed with its counts, in the order listed; `total`: their sums; `unreadable`: the needs log
/// lines that could not be read; `top_paths`: the paths needed most, with their counts, at most ten.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct NeedStats {
    pub zones: Vec<(String, ZoneCounts)>,
    pub total: ZoneCounts,
    pub unreadable: u64,
    pub top_paths: Vec<(String, u64)>,
}
