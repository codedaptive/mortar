//! ZoneCounts: the default has zero counts.

use super::ZoneCounts;

#[test]
fn bare_type_contract_zone_counts_default_has_zero_counts() {
    let counts = ZoneCounts::default();
    assert_eq!(counts.requests, 0);
    assert_eq!(counts.needs, 0);
    assert_eq!(counts.gaps, 0);
    assert_eq!(counts.requests_that_needed, 0);
}
