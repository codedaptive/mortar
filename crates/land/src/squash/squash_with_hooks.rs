//! squash_with_hooks: a zone's changes squashed onto origin as one commit at `refs/mortar/squash/<zone>`, its
//! message led by the caller's text when there is one, with the repository's pre-commit and commit-msg hooks run on
//! the composed message before the repeat check. It takes no lock: the caller holds `land` and has run recover. It
//! never moves the zone branch and never rewrites a zone commit.
//! No unit test: it runs git and the hooks; squash_steps' header names the unit tests of its decisions, and
//! hooked_message_reads_back_tests covers its trailer and request comparison. In a throwaway repository,
//! tests/squash_zit/hook_cases.rs covers it with hooks,
//! a_commit_msg_hook_that_adds_a_malformed_change_id_is_unreadable_and_moves_nothing among its cases;
//! tests/squash_zit/message_cases.rs covers a_caller_message_comes_before_the_request_lines_and_reads_back,
//! the_same_message_again_answers_same_and_moves_no_ref and
//! a_new_message_on_an_unchanged_squash_is_a_new_commit_with_the_same_change_id; tests/squash_zit/squash_cases.rs
//! covers a_squash_keeps_origins_newer_change_and_adds_only_the_zones, a_conflict_lists_the_files_and_moves_nothing
//! and a_zone_at_origin_has_nothing_to_squash; tests/squash_zit/resquash.rs covers a_resquash_keeps_the_change_id,
//! a_repeated_squash_answers_same_and_moves_no_ref and
//! a_squash_after_the_prior_one_is_in_origin_draws_a_new_change_id.

use crate::squash::{hooked_message_reads_back, squash_steps, HookedSquashError, LandRefs, SquashAnswer, SquashError};
use gitio::{CommitHooksOutcome, Git};
use oplog::{pick_mortar_trailers, MORTAR_CHANGE_ID_KEY};

/// Squashes `refs/heads/zone/<zone>` onto the tip of `refs/heads/<origin_branch>`. The zone tip at its merge base
/// with origin: Nothing. Otherwise the zone's changes since the merge base are merged onto origin, with origin as
/// the attribute source (checked to exist first): conflicted, Conflicted with the files and nothing written but
/// git's tree objects. Clean: a commit of the merged tree with origin as its only parent, its message naming each
/// request's commits and carrying Mortar-Change-Id, Mortar-Zone and Mortar-Squash-Of. `message`, trimmed and not
/// empty, leads the message in place of Mortar's `<zone>: <n> requests` subject; the request lines and trailers
/// follow it as without one. The change ID is the prior squash's while that one is not in origin, else a new one.
/// The commit is written (commit_tree, author and committer None) before the repeat check. The commit already at
/// the squash ref with the same tree, parent and message answers Same: that prior commit, no ref, no op, the commit
/// just written left unreachable; otherwise one op moves the squash ref from the prior commit (or from absent) to
/// the new commit: Made. So a new message on an unchanged squash is a new commit with the same change ID.
///
/// The commit hooks run (Git::commit_hooks) on every squash that has a commit to make: Nothing and Conflicted
/// run none; a hook that is missing or not executable is skipped, as Git::commit_hooks skips it. A refusing hook is
/// Refused with no commit written, no ref and no op, even on a repeat that would have answered Same. The message
/// the hooks leave must read back as read_squash and read_prior_squash read it: every Mortar-Change-Id a change ID
/// (else Unreadable naming Mortar-Change-Id), the last value of each Mortar trailer written unchanged, and the same
/// requests; else Unreadable with no commit written, no ref and no op. That hooked text is what is committed and
/// what same_squash compares with the prior squash, so a commit-msg hook that rewrites the same way each time still
/// answers Same on a repeat. Every other refusal is a SquashError, as Squash.
pub fn squash_with_hooks(
    git: &Git,
    refs: &LandRefs,
    zone: &str,
    actor: &str,
    message: Option<&str>,
) -> Result<SquashAnswer, HookedSquashError> {
    squash_steps(git, refs, zone, actor, message, |tree, origin, composed, written, requests| {
        let hooked = match git.commit_hooks(tree, &composed).map_err(SquashError::Git)? {
            CommitHooksOutcome::Refused(refusal) => return Err(HookedSquashError::Refused(refusal)),
            CommitHooksOutcome::Message(hooked) => hooked,
        };
        let pairs = git.trailers(&hooked).map_err(SquashError::Git)?;
        if pick_mortar_trailers(&pairs).is_err() {
            return Err(HookedSquashError::Unreadable { part: MORTAR_CHANGE_ID_KEY.to_string(), message: hooked });
        }
        if let Err(part) = hooked_message_reads_back(written, &pairs, requests, &hooked) {
            return Err(HookedSquashError::Unreadable { part, message: hooked });
        }
        let commit = git.commit_tree(tree, std::slice::from_ref(origin), &hooked, None, None).map_err(SquashError::Git)?;
        Ok((commit, hooked))
    })
}
