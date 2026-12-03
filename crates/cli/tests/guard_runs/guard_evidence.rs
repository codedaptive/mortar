//! The installed guard and evidence (SPEC-land 10 "Where it is checked", SPEC-land 06): `ccwuji evidence add` creates
//! a record through the hooks, and a plain git move or deletion of it is refused; a forward move of the origin branch
//! under an open intent is refused when the new commit lacks the rule's publish evidence, and with no rule at all.
use crate::{guard_fixture::Guard, json::check, support::write_fixture_rule};
use gitio::Oid;
use oplog::{Op, RefMove, WUJI_OP_ENV};

const MAIN: &str = "refs/heads/main";

/// `ccwuji evidence add <name> <commit>` through the guarded repository's hooks; the record's ref.
fn record(g: &Guard, name: &str, commit: &Oid) -> String {
    let words = ["--actor", "guard-validation", "--json", "evidence", "add", name, commit.as_str()];
    check(g.ccwuji(&words), "evidence", 0, "recorded").text("ref").to_string()
}

/// An open intent `op_id` moving main from the base to `new`, appended to the op log as apply_protected opens one.
fn open_intent(g: &Guard, op_id: &str, new: &Oid) {
    let op = Op {
        op_id: op_id.into(), key: op_id.into(), kind: "publish-origin".into(), actor: "guard-validation".into(),
        reason: "an origin move opened by the test".into(), at: 1_700_000_000,
        moves: vec![RefMove { refname: MAIN.into(), old: Some(g.f.base.clone()), new: new.clone() }],
    };
    oplog::append_op_record(&g.f.common, &oplog::intent_record(&op)).unwrap();
}

#[test]
fn guard_refuses_moving_or_deleting_an_evidence_record_that_evidence_add_created() {
    let g = Guard::new();
    let refname = record(&g, "approval", &g.f.base);
    let held = g.f.git.read_ref(&refname).unwrap().expect("the record's ref");
    let before = g.branches();
    let refused = format!("only Wuji creates {refname}");
    g.no_move(&before, g.output(&["update-ref", &refname, g.new.as_str(), held.as_str()]), &refused);
    g.no_move(&before, g.output(&["update-ref", "-d", &refname, held.as_str()]), &refused);
    assert_eq!(g.f.git.read_ref(&refname).unwrap(), Some(held));
}

#[test]
fn guard_refuses_an_origin_move_under_an_open_intent_without_the_publish_evidence() {
    // Rows: the rule's flags, and whether a move to a commit carrying `ccjin-proven` passes.
    let rows: [(&[&str], bool); 2] = [(&["--require-publish", "ccjin-proven"], true), (&[], false)];
    for (rule, proven_passes) in rows {
        let g = Guard::new();
        let proven = g.f.commit(&g.f.base, &[("src/file", b"proven work\n")], "proven work\n");
        record(&g, "ccjin-proven", &proven);
        write_fixture_rule(&g.f.git.repo, &g.f.init_args, rule).unwrap();
        open_intent(&g, "guard-zit-unproven", &g.new);
        open_intent(&g, "guard-zit-proven", &proven);
        let before = g.branches();
        let mut unproven = g.command(&["update-ref", MAIN, g.new.as_str(), g.f.base.as_str()]);
        g.no_move(&before, unproven.env(WUJI_OP_ENV, "guard-zit-unproven").output().unwrap(),
            &format!("cannot move to {}", g.new));
        let mut moved = g.command(&["update-ref", MAIN, proven.as_str(), g.f.base.as_str()]);
        let output = moved.env(WUJI_OP_ENV, "guard-zit-proven").output().unwrap();
        if proven_passes {
            assert!(output.status.success(), "{rule:?}: {output:?}");
            assert_eq!(g.f.git.read_ref(MAIN).unwrap(), Some(proven));
        } else {
            g.no_move(&before, output, &format!("cannot move to {proven}"));
        }
    }
}
