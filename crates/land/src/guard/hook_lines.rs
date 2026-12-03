//! hook_lines: the readable lines of one hook run that the guard checks. No sibling unit test:
//! guard_decide_with_evidence_tests covers it through guard_decide_with_evidence, and tests/guard_zit/evidence.rs
//! through read_guard_evidence.

use gitio::Oid;

use super::guarded_push::guarded_push;
use super::hook_line::HookLine;
use super::hook_value::HookValue;
use super::read_line::read_line;
use super::read_value::read_value;
use super::GuardHook;
use crate::LandRefs;

/// The lines guard_decide reads, in order: a reference-transaction's in state `prepared`
/// (`<old> SP <new> SP <refname>`), and a pre-push's when it is to the guarded remote `refs.remote`
/// (`<local ref> SP <local oid> SP <remote ref> SP <remote oid>`). A line that cannot be read is skipped, since
/// guard_decide refuses it; every other hook run gives none.
pub(crate) fn hook_lines<'a>(hook: &GuardHook, input: &'a str, refs: &LandRefs) -> Vec<HookLine<'a>> {
    let lines = input.split('\n').filter(|line| !line.is_empty());
    match hook {
        GuardHook::ReferenceTransaction { state } if state == "prepared" => {
            lines.filter_map(transaction_line).collect()
        }
        GuardHook::PrePush { remote, url, push_urls }
            if guarded_push(remote, url, push_urls.as_deref(), &refs.remote) == Some(true) =>
        {
            lines.filter_map(push_line).collect()
        }
        _ => Vec::new(),
    }
}

fn transaction_line(line: &str) -> Option<HookLine<'_>> {
    let [old, new, refname] = read_line(line)?;
    Some(HookLine { refname, old: read_value(old)?, new: read_value(new)? })
}

/// The remote ref moves from the remote oid to the local oid.
fn push_line(line: &str) -> Option<HookLine<'_>> {
    let [_, local_oid, remote_ref, remote_oid] = read_line(line)?;
    let new = HookValue::Oid(Oid::parse(local_oid).ok()?);
    Some(HookLine { refname: remote_ref, old: HookValue::Oid(Oid::parse(remote_oid).ok()?), new })
}
