//! listing_from_query: a BaselineQuery as the Listing ccvcslib's question 51 (`listing_size`) counts
//! (listing_from_query_tests.rs).

use crate::path_text::path_text;
use crate::{BaselineQuery, GitError};
use ccvcslib::{Listing, Revision};
use std::path::PathBuf;

/// The Listing for `query`, each revision named in it turned into an id by `resolve`, in the order the query names
/// them (a range's base, then its tip; a diff's `a`, then its `b`); `resolve`'s error is passed on unchanged.
/// Refused (no args, no code) before `resolve` is called: a LogPatches range that is not `<base>..<tip>` (no `..`, or
/// `...`); a revision or range side that is empty or holds ':' or a NUL; a path that is empty or not UTF-8; and a
/// Status with any path, since the status listing covers the whole working copy. Anything else (a revision starting
/// with '-', a path holding a NUL) is left to `resolve` and to ccvcslib's `listing_size`.
pub(crate) fn listing_from_query(
    query: &BaselineQuery,
    mut resolve: impl FnMut(&str) -> Result<Revision, GitError>,
) -> Result<Listing, GitError> {
    match query {
        BaselineQuery::LogPatches { range, paths } => {
            let (base, tip) = range_sides(range)?;
            Ok(Listing::LogWithPatches { paths: path_texts(paths)?, base: resolve(base)?, tip: resolve(tip)? })
        }
        BaselineQuery::Diff { a, b, paths } => {
            usable_revision(a)?;
            usable_revision(b)?;
            Ok(Listing::Diff { paths: path_texts(paths)?, from: resolve(a)?, to: resolve(b)? })
        }
        BaselineQuery::DiffHead { paths } => Ok(Listing::DiffToWorkingCopy { paths: path_texts(paths)? }),
        BaselineQuery::Status { paths } if paths.is_empty() => Ok(Listing::Status),
        BaselineQuery::Status { paths } => {
            Err(GitError::refusal(Vec::new(), format!("status takes no paths: {paths:?}")))
        }
    }
}

/// The two sides of `<base>..<tip>`, each a usable revision; any other range is refused naming it.
fn range_sides(range: &str) -> Result<(&str, &str), GitError> {
    let (base, tip) = range
        .split_once("..")
        .filter(|_| !range.contains("..."))
        .ok_or_else(|| GitError::refusal(Vec::new(), format!("not a <base>..<tip> range: {range:?}")))?;
    usable_revision(base)?;
    usable_revision(tip)?;
    Ok((base, tip))
}

/// Ok for a revision that is not empty and holds no ':', which would make git read it as `<revision>:<path>`, and no
/// NUL, which cannot go in an argument; else a refusal naming it.
fn usable_revision(revision: &str) -> Result<(), GitError> {
    if revision.is_empty() || revision.contains([':', '\0']) {
        return Err(GitError::refusal(Vec::new(), format!("not a usable revision: {revision:?}")));
    }
    Ok(())
}

/// Each path as text, in order; an empty path names no file and is refused.
fn path_texts(paths: &[PathBuf]) -> Result<Vec<String>, GitError> {
    paths
        .iter()
        .map(|path| match path_text(path)? {
            "" => Err(GitError::refusal(Vec::new(), "not a usable path (empty)")),
            text => Ok(text.to_owned()),
        })
        .collect()
}
