//! PublishGate: where publish asks its gate. A bare type; publish_with_gate builds it and the gate of
//! publish_with_push_checked reads it, exercised by publish_zit's evidence.rs.

use crate::landing::LandingState;
use gitio::Oid;

/// Publish: the landing in `state` is about to be published (pushed, or with push off moved onto the local origin).
/// Fetched: someone else moved the remote's origin branch to `found`, fetched with its evidence refs, and the local
/// origin is about to be fast-forwarded onto it.
pub(crate) enum PublishGate<'a> {
    Publish { state: &'a LandingState },
    Fetched { found: &'a Oid },
}
