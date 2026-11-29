# WO-land-2: re-review diff

## answer_rereview(git, reviewed, new) -> RereviewAnswer { text, same_patch } (M7, published 92e15af2)
- `reviewed` and `new` are two commits of one squash (same Mortar-Change-Id; otherwise refused naming both ids).
- `text`: gitio range_diff_ranges(`reviewed^`, `reviewed`, `new^`, `new`) (S-77, WO-gitio-15): only what changed since
  the reviewed commit, also when origin moved between them. Identical trees and parents: a line saying nothing changed.
- `same_patch` is true when the two have the same tree and parents, or when gitio patch_id of each (against its own
  first parent) is present and equal. It is a fact about the two commits only, never a judgement that the review still
  holds on the new base; that is the caller's (Bob #4285).
- Refused also as NoParent for a root commit with a different tree or parents. A git failure, reading a patch ID
  included, is an error, never "not the same patch". Read only.
- answer_rereview is the one re-review call; the earlier String call was removed on develop a52ff88a
  (WO-land-drop-string-rereview).

## Tests
ZUT: the same-change check and the same-patch rule. ZIT (crates/land/tests/rereview_zit.rs). RIT (Nagatha; S-135): an
edit after review shows only the edit; a remake on a moved origin shows no change of its own.
