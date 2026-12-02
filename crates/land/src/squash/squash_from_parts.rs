//! squash_from_parts: a Squash from what read_squash reads off its commit, or the refusal that names what is wrong.
//! squash_from_parts_tests covers each decision.

use crate::squash::{squash_message_requests, Squash, SquashError};
use gitio::Oid;
use oplog::{squash_of_value, ChangeIdError, MortarTrailers, MORTAR_CHANGE_ID_KEY, WUJI_SQUASH_OF_KEY};

/// `commit`'s Squash from its picked oplog trailers, its trailer pairs and its message. The squash-of is read
/// through oplog's squash_of_value (Wuji-Squash-Of, else its old spelling). A malformed Change-Id in the pick (a
/// Wuji-Change-Id, or the old Mortar-Change-Id when no Wuji one is there) is TrailerMalformed naming Wuji-Change-Id
/// and its text, any other pick error ChangeId; a missing Change-Id is TrailerMissing naming Wuji-Change-Id, a
/// missing squash-of TrailerMissing naming Wuji-Squash-Of (the key land writes); a squash-of that is not a commit id
/// is TrailerMalformed naming Wuji-Squash-Of; a request line with no `": "`, or request lines that do not match the
/// count of a `<zone>: <n> requests` subject, are RequestsMalformed. Wuji-Zone is not read: Squash has no zone.
pub(crate) fn squash_from_parts(
    commit: Oid,
    picked: Result<MortarTrailers, ChangeIdError>,
    trailers: &[(String, String)],
    message: &str,
) -> Result<Squash, SquashError> {
    let missing = |trailer: &str| SquashError::TrailerMissing { commit: commit.clone(), trailer: trailer.to_string() };
    let malformed = |trailer: &str, value: String| SquashError::TrailerMalformed {
        commit: commit.clone(),
        trailer: trailer.to_string(),
        value,
    };
    let change_id = match picked {
        Ok(trailers) => trailers.change_id.ok_or_else(|| missing(MORTAR_CHANGE_ID_KEY))?,
        Err(ChangeIdError::Malformed { text, .. }) => return Err(malformed(MORTAR_CHANGE_ID_KEY, text)),
        Err(e) => return Err(SquashError::ChangeId(e)),
    };
    let value = squash_of_value(trailers).ok_or_else(|| missing(WUJI_SQUASH_OF_KEY))?;
    let source = Oid::parse(value).map_err(|_| malformed(WUJI_SQUASH_OF_KEY, value.to_string()))?;
    let requests =
        squash_message_requests(message).ok_or_else(|| SquashError::RequestsMalformed { commit: commit.clone() })?;
    Ok(Squash { commit, change_id, source, requests })
}
