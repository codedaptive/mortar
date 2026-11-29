# WO-land-8: in-flight work backed up to the remote

## backup(git, refs, actor) -> Backup {pushed, unchanged}
- Pushes every `refs/heads/zone/*`, `refs/heads/req/*`, `refs/mortar/snap/*` and `refs/mortar/squash/*` to
  `refs/mortar-backup/<host>/<same path>` on the remote, forced (the backup mirrors; it is nobody's history).
  A ref gone locally is deleted from the backup. Refs already equal are not pushed.
- Never touches the remote's origin or integration branch; the guard's pre-push allows the backup namespace.

## restore_backup(git, refs, host, actor) -> Vec<ref>
(actor: the op's actor; its one op goes through oplog apply, which requires one; #1384)
- Fetches `refs/mortar-backup/<host>/*` and lists what is there against what is here. It creates only refs that
  are absent locally (one op); a ref that exists and differs is listed, not moved.

## Tests
ZUT: the push/delete/skip plan from two ref lists. RIT (Nagatha; S-135): backup then a fresh store restores every ref;
a second backup pushes nothing.
