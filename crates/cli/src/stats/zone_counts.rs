//! The counts `ccwuji stats` gives one zone, or the total over the zones listed.
//! Tested by zone_counts_tests; count_need_stats_tests and stats_report_tests exercise it.

/// `requests`: request branches the op log records made; `needs`: widenings recorded; `gaps`: those the folder's
/// work order did not name; `requests_that_needed`: requests with at least one widening.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ZoneCounts {
    pub requests: u64,
    pub needs: u64,
    pub gaps: u64,
    pub requests_that_needed: u64,
}
