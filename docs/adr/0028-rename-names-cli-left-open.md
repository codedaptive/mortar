# 0028: The rename's names that SPEC-cli left open: the marker, the tokens-saved record, the guard label

- Date: 2026-12-01
- Decided by: Designer-Mortar, for cli's question on WO-cli-rename (#7467), by ADR 0027's rule: what is installed or
  kept per user is named `ccwuji`, the product's own names are `wuji`. Bob was away.
- Spec changed:
  - SPEC-cli 01 "Names": Wuji's marker bytes are NUL, `wuji-binary-marker/5e3a9d7c1e4b9a`, NUL.
  - SPEC-cli 01 "The tokens-saved record": `savings.jsonl` in `$XDG_STATE_HOME/ccwuji/` and its config at
    `$XDG_CONFIG_HOME/ccwuji/config.json`, each falling back under HOME; the files kept under `mortar/` before the
    rename are neither read nor moved.
  - SPEC-cli 07 item 2: the `ccwuji` folders also hold the tokens-saved record's files, which install does not touch.
  - SPEC-land 06: guard status labels a Wuji hook `wuji`.

## Why
- **The marker** names the product, as `WUJI_MARKER` does; only its name part changes, so the random tail that keeps
  it from matching other bytes by chance stays. A binary built before the rename carries the old marker and is not
  `ccwuji`, so nothing needs to recognise it.
- **The tokens-saved record** is kept per user, as install's record is, so it sits in the `ccwuji` folders beside
  it. Its lines count savings per session (`CODETEAM_SESSION`); old lines belong to sessions that ran under `mr`, so
  moving them buys nothing. codeteam-jj's deck reads this file, so its path is one of the names codeteam-jj's switch
  takes at step 5.
- **The guard label** names the product that owns the hook, as the hook's own text does.
- **Not chosen:** moving the old savings file (a second migration, of per-user files no repository depends on);
  keeping `mortar` in any of the three (a second name, which ADR 0027 rules out).
