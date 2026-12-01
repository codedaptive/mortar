//! squash_bounds: the three commits a zone's squash is made from: origin's tip, the zone's tip and their merge base.
//! No unit test: it runs git. In a throwaway repository, squash_with_commit_hooks reads its bounds here on every
//! call, covered by tests/squash_zit/squash_cases.rs, message_cases.rs, commit_hook_cases.rs, resquash.rs and
//! tests/withdraw_zit/withdraw_cases.rs.

use crate::squash::{read_tip, LandRefs, SquashError};
use gitio::{Git, Oid};

/// Returns (origin, source, base): the tip of `refs/heads/<origin_branch>`, the tip of `refs/heads/zone/<zone>`
/// and their merge base. A tip that cannot be read is read_tip's error; a git failure is SquashError::Git; tips
/// with no merge base are SquashError::Unrelated naming both.
pub(crate) fn squash_bounds(git: &Git, refs: &LandRefs, zone: &str) -> Result<(Oid, Oid, Oid), SquashError> {
    let origin = read_tip(git, &format!("refs/heads/{}", refs.origin_branch))?;
    let source = read_tip(git, &format!("refs/heads/zone/{zone}"))?;
    let base = git
        .merge_base(&origin, &source)
        .map_err(SquashError::Git)?
        .ok_or_else(|| SquashError::Unrelated { origin: origin.clone(), source: source.clone() })?;
    Ok((origin, source, base))
}
