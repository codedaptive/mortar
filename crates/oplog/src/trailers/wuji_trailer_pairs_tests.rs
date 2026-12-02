//! wuji_trailer_pairs: present trailers in the order Wuji-Change-Id, Wuji-Request, Wuji-Zone,
//! absent ones skipped; and pick_wuji_trailers reads back what it gives.

use super::{pick_wuji_trailers, wuji_trailer_pairs, WujiTrailers};
use crate::change_id::ChangeId;

const ID_A: &str = "kzlymxnwovpuqtrssrtqupvowxnymlzk";

fn full() -> WujiTrailers {
    WujiTrailers {
        change_id: Some(ChangeId::parse(ID_A).unwrap()),
        request: Some("r1".to_string()),
        zone: Some("oplog".to_string()),
    }
}

fn pairs(list: &[(&str, &str)]) -> Vec<(String, String)> {
    list.iter().map(|(k, v)| (k.to_string(), v.to_string())).collect()
}

#[test]
fn all_three_in_order() {
    let expected = pairs(&[
        ("Wuji-Change-Id", ID_A),
        ("Wuji-Request", "r1"),
        ("Wuji-Zone", "oplog"),
    ]);
    assert_eq!(wuji_trailer_pairs(&full()), expected);
}

#[test]
fn absent_change_id_is_skipped() {
    let trailers = WujiTrailers { change_id: None, ..full() };
    let expected = pairs(&[("Wuji-Request", "r1"), ("Wuji-Zone", "oplog")]);
    assert_eq!(wuji_trailer_pairs(&trailers), expected);
}

#[test]
fn absent_request_is_skipped() {
    let trailers = WujiTrailers { request: None, ..full() };
    let expected = pairs(&[("Wuji-Change-Id", ID_A), ("Wuji-Zone", "oplog")]);
    assert_eq!(wuji_trailer_pairs(&trailers), expected);
}

#[test]
fn absent_zone_is_skipped() {
    let trailers = WujiTrailers { zone: None, ..full() };
    let expected = pairs(&[("Wuji-Change-Id", ID_A), ("Wuji-Request", "r1")]);
    assert_eq!(wuji_trailer_pairs(&trailers), expected);
}

#[test]
fn all_absent_is_empty() {
    assert_eq!(wuji_trailer_pairs(&WujiTrailers::default()), Vec::new());
}

#[test]
fn pick_reads_back_what_pairs_gives() {
    let ids = [None, Some("kzlymxnwovpuqtrssrtqupvowxnymlzk"), Some("zzzzzzzzzzzzzzzzkkkkkkkkkkkkkkkk")];
    let texts = [None, Some("R3"), Some("with spaces: and a colon")];
    for change_id in ids {
        for request in texts {
            for zone in texts {
                let trailers = WujiTrailers {
                    change_id: change_id.map(|text| ChangeId::parse(text).unwrap()),
                    request: request.map(str::to_string),
                    zone: zone.map(str::to_string),
                };
                let back = pick_wuji_trailers(&wuji_trailer_pairs(&trailers)).unwrap();
                assert_eq!(back, trailers);
            }
        }
    }
}
