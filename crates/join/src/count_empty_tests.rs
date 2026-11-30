use crate::count_empty::count_empty;
use crate::fake_call::FakeCall;
use crate::replay_git_fake::ReplayGitFake;
use gitio::{CommitInfo, Oid, Person};

const BASE: &str = "1111111111111111111111111111111111111111";
const TIP: &str = "2222222222222222222222222222222222222222";
const A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const C: &str = "cccccccccccccccccccccccccccccccccccccccc";
const ROOT: &str = "dddddddddddddddddddddddddddddddddddddddd";
const FIRST: &str = "eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee";
const SECOND: &str = "ffffffffffffffffffffffffffffffffffffffff";
const T0: &str = "0000000000000000000000000000000000000000";
const T1: &str = "1111111111111111111111111111111111111111";
const T2: &str = "2222222222222222222222222222222222222222";

fn oid(hex: &str) -> Oid { Oid::parse(hex).unwrap() }

macro_rules! count_cases {
    ($( $name:ident: ($range:expr, $expected:expr, $lookups:expr) ),+ $(,)?) => {
        $(#[test]
        fn $name() {
            let mut git = ReplayGitFake::default();
            git.rev_list.insert((oid(BASE), oid(TIP)), $range.iter().map(|id| oid(id)).collect());
            for (id, tree, parents) in [
                (BASE, T0, vec![]), (A, T1, vec![BASE]), (B, T1, vec![A]),
                (C, T2, vec![B]), (ROOT, T0, vec![]),
                (FIRST, T1, vec![A, C]), (SECOND, T2, vec![A, C]),
            ] {
                git.commits.insert(oid(id), CommitInfo {
                    tree: oid(tree), parents: parents.iter().map(|id| oid(id)).collect(),
                    author: Person { name: "Bo".into(), email: "bo@example.com".into(), date: None },
                    message: String::new(),
                });
            }
            assert_eq!(count_empty(&git, &oid(BASE), &oid(TIP)), Ok($expected));
            let mut calls = vec![FakeCall::RevList { base: oid(BASE), tip: oid(TIP) }];
            calls.extend($lookups.iter().map(|id| FakeCall::CommitInfo(oid(id))));
            assert_eq!(*git.calls.borrow(), calls);
        })+
    };
}

count_cases! {
    count_empty_no_commits: (Vec::<&str>::new(), 0, Vec::<&str>::new()),
    count_empty_nonempty_commits: ([A, C], 0, [A, BASE, C, B]),
    count_empty_one_among_others: ([A, B, C], 1, [A, BASE, B, A, C, B]),
    count_empty_root_is_not_empty: ([ROOT], 0, [ROOT]),
    count_empty_merge_equal_to_first: ([FIRST], 1, [FIRST, A]),
    count_empty_merge_equal_only_to_second: ([SECOND], 0, [SECOND, A]),
}
