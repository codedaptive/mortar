use std::path::PathBuf;

use ccvcslib::{Listing, Revision};

use crate::{listing_from_query::listing_from_query, BaselineQuery, GitError};

#[test]
fn converts_baseline_queries() {
    enum Expected {
        Listing(Listing),
        Refused,
        ResolverError,
    }
    let log = |range: &str, paths: Vec<PathBuf>| BaselineQuery::LogPatches {
        range: range.into(),
        paths,
    };
    let diff = |a: &str, b: &str, paths: Vec<PathBuf>| BaselineQuery::Diff {
        a: a.into(),
        b: b.into(),
        paths,
    };
    let head = |paths: Vec<PathBuf>| BaselineQuery::DiffHead { paths };
    let status = |paths: Vec<PathBuf>| BaselineQuery::Status { paths };
    let error = GitError { args: vec!["resolver argument".into()], code: Some(42), stderr: "resolver failed".into() };
    // Only the cfg(unix) block below adds cases.
    #[cfg_attr(not(unix), allow(unused_mut))]
    let mut cases = vec![
        ("log", log("refs/heads/main..abc", vec![]), Expected::Listing(Listing::LogWithPatches {
            base: Revision("1111111111111111111111111111111111111111".into()),
            tip: Revision("2222222222222222222222222222222222222222".into()),
            paths: vec![],
        }), vec!["refs/heads/main", "abc"]),
        ("log paths", log("refs/heads/main..abc", vec!["src".into(), "a b.txt".into()]), Expected::Listing(Listing::LogWithPatches {
            base: Revision("1111111111111111111111111111111111111111".into()),
            tip: Revision("2222222222222222222222222222222222222222".into()),
            paths: vec!["src".into(), "a b.txt".into()],
        }), vec!["refs/heads/main", "abc"]),
        ("diff", diff("abc", "refs/heads/main", vec!["src".into(), "a b.txt".into()]), Expected::Listing(Listing::Diff {
            from: Revision("2222222222222222222222222222222222222222".into()),
            to: Revision("1111111111111111111111111111111111111111".into()),
            paths: vec!["src".into(), "a b.txt".into()],
        }), vec!["abc", "refs/heads/main"]),
        ("diff head", head(vec!["src".into(), "a b.txt".into()]), Expected::Listing(Listing::DiffToWorkingCopy {
            paths: vec!["src".into(), "a b.txt".into()],
        }), vec![]),
        ("status", status(vec![]), Expected::Listing(Listing::Status), vec![]),
        ("range without separator", log("abc", vec![]), Expected::Refused, vec![]),
        ("three dots", log("a...b", vec![]), Expected::Refused, vec![]),
        ("empty base", log("..abc", vec![]), Expected::Refused, vec![]),
        ("empty tip", log("abc..", vec![]), Expected::Refused, vec![]),
        ("option base", log("-bad..abc", vec![]), Expected::ResolverError, vec!["-bad"]),
        ("option tip", log("abc..-bad", vec![]), Expected::ResolverError, vec!["abc", "-bad"]),
        ("colon base", log("bad:path..abc", vec![]), Expected::Refused, vec![]),
        ("colon tip", log("abc..bad:path", vec![]), Expected::Refused, vec![]),
        ("empty diff from", diff("", "abc", vec![]), Expected::Refused, vec![]),
        ("empty diff to", diff("abc", "", vec![]), Expected::Refused, vec![]),
        ("option diff from", diff("-bad", "abc", vec![]), Expected::ResolverError, vec!["-bad"]),
        ("option diff to", diff("abc", "-bad", vec![]), Expected::ResolverError, vec!["abc", "-bad"]),
        ("colon diff from", diff("bad:path", "abc", vec![]), Expected::Refused, vec![]),
        ("colon diff to", diff("abc", "bad:path", vec![]), Expected::Refused, vec![]),
        ("NUL diff from", diff("a\0b", "abc", vec![]), Expected::Refused, vec![]),
        ("empty log path", log("refs/heads/main..abc", vec!["".into()]), Expected::Refused, vec![]),
        ("empty diff path", diff("abc", "refs/heads/main", vec!["".into()]), Expected::Refused, vec![]),
        ("empty head path", head(vec!["".into()]), Expected::Refused, vec![]),
        ("empty status path", status(vec!["".into()]), Expected::Refused, vec![]),
        ("status path", status(vec!["src".into()]), Expected::Refused, vec![]),
        ("NUL head path", head(vec!["a\0b".into()]), Expected::Listing(Listing::DiffToWorkingCopy {
            paths: vec!["a\0b".into()],
        }), vec![]),
        ("resolver error on base", log("fail..abc", vec![]), Expected::ResolverError, vec!["fail"]),
        ("resolver error on tip", log("abc..fail", vec![]), Expected::ResolverError, vec!["abc", "fail"]),
        ("resolver error on diff from", diff("fail", "abc", vec![]), Expected::ResolverError, vec!["fail"]),
        ("resolver error on diff to", diff("abc", "fail", vec![]), Expected::ResolverError, vec!["abc", "fail"]),
    ];
    #[cfg(unix)]
    {
        use std::ffi::OsStr;
        use std::os::unix::ffi::OsStrExt;
        let invalid = PathBuf::from(OsStr::from_bytes(b"caf\xe9"));
        cases.extend([
            ("non-UTF-8 log path", log("refs/heads/main..abc", vec![invalid.clone()]), Expected::Refused, vec![]),
            ("non-UTF-8 diff path", diff("abc", "refs/heads/main", vec![invalid.clone()]), Expected::Refused, vec![]),
            ("non-UTF-8 head path", head(vec![invalid.clone()]), Expected::Refused, vec![]),
            ("non-UTF-8 status path", status(vec![invalid]), Expected::Refused, vec![]),
        ]);
    }
    for (name, query, expected, expected_calls) in cases {
        let mut calls = Vec::new();
        let result = listing_from_query(&query, |revision| {
            calls.push(revision.to_owned());
            match revision {
                "refs/heads/main" => Ok(Revision("1111111111111111111111111111111111111111".into())),
                "abc" => Ok(Revision("2222222222222222222222222222222222222222".into())),
                "fail" | "-bad" => Err(error.clone()),
                other => panic!("{name}: unexpected resolution of {other}"),
            }
        });
        match expected {
            Expected::Listing(listing) => assert_eq!(result, Ok(listing), "{name}"),
            Expected::Refused => {
                let refusal = result.expect_err(name);
                assert_eq!(refusal.code, None, "{name}");
                assert!(refusal.args.is_empty(), "{name}");
            }
            Expected::ResolverError => assert_eq!(result, Err(error.clone()), "{name}"),
        }
        assert_eq!(calls, expected_calls, "{name}: resolver calls");
    }
}
