//! utc_time_text: unix times whose calendar dates were worked out by hand (the epoch, leap days in 2000 and 2024, the
//! day after a leap day, a non-leap century's March 1, and a time of day), each row reported on its own.

use super::utc_time_text;

#[test]
fn utc_time_text_writes_the_calendar_date_and_time_in_utc() {
    let rows = [
        (0, "1970-01-01T00:00:00Z"),
        (951_782_400, "2000-02-29T00:00:00Z"),
        (951_868_800, "2000-03-01T00:00:00Z"),
        (1_709_164_800, "2024-02-29T00:00:00Z"),
        (1_764_720_000, "2025-12-03T00:00:00Z"),
        (1_764_763_199, "2025-12-03T11:59:59Z"),
        (4_107_542_400, "2100-03-01T00:00:00Z"),
    ];
    let failures: Vec<String> = rows
        .iter()
        .filter_map(|(secs, expected)| {
            let actual = utc_time_text(*secs);
            (actual != *expected).then(|| format!("{secs}: expected {expected}, got {actual}"))
        })
        .collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
