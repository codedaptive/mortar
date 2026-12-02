//! squash_ref: the ref a zone's squash commit lives at, `refs/wuji/squash/<zone>`.

/// `refs/wuji/squash/<zone>`.
pub(crate) fn squash_ref(zone: &str) -> String {
    format!("refs/wuji/squash/{zone}")
}
