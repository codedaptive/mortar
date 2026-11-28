//! Joins finish_stopped_move through CLI land/back-out/publish with real Land ops, Folder moves and Git indexes.
//! A blocked finish stops BEFORE the verb's own call; clearing preserves the index, not HEAD.
//! A repeat of land refuses a folder holding a staged edit to a path the move changes or an unmerged index, as
//! land's own folder move does.
use super::fixture::Landing;
use crate::{json::Report, support::{raw, write}};
use gitio::{Oid, RunOpts};

#[test]
fn refused_pre_act_finish_stops_land_before_its_own_move_then_clear_and_repeat_finishes() { refused_pre_act_finish_then_clear_and_repeat_finishes("land"); }

#[test]
fn refused_pre_act_finish_stops_back_out_before_its_own_move_then_clear_and_repeat_finishes() { refused_pre_act_finish_then_clear_and_repeat_finishes("back-out"); }

#[test]
fn refused_pre_act_finish_stops_publish_before_its_own_push_then_clear_and_repeat_finishes_and_pushes() { refused_pre_act_finish_then_clear_and_repeat_finishes("publish"); }

fn refused_pre_act_finish_then_clear_and_repeat_finishes(verb: &str) {
    let s = Landing::new(true);
    let (old, tip) = if verb == "land" {
        s.land(); s.kit_back_out(); (s.squash.commit.clone(), s.f.base.clone())
    } else { s.kit_land(); (s.f.base.clone(), s.squash.commit.clone()) };
    s.obstruct(); let before = s.observe();
    let r = s.run(verb, word(&s, verb), 3, "folder-not-moved");
    assert_eq!(s.observe(), before, "{verb} must not move integration, publish, consume state, log or touch the folder");
    assert_eq!(r.strings("lines")[0], format!("{verb} stopped before its land call and moved nothing: integration is at {tip}, where an earlier run moved it, and its folder is still at {old}"));
    refusal(&s, &r, &old, &tip, &repeat_next(&s, verb));
    let index = s.index(); s.clear_to_index(); assert_eq!(s.index(), index);
    let r = s.run(verb, word(&s, verb), 0, if verb == "land" { "landed" } else if verb == "back-out" { "backed-out" } else { "published" });
    s.assert_finished(&r, &old, &tip);
    let final_tip = if verb == "back-out" { &s.f.base } else { &s.squash.commit };
    s.assert_clean_at(final_tip, if verb == "back-out" { b"base\n" } else { b"zone work\n" });
    if verb == "publish" {
        assert_eq!(raw(&gitio::Git { repo: s.bare.clone(), ..s.f.git.clone() }, &["rev-parse", "refs/heads/main"]), format!("{}\n", s.squash.commit).as_bytes());
    }
}

#[test]
fn refused_own_folder_move_of_land_is_finished_on_the_plain_repeat() { refused_own_folder_move_is_finished_on_the_plain_repeat("land"); }

#[test]
fn refused_own_folder_move_of_back_out_is_finished_on_the_plain_repeat() { refused_own_folder_move_is_finished_on_the_plain_repeat("back-out"); }

#[test]
fn refused_own_folder_move_of_origin_moved_publish_is_finished_on_the_plain_repeat() { refused_own_folder_move_is_finished_on_the_plain_repeat("publish"); }

fn refused_own_folder_move_is_finished_on_the_plain_repeat(verb: &str) {
    let s = Landing::new(true);
    let (old, tip) = if verb == "land" { (s.f.base.clone(), s.squash.commit.clone()) }
    else {
        s.land();
        let tip = if verb == "publish" { s.remote_move() } else { s.f.base.clone() };
        (s.squash.commit.clone(), tip)
    };
    s.obstruct(); let index = s.index(); let bytes = s.bytes();
    let r = s.run(verb, word(&s, verb), 3, "folder-not-moved");
    assert_eq!(s.tip(), tip); assert_eq!(s.index(), index); assert_eq!(s.bytes(), bytes);
    assert!(!r.lines().contains("stopped before its land call"));
    refusal(&s, &r, &old, &tip, &if verb == "land" { back_out_next(&s) } else { repeat_next(&s, verb) });
    s.clear_to_index(); assert_eq!(s.index(), index);
    let r = s.run(verb, word(&s, verb), 0, repeat_outcome(verb));
    s.assert_finished(&r, &old, &tip);
    s.assert_clean_at(&tip, if verb == "land" { b"zone work\n" } else if verb == "back-out" { b"base\n" } else { b"remote work\n" });
    let before = s.observe(); s.run(verb, word(&s, verb), 0, repeat_outcome(verb)); assert_eq!(s.observe(), before);
}

#[test]
fn refused_land_then_peer_append_back_out_and_reland_batch() {
    let s = Landing::new(true); s.obstruct();
    let r = s.run("land", word(&s, "land"), 3, "folder-not-moved");
    refusal(&s, &r, &s.f.base, &s.squash.commit, &back_out_next(&s));
    let peer = s.peer_squash(); s.kit_append(&peer);
    s.clear_to_index();
    let r = s.run("back-out", None, 0, "backed-out");
    assert_eq!(r.strings("backed_out"), &[s.squash.change_id.as_str(), peer.change_id.as_str()]);
    s.land();
    let r = s.run("land", Some(peer.commit.as_str()), 0, "landed");
    assert_eq!(r.strings("batch"), &[s.squash.change_id.as_str(), peer.change_id.as_str()]);
    let tip = s.tip(); assert_eq!(r.text("integration"), tip.as_str());
    s.assert_clean_at(&tip, b"zone work\n");
    assert_eq!(raw(&s.folder_git(), &["show", "HEAD:src/peer"]), b"peer work\n");
}

#[test]
fn land_repeat_refuses_staged_edit_until_folder_is_cleared() {
    let s = Landing::without_remote(true);
    write(&s.folder, "src/file", b"staged owner work\n");
    raw(&s.folder_git(), &["add", "src/file"]);
    let index = s.index();
    let bytes = s.bytes();
    let r = s.run("land", word(&s, "land"), 3, "folder-not-moved");
    assert_eq!(s.tip(), s.squash.commit);
    assert_eq!(s.index(), index);
    assert_eq!(s.bytes(), bytes);
    refusal(&s, &r, &s.f.base, &s.squash.commit, &back_out_next(&s));

    let r = s.run("land", word(&s, "land"), 3, "folder-not-moved");
    assert_eq!(r.strings("paths"), &["src/file"]);
    assert_eq!(s.index(), index);
    assert_eq!(s.bytes(), bytes);

    raw(&s.folder_git(), &["read-tree", s.f.base.as_str()]);
    s.clear_to_index();
    s.land();
    s.assert_clean_at(&s.squash.commit, b"zone work\n");
}

#[test]
fn land_repeat_refuses_an_unmerged_folder_index() {
    let s = Landing::without_remote(true);
    s.land();
    let other = s.f.commit(&s.f.base, &[("src/file", b"other conflict\n")], "conflicting index\n");
    raw(&s.folder_git(), &["read-tree", "-m", s.f.base.as_str(), s.squash.commit.as_str(), other.as_str()]);
    assert!(!raw(&s.folder_git(), &["ls-files", "-u"]).is_empty());
    let before = s.observe();
    s.run("land", word(&s, "land"), 3, "folder-not-moved");
    assert_eq!(s.observe(), before);
}

#[test]
fn stopped_back_out_finishes_even_when_the_kit_repeat_answers_nothing() { stopped_move_finishes_even_when_the_kit_repeat_answers_nothing("back-out"); }

#[test]
fn stopped_origin_moved_publish_finishes_even_when_the_kit_repeat_answers_nothing() { stopped_move_finishes_even_when_the_kit_repeat_answers_nothing("publish"); }

fn stopped_move_finishes_even_when_the_kit_repeat_answers_nothing(verb: &str) {
    let s = Landing::new(true); s.land();
    let old = s.squash.commit.clone();
    let tip = if verb == "back-out" { s.kit_back_out(); s.f.base.clone() }
    else {
        let tip = s.remote_move();
        assert_eq!(s.locked(|| land::publish(&s.f.git, &s.refs, "land-flow-setup").unwrap()), land::PublishAnswer::OriginMoved { found: tip.clone() });
        tip
    };
    assert_eq!(s.bytes(), b"zone work\n");
    let records = s.f.records();
    let r = s.run(verb, None, 0, repeat_outcome(verb)); s.assert_finished(&r, &old, &tip);
    s.assert_clean_at(&tip, if verb == "back-out" { b"base\n" } else { b"remote work\n" });
    assert_eq!(s.f.records(), records, "catch-up logs no second integration move");
}

#[test]
fn a_staged_index_is_not_a_stall_and_is_left_byte_for_byte_while_publish_goes_on() { index_is_not_a_stall_and_is_left_byte_for_byte(false); }

#[test]
fn an_unmerged_index_is_not_a_stall_and_is_left_byte_for_byte_while_publish_goes_on() { index_is_not_a_stall_and_is_left_byte_for_byte(true); }

fn index_is_not_a_stall_and_is_left_byte_for_byte(unmerged: bool) {
    let s = Landing::new(true); s.land(); s.kit_back_out();
    if unmerged {
        let other = s.f.commit(&s.f.base, &[("src/file", b"other conflict\n")], "conflicting index\n");
        raw(&s.folder_git(), &["read-tree", "-m", s.f.base.as_str(), s.squash.commit.as_str(), other.as_str()]);
        assert!(!raw(&s.folder_git(), &["ls-files", "-u"]).is_empty());
    } else {
        write(&s.folder, "src/file", b"staged owner work\n"); raw(&s.folder_git(), &["add", "src/file"]);
    }
    let before = s.observe();
    let r = s.run("publish", None, 0, "nothing-to-publish");
    assert!(!r.lines().contains("first finished a stopped move")); assert_eq!(s.observe(), before);
}

#[test]
fn land_with_a_staged_non_stall_index_goes_on_to_land_the_peer() {
    let s = Landing::new(true); let peer = s.peer_squash(); s.kit_land();
    write(&s.folder, "sub/keep", b"staged owner work\n"); raw(&s.folder_git(), &["add", "sub/keep"]);
    let r = s.run("land", Some(peer.commit.as_str()), 0, "landed");
    assert_eq!(r.text("change_id"), peer.change_id.as_str());
    assert!(!r.lines().contains("first finished a stopped move"));
    assert_eq!(raw(&s.folder_git(), &["show", ":sub/keep"]), b"staged owner work\n");
}

#[test]
fn no_integration_folder_or_no_done_integration_op_means_no_catch_up() {
    let s = Landing::new(false); s.kit_land();
    let r = s.land(); assert!(r.is_null("folder")); assert!(!r.lines().contains("first finished"));
    let s = Landing::new(true);
    raw(&s.f.git, &["update-ref", "refs/heads/integration", s.squash.commit.as_str()]);
    // The index is at base and branch elsewhere, but no Done op moved integration: do not guess a stall.
    let before = s.observe(); let r = s.run("publish", None, 0, "nothing-to-publish");
    assert!(!r.lines().contains("first finished")); assert_eq!(s.observe(), before);
}

#[test]
fn setting_the_index_to_head_removes_the_stall_and_does_not_invent_a_worktree_content_heuristic() {
    let s = Landing::new(true); s.land(); s.kit_back_out(); s.obstruct();
    s.run("publish", None, 3, "folder-not-moved");
    // Deliberately NOT the prescribed clear: index at HEAD, owner's file still differs, which is left unreported.
    s.folder_git().run(&["read-tree", "HEAD"], &RunOpts::default()).unwrap();
    let before = s.observe(); let r = s.run("publish", None, 0, "nothing-to-publish");
    assert!(!r.lines().contains("first finished")); assert_eq!(s.observe(), before);
    assert_eq!(s.bytes(), b"owner's unsaved work\n");
}

fn word<'a>(s: &'a Landing, verb: &str) -> Option<&'a str> { (verb == "land").then_some(s.squash.commit.as_str()) }
fn repeat_outcome(verb: &str) -> &str { match verb { "land" => "landed", "back-out" => "nothing-to-back-out", "publish" => "nothing-to-publish", _ => unreachable!() } }
fn repeat_next(s: &Landing, verb: &str) -> String {
    format!("move each path listed out of the integration folder {}, or put it back to the folder's index copy, and leave the index as it is; then repeat the same command: mr {verb}{} --actor <name>", s.folder.display(), if verb == "land" { format!(" {}", s.squash.commit) } else { String::new() })
}
fn back_out_next(s: &Landing) -> String {
    format!("move each path listed out of the integration folder {}, or put it back to the folder's index copy, and leave the index as it is; then back out the batch: mr back-out --actor <name>; then land again each squash that stands, in landing order, this one with: mr land {} --actor <name>", s.folder.display(), s.squash.commit)
}
fn refusal(s: &Landing, r: &Report, old: &Oid, tip: &Oid, next: &str) {
    assert_eq!(r.text("folder"), s.folder.to_str().unwrap()); assert_eq!(r.text("old"), old.as_str()); assert_eq!(r.text("new"), tip.as_str());
    assert_eq!(r.strings("paths"), &["src/file"]); assert!(r.text("owner").contains(s.folder.to_str().unwrap()));
    assert!(r.strings("lines").iter().any(|line| line == "src/file"));
    assert_eq!(r.text("next"), next);
    assert!(!r.text("next").contains("git "));
}
