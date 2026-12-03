//! guard_decide_with_evidence: every case as data. Guarded refs are refs/heads/main (origin) and
//! refs/heads/integration on remote origin; the evidence ref is EV. Expected verdicts and the tokens each refusal's
//! why must name come from guard_decide_with_evidence's contract.

use gitio::Oid;
use oplog::RefMove;

use super::{guard_decide_with_evidence, GuardHook, GuardVerdict, OriginEvidence};
use crate::evidence::EvidenceRule;
use crate::LandRefs;

const A: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";
const B: &str = "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb";
const C: &str = "cccccccccccccccccccccccccccccccccccccccc";
const Z: &str = "0000000000000000000000000000000000000000";
const EV: &str = "refs/wuji/evidence/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa/approval";
const MAIN: &str = "refs/heads/main";
const URL: &str = "git@example.com:team/app.git";

fn oid(text: &str) -> Oid {
    Oid::parse(text).unwrap()
}

fn mv(refname: &str, old: Option<&str>, new: &str) -> RefMove {
    RefMove { refname: refname.into(), old: old.map(oid), new: oid(new) }
}

fn read(old: Option<&str>, new: &str, backward: bool, names: &[&str]) -> OriginEvidence {
    OriginEvidence { old: old.map(oid), new: oid(new), backward, names: names.iter().map(|n| n.to_string()).collect() }
}

fn rule(publish: &[&str]) -> Option<EvidenceRule> {
    Some(EvidenceRule { land: vec!["approval".into()], publish: publish.iter().map(|n| n.to_string()).collect() })
}

fn tx(state: &str) -> GuardHook {
    GuardHook::ReferenceTransaction { state: state.into() }
}

fn push(remote: &str, url: &str) -> GuardHook {
    GuardHook::PrePush { remote: remote.into(), url: url.into(), push_urls: Some(vec![URL.into()]) }
}

/// Allow, or Refuse whose why holds every token.
enum Want {
    Allow,
    Refuse(Vec<String>),
}

fn refuse(tokens: &[&str]) -> Want {
    Want::Refuse(tokens.iter().map(|t| t.to_string()).collect())
}

struct Row {
    name: &'static str,
    hook: GuardHook,
    input: String,
    moves: Option<Vec<RefMove>>,
    rule: Option<EvidenceRule>,
    evidence: Vec<OriginEvidence>,
    want: Want,
}

#[rustfmt::skip]
fn rows() -> Vec<Row> {
    let row = |name, hook, input: String, moves, rule, evidence, want| Row { name, hook, input, moves, rule, evidence, want };
    let proven = rule(&["ccjin-proven"]);
    let main_ab = format!("{A} {B} {MAIN}");
    let main_intent = || Some(vec![mv(MAIN, Some(A), B)]);
    let ev_create = format!("{Z} {C} {EV}");
    let ev_listed = || Some(vec![mv(EV, None, C)]);
    let ev_push = format!("{EV} {C} {EV} {Z}");
    vec![
        row("guard_decide refusal passes through", tx("prepared"), main_ab.clone(), None, proven.clone(),
            vec![read(Some(A), B, true, &[])], refuse(&["only Wuji moves", MAIN])),
        row("evidence creation listed", tx("prepared"), ev_create.clone(), ev_listed(), proven.clone(), vec![],
            Want::Allow),
        row("evidence creation not listed", tx("prepared"), ev_create.clone(), main_intent(), proven.clone(), vec![],
            refuse(&[EV])),
        row("evidence creation no intent", tx("prepared"), ev_create.clone(), None, proven.clone(), vec![],
            refuse(&[EV])),
        row("evidence creation listed with another new", tx("prepared"), ev_create, Some(vec![mv(EV, None, B)]),
            proven.clone(), vec![], refuse(&[EV])),
        row("evidence moved under listing intent", tx("prepared"), format!("{C} {B} {EV}"),
            Some(vec![mv(EV, Some(C), B)]), proven.clone(), vec![], refuse(&[EV])),
        row("evidence deleted under listing intent", tx("prepared"), format!("{C} {Z} {EV}"),
            Some(vec![mv(EV, Some(C), Z)]), proven.clone(), vec![], refuse(&[EV])),
        row("evidence to a symref", tx("prepared"), format!("{Z} ref:refs/heads/x {EV}"), ev_listed(),
            proven.clone(), vec![], refuse(&[EV])),
        row("origin forward with every publish name", tx("prepared"), main_ab.clone(), main_intent(),
            rule(&["ccjin-proven", "approval"]), vec![read(Some(A), B, false, &["approval", "x", "ccjin-proven"])],
            Want::Allow),
        row("origin forward missing one name", tx("prepared"), main_ab.clone(), main_intent(),
            rule(&["approval", "ccjin-proven"]), vec![read(Some(A), B, false, &["approval"])],
            refuse(&[MAIN, B, "ccjin-proven"])),
        row("origin forward no rule", tx("prepared"), main_ab.clone(), main_intent(), None,
            vec![read(Some(A), B, false, &["ccjin-proven"])], refuse(&[MAIN, B, "no evidence rule"])),
        row("origin backward", tx("prepared"), main_ab.clone(), main_intent(), proven.clone(),
            vec![read(Some(A), B, true, &[])], Want::Allow),
        row("origin backward no rule", tx("prepared"), main_ab.clone(), main_intent(), None,
            vec![read(Some(A), B, true, &[])], Want::Allow),
        row("origin no entry for this old", tx("prepared"), main_ab.clone(), main_intent(), proven.clone(),
            vec![read(Some(C), B, true, &["ccjin-proven"])], refuse(&[MAIN, B])),
        row("origin empty publish list", tx("prepared"), main_ab.clone(), main_intent(), rule(&[]),
            vec![read(Some(A), B, false, &[])], Want::Allow),
        row("origin created with evidence", tx("prepared"), format!("{Z} {B} {MAIN}"),
            Some(vec![mv(MAIN, None, B)]), proven.clone(), vec![read(None, B, false, &["ccjin-proven"])], Want::Allow),
        row("origin created, entry has an old", tx("prepared"), format!("{Z} {B} {MAIN}"),
            Some(vec![mv(MAIN, None, B)]), proven.clone(), vec![read(Some(A), B, true, &["ccjin-proven"])],
            refuse(&[MAIN, B])),
        row("push evidence creation listed", push("origin", URL), ev_push.clone(), ev_listed(), proven.clone(),
            vec![], Want::Allow),
        row("push evidence creation not listed", push("origin", URL), ev_push.clone(), Some(vec![]),
            proven.clone(), vec![], refuse(&[EV])),
        row("push origin forward missing evidence", push("origin", URL), format!("{MAIN} {B} {MAIN} {A}"),
            main_intent(), proven.clone(), vec![read(Some(A), B, false, &[])], refuse(&[MAIN, B, "ccjin-proven"])),
        row("push to another remote", push("fork", "git@example.com:me/app.git"),
            format!("{EV} {B} {EV} {C}\n{MAIN} {B} {MAIN} {A}"), None, None, vec![], Want::Allow),
        row("state committed", tx("committed"), format!("{C} {B} {EV}\n{main_ab}"), None, None, vec![],
            Want::Allow),
    ]
}

#[test]
fn guard_decide_with_evidence_cases() {
    let refs =
        LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() };
    let mut failures = Vec::new();
    for r in rows() {
        let got =
            guard_decide_with_evidence(&r.hook, &r.input, &refs, r.moves.as_deref(), r.rule.as_ref(), &r.evidence);
        let ok = match (&r.want, &got) {
            (Want::Allow, GuardVerdict::Allow) => true,
            (Want::Refuse(tokens), GuardVerdict::Refuse { why, .. }) => tokens.iter().all(|t| why.contains(t.as_str())),
            _ => false,
        };
        if !ok {
            failures.push(format!("{}: got {got:?}", r.name));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
