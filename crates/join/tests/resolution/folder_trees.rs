//! Folder trees over rounds: resolve -> persisted handoff tree -> real gitio index/file movement, no new dependency.
use super::*;
use gitio::Person;

#[test]
fn two_round_resolution_returns_every_rounds_paths_over_old_tip_then_real_folder_move_keeps_unrelated_edits() {
    let Ready { r, caller_tree, folder_tree, chain } = ready();
    let to = assert_answer(r.resolve(&caller_tree).unwrap(), &r, &folder_tree);
    assert_chain(&r, &to, &chain, true);
    assert_one_rebase(&r, &to);
    // The saved folder tree is NOT the final replay tree or the entire caller tree: it keeps the old tip's outside/one.
    assert_ne!(folder_tree, caller_tree);
    assert_ne!(folder_tree, r.f.git.commit_info(&to).unwrap().tree);
    assert_eq!(r.f.blob(&folder_tree, "outside"), b"old outside\n");
    assert_eq!(r.f.blob(&folder_tree, "one"), b"one\n");
    let log = r.log(); let refs = r.f.state().0;
    // Consume the handoff through the public gitio primitives already available to this crate's callers.
    // This proves tree semantics and real movement, not folders::move_folder's fallback orchestration.
    let moved = caller(&r.f.git, || {
        r.f.git.set_index(&r.f.repo.path, &folder_tree).map_err(JoinRunError::Git)?;
        assert_eq!(fs::read(r.f.repo.path.join("one")).unwrap(), b"unrelated local edit\n", "set_index changes no files");
        r.f.git.folder_move(&r.f.repo.path, &folder_tree, &to).map_err(JoinRunError::Git)
    }).unwrap();
    assert_eq!(moved, gitio::FolderMoveOutcome::Moved);
    assert_eq!(fs::read(r.f.repo.path.join(&r.path)).unwrap(), b"first resolution\n");
    assert_eq!(fs::read(r.f.repo.path.join("second")).unwrap(), b"final second resolution\n");
    assert_eq!(fs::read(r.f.repo.path.join("outside")).unwrap(), b"advanced zone work\n");
    assert_eq!(fs::read(r.f.repo.path.join("one")).unwrap(), b"unrelated local edit\n");
    assert_eq!(fs::read(r.f.repo.path.join("local-only")).unwrap(), b"local work must survive\n");
    assert_eq!(r.f.run(&["write-tree"]), format!("{}\n", r.f.git.commit_info(&to).unwrap().tree).as_bytes());
    assert_eq!(r.f.run(&["diff", "--name-only"]), b"one\n");
    assert_eq!(r.f.git.rev_parse("HEAD").unwrap(), Some(to));
    assert_eq!(r.f.state().0, refs); assert_eq!(r.log(), log, "caller folder movement adds no second rebase op");
}

#[test]
fn earlier_round_path_becoming_a_folder_refuses_the_final_handoff_and_keeps_the_pause() {
    let Ready { r, .. } = ready();
    fs::remove_file(r.f.repo.path.join(&r.path)).unwrap();
    fs::create_dir(r.f.repo.path.join(&r.path)).unwrap();
    fs::write(r.f.repo.path.join(&r.path).join("child"), b"earlier path is now a folder\n").unwrap();
    let caller_tree = r.f.tree(&[("conflict/child", b"earlier path is now a folder\n"), ("second", b"final second resolution\n"),
        ("outside", b"old outside\n"), ("one", b"unrelated local edit\n"), ("two", b"two\n")]);
    let before = r.f.state(); let state = r.state_text(); let log = r.log();
    assert!(state.contains("\"files\":[\"second\"],\"all_files\":[\"conflict\",\"second\"]"));
    assert!(matches!(r.resolve(&caller_tree), Err(JoinRunError::ConflictedPathIsFolder { path }) if path == std::path::Path::new(&r.path)));
    r.f.assert_state(&before); assert_eq!(r.state_text(), state); assert_eq!(r.log(), log);
    assert_eq!(fs::read(r.f.repo.path.join(&r.path).join("child")).unwrap(), b"earlier path is now a folder\n");
    // The implementation may already have written an unreferenced resolved commit before building the handoff.
    // The contract here is refusal without a ref move or loss of the paused state, not zero object writes.
}

#[test]
fn killed_after_the_final_two_round_op_repeats_the_same_folder_tree_from_durable_state() {
    let Ready { r, caller_tree, folder_tree, chain } = ready();
    super::crashes::kill_at_boundary(&r, &caller_tree, "after");
    let to = r.f.git.read_ref(REQUEST_REF).unwrap().unwrap();
    // resolution/crashes.rs's resolve_crash_worker sets its own committer through Git.env, so the tip it writes does not carry git's identity.
    assert_chain(&r, &to, &chain, false);
    let state = r.state_text();
    assert!(state.contains(&format!("\"rebased_to\":\"{to}\",\"folder_tree\":\"{folder_tree}\"")));
    assert!(state.contains("\"all_files\":[\"conflict\",\"second\"]"));
    // A recomputation from the new caller input would either fail or produce a different tree.
    fs::write(r.f.repo.path.join(&r.path), b"<<<<<<< later edit must not be reread\n").unwrap();
    let invalid_tree = Oid::parse(&"f".repeat(40)).unwrap();
    assert_eq!(assert_answer(r.resolve(&invalid_tree).unwrap(), &r, &folder_tree), to);
    assert_one_rebase(&r, &to);
    assert_eq!(fs::read(r.f.repo.path.join(&r.path)).unwrap(), b"<<<<<<< later edit must not be reread\n");
    assert!(matches!(r.resolve(&invalid_tree), Err(JoinRunError::NothingToResolve { .. })),
        "once the state is removed, resolve does not recover the folder tree from the op");
}

struct Ready { r: Paused, caller_tree: Oid, folder_tree: Oid, chain: Vec<Expected> }
/// One commit resolve must write: its tree, message and author. Its committer is git's own identity and clock:
/// assert_chain checks that identity through git_committer and leaves the clock unchecked, so the chain is checked
/// by these fields and that identity rather than by a hand-built commit id.
struct Expected { tree: Oid, message: &'static str, author: Person }
fn ready() -> Ready {
    let r = Paused::new("conflict"); r.first();
    fs::write(r.f.repo.path.join(&r.path), b"first resolution\n").unwrap();
    let first_caller = r.f.tree(&[(&r.path, b"first resolution\n"), ("outside", b"old outside\n"), ("second", b"request second\n"), ("one", b"one\n"), ("two", b"two\n")]);
    let answer = r.resolve(&first_caller).unwrap();
    assert!(matches!(answer, JoinAnswer::Conflicted { commit, files, .. } if commit == r.extras[1] && files == vec![PathBuf::from("second")]));
    assert!(r.state_text().contains("\"files\":[\"second\"],\"all_files\":[\"conflict\",\"second\"]"));
    let answer = r.resolve(&first_caller).unwrap();
    assert!(matches!(answer, JoinAnswer::FilesWritten { files, .. } if files == vec![PathBuf::from("second")]));
    fs::write(r.f.repo.path.join("second"), b"final second resolution\n").unwrap();
    fs::write(r.f.repo.path.join("one"), b"unrelated local edit\n").unwrap();
    let caller_tree = r.f.tree(&[(&r.path, b"first resolution\n"), ("outside", b"old outside\n"), ("second", b"final second resolution\n"), ("one", b"unrelated local edit\n"), ("two", b"two\n")]);
    // Literal, independent tree oracle: old request tip except BOTH resolved paths, not just current second.
    let folder_tree = r.f.tree(&[(&r.path, b"first resolution\n"), ("outside", b"old outside\n"), ("second", b"final second resolution\n"), ("one", b"one\n"), ("two", b"two\n")]);
    // The replayed chain, oldest first, on the zone tip: the resolved commit, then one, then the final resolution.
    let chain = vec![
        Expected { tree: r.f.tree(&[(&r.path, b"first resolution\n"), ("outside", b"advanced zone work\n"), ("second", b"zone second\n")]),
            message: "conflicted message\n", author: author("Zoë", "1700000100 -0530") },
        Expected { tree: r.f.tree(&[(&r.path, b"first resolution\n"), ("outside", b"advanced zone work\n"), ("second", b"zone second\n"), ("one", b"one\n")]),
            message: "one message\n", author: author("One", "1700000200 +0000") },
        Expected { tree: r.f.tree(&[(&r.path, b"first resolution\n"), ("outside", b"advanced zone work\n"), ("second", b"final second resolution\n"), ("one", b"one\n"), ("two", b"two\n")]),
            message: "two message\n", author: author("Two", "1700000300 +0000") },
    ];
    Ready { r, caller_tree, folder_tree, chain }
}
/// Walks `tip` back through first parents: each commit matches `chain` (oldest first), has one parent and carries
/// git's own committer identity (resolve leaves the committer to git; its date is git's clock, unchecked),
/// ending at the zone tip. `check_tip_committer` false leaves the tip commit's committer unchecked.
fn assert_chain(r: &Paused, tip: &Oid, chain: &[Expected], check_tip_committer: bool) {
    let committer = format!("{}\n", crate::common::git_committer(&r.f.repo.path));
    let mut id = tip.clone();
    for expected in chain.iter().rev() {
        let info = r.f.git.commit_info(&id).unwrap();
        assert_eq!((&info.tree, info.message.as_str(), &info.author), (&expected.tree, expected.message, &expected.author), "{id}");
        if check_tip_committer || &id != tip {
            assert_eq!(r.f.run(&["log", "-1", "--format=%cn <%ce>", id.as_str()]), committer.as_bytes(), "{id}");
        }
        let [parent] = info.parents.as_slice() else { panic!("{id} must have one parent: {:?}", info.parents) };
        id = parent.clone();
    }
    assert_eq!(id, r.zone);
}
/// Checks the Rebased answer's request ref, old tip and folder tree, and returns its new tip.
fn assert_answer(answer: JoinAnswer, r: &Paused, folder_tree: &Oid) -> Oid {
    let JoinAnswer::Rebased { request_ref, from, to, folder_tree: actual_tree } = answer else { panic!("expected Rebased") };
    assert_eq!(request_ref, REQUEST_REF); assert_eq!(from, r.tip);
    assert_eq!(actual_tree, Some(folder_tree.clone()));
    to
}
