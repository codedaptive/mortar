use super::trailers_missing;

const ALL: &str = "Wuji-Change-Id: kzlymxnwovpuqtrssrtqupvowxnymlzk\nWuji-Request: r1\nWuji-Zone: a\n";

#[test]
fn all_three_for_the_request_and_zone_lack_nothing() {
    assert!(trailers_missing(ALL, "r1", "a").is_empty());
}

#[test]
fn no_trailers_lack_all_three() {
    assert_eq!(
        trailers_missing("", "r1", "a"),
        vec!["Wuji-Change-Id".to_string(), "Wuji-Request: r1".to_string(), "Wuji-Zone: a".to_string()]
    );
}

#[test]
fn another_request_or_zone_is_named() {
    assert_eq!(trailers_missing(ALL, "r2", "b"), vec!["Wuji-Request: r2".to_string(), "Wuji-Zone: b".to_string()]);
}

#[test]
fn an_empty_change_id_is_missing() {
    let text = "Wuji-Change-Id: \nWuji-Request: r1\nWuji-Zone: a\n";
    assert_eq!(trailers_missing(text, "r1", "a"), vec!["Wuji-Change-Id".to_string()]);
}

#[test]
fn keys_match_whatever_their_case_and_the_last_one_counts() {
    let text = "wuji-change-id: kzlymxnwovpuqtrssrtqupvowxnymlzk\nWUJI-REQUEST: r9\nWuji-Request: r1\n\
                wuji-zone: a\n";
    assert!(trailers_missing(text, "r1", "a").is_empty());
}

#[test]
fn other_trailers_are_ignored() {
    let text = "Signed-off-by: someone\nWuji-Squash-Of: 0a1b\n";
    assert_eq!(trailers_missing(text, "r1", "a").len(), 3);
}
