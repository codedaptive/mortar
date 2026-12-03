//! Zone integration tests of land_batch and back_out: landing (a fast-forward, a merge, a conflict, a repeat of a
//! landed squash), batch (zones appended to one batch, repeats, a duplicate zone, back_out
//! of the batch), backing_out (back_out after a merge landing) and kills (a merge landing killed before or after its
//! update-ref, or a batch's second member killed before its update-ref, with their worker), hooks (a merge
//! landing runs no commit hooks) and evidence (land_batch_checked refused without the rule's evidence, landed with
//! it, with no rule and with an empty rule), each case in its own throwaway repository; plain_git is the fixture's plain git.
//! kills runs on unix only.

#[path = "landing_zit/batch.rs"]
mod batch;
#[path = "landing_zit/backing_out.rs"]
mod backing_out;
#[path = "landing_zit/evidence.rs"]
mod evidence;
#[path = "landing_zit/fixture.rs"]
mod fixture;
#[path = "landing_zit/hooks.rs"]
mod hooks;
// Windows lacks a signal and a git shim script.
#[cfg(unix)]
#[path = "landing_zit/kills.rs"]
mod kills;
#[path = "landing_zit/landing.rs"]
mod landing;
#[path = "support/plain_git/mod.rs"]
mod plain_git;
