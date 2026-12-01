//! squash_with_commit_hooks: a zone's changes squashed onto origin as one commit at `refs/mortar/squash/<zone>`, its
//! message led by the caller's text when there is one, committed through Git::commit_with_hooks before the repeat
//! check. It takes no lock: the caller holds `land` and has run recover. It never moves the zone branch and never
//! rewrites a zone commit.
//! No unit test: it runs git, the hooks and the op log; squash_requests_tests, squash_message_tests,
//! choose_change_id_tests, same_squash_tests and squash_applied_tests cover its decisions, and
//! hooked_message_reads_back_tests covers its trailer and request comparison. In a throwaway repository,
//! tests/squash_zit/commit_hook_cases.rs covers it with hooks: a_refusing_hook_stops_the_squash_and_moves_nothing,
//! a_commit_msg_edit_is_committed_and_a_repeat_is_same, a_refusing_pre_commit_refuses_a_repeat_that_would_be_same,
//! a_commit_msg_hook_that_drops_the_trailers_is_unreadable_and_moves_nothing,
//! a_commit_msg_hook_that_adds_a_malformed_change_id_is_unreadable_and_moves_nothing and
//! nothing_and_conflicted_run_no_hooks; tests/squash_zit/message_cases.rs, squash_cases.rs, resquash.rs,
//! read_squash_cases.rs, would_merge_cases.rs and would_merge_with_cases.rs call it with no hooks installed.

use crate::squash::{
    check_attr_source, choose_change_id, hooked_message_reads_back, read_prior_squash, read_tip, request_commits,
    same_squash, squash_applied, squash_message, squash_op, squash_ref, squash_requests, squash_trailer_pairs,
    HookedCommitSquashError, LandRefs, Squash, SquashAnswer, SquashError,
};
use gitio::{Git, HookedCommitOutcome, MergeTreeOutcome};
use oplog::{apply, new_change_id, new_op_id, pick_mortar_trailers, unix_now, MORTAR_CHANGE_ID_KEY};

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
    let origin = read_tip(git, &format!("refs/heads/{}", refs.origin_branch))?;
    let source = read_tip(git, &format!("refs/heads/zone/{zone}"))?;
    let base = git
        .merge_base(&origin, &source)
        .map_err(SquashError::Git)?
        .ok_or_else(|| SquashError::Unrelated { origin: origin.clone(), source: source.clone() })?;
    if source == base {
        return Ok(SquashAnswer::Nothing { source });
    }
    check_attr_source(git, &origin)?;
    let tree = match git.merge_tree(&origin, Some(&base), &origin, &source).map_err(SquashError::Git)? {
        MergeTreeOutcome::Clean(tree) => tree,
        MergeTreeOutcome::Conflicted { files, .. } => return Ok(SquashAnswer::Conflicted { files }),
    };
    let groups = squash_requests(&request_commits(git, &base, &source)?);
    let refname = squash_ref(zone);
    let prior = read_prior_squash(git, &refname, &origin)?;
    let change_id = match choose_change_id(prior.as_ref()) {
        Some(id) => id,
        None => new_change_id().map_err(SquashError::ChangeId)?,
    };
    let trailers = squash_trailer_pairs(&change_id, zone, &source);
    let composed = git.with_trailers(&squash_message(zone, &groups, message), &trailers).map_err(SquashError::Git)?;
    let requests: Vec<String> = groups.into_iter().map(|group| group.request).collect();
    let outcome =
        git.commit_with_hooks(&tree, std::slice::from_ref(&origin), &composed, None, None).map_err(SquashError::Git)?;
    let (commit, hooked) = match outcome {
        HookedCommitOutcome::Refused(refusal) => return Err(HookedCommitSquashError::Refused(refusal)),
        HookedCommitOutcome::Committed { commit, message } => (commit, message),
    };
    let pairs = git.trailers(&hooked).map_err(SquashError::Git)?;
    if pick_mortar_trailers(&pairs).is_err() {
        return Err(HookedCommitSquashError::Unreadable { part: MORTAR_CHANGE_ID_KEY.to_string(), message: hooked });
    }
    if let Err(part) = hooked_message_reads_back(&trailers, &pairs, &requests, &hooked) {
        return Err(HookedCommitSquashError::Unreadable { part, message: hooked });
    }
    if let Some(prior) = prior.as_ref().filter(|prior| same_squash(&prior.info, &tree, &origin, &hooked)) {
        return Ok(SquashAnswer::Same(Squash { commit: prior.commit.clone(), change_id, source, requests }));
    }
    let common = git.common_dir().map_err(SquashError::Git)?;
    let op = squash_op(&refname, prior.as_ref().map(|prior| &prior.commit), &commit, new_op_id(), actor, unix_now());
    squash_applied(apply(git, &common, &op))?;
    Ok(SquashAnswer::Made(Squash { commit, change_id, source, requests }))
}
