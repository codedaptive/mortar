//! squash_with_commit_hooks: a zone's changes squashed onto origin as one commit at `refs/wuji/squash/<zone>`, its
//! message led by the caller's text when there is one, committed through Git::commit_with_hooks (hooked_squash_commit)
//! before the repeat check. squash_bounds reads its tips, compose_squash its message, and record_squash makes the
//! commit, the repeat check and the op. It takes no lock: the caller holds `land` and has run recover. It never moves
//! the zone branch and never rewrites a zone commit.
//! No unit test: it runs git, the hooks and the op log; squash_requests_tests, squash_message_tests,
//! choose_change_id_tests, same_squash_tests and squash_applied_tests cover its decisions, and
//! hooked_message_reads_back_tests covers its trailer and request comparison. In a throwaway repository,
//! tests/squash_zit/commit_hook_cases.rs covers it with hooks: a_refusing_hook_stops_the_squash_and_moves_nothing,
//! a_killed_hook_stops_the_squash_and_moves_nothing,
//! a_commit_msg_edit_is_committed_and_a_repeat_is_same, a_refusing_pre_commit_refuses_a_repeat_that_would_be_same,
//! a_commit_msg_hook_that_drops_the_trailers_is_unreadable_and_moves_nothing,
//! a_commit_msg_hook_that_adds_a_malformed_change_id_is_unreadable_and_moves_nothing,
//! a_commit_msg_hook_that_adds_a_malformed_old_change_id_is_committed and nothing_and_conflicted_run_no_hooks;
//! tests/squash_zit/message_cases.rs, squash_cases.rs, resquash.rs,
//! read_squash_cases.rs, would_merge_cases.rs and would_merge_with_cases.rs call it with no hooks installed.

use crate::squash::{
    check_attr_source, compose_squash, record_squash, squash_bounds, HookedCommitSquashError, LandRefs,
    SquashAnswer, SquashError,
};
use gitio::{Git, MergeTreeOutcome};

/// Squashes `refs/heads/zone/<zone>` onto the tip of `refs/heads/<origin_branch>`. The zone tip at its merge base
/// with origin: Nothing. Otherwise the zone's changes since the merge base are merged onto origin, with origin as
/// the attribute source (checked to exist first): conflicted, Conflicted with the files and nothing written but
/// git's tree objects. Clean: a commit of the merged tree with origin as its only parent, its message naming each
/// request's commits and carrying Wuji-Change-Id, Wuji-Zone and Wuji-Squash-Of. `message`, trimmed and not
/// empty, leads the message in place of Wuji's `<zone>: <n> requests` subject; the request lines and trailers
/// follow it as without one. The change ID is the prior squash's while that one is not in origin, else a new one.
///
/// The commit is made through Git::commit_with_hooks by hooked_squash_commit (pre-commit, then commit-msg; author
/// and committer None, left to git's settings) before the repeat check, on every squash that has a commit to make:
/// Nothing and Conflicted run no hooks. A refusing hook is Refused with nothing committed and no op, even on a repeat
/// that would have answered Same. The message commit-msg leaves must read back as read_squash and read_prior_squash
/// read it: every Change-Id of the spelling oplog's pick reads a change ID (Wuji-Change-Id, or the old
/// Mortar-Change-Id only when no Wuji one is there; else Unreadable naming Wuji-Change-Id), the last value of each
/// written trailer kept unchanged, and the same requests; else Unreadable, before any ref or op, the hooked commit
/// left unreachable. The commit already at the squash ref with the same tree, parent and hooked message answers Same:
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
    let (origin, source, base) = squash_bounds(git, refs, zone)?;
    if source == base {
        return Ok(SquashAnswer::Nothing { source });
    }
    check_attr_source(git, &origin)?;
    let tree = match git.merge_tree(&origin, Some(&base), &origin, &source).map_err(SquashError::Git)? {
        MergeTreeOutcome::Clean(tree) => tree,
        MergeTreeOutcome::Conflicted { files, .. } => return Ok(SquashAnswer::Conflicted { files }),
    };
    let draft = compose_squash(git, zone, &origin, &base, &source, message)?;
    record_squash(git, &tree, &origin, source, actor, draft)
}
