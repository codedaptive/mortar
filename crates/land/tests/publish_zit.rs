//! Zone integration tests of publish: publishing (the remote then the local origin moved, a remote moved by someone
//! else, nothing to publish, refused pushes, a push intent left open settled on the repeat, a remote already past the
//! squash with no intent), batch (a batch of two published with one push, its squash refs deleted in order), kills (a
//! publish killed between its two steps, with its worker), and no_push (push off, cleanup after interruption, moved
//! local origin, and push-on outcomes), and repeats (mixed push settings across interruptions), status (the
//! landing status read after a publish killed inside its push, and with no publish in progress), and evidence
//! (publish_checked refused without the rule's evidence, published with its records pushed, and a moved remote taken
//! in with its records or not taken in without them), each in a throwaway
//! local and bare remote; plain_git is the fixture's plain git. kills, and the killed cases in repeats and status,
//! run on unix only.

#[path = "publish_zit/batch.rs"]
mod batch;
#[path = "publish_zit/evidence.rs"]
mod evidence;
#[path = "publish_zit/fixture.rs"]
mod fixture;
// Windows lacks a signal and a git shim script.
#[cfg(unix)]
#[path = "publish_zit/kills.rs"]
mod kills;
#[path = "publish_zit/no_push.rs"]
mod no_push;
#[path = "support/plain_git/mod.rs"]
mod plain_git;
#[path = "publish_zit/publishing.rs"]
mod publishing;
#[path = "publish_zit/repeats.rs"]
mod repeats;
#[path = "publish_zit/status.rs"]
mod status;
