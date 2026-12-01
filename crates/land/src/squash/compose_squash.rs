//! compose_squash: a zone's squash message, trailers and change ID, read from the commits it takes in and the
//! squash already at its ref.
//! No unit test: it runs git; squash_requests_tests, squash_message_tests and choose_change_id_tests cover its
//! decisions. In a throwaway repository, squash_with_commit_hooks composes every squash it commits here, covered by
//! tests/squash_zit/squash_cases.rs, message_cases.rs, commit_hook_cases.rs, resquash.rs and
//! tests/withdraw_zit/withdraw_cases.rs.

use crate::squash::{
    choose_change_id, read_prior_squash, request_commits, squash_message, squash_ref, squash_requests,
    squash_trailer_pairs, SquashDraft, SquashError,
};
use gitio::{Git, Oid};
use oplog::new_change_id;

/// Groups the commits from `base` to `source` by request, reads the prior squash at `zone`'s squash ref against
/// `origin`, keeps its change ID while choose_change_id says so (else draws a new one, a failure being
/// SquashError::ChangeId), and composes the message (`message` leading it when given) with the Mortar trailers.
/// A failure reading the commits or the prior squash is that reader's SquashError; a git failure writing the
/// trailers is SquashError::Git.
pub(crate) fn compose_squash(
    git: &Git,
    zone: &str,
    origin: &Oid,
    base: &Oid,
    source: &Oid,
    message: Option<&str>,
) -> Result<SquashDraft, SquashError> {
    let groups = squash_requests(&request_commits(git, base, source)?);
    let refname = squash_ref(zone);
    let prior = read_prior_squash(git, &refname, origin)?;
    let change_id = match choose_change_id(prior.as_ref()) {
        Some(id) => id,
        None => new_change_id().map_err(SquashError::ChangeId)?,
    };
    let trailers = squash_trailer_pairs(&change_id, zone, source);
    let composed = git.with_trailers(&squash_message(zone, &groups, message), &trailers).map_err(SquashError::Git)?;
    let requests = groups.into_iter().map(|group| group.request).collect();
    Ok(SquashDraft { refname, prior, change_id, trailers, composed, requests })
}
