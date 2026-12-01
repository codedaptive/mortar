# 0025: Windows: a change ID's random bits, the op log's folder sync, free disk

- Date: 2026-12-01
- Decided by: Designer-Mortar, for Orc #7122, from the first Windows run (develop 630fdd6a, 539 failures; output in
  `target/windows-run/630fdd6a53ff/out/cargo-test.txt`). Bob was away; this sits inside PLAN-finish-wuji step 3
  ("the whole suite passes there"), and names the two dependencies the step needs.
- Spec changed:
  - SPEC-oplog WO-oplog-4: a change ID's bits come from the system's random source through `getrandom`, on every
    platform.
  - SPEC-oplog WO-oplog-1: each append syncs the log file, then its folder; on Windows the file only.
  - SPEC-folders WO-folders-1: what free disk is, `df` on Unix, GetDiskFreeSpaceExW through `windows-sys` on
    Windows.
  - SPEC-platforms "On Windows": items 7 and 8. Also its Windows run exit 2, which now names a failed setup step as
    the scripts do (`scripts/windows_result.sh:19-25`), and the SPEC-cli 07 Windows paragraph reworded (no change in
    meaning).

## Why
- **Random bits through `getrandom`, on every platform.** `crates/oplog/src/change_id/new_change_id.rs:13` reads
  `/dev/urandom`, which Windows lacks (about 45 failures). `getrandom` asks each system's own source, so one call
  serves every platform and no gate is needed: SPEC-platforms says portable where possible. oplog stays free of
  `unsafe`. The crate is already in `Cargo.lock` (0.4.3, through tempfile), and the `libc` it uses on Unix is
  already a dependency of ccvcslib.
- **The op log's folder is not synced on Windows.** `crates/oplog/src/store/marked/append_marked_record.rs:38-40`
  opens `<common>/mortar/` to sync it, and Windows refuses that open with Access denied (about 100 failures). NTFS
  journals a folder's entries itself. The file's own sync, which makes the record durable, is kept.
- **Free disk through GetDiskFreeSpaceExW and `windows-sys`.** `crates/folders/src/plan/df_free_disk.rs:17` runs
  `df`, which Windows lacks (about 100 failures). The bytes free to the caller are what `df`'s available column
  means: space a quota or a reservation keeps from the caller is not counted. Asking the system runs no program and
  reads no translated output. `windows-sys` is already in `Cargo.lock` (0.61.2), and it is what Jin's receipts use
  for its Windows calls. Its declarations are generated from Windows' own metadata, so none is typed by hand. The
  call is still `unsafe`, so it sits in one file whose header says why. Unix keeps `df`.
- **Not chosen:**
  - A hand-declared Windows random call (BCryptGenRandom or ProcessPrng) with `/dev/urandom` kept on Unix: two code
    paths and oplog's first `unsafe`, where one crate call serves both.
  - std's `RandomState` keys as the random source (land's and cli's temporary names use them): std does not promise
    they are the system's random bits, and a change ID must not repeat.
  - Opening the folder with Windows' backup-semantics flag to flush it: a workaround std does not make, for an entry
    NTFS's journal already records.
  - A program for free disk on Windows (`fsutil`, PowerShell): another process, and output that Windows translates.
