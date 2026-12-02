//! Commit hooks can refuse a squash, even a repeat that would be Same, and a commit-msg edit is kept on the commit;
//! a repeat of that squash is Same. A commit-msg edit that does not read back is Unreadable; a malformed old
//! Mortar-Change-Id beside land's Change-Id is not read, so that squash is made. Nothing and Conflicted squashes run
//! no hooks.

use crate::fixture::{made, oid, refs, Fixture, ACTOR, SQUASH_REF, ZONE};
use gitio::HookedCommitRefusal;
use land::{squash_with_commit_hooks, HookedCommitSquashError, SquashAnswer};
use oplog::{MORTAR_CHANGE_ID_KEY, MORTAR_ZONE_KEY};

/// Installs `hook` as `script` on a one-commit zone and checks the squash is refused with `code` (and `output`, when
/// given), writing no squash ref and no oplog record.
fn assert_hook_refuses(hook: &str, script: &str, code: i32, output: Option<&str>) {
    let fx = Fixture::new();
    let z = fx.commit_on(&fx.base, &[("z", "zone\n")], "add z", Some("r1"));
    fx.set_branch("zone/land", &z);
    fx.install_hook(hook, script);
    let log = fx.oplog();

    let Err(HookedCommitSquashError::Refused(refusal)) =
        squash_with_commit_hooks(&fx.land_git(), &refs(), ZONE, ACTOR, Some("Fix the guard")) else {
            panic!("{hook} must refuse the squash");
        };
    assert_eq!(refusal.hook, hook, "{hook}");
    assert_eq!(refusal.code, code, "{hook}");
    if let Some(output) = output {
        assert_eq!(refusal.output, output, "{hook}");
    }
    assert_eq!(fx.ref_of(SQUASH_REF), None, "{hook}");
    assert_eq!(fx.oplog(), log, "{hook}");
}

#[test]
fn a_refusing_hook_stops_the_squash_and_moves_nothing() {
    for (hook, script, code) in [
        ("pre-commit", "#!/bin/sh\nprintf 'hook output\n'\nprintf 'hook error\n' >&2\nexit 7\n", 7),
        ("commit-msg", "#!/bin/sh\nprintf 'hook output\n'\nprintf 'hook error\n' >&2\nexit 9\n", 9),
    ] {
        assert_hook_refuses(hook, script, code, Some("hook output\nhook error\n"));
    }
}

// Windows lacks a signal.
#[cfg(unix)]
#[test]
fn a_killed_hook_stops_the_squash_and_moves_nothing() {
    assert_hook_refuses("pre-commit", "#!/bin/sh\nkill -9 $$\n", 137, None);
}

#[test]
fn a_commit_msg_edit_is_committed_and_a_repeat_is_same() {
    let fx = Fixture::new();
    let z = fx.commit_on(&fx.base, &[("z", "zone\n")], "add z", Some("r1"));
    fx.set_branch("zone/land", &z);
    fx.install_hook("commit-msg", "#!/bin/sh\n{ printf 'Hooked: '; cat \"$1\"; } > \"$1.tmp\"\nmv \"$1.tmp\" \"$1\"\n");

    let first = made(squash_with_commit_hooks(&fx.land_git(), &refs(), ZONE, ACTOR, Some("Fix the guard")).unwrap());
    let expected = format!(
        "Hooked: Fix the guard\n\n- r1: add z\n\n{MORTAR_CHANGE_ID_KEY}: {}\n{MORTAR_ZONE_KEY}: land\nWuji-Squash-Of: {z}\n",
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

#[test]
fn a_refusing_pre_commit_refuses_a_repeat_that_would_be_same() {
    let fx = Fixture::new();
    let z = fx.commit_on(&fx.base, &[("z", "zone\n")], "add z", Some("r1"));
    fx.set_branch("zone/land", &z);
    let first = made(squash_with_commit_hooks(&fx.land_git(), &refs(), ZONE, ACTOR, Some("Fix the guard")).unwrap());
    let log = fx.oplog();
    fx.install_hook("pre-commit", "#!/bin/sh\nprintf 'repeat output\n'\nprintf 'repeat error\n' >&2\nexit 7\n");

    let Err(HookedCommitSquashError::Refused(refusal)) =
        squash_with_commit_hooks(&fx.land_git(), &refs(), ZONE, ACTOR, Some("Fix the guard")) else {
            panic!("pre-commit must refuse the repeat");
        };
    assert_eq!(refusal, HookedCommitRefusal {
        hook: "pre-commit", code: 7, output: "repeat output\nrepeat error\n".into(),
    });
    assert_eq!(fx.ref_of(SQUASH_REF), Some(first.commit.to_string()));
    assert_eq!(fx.oplog(), log);
}

#[test]
fn a_commit_msg_hook_that_drops_the_trailers_is_unreadable_and_moves_nothing() {
    let fx = Fixture::new();
    let z = fx.commit_on(&fx.base, &[("z", "zone\n")], "add z", Some("r1"));
    fx.set_branch("zone/land", &z);
    fx.install_hook("commit-msg", "#!/bin/sh\nprintf 'subject\n' > \"$1\"\n");
    let log = fx.oplog();

    let Err(HookedCommitSquashError::Unreadable { part, message }) =
        squash_with_commit_hooks(&fx.land_git(), &refs(), ZONE, ACTOR, Some("Fix the guard")) else {
            panic!("missing trailers must be unreadable");
        };
    assert_eq!(part, MORTAR_CHANGE_ID_KEY);
    assert_eq!(message, "subject\n");
    assert_eq!(fx.ref_of(SQUASH_REF), None);
    assert_eq!(fx.oplog(), log);
}

#[test]
fn a_commit_msg_hook_that_adds_a_malformed_change_id_is_unreadable_and_moves_nothing() {
    let fx = Fixture::new();
    let z = fx.commit_on(&fx.base, &[("z", "zone\n")], "add z", Some("r1"));
    fx.set_branch("zone/land", &z);
    fx.install_hook(
        "commit-msg",
        &format!(
            "#!/bin/sh\nawk '/^{MORTAR_CHANGE_ID_KEY}:/ {{ print \"{MORTAR_CHANGE_ID_KEY}: zzz\" }} {{ print }}' \"$1\" > \"$1.tmp\"\nmv \"$1.tmp\" \"$1\"\n"
        ),
    );
    let log = fx.oplog();

    let answer = squash_with_commit_hooks(&fx.land_git(), &refs(), ZONE, ACTOR, Some("Fix the guard"));
    assert!(matches!(&answer, Err(HookedCommitSquashError::Unreadable { .. })), "expected Unreadable, got {answer:?}");
    let Err(HookedCommitSquashError::Unreadable { part, message }) = answer else { unreachable!() };
    assert_eq!(part, MORTAR_CHANGE_ID_KEY);
    assert!(message.contains(&format!("{MORTAR_CHANGE_ID_KEY}: zzz\n{MORTAR_CHANGE_ID_KEY}: ")));
    assert!(message.ends_with(&format!("Wuji-Squash-Of: {z}\n")));
    assert_eq!(fx.ref_of(SQUASH_REF), None);
    assert_eq!(fx.oplog(), log);
}

/// SPEC-oplog WO-oplog-4: a message carrying both spellings of one trailer is read by its Wuji- one, so a malformed
/// old Mortar-Change-Id beside the Change-Id land wrote is not read and the squash is made.
#[test]
fn a_commit_msg_hook_that_adds_a_malformed_old_change_id_is_committed() {
    let fx = Fixture::new();
    let z = fx.commit_on(&fx.base, &[("z", "zone\n")], "add z", Some("r1"));
    fx.set_branch("zone/land", &z);
    fx.install_hook(
        "commit-msg",
        &format!(
            "#!/bin/sh\nawk '/^{MORTAR_CHANGE_ID_KEY}:/ {{ print \"Mortar-Change-Id: zzz\" }} {{ print }}' \"$1\" > \"$1.tmp\"\nmv \"$1.tmp\" \"$1\"\n"
        ),
    );

    let squash = match squash_with_commit_hooks(&fx.land_git(), &refs(), ZONE, ACTOR, Some("Fix the guard")) {
        Ok(SquashAnswer::Made(squash)) => squash,
        other => panic!("expected Made, got {other:?}"),
    };
    assert_eq!(fx.ref_of(SQUASH_REF), Some(squash.commit.to_string()));
    let message = fx.message(&squash.commit.to_string());
    let both = format!("Mortar-Change-Id: zzz\n{MORTAR_CHANGE_ID_KEY}: {}\n", squash.change_id.as_str());
    assert!(message.contains(&both), "{message:?} lacks {both:?}");
}

#[test]
fn nothing_and_conflicted_run_no_hooks() {
    for conflict in [false, true] {
        let fx = Fixture::new();
        let expected = if conflict {
            let origin = fx.commit_on(&fx.base, &[("f", "origin\n")], "origin f", None);
            fx.set_branch("main", &origin);
            let zone = fx.commit_on(&fx.base, &[("f", "zone\n")], "zone f", Some("r1"));
            fx.set_branch("zone/land", &zone);
            SquashAnswer::Conflicted { files: vec!["f".into()] }
        } else {
            fx.set_branch("zone/land", &fx.base);
            SquashAnswer::Nothing { source: oid(&fx.base) }
        };
        fx.install_hook("pre-commit", "#!/bin/sh\nexit 7\n");
        fx.install_hook("commit-msg", "#!/bin/sh\nexit 9\n");

        let answer = squash_with_commit_hooks(&fx.land_git(), &refs(), ZONE, ACTOR, None).unwrap();
        assert_eq!(answer, expected, "conflict={conflict}");
        assert_eq!(fx.ref_of(SQUASH_REF), None);
    }
}
