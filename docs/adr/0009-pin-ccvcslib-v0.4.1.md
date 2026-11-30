# 0009: pin ccvcslib v0.4.1; gitio's last four runs ask ccvcslib

- Date: 2026-11-29
- Decided by: Designer-Mortar, on ccvcslib v0.4.1 (Ccvcslib-Orc #6284), which answers the requests ADR 0007 and
  ADR 0008 name.
- Spec changed: SPEC-gitio "Step 2": the pin is v0.4.1; the bullet of operations that waited on a ccvcslib tag
  becomes the bullet saying v0.4.1 answers them; "what gitio is now" and the table no longer name an exception.

## Why
- **v0.4.1 answers as Wuji's runs did.** q61 sets the index with `read-tree --reset`, so local edits and an
  unmerged index never stop it. q62 refreshes, checks with a dry run with sparse checkout off, then moves, so an
  untracked file in the way is refused in a partial folder too. q59 and q63 take a path starting with `-`. No
  signature changed. With these, nothing is left that gitio has to run itself, and its runner can go: gitio is
  no second git layer, which is what Wuji step 2 is for.
