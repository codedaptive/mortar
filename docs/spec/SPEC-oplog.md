# SPEC oplog (Designer-Mortar, 2026-11-13)

Governed by: mission (Layout: "operation log, undo and restore, locks, change IDs, repeat-safe operation keys";
Done 3 "Nothing lost, nothing twice"), feature list §4, §5, §6 ("safe to repeat with the same operation key").
Depends on gitio only. Settled calls: S-1, S-2, S-3 in team/settled.md.

## WO-oplog-1: the log and the atomic ref move
- Store: `<git-common-dir>/wuji/oplog.jsonl`, one JSON line per record, appended with O_APPEND and fsync (S-1).
  Each append syncs the file, then its folder `<git-common-dir>/wuji/`, so a log file the append created survives
  a crash. On Windows only the file is synced: std's open of a folder is refused there (Access denied), and NTFS
  journals a folder's entries itself (SPEC-platforms, ADR 0025).
- Record: `{op_id, key, kind, actor, reason, at, phase, moves:[{ref, old, new}], values?, result?}`; phase is
  `intent` | `done` | `failed`. `actor` comes from the caller (who asked), `reason` a sentence.
- `values` (S-89, WO-oplog-12): Op carries `values: Vec<(String, String)>`, name/value pairs the caller sets,
  written in the intent record, kept in the done record and readable back from the op. The JSON key is omitted
  when empty, so older logs stay byte-identical and older records read as empty. oplog gives the names no meaning.
- `apply_protected_with_values` (M9 G10, Orc #5067; fix-forward): apply_protected's refusal of a protected ref's
  move that is not a fast-forward (Protected, nothing written), with values recorded as apply_with_values records
  them. join's join-zone-request op uses it (SPEC-join WO-join-7).
- `apply(op)`: (1) if a `done` record with this key exists, return its result and move nothing (repeat-safe);
  (2) append `intent` with every planned move; (3) one gitio `update_refs_labelled` transaction carrying the op
  label (`WUJI_OP=<op id>`), each move with its expected old; (4) append `done` or `failed` (failed names the
  ref not at its expected value and its actual value).
- `recover()`, run at the start of every command: for each `intent` with no closing record, read the refs: all at
  `new` -> append `done`; no ref whose move changes something at `new` -> append `failed` as
  `{outcome: not-moved, refs: [{ref, actual}]}` (the transaction is all-or-nothing, so nothing moved; the caller's
  repeat redoes it once). A no-op move (old == new, or deleting an absent ref) proves nothing and is not counted.
  Some changing moves at `new` and some not means a foreign move: refuse
  and report it (S-13). Before the intent, apply refuses a ref name that
  fails `check-ref-format` or is not under `refs/` (`heads/main` passes the check, and update-ref would write it
  to `.git/heads/main`, where read_ref cannot see it); refs are read by full name (S-14).
- Remote intents (S-103 as amended; WO-oplog-13): a separate entry point opens an intent for a move on a remote
  (op, remote name): the intent record is marked with the remote and written with no local transaction. Op,
  RefMove and apply are unchanged. recover leaves a remote intent open: not read, not closed, not foreign.
  `close_intent(op_id, Done | Failed{refs})` lets the caller who read the remote close it, once.
- Each record is one write(); a torn last line (a kill mid-write) is skipped and listed by recover; any other
  unreadable line is refused (S-15).
- The log takes no lock of its own: the command layer holds `join-<zone>` or `land` (WO-oplog-3) around
  recover and apply (S-16). The rename's refs step holds `rename` and settles only its own kind's intents (below).
- Reading: `history(filter by ref | key | actor)`.
- Lock takeovers (S-4): WO-oplog-3's acquire returns the previous holder; this order writes the takeover as an op
  (kind `lock-takeover`, actor = the new holder, reason naming the old pid, host and key).

## WO-oplog-2: undo and restore
- `undo(scope)`: the last `done` op touching the scope's refs, reversed as a new op (expected = its `new`). Refused
  when a ref moved since, naming the op and actor that moved it.
- `restore(op_id, refs)`: every named ref to its value as of that op, as one new op.
- Protected refs (caller supplies the list: origin's branch, proven commits) are never moved backward; refused.
- Evidence records (`refs/wuji/evidence/...`, SPEC-land 10) are written once and never moved, so undo and restore
  never move one (ADR 0038). An op whose undo, or a restore whose refs, would create, move or delete such a ref is
  refused before anything moves, naming the ref: `<ref> is an evidence record, which is never moved` (cli exit 3).
  This holds whatever the op's kind, so an `evidence-record` or `evidence-fetched` op is never undone. A record is
  created only by those two ops (SPEC-land 10), never by undo or restore (ADR 0043).

## WO-oplog-3: locks
- `<git-common-dir>/wuji/locks/<name>.lock`, holding pid, host, op key, time (S-3). Exclusive create: the record
  is written to a create_new temp file in the locks dir and published with link(2), which fails if the name exists;
  the lock is never seen empty (S-8).
- Names: `join-<zone>` (one per zone), `land` (one), `rename` (one; the rename's move, below) and `folders` (one per
  store: folders are made one at a time, SPEC-folders §WO-folders-1). Held lock: refusal says who holds it and since
  when.
- Stale (same host, pid not alive): taken over. acquire returns the previous holder; WO-oplog-1 logs it (S-4).
- Whether a pid is alive is asked of the system, leaning to alive, so a lock is never taken over on doubt. On Unix
  the probe is `kill -0 <pid>`: alive unless it fails saying there is no such process. Windows has no `kill`, so
  there it is `tasklist /FI "PID eq <pid>" /FO CSV /NH`: dead only when tasklist exits 0 and no row's PID field is
  that pid. The PID field is read, never tasklist's message, which Windows translates. A probe that cannot run, or
  that fails, answers alive (SPEC-platforms, ADR 0024).
- Takeovers are serialized by a `<lock>.takeover` guard, made the same way (create_new temp + link(2), S-8). A guard
  present refuses with TakeoverInProgress naming its holder only when that holder is live or on another host, or
  when a crash-left reap guard stands (WO-oplog-5); a dead holder's guard on this host is removed there (S-6, S-30).

## WO-oplog-5: stale takeover guard (after WO-oplog-1; S-6)
- A `.takeover` guard whose holder is a dead pid on this host is removed; a live or other-host holder still
  refuses as in WO-oplog-3.
- One taker removes a given dead guard: it first makes a reap guard `<lock>.takeover.reap-<pid>-<since>` (exclusive
  create, S-8), named for the dead guard's pid and time. A reap guard left by a crash refuses like S-6's.
- acquire returns every guard it removed in that call, in order, on success (AcquiredLock) and on each refusal
  (`removed_guards` on the LockError); the caller logs each removal as an op, as S-4 (S-30).

## WO-oplog-4: change IDs and trailers
- Change ID: 128 random bits, written as 32 chars of `k`..`z` (jj's alphabet, cannot be mistaken for a hex hash) (S-2).
  The bits come from the system's random source through the `getrandom` crate, the same call on every platform
  (ADR 0025). When the system gives none, the answer is Random, naming the cause.
- Trailers: `Wuji-Change-Id`, `Wuji-Request`, `Wuji-Zone` and `Wuji-Squash-Of`, written and read through gitio
  `trailers`.
- Same change ID kept across edits and replays: the replay copies trailers.
- A commit made before the rename carries `Mortar-Change-Id`, `Mortar-Request`, `Mortar-Zone` or `Mortar-Squash-Of`.
  Every reader takes each as the old spelling of its `Wuji-` trailer; a message carrying both spellings of one trailer
  is read by its `Wuji-` one. A trailer Wuji adds to a message is always a `Wuji-` one. A replay copies a message as
  it is (SPEC-join WO-join-1), so a commit replayed from one made before the rename keeps its `Mortar-` trailers, and
  the readers take them as above (ADR 0027).

## The rename's move (PLAN-finish-wuji step 4, ADR 0027)
A repository Wuji used before the rename holds its state under the old names. The verbs move that state to the new
names in three steps, so it works under `ccwuji` with no step by hand.
- **When, and in what order.** Every verb that reads the store (all but help, `--version`, install, uninstall and
  guard-hook) runs the three steps before the verb, in this order: the folder, the hooks, the refs. Each step has its
  own trigger, looked at on every such verb whatever the others found, so a kill after any step leaves nothing
  stranded: the next verb finishes the rest. A step whose trigger finds nothing does nothing.
- **Hooks before refs.** Every ref transaction runs the store's `reference-transaction` hook. Until it is rewritten,
  Wuji's old hook runs `mortar`, which is no longer on PATH once the old binary is gone; it fails, and git aborts the
  transaction. So the hooks are rewritten before any ref moves.
- **1. The folder** (oplog). Trigger: `<git-common-dir>/mortar/` is there and `<git-common-dir>/wuji/` is not. It is
  renamed to `<git-common-dir>/wuji/` in one rename, which is atomic on one filesystem; the op log, locks, config,
  guard.json and every other file in it move with it. Of two runs that race, the one whose rename fails because the
  folder already moved goes on as if it had moved it. Both folders there: exit 3 naming both, nothing changed; next:
  keep the one in use and move the other out of the store by hand. Second trigger, looked at whatever the folders say:
  in the git dir of the store and of every worktree under `<git-common-dir>/worktrees/`, a `mortar-folder.json` (the
  folder record), `mortar-join.json` or `mortar-commit-files-pending` with no new-named file beside it is renamed to
  `wuji-folder.json`, `wuji-join.json` or `wuji-commit-files-pending`; with both there, the old one is left and named
  in the verb's report.
- **2. The hooks** (land, SPEC-land 06). Trigger: a hook in the store's hooks folder whose text is exactly what Wuji
  wrote before the rename (`#!/bin/sh` and `exec mortar guard-hook <name>`). It is rewritten to the new script; any
  other hook is left as it is. `ccwuji guard install` also counts the old script as Wuji's own, so a repeat install
  replaces it.
- **3. The refs** (oplog). Trigger: any ref under `refs/mortar/` or `refs/mortar-backup/`. Under the lock `rename`,
  each is moved to the same name under `refs/wuji/` and `refs/wuji-backup/`, as one op (WO-oplog-1): each new ref
  created at the old one's value and each old ref deleted, expected olds given, in one transaction. The op's kind
  is `rename-refs`; only this step writes that kind, and only under `rename`. A kill part way is recovered under
  the same lock: after taking `rename` and before listing the old refs, the step settles each open intent of kind
  `rename-refs` as recover settles any intent (WO-oplog-1), and only those. Every other open intent belongs to the
  holder of its own lock (`join-<zone>`, `land`) and is left for that holder's recover, since its op may still be
  running. A repeat then moves nothing twice. An open `rename-refs` intent that recover cannot settle (some of its
  changing refs at `new` and some not: Mixed) stops the verb, refused (exit 3), since a repeat meets it again: the
  line names the op as open with its refs neither all moved nor all unmoved; next: ask the operator to settle op
  `<op id>` on `<its first ref>` (`ccwuji log --ref <that ref>` shows who moved it). Every other error of the step
  is a failure (exit 5), whose next is to repeat the same command. The op's actor is always `ccwuji`: the tool moves
  these refs and no caller asked, the step runs before the verb's folder and config are read, and a read-only verb
  that runs it has no actor of its own. So an agent's `ccwuji undo` never picks this op.
- **Who runs what.** oplog gives the folder step and the refs step as two functions; land gives the hook rewrite,
  since the guard's script is land's and oplog sits below land; cli runs the three in the order above.
- **What is not moved.** Trailers on commits already made (history is not rewritten; WO-oplog-4 reads them), a
  user's `merge=mortar-regenerate` attribute (SPEC-join reads it as `wuji-regenerate`) and an install from before
  the rename (SPEC-cli 07).
- **Tests.** ZUT: each step's trigger (old folder, new folder, both, neither; old files beside new; an old hook, a
  changed one; old refs left) as data. ZIT (oplog zone): the folder and refs steps on a store and refs laid out as
  `mr` 0.3.0 left them; a kill part way through the refs op, then a repeat, which closes the killed intent before
  its own op; a killed `rename-refs` intent beside another kind's open intent, the second left open; two runs at
  once. ZIT (land zone): the
  hook rewrite, a user's hook left alone. ZIT (cli zone): the three in order; a kill after the folder step, then a
  repeat with no `mortar` on PATH, which rewrites the hooks and then moves the refs. RIT (Nagatha): a repository made
  by `mr` 0.3.0 (its layout built by the test, or the 0.3.0 binary when the test can build it) joins, lands and
  publishes under `ccwuji` with no step by hand, and the guard still refuses a direct move of integration.

## Tests
- ZUT: record encode/decode, recovery decisions from (records, ref values) given as data, change-ID alphabet,
  lock-file contents and the staleness decision.
- RIT (Nagatha; S-135): kill between intent and transaction and after it, then recover; repeat with the same key
  moves once; undo refused after a foreign move.
- ZIT (oplog): undo of an op that created a ref under `refs/wuji/evidence/`, a restore naming such a ref, and an
  undo or restore that would create one, are each refused with the ref named and nothing moved.
