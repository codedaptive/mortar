//! guarded_push: whether a pre-push is to the guarded remote. No sibling unit test: guard_decide_tests covers it
//! through guard_decide's push_url_cases, and guard_decide_with_evidence_tests through guard_decide_with_evidence.

/// Some(true) when the push is to `guarded`: its first argument `remote` is that name, or its `url` is exactly one
/// of the guarded remote's push URLs as the caller read them. Some(false) when it is not. None when the name is
/// another and the push URLs could not be read (`push_urls` None), so the guard cannot tell.
pub(crate) fn guarded_push(remote: &str, url: &str, push_urls: Option<&[String]>, guarded: &str) -> Option<bool> {
    if remote == guarded {
        return Some(true);
    }
    push_urls.map(|urls| urls.iter().any(|u| u == url))
}
