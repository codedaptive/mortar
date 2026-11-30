//! Commit hooks can refuse a squash, and a commit-msg edit is kept on the commit; a repeat of that squash is Same.

use crate::fixture::{made, refs, Fixture, ACTOR, SQUASH_REF, ZONE};
use gitio::HookedCommitRefusal;
use land::{squash_with_commit_hooks, HookedCommitSquashError, SquashAnswer};

#[test]
fn a_refusing_hook_stops_the_squash_and_moves_nothing() {
    for (hook, script, code) in [
        ("pre-commit", "#!/bin/sh\nprintf 'hook output\n'\nprintf 'hook error\n' >&2\nexit 7\n", 7),
        ("commit-msg", "#!/bin/sh\nprintf 'hook output\n'\nprintf 'hook error\n' >&2\nexit 9\n", 9),
    ] {
        let fx = Fixture::new();
        let z = fx.commit_on(&fx.base, &[("z", "zone\n")], "add z", Some("r1"));
        fx.set_branch("zone/land", &z);
        fx.install_hook(hook, script);
        let log = fx.oplog();

        let Err(HookedCommitSquashError::Refused(refusal)) =
            squash_with_commit_hooks(&fx.land_git(), &refs(), ZONE, ACTOR, Some("Fix the guard")) else {
                panic!("{hook} must refuse the squash");
            };
        assert_eq!(refusal, HookedCommitRefusal {
            hook, code, output: "hook output\nhook error\n".into(),
        }, "{hook}");
        assert_eq!(fx.ref_of(SQUASH_REF), None, "{hook}");
        assert_eq!(fx.oplog(), log, "{hook}");
    }
}

#[test]
fn a_commit_msg_edit_is_committed_and_a_repeat_is_same() {
    let fx = Fixture::new();
    let z = fx.commit_on(&fx.base, &[("z", "zone\n")], "add z", Some("r1"));
    fx.set_branch("zone/land", &z);
    fx.install_hook("commit-msg", "#!/bin/sh\n{ printf 'Hooked: '; cat \"$1\"; } > \"$1.tmp\"\nmv \"$1.tmp\" \"$1\"\n");

    let first = made(squash_with_commit_hooks(&fx.land_git(), &refs(), ZONE, ACTOR, Some("Fix the guard")).unwrap());
    let expected = format!(
        "Hooked: Fix the guard\n\n- r1: add z\n\nMortar-Change-Id: {}\nMortar-Zone: land\nMortar-Squash-Of: {z}\n",
        first.change_id.as_str()
    );
    assert_eq!(fx.message(&first.commit.to_string()), expected);
    let log = fx.oplog();
    assert!(log.is_some());

    let again = squash_with_commit_hooks(&fx.land_git(), &refs(), ZONE, ACTOR, Some("Fix the guard")).unwrap();
    assert_eq!(again, SquashAnswer::Same(first.clone()));
    assert_eq!(fx.ref_of(SQUASH_REF), Some(first.commit.to_string()));
    assert_eq!(fx.oplog(), log);
}
