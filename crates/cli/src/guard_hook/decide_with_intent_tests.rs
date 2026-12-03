//! decide_with_intent with land::guard_decide_with_evidence itself (pure: no repository). Guarded refs are
//! refs/heads/main (origin) and refs/heads/integration on remote origin, whose push URL is ORIGIN_URL; expected
//! verdicts and call counts are literals from the contracts of decide_with_intent and SPEC-land 06 and 10.

use std::cell::Cell;
use std::convert::Infallible;

use gitio::Oid;
use land::{guard_decide_with_evidence, EvidenceRule, GuardHook, GuardVerdict, LandRefs, OriginEvidence};
use oplog::RefMove;

use super::decide_with_intent::decide_with_intent;
use super::GuardFacts;

const A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const Z: &str = "0000000000000000000000000000000000000000";
/// An evidence record's ref for commit A.
const EV: &str = "refs/wuji/evidence/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa/approval";
const ORIGIN_URL: &str = "git@example.com:team/app.git";
const FORK_URL: &str = "git@example.com:me/app.git";

fn refs() -> LandRefs {
    LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() }
}

fn tx(state: &str) -> GuardHook {
    GuardHook::ReferenceTransaction { state: state.into() }
}

fn push(remote: &str, url: &str, push_urls: Option<&[&str]>) -> GuardHook {
    let push_urls = push_urls.map(|urls| urls.iter().map(|u| u.to_string()).collect());
    GuardHook::PrePush { remote: remote.into(), url: url.into(), push_urls }
}

/// A transaction moving refs/heads/integration from A to B.
fn guarded() -> String {
    format!("{A} {B} refs/heads/integration\n")
}

/// A push moving origin's refs/heads/main from B to A.
fn guarded_push() -> String {
    format!("refs/heads/main {A} refs/heads/main {B}\n")
}

fn oid(text: &str) -> Oid {
    Oid::parse(text).unwrap()
}

fn mv(refname: &str, old: Option<&str>, new: &str) -> RefMove {
    RefMove { refname: refname.into(), old: old.map(oid), new: oid(new) }
}

fn integration_move() -> RefMove {
    mv("refs/heads/integration", Some(A), B)
}

/// The facts with only the intent's moves.
fn moves_only(moves: Option<Vec<RefMove>>) -> GuardFacts {
    GuardFacts { moves, rule: None, evidence: Vec::new() }
}

/// decide_with_intent's verdict and how many times it called the reader, which gives `moves` and nothing else.
fn decide(hook: &GuardHook, input: &str, moves: Option<Vec<RefMove>>) -> (GuardVerdict, u32) {
    decide_facts(hook, input, moves_only(moves))
}

/// decide_with_intent's verdict and how many times it called the reader, which gives `facts`.
fn decide_facts(hook: &GuardHook, input: &str, facts: GuardFacts) -> (GuardVerdict, u32) {
    let calls = Cell::new(0);
    let verdict = decide_with_intent(hook, input, &refs(), || {
        calls.set(calls.get() + 1);
        Ok::<_, Infallible>(facts)
    });
    match verdict {
        Ok(verdict) => (verdict, calls.get()),
        Err(never) => match never {},
    }
}

fn is_refuse(verdict: &GuardVerdict) -> bool {
    matches!(verdict, GuardVerdict::Refuse { .. })
}

#[test]
fn committed_and_aborted_never_read_the_intent() {
    for state in ["committed", "aborted"] {
        assert_eq!(decide(&tx(state), &guarded(), None), (GuardVerdict::Allow, 0), "{state}");
    }
}

#[test]
fn prepared_guarded_with_its_move_in_the_intent_reads_once_and_allows() {
    assert_eq!(decide(&tx("prepared"), &guarded(), Some(vec![integration_move()])), (GuardVerdict::Allow, 1));
}

#[test]
fn prepared_guarded_without_an_intent_reads_once_and_refuses() {
    let (verdict, calls) = decide(&tx("prepared"), &guarded(), None);
    assert_eq!(calls, 1);
    let GuardVerdict::Refuse { why, .. } = verdict else { panic!("expected a refusal: {verdict:?}") };
    assert_eq!(why, "only Wuji moves refs/heads/integration");
}

#[test]
fn prepared_unguarded_reads_once_and_allows() {
    let input = format!("{A} {B} refs/heads/feature\n");
    assert_eq!(decide(&tx("prepared"), &input, None), (GuardVerdict::Allow, 1));
}

#[test]
fn prepared_gives_back_the_readers_error() {
    let verdict = decide_with_intent(&tx("prepared"), &guarded(), &refs(), || Err("log unreadable"));
    assert_eq!(verdict, Err("log unreadable"));
}

#[test]
fn push_to_the_guarded_remote_reads_once() {
    let (verdict, calls) = decide(&push("origin", ORIGIN_URL, Some(&[ORIGIN_URL])), &guarded_push(), None);
    assert_eq!(calls, 1);
    assert!(is_refuse(&verdict), "{verdict:?}");
}

#[test]
fn push_under_another_name_with_unread_urls_reads_once_and_refuses() {
    let (verdict, calls) = decide(&push("fork", FORK_URL, None), &guarded_push(), None);
    assert_eq!(calls, 1);
    assert!(is_refuse(&verdict), "{verdict:?}");
}

#[test]
fn push_elsewhere_never_reads_the_intent() {
    assert_eq!(decide(&push("fork", FORK_URL, Some(&[ORIGIN_URL])), &guarded_push(), None), (GuardVerdict::Allow, 0));
}

#[test]
fn evidence_refs_and_origin_moves_are_decided_on_the_facts_read() {
    let publish = |names: &[&str]| {
        let names = names.iter().map(|name| name.to_string()).collect();
        Some(EvidenceRule { land: vec!["approval".to_string()], publish: names })
    };
    let read = |backward: bool, names: &[&str]| OriginEvidence {
        old: Some(oid(A)),
        new: oid(B),
        backward,
        names: names.iter().map(|name| name.to_string()).collect(),
    };
    let main_ab = format!("{A} {B} refs/heads/main\n");
    let main_move = || Some(vec![mv("refs/heads/main", Some(A), B)]);
    let rows: Vec<(&str, String, GuardFacts, bool)> = vec![
        (
            "an evidence ref created as the intent lists it",
            format!("{Z} {B} {EV}\n"),
            moves_only(Some(vec![mv(EV, None, B)])),
            true,
        ),
        (
            "an evidence ref moved, even as the intent lists it",
            format!("{A} {B} {EV}\n"),
            moves_only(Some(vec![mv(EV, Some(A), B)])),
            false,
        ),
        (
            "an evidence ref deleted, even as the intent lists it",
            format!("{A} {Z} {EV}\n"),
            moves_only(Some(vec![mv(EV, Some(A), Z)])),
            false,
        ),
        (
            "origin forward with the rule's publish names recorded",
            main_ab.clone(),
            GuardFacts {
                moves: main_move(),
                rule: publish(&["ccjin-proven"]),
                evidence: vec![read(false, &["ccjin-proven"])],
            },
            true,
        ),
        (
            "origin forward lacking the rule's publish names",
            main_ab.clone(),
            GuardFacts {
                moves: main_move(),
                rule: publish(&["ccjin-proven"]),
                evidence: vec![read(false, &["approval"])],
            },
            false,
        ),
        (
            "origin forward with no rule",
            main_ab.clone(),
            GuardFacts { moves: main_move(), rule: None, evidence: vec![read(false, &["ccjin-proven"])] },
            false,
        ),
        (
            "origin backward with nothing recorded",
            main_ab,
            GuardFacts { moves: main_move(), rule: publish(&["ccjin-proven"]), evidence: vec![read(true, &[])] },
            true,
        ),
    ];
    for (name, input, facts, allowed) in rows {
        let (verdict, calls) = decide_facts(&tx("prepared"), &input, facts);
        assert_eq!(calls, 1, "{name}");
        assert_eq!(verdict == GuardVerdict::Allow, allowed, "{name}: {verdict:?}");
    }
}

/// The rule the probe rests on: a hook that lets the unreadable line through lets every input through.
#[test]
fn a_hook_that_allows_the_unreadable_line_allows_every_input() {
    let hooks = [
        tx("committed"),
        tx("aborted"),
        tx("preparing"),
        tx("prepared"),
        push("origin", ORIGIN_URL, Some(&[ORIGIN_URL])),
        push("origin", ORIGIN_URL, None),
        push("fork", FORK_URL, Some(&[ORIGIN_URL])),
        push("fork", ORIGIN_URL, Some(&[ORIGIN_URL])),
        push("fork", FORK_URL, None),
    ];
    let inputs = [
        guarded(),
        format!("{A} {B} refs/heads/feature\n"),
        guarded_push(),
        format!("refs/heads/feature {A} refs/heads/feature {B}\n"),
        "unreadable".to_string(),
        "garbage line\n".to_string(),
        format!("{A} {B} refs/heads/feature\n{A} {B} refs/heads/main\n"),
        format!("refs/heads/x {A} refs/heads/x {B}\nrefs/heads/main {A} refs/heads/main {B}\n"),
        format!("{A} {B} {EV}\n"),
        format!("{A} {Z} {EV}\n"),
    ];
    let mut allowing = 0;
    for hook in &hooks {
        if guard_decide_with_evidence(hook, "unreadable", &refs(), None, None, &[]) != GuardVerdict::Allow {
            continue;
        }
        allowing += 1;
        for input in &inputs {
            let verdict = guard_decide_with_evidence(hook, input, &refs(), None, None, &[]);
            assert_eq!(verdict, GuardVerdict::Allow, "{hook:?} {input:?}");
        }
    }
    assert_eq!(allowing, 4, "committed, aborted, preparing and the push to fork");
}

#[test]
fn the_unreadable_line_is_refused_where_the_input_is_read() {
    for hook in [tx("prepared"), push("origin", ORIGIN_URL, Some(&[ORIGIN_URL])), push("fork", FORK_URL, None)] {
        assert!(is_refuse(&guard_decide_with_evidence(&hook, "unreadable", &refs(), None, None, &[])), "{hook:?}");
    }
}
