//! Zone integration tests of land::squash_with_commit_hooks, land::would_merge and land::would_merge_with, each case
//! in its own throwaway repository; every case but commit_hook_cases' installs no hooks:
//! squash_cases (a squash over a newer origin, a conflict, a zone at origin), resquash (the change ID kept on a
//! re-squash and new once origin took the squash) and would_merge_cases (Yes, and No with the conflicted files);
//! read_squash_cases reads a squash back with land::read_squash and its refusals; message_cases squashes with
//! land::squash_with_commit_hooks and a caller message (the caller's text before the request lines, Same on a
//! repeat, a new message on an unchanged zone a new commit with the same change ID); would_merge_with_cases checks
//! ordered clean and conflicting squashes without writes; commit_hook_cases checks gitio::HookedCommitRefusal
//! refusals (a repeat that would be Same included), a commit-msg edit kept with Same on a repeat, unreadable
//! messages, and no hooks for Nothing or Conflicted.

#[path = "squash_zit/commit_hook_cases.rs"]
mod commit_hook_cases;
#[path = "squash_zit/fixture.rs"]
mod fixture;
#[path = "squash_zit/message_cases.rs"]
mod message_cases;
#[path = "squash_zit/read_squash_cases.rs"]
mod read_squash_cases;
#[path = "squash_zit/resquash.rs"]
mod resquash;
#[path = "squash_zit/squash_cases.rs"]
mod squash_cases;
#[path = "squash_zit/would_merge_cases.rs"]
mod would_merge_cases;
#[path = "squash_zit/would_merge_with_cases.rs"]
mod would_merge_with_cases;
