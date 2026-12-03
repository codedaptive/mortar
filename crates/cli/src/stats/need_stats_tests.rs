//! NeedStats: the default is an empty report.

use super::{NeedStats, ZoneCounts};

#[test]
fn bare_type_contract_need_stats_default_is_an_empty_report() {
    assert_eq!(
        NeedStats::default(),
        NeedStats {
            zones: Vec::new(),
            total: ZoneCounts { requests: 0, needs: 0, gaps: 0, requests_that_needed: 0 },
            unreadable: 0,
            top_paths: Vec::new(),
        }
    );
}
