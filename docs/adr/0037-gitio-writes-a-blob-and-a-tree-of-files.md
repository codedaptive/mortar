# 0037: gitio writes a blob from bytes and a tree of plain files

- Date: 2026-12-03
- Decided by: Designer-Mortar, on Orc-Mortar #8582 (Coord-land #8581: WO-land-10's preflight was RED, since
  SPEC-land 10's evidence commit needs objects gitio could not write).
- Spec changed:
  - SPEC-gitio "Step 2": `write_blob` (q76) and `tree_of_files` (q77), their Returns and tests, and their row in the
    question table.
  - SPEC-land 10 "An evidence record": `record_evidence` names the gitio operations that write its objects.
  - SPEC-gitio "The pin": the sentence naming the set that pinned v0.5.0 no longer names it (Kong, sev 3).

## Why
- **The record must be written from bytes.** An evidence record is a parentless commit whose tree holds
  `evidence.json` and, when attached, a file (SPEC-land 10). Neither exists on disk in a working folder, so no
  operation gitio had (which hash a folder's files or copy entries between trees) could write them. ccvcslib v0.6.0,
  which Wuji pins (ADR 0036), asks exactly this with q76 and q77; its own tests name Wuji's record as their case.
- **Plain files only.** q77 also takes executable files, links and nested repositories. Wuji's one caller writes two
  plain files, so gitio takes `(path, blob)` pairs and names q77's `File` kind itself: no type with kinds nobody
  uses. Another kind is a later question for the designer, not a variant kept in case.
- **The name says what it writes.** `tree_of_files`, not q77's `tree_of_entries`, since it takes only files.

## Not chosen
- gitio's own `TreeEntryAt` with q77's four kinds (Orc's recommendation, the form as ccvcslib's): three of the four
  would have no caller.
- Writing the files into a temporary folder and hashing it with `snapshot_tree_excluding`: a working copy for two
  files, and the record's bytes would pass through git's filters, which q76 leaves out.
