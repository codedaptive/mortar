//! squash_with_commit_hooks: a zone's changes squashed onto origin as one commit at `refs/mortar/squash/<zone>`, its
//! message led by the caller's text when there is one, committed through Git::commit_with_hooks before the repeat
//! check. It takes no lock: the caller holds `land` and has run recover. It never moves the zone branch and never
//! rewrites a zone commit.
//! No unit test: it runs git and the hooks; squash_steps' header names the unit tests of its decisions, and
//! hooked_message_reads_back_tests covers its trailer and request comparison. In a throwaway repository,
//! tests/squash_zit/commit_hook_cases.rs covers it with hooks: a_refusing_hook_stops_the_squash_and_moves_nothing,
//! a_commit_msg_edit_is_committed_and_a_repeat_is_same, a_refusing_pre_commit_refuses_a_repeat_that_would_be_same,
//! a_commit_msg_hook_that_drops_the_trailers_is_unreadable_and_moves_nothing,
//! a_commit_msg_hook_that_adds_a_malformed_change_id_is_unreadable_and_moves_nothing and
//! nothing_and_conflicted_run_no_hooks; tests/squash_zit/message_cases.rs, squash_cases.rs, resquash.rs,
//! read_squash_cases.rs, would_merge_cases.rs and would_merge_with_cases.rs call it with no hooks installed.

use crate::squash::{hooked_message_reads_back, squash_steps, HookedCommitSquashError, LandRefs, SquashAnswer, SquashError};
use gitio::{Git, HookedCommitOutcome};
use oplog::{pick_mortar_trailers, MORTAR_CHANGE_ID_KEY};

/// Squashes `refs/heads/zone/<zone>` onto the tip of `refs/heads/<origin_branch>`. The zone tip at its merge base
/// with origin: Nothing. Otherwise the zone's changes since the merge base are merged onto origin, with origin as
/// the attribute source (checked to exist first): conflicted, Conflicted with the files and nothing written but
/// git's tree objects. Clean: a commit of the merged tree with origin as its only parent, its message naming each
/// request's commits and carrying Mortar-Change-Id, Mortar-Zone and Mortar-Squash-Of. `message`, trimmed and not
/// empty, leads the message in place of Mortar's `<zone>: <n> requests` subject; the request lines and trailers
/// follow it as without one. The change ID is the prior squash's while that one is not in origin, else a new one.
///
/// The commit is made through Git::commit_with_hooks (pre-commit, then commit-msg; author and committer None, left
/// to git's settings) before the repeat check, on every squash that has a commit to make: Nothing and Conflicted
/// run no hooks. A refusing hook is Refused with nothing committed and no op, even on a repeat that would have
/// answered Same. The message commit-msg leaves must read back as read_squash and read_prior_squash read it: every
/// Mortar-Change-Id a change ID (else Unreadable naming Mortar-Change-Id), the last value of each Mortar trailer
/// written unchanged, and the same requests; else Unreadable, before any ref or op, the hooked commit left
/// unreachable. The commit already at the squash ref with the same tree, parent and hooked message answers Same:
/// that prior commit, no ref, no op, the hooked commit left unreachable; so a commit-msg hook that rewrites the
/// same way each time still answers Same on a repeat. Otherwise one op moves the squash ref from the prior commit
/// (or from absent) to the hooked commit: Made. So a new message on an unchanged squash is a new commit with the
/// same change ID. Every other refusal is a SquashError, as Squash.
pub fn squash_with_commit_hooks(
    git: &Git,
    refs: &LandRefs,
    zone: &str,
    actor: &str,
    message: Option<&str>,
) -> Result<SquashAnswer, HookedCommitSquashError> {
    squash_steps(git, refs, zone, actor, message, |tree, origin, composed, written, requests| {
        let outcome =
            git.commit_with_hooks(tree, std::slice::from_ref(origin), &composed, None, None).map_err(SquashError::Git)?;
        let (commit, hooked) = match outcome {
            HookedCommitOutcome::Refused(refusal) => return Err(HookedCommitSquashError::Refused(refusal)),
            HookedCommitOutcome::Committed { commit, message } => (commit, message),
        };
        let pairs = git.trailers(&hooked).map_err(SquashError::Git)?;
        if pick_mortar_trailers(&pairs).is_err() {
            return Err(HookedCommitSquashError::Unreadable { part: MORTAR_CHANGE_ID_KEY.to_string(), message: hooked });
        }
        if let Err(part) = hooked_message_reads_back(written, &pairs, requests, &hooked) {
            return Err(HookedCommitSquashError::Unreadable { part, message: hooked });
        }
        Ok((commit, hooked))
    })
}
