# 0034: save_refuse patterns match the whole path

- Date: 2026-12-03
- Decided by: Designer-Mortar, confirming Coord-snapshot's pick (#8385) on Kong's finding tknqppkx#1, as creator
  #7704 asks: the designer settles spec details rather than holding them for Bob. Bob was away. Written for his
  review on his return.
- Spec changed: SPEC-cli 01, Config, the `save_refuse` bullet. Each pattern is matched against the whole path from
  the folder's top. A pattern reaches into folders only through `**` (a leading `**/`, a `/**/` or a trailing
  `/**`), so `*.pem` refuses a top-level `k.pem` but not `src/k.pem`. The phrase "read as `.gitignore` reads its
  lines" is gone, and the bullet says that this is not `.gitignore`'s reading.

## Why
- **The spec said two things.** It said patterns are read as `.gitignore` reads its lines, where a pattern with no
  `/` matches at any depth. Then it defined matching as git's wildmatch with WM_PATHNAME against the whole path,
  where it does not. The code (snapshot's refusing_pattern, through wildmatch) does the second.
- **The second was meant.** The definition is the exact one, and the default list in SPEC-cli 02 writes `**/` in
  front of every pattern that must match at any depth (`**/.env`, `**/*.pem`). Under `.gitignore`'s reading that
  prefix would change nothing. The phrase came in with the order and negation rules (Coord-snapshot #7843): last
  match decides, and `!` negates, as in `.gitignore`.
- **Safety.** The default list refuses secrets at any depth either way. A `save_refuse` someone writes is
  read the same way. The spec now says plainly that `*.pem` covers the top level only, so nobody counts on depth
  they did not write.
- **Not chosen:** `.gitignore`'s reading, which would change the code and make every `**/` in the defaults
  redundant. It would also make a pattern with a `/` in the middle behave differently from one without.
