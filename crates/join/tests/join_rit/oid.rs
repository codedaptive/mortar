//! Parses raw git's printed object id.

use gitio::Oid;

pub(super) fn oid(bytes: &[u8]) -> Oid { Oid::parse(std::str::from_utf8(bytes).unwrap().trim_end()).unwrap() }
