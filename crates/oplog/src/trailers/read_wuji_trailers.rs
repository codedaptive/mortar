//! Reading a message's Wuji trailers through git; pick_wuji_trailers makes every decision.
//! No unit test: it runs git. Integration tests should cover: "read_wuji_trailers reads what
//! write_wuji_trailers wrote", "read_wuji_trailers on a message with no trailers is all absent" and "a
//! body with a `---` line still has Wuji's trailers read". The old Mortar- spelling read is covered by
//! tests/oplog/old_trailers.rs (read_old_trailers_from_real_commits).

use gitio::Git;

use super::{pick_wuji_trailers, WujiTrailerError, WujiTrailers};

/// The Wuji trailers of `message`, each in its Wuji- spelling or else its old Mortar- one; Git when git
/// fails, ChangeId when a Change-Id of the spelling read is malformed.
pub fn read_wuji_trailers(git: &Git, message: &str) -> Result<WujiTrailers, WujiTrailerError> {
    let pairs = git.trailers(message).map_err(WujiTrailerError::Git)?;
    pick_wuji_trailers(&pairs).map_err(WujiTrailerError::ChangeId)
}
