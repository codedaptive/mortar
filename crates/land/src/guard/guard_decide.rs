//! guard_decide: whether a git hook may let a move of origin or integration through.

use gitio::Oid;
use oplog::RefMove;

use super::guard_owner::GUARD_OWNER;
use super::guarded_push::guarded_push;
use super::hook_value::HookValue;
use super::intended::intended;
use super::is_zero::is_zero;
use super::read_line::read_line;
use super::read_value::read_value;
use super::{GuardHook, GuardVerdict};
use crate::LandRefs;

const NEXT: &str = "bring your work in with `ccwuji join`, or ask for a landing";

/// Decides one hook run from its stdin `input`. `op_moves` is the moves of the open intent MORTAR_OP names, None
/// when MORTAR_OP is unset or names no open intent: the env var alone never allows anything, since anyone can set
/// it. A reference-transaction line on `refs/heads/<origin_branch>` or `refs/heads/<integration_branch>`
/// whose old and new are the same non-zero oid moves nothing and is allowed, as a checkout of the branch writes it;
/// a line that changes them is allowed only when the intent lists that ref with the same old and new. A
/// symbolic value (`ref:<target>`, as git 2.46+ writes it) as old or new is refused on those two refs whatever the
/// intent lists, since an intent's moves hold oids only, and allowed on any other ref. Every other readable line is
/// allowed, and a line the guard cannot read is refused. The first line refused decides.
///
/// A pre-push is read only when it is to the guarded remote `refs.remote`: its first argument is that name,
/// or its URL is exactly one of the push URLs the caller read for it (text compared as is: no folding of case,
/// trailing slash, `.git` or ssh against https, since the guard stops accidental moves and is no defence against
/// someone working round it). A push by that name is decided without the URLs. A push under another name when the
/// caller could not read those URLs (`push_urls` None) is refused whole, unread: the guard cannot tell where it
/// goes, so it fails closed, as it does on input it cannot read.
///
/// It does not check evidence; guard_decide_with_evidence does, after it. It is
/// removed when cli switches to the checked entry (WO-land-10 follow-up).
pub fn guard_decide(hook: &GuardHook, input: &str, refs: &LandRefs, op_moves: Option<&[RefMove]>) -> GuardVerdict {
    let guarded = [format!("refs/heads/{}", refs.origin_branch), format!("refs/heads/{}", refs.integration_branch)];
    let moves = op_moves.unwrap_or_default();
    let lines = || input.split('\n').filter(|line| !line.is_empty());
    let push_lines = || lines().find_map(|line| push_refusal(line, &refs.remote, &guarded, moves));
    let why = match hook {
        // prepared is the state in which every ref is locked and git still aborts on a non-zero exit, so one check
        // there covers each transaction; the other states are let through unread.
        GuardHook::ReferenceTransaction { state } if state == "prepared" => {
            lines().find_map(|line| transaction_refusal(line, &guarded, moves))
        }
        GuardHook::PrePush { remote, url, push_urls } => {
            match guarded_push(remote, url, push_urls.as_deref(), &refs.remote) {
                Some(true) => push_lines(),
                Some(false) => None,
                None => Some(format!(
                    "cannot read {0}'s push URLs, so the guard cannot tell whether the push to {url} is to {0}",
                    refs.remote
                )),
            }
        }
        _ => None,
    };
    match why {
        None => GuardVerdict::Allow,
        Some(why) => GuardVerdict::Refuse { why, owner: GUARD_OWNER.to_string(), next: NEXT.to_string() },
    }
}

/// A reference-transaction line, `<old> SP <new> SP <refname>`, each of old and new an oid or a symbolic value: the
/// refusal's why, or None when it may pass.
fn transaction_refusal(line: &str, guarded: &[String], moves: &[RefMove]) -> Option<String> {
    let Some([old, new, refname]) = read_line(line) else {
        return Some(unreadable("reference-transaction", line));
    };
    let (Some(old), Some(new)) = (read_value(old), read_value(new)) else {
        return Some(unreadable("reference-transaction", line));
    };
    if !guarded.iter().any(|g| g == refname) {
        return None;
    }
    let refused = Some(format!("only Wuji moves {refname}"));
    let (HookValue::Oid(old), HookValue::Oid(new)) = (old, new) else {
        return refused;
    };
    if (old == new && !is_zero(&old)) || intended(moves, refname, old, new) {
        return None;
    }
    refused
}

/// A pre-push line, `<local ref> SP <local oid> SP <remote ref> SP <remote oid>`; the remote ref is the one moved,
/// from the remote oid to the local oid. `(delete)` as the local ref comes with an all-zero local oid. `remote` is
/// the guarded remote's name.
fn push_refusal(line: &str, remote: &str, guarded: &[String], moves: &[RefMove]) -> Option<String> {
    let Some([_, local_oid, remote_ref, remote_oid]) = read_line(line) else {
        return Some(unreadable("pre-push", line));
    };
    let (Ok(new), Ok(old)) = (Oid::parse(local_oid), Oid::parse(remote_oid)) else {
        return Some(unreadable("pre-push", line));
    };
    if !guarded.iter().any(|g| g == remote_ref) || intended(moves, remote_ref, old, new) {
        return None;
    }
    Some(format!("only Wuji pushes {remote_ref} to {remote}"))
}

/// A line the guard cannot read is refused: it cannot tell what the line moves, so it fails closed.
fn unreadable(hook: &str, line: &str) -> String {
    format!("cannot read the {hook} hook's input line {line:?}")
}
