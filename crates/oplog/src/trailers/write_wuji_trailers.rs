//! Writing Wuji's trailers onto a message through git, last; wuji_trailer_pairs makes the pairs.
//! No unit test: it runs git. Integration tests should cover: "write_wuji_trailers then read_wuji_trailers
//! round trip" and "a message already holding an older Wuji-Change-Id reads back the one written last".

use gitio::{Git, GitError};

use super::{wuji_trailer_pairs, WujiTrailers};

/// `message` with the present Wuji trailers added, in their Wuji- spelling, after its existing trailers.
/// Existing trailers, Mortar- ones included, are left as they are.
pub fn write_wuji_trailers(git: &Git, message: &str, trailers: &WujiTrailers) -> Result<String, GitError> {
    git.with_trailers(message, &wuji_trailer_pairs(trailers))
}
