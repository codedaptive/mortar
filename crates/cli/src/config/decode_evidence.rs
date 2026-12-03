//! The config's `evidence` member.

use land::EvidenceRule;
use oplog::JsonValue;

use super::{take_members, take_strings};

/// Absent is None: no rule is set. Otherwise exactly `{"land": [strings], "publish": [strings]}`, both keys
/// required; anything else is refused naming evidence.
pub(crate) fn decode_evidence(slot: Option<JsonValue>) -> Result<Option<EvidenceRule>, String> {
    let Some(value) = slot else {
        return Ok(None);
    };
    let [land, publish] = take_members(value, ["land", "publish"], "evidence")?;
    Ok(Some(EvidenceRule {
        land: take_strings(land, "evidence.land")?,
        publish: take_strings(publish, "evidence.publish")?,
    }))
}
