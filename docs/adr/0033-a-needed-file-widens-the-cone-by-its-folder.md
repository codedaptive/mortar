# 0033: A needed file widens the cone by its folder

- Date: 2026-12-03
- Decided by: Designer-Mortar, confirming Coord-folders' pick (#8382) on Kong's sev 1 finding krkvqwtt#2, as
  creator #7704 asks: the designer settles spec details rather than holding them for Bob. Bob was away. Written for
  his review on his return.
- Spec changed:
  - SPEC-folders WO-folders-1, a new bullet "What goes to git's cone": each time a cone is set or added to (make
    and its refill, a zone folder's paths set again, need, remake_orphans), a top-level file is left out, a nested
    file is replaced by its parent folder, and any other path goes as it is, each folder once, in the order first
    met. The record's work-order and needed paths, and needs.jsonl, keep each path as it was asked.
  - SPEC-folders WO-folders-2: need's sparse_add takes the path as that rule gives it.

## Why
- **The finding.** `ccwuji need` on a nested file failed: git's cone-mode `sparse-checkout add` takes folders
  only, and need handed it the file. SPEC-cli 07 tells agents that need adds a file, and SPEC-folders did not say
  what goes to git for one.
- **The parent folder** is the smallest set cone mode can check out that holds the file. Top-level files were
  already left out for the same reason (cone mode always checks them out, and git refuses them). One rule for every
  caller keeps make's refill, need and remake_orphans giving git the same cone for the same record.
- **The record keeps the path as asked.** The gap count, `ccwuji stats` and save's "outside the request's
  paths" check all work from what the request asked for, not from what git had to check out to give it. A sibling
  file checked out with the folder is readable, but saving a change to it still needs its own `need` or a named
  `--path`.
- **Not chosen:** non-cone sparse patterns, which take single files. WO-folders-1 makes every folder a cone, and
  git's own documentation deprecates non-cone mode and names its slowness.
