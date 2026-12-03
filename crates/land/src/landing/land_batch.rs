//! land_batch: lands a zone's squash on integration as a member of the landing batch, answering in the batch's
//! terms, with no evidence check; land_batch_with has the steps. It takes no lock: the caller holds `land` and has
//! run recover.
//! No unit test: it answers through land_batch_with, which runs git; decide_landing_tests, zone_in_batch_tests,
//! is_fast_forward_tests and landing_applied_tests cover its decisions.
//! Covered by the landing_zit tests a_squash_on_origin_fast_forwards_integration_to_the_squash,
//! a_squash_behind_a_moved_origin_lands_as_a_merge_commit, a_conflicting_squash_moves_nothing_and_writes_no_state,
//! a_repeat_of_the_first_squash_is_landed_with_the_log_unchanged, three_zones_append_in_order,
//! conflict_keeps_batch_and_next_zone_can_append, duplicate_zone_reports_its_member_and_changes_nothing,
//! off_tip_is_busy_with_newest_member, repeat_earlier_member_returns_its_own_commit,
//! killed_between_state_and_op_recovers_and_the_repeat_lands_the_states_commit,
//! killed_after_the_op_recovers_done_and_the_repeat_is_landed_with_no_new_record,
//! killed_second_member_recovers_and_repeat_lands_once and killed_second_member_recovers_then_back_out_discards_both,
//! and by the commit_files_zit test append_after_commit_files_uses_the_named_commit_as_parent.

use crate::landing::{land_batch_with, BatchLandAnswer, LandError};
use crate::squash::{LandRefs, Squash};
use gitio::Git;
use std::convert::Infallible;
use std::ops::ControlFlow;

/// land_batch_with with a gate that always lets the landing go on, so no refusal can be answered: Landed (moved now or
/// by an earlier call this one repeats), Conflicted, Busy or ZoneInBatch, as land_batch_with describes.
/// removed when cli switches to the checked entry (WO-land-10 follow-up)
pub fn land_batch(git: &Git, refs: &LandRefs, squash: &Squash, actor: &str) -> Result<BatchLandAnswer, LandError> {
    let landed = land_batch_with(git, refs, squash, actor, |_| Ok(ControlFlow::<Infallible>::Continue(())))?;
    Ok(landed.unwrap_or_else(|never| match never {}))
}
