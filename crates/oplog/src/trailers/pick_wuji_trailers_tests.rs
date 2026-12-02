//! pick_wuji_trailers: Wuji's three keys picked case-insensitively, other keys ignored, the last of a
//! repeated key winning, the old Mortar- spelling read when the Wuji- one is absent and losing to it when
//! both are there, and every malformed Change-Id of the spelling read refused naming its text.

use super::{pick_wuji_trailers, WujiTrailers};
use crate::change_id::{ChangeId, ChangeIdError};

const ID_A: &str = "kzlymxnwovpuqtrssrtqupvowxnymlzk";
const ID_B: &str = "zzzzzzzzzzzzzzzzkkkkkkkkkkkkkkkk";

fn pairs(list: &[(&str, &str)]) -> Vec<(String, String)> {
    list.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
}

fn id(text: &str) -> ChangeId {
    ChangeId::parse(text).unwrap()
}

fn assert_refused_naming(list: &[(&str, &str)], bad: &str) {
    match pick_wuji_trailers(&pairs(list)) {
        Err(err @ ChangeIdError::Malformed { .. }) => {
            let message = err.to_string();
            assert!(message.contains(&format!("{bad:?}")), "{message} does not name {bad:?}");
        }
        other => panic!("{list:?} gave {other:?}, not Malformed"),
    }
}

#[test]
fn no_pairs_is_all_absent() {
    assert_eq!(pick_wuji_trailers(&[]).unwrap(), WujiTrailers::default());
}

#[test]
fn only_foreign_keys_is_all_absent() {
    let list = [("Signed-off-by", "A <a@example.com>"), ("Change-Id", "I0123abcd"), ("Wuji", "x"), ("Mortar", "y")];
    assert_eq!(pick_wuji_trailers(&pairs(&list)).unwrap(), WujiTrailers::default());
}

#[test]
fn all_three_present_fill_each_field() {
    let list = [
        ("Signed-off-by", "A <a@example.com>"),
        ("Wuji-Change-Id", ID_A),
        ("Wuji-Request", "r1"),
        ("Wuji-Zone", "oplog"),
    ];
    let expected = WujiTrailers {
        change_id: Some(id(ID_A)),
        request: Some("r1".to_string()),
        zone: Some("oplog".to_string()),
    };
    assert_eq!(pick_wuji_trailers(&pairs(&list)).unwrap(), expected);
}

#[test]
fn lower_case_keys_match() {
    let list = [("wuji-change-id", ID_A), ("wuji-request", "r1"), ("wuji-zone", "z1")];
    let expected = WujiTrailers {
        change_id: Some(id(ID_A)),
        request: Some("r1".to_string()),
        zone: Some("z1".to_string()),
    };
    assert_eq!(pick_wuji_trailers(&pairs(&list)).unwrap(), expected);
}

#[test]
fn upper_case_keys_match() {
    let list = [("WUJI-CHANGE-ID", ID_B), ("WUJI-REQUEST", "r2"), ("WUJI-ZONE", "z2")];
    let expected = WujiTrailers {
        change_id: Some(id(ID_B)),
        request: Some("r2".to_string()),
        zone: Some("z2".to_string()),
    };
    assert_eq!(pick_wuji_trailers(&pairs(&list)).unwrap(), expected);
}

#[test]
fn repeated_change_id_takes_the_last() {
    let list = [("Wuji-Change-Id", ID_A), ("Wuji-Change-Id", ID_B)];
    let picked = pick_wuji_trailers(&pairs(&list)).unwrap();
    assert_eq!(picked.change_id.as_ref().map(ChangeId::as_str), Some(ID_B));
}

#[test]
fn repeated_request_takes_the_last() {
    let list = [("Wuji-Request", "first"), ("Wuji-Zone", "z"), ("wuji-request", "second")];
    assert_eq!(pick_wuji_trailers(&pairs(&list)).unwrap().request.as_deref(), Some("second"));
}

#[test]
fn repeated_zone_takes_the_last() {
    let list = [("Wuji-Zone", "gitio"), ("Wuji-Zone", "oplog")];
    assert_eq!(pick_wuji_trailers(&pairs(&list)).unwrap().zone.as_deref(), Some("oplog"));
}

#[test]
fn malformed_change_id_alone_is_refused_naming_it() {
    assert_refused_naming(&[("Wuji-Change-Id", "abc123")], "abc123");
}

#[test]
fn malformed_then_valid_change_id_is_refused_naming_the_bad_one() {
    let bad = "kzlymxnwovpuqtrssrtqupvowxnymlz";
    assert_refused_naming(&[("Wuji-Change-Id", bad), ("Wuji-Change-Id", ID_A)], bad);
}

#[test]
fn malformed_old_change_id_alone_is_refused_naming_it() {
    let bad = "kzlymxnwovpuqtrssrtqupvowxnymlz";
    assert_refused_naming(&[("Mortar-Change-Id", bad)], bad);
}

#[test]
fn malformed_old_change_id_beside_a_valid_new_one_reads_the_new_one() {
    let list = [
        ("Wuji-Change-Id", "kzlymxnwovpuqtrssrtqupvowxnymlzk"),
        ("Mortar-Change-Id", "kzlymxnwovpuqtrssrtqupvowxnymlz"),
    ];
    let picked = pick_wuji_trailers(&pairs(&list)).unwrap();
    assert_eq!(picked.change_id.as_ref().map(ChangeId::as_str), Some("kzlymxnwovpuqtrssrtqupvowxnymlzk"));
}

#[test]
fn absent_change_id_with_request_and_zone() {
    let list = [("Wuji-Request", "r2"), ("Wuji-Zone", "join")];
    let expected = WujiTrailers {
        change_id: None,
        request: Some("r2".to_string()),
        zone: Some("join".to_string()),
    };
    assert_eq!(pick_wuji_trailers(&pairs(&list)).unwrap(), expected);
}

#[test]
fn old_spelling_only_is_read() {
    let list = [("Mortar-Change-Id", ID_A), ("Mortar-Request", "r1"), ("mortar-zone", "oplog")];
    let expected = WujiTrailers {
        change_id: Some(id(ID_A)),
        request: Some("r1".to_string()),
        zone: Some("oplog".to_string()),
    };
    assert_eq!(pick_wuji_trailers(&pairs(&list)).unwrap(), expected);
}

/// One case: its name, the two spellings' pairs (Wuji first), the trailers expected.
type BothRow<'a> = (&'a str, [(&'a str, &'a str); 2], WujiTrailers);

#[test]
fn both_spellings_the_wuji_one_wins_even_with_the_old_one_last() {
    let rows: [BothRow; 3] = [
        (
            "change id",
            [("Wuji-Change-Id", ID_A), ("Mortar-Change-Id", ID_B)],
            WujiTrailers { change_id: Some(id(ID_A)), ..WujiTrailers::default() },
        ),
        (
            "request",
            [("Wuji-Request", "new"), ("Mortar-Request", "old")],
            WujiTrailers { request: Some("new".to_string()), ..WujiTrailers::default() },
        ),
        (
            "zone",
            [("Wuji-Zone", "oplog"), ("Mortar-Zone", "join")],
            WujiTrailers { zone: Some("oplog".to_string()), ..WujiTrailers::default() },
        ),
    ];
    for (name, list, expected) in rows {
        assert_eq!(pick_wuji_trailers(&pairs(&list)).unwrap(), expected, "{name}");
    }
}
