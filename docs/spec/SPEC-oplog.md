# SPEC oplog (Designer-Mortar, 2026-11-13)

Governed by: mission (Layout: "operation log, undo and restore, locks, change IDs, repeat-safe operation keys";
Done 3 "Nothing lost, nothing twice"), feature list §4, §5, §6 ("safe to repeat with the same operation key").
Depends on gitio only. Settled calls: S-1, S-2, S-3 in team/settled.md.

## WO-oplog-1: the log and the atomic ref move
- Store: `<git-common-dir>/mortar/oplog.jsonl`, one JSON line per record, appended with O_APPEND and fsync (S-1).
  Each append syncs the file, then its folder `<git-common-dir>/mortar/`, so a log file the append created survives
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
  label (`MORTAR_OP=<op id>`), each move with its expected old; (4) append `done` or `failed` (failed names the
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
  recover and apply (S-16).
- Reading: `history(filter by ref | key | actor)`.
- Lock takeovers (S-4): WO-oplog-3's acquire returns the previous holder; this order writes the takeover as an op
  (kind `lock-takeover`, actor = the new holder, reason naming the old pid, host and key).

## WO-oplog-2: undo and restore
- `undo(scope)`: the last `done` op touching the scope's refs, reversed as a new op (expected = its `new`). Refused
  when a ref moved since, naming the op and actor that moved it.
- `restore(op_id, refs)`: every named ref to its value as of that op, as one new op.
- Protected refs (caller supplies the list: origin's branch, proven commits) are never moved backward; refused.

## WO-oplog-3: locks
- `<git-common-dir>/mortar/locks/<name>.lock`, holding pid, host, op key, time (S-3). Exclusive create: the record
  is written to a create_new temp file in the locks dir and published with link(2), which fails if the name exists;
  the lock is never seen empty (S-8).
- Names: `join-<zone>` (one per zone), `land` (one) and `folders` (one per store: folders are made one at a time,
  SPEC-folders §WO-folders-1). Held lock: refusal says who holds it and since when.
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
- Trailers: `Mortar-Change-Id`, `Mortar-Request`, `Mortar-Zone`, written and read through gitio `trailers`.
- Same change ID kept across edits and replays: the replay copies trailers.

## Tests
- ZUT: record encode/decode, recovery decisions from (records, ref values) given as data, change-ID alphabet,
  lock-file contents and the staleness decision.
- RIT (Nagatha; S-135): kill between intent and transaction and after it, then recover; repeat with the same key
  moves once; undo refused after a foreign move.
