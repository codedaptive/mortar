//! publish_with_push: puts a landing on the remote (push on) and then on the local origin branch, with no evidence
//! check; publish_with_gate has the steps. It takes no lock: the caller holds `land` and has run recover.
//! No unit test: it answers through publish_with_gate, which runs git; decide_publish_tests covers its decisions.
//! Covered by the publish_zit tests (through publish, push on)
//! publish_moves_the_remote_then_the_local_origin_and_cleans_up,
//! a_remote_moved_by_someone_else_is_fetched_backed_out_onto_and_lands_again,
//! killed_between_the_steps_recovers_and_the_repeat_publishes_once,
//! with_no_landing_state_there_is_nothing_to_publish_and_the_remote_is_untouched,
//! publishing::a_remote_already_past_new_with_no_open_intent_is_published,
//! publishing::an_open_push_intent_after_the_push_is_closed_done_on_the_repeat,
//! publishing::an_open_push_intent_before_the_push_is_closed_failed_and_pushed_again and
//! publishing::an_open_push_intent_with_the_remote_past_new_is_closed_done (a push intent left open is settled
//! before the step is decided); and directly by no_push::push_off_publishes_locally_without_reading_the_remote,
//! no_push::push_off_repeat_after_origin_advanced_only_cleans_up,
//! no_push::push_off_moved_local_origin_backs_out_without_fetching, no_push::push_on_published_reports_pushed and
//! no_push::push_on_moved_remote_reports_not_pushed, repeats::open_push_intent_refuses_push_off_then_push_on_finishes
//! and repeats::push_off_killed_after_origin_move_finishes_push_on_without_push; a commit_files_with_commit_hooks
//! commit by the commit_files_zit tests committing::named_commit_is_published_without_the_unnamed_edit and
//! kills::killed_after_update_ref_recovers_done_repeats_same_and_publishes (a pending commit integration reached);
//! a batch of two by the publish_zit tests batch::publish_batch_pushes_once_and_deletes_both_squashes_in_order,
//! batch::resquashed_member_is_kept_and_other_member_is_deleted and
//! batch::repeat_after_first_squash_cleanup_deletes_the_second_once.

use crate::landing::{publish_with_gate, PublishError, PublishOutcome};
use crate::squash::LandRefs;
use gitio::Git;
use std::convert::Infallible;
use std::ops::ControlFlow;

/// publish_with_gate with a gate that always lets publish go on, so no refusal can be answered: Published,
/// OriginMoved or NothingToPublish with whether it pushed, as publish_with_gate describes.
/// removed when cli switches to the checked entry (WO-land-10 follow-up)
pub fn publish_with_push(git: &Git, refs: &LandRefs, actor: &str, push: bool) -> Result<PublishOutcome, PublishError> {
    let published = publish_with_gate(git, refs, actor, push, |_| Ok(ControlFlow::<Infallible>::Continue(())))?;
    Ok(published.unwrap_or_else(|never| match never {}))
}
