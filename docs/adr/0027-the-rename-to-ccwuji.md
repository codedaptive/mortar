# 0027: The rename to `ccwuji`, and the move of a repository's state to the new names

- Date: 2026-12-01
- Decided by: Bob for the rename and its names of record (PLAN-finish-wuji step 4: the binary `mr` and `mortar`
  become `ccwuji`, the guard hook runs `ccwuji guard-hook`, the trailers, help and `--version` (`ccwuji
  <semver>`) are renamed, one rename with no second name; creator #7431, 2026-12-01: cut it now).
  Designer-Mortar for the choice the plan leaves to the designer (move the state, or keep the old names inside),
  and for the new names of what the plan does not name, for Orc-Mortar's request of 2026-12-01 20:42. Bob was away.
- Spec changed:
  - Every spec file and the acceptance list: `mr` and `mortar` as a command are `ccwuji`; Mortar as the product is
    Wuji.
  - SPEC-cli 01 "Names": one binary with one name. The second name, the myrepos clash it answered and the advice to
    use `mortar` go. Names from before the rename are described.
  - SPEC-cli 07: install places `ccwuji` only; the short-name link and `--short-name` go. An install from before the
    rename is left alone. `--version` prints `ccwuji <version> <commit>`. The skill is named `ccwuji`.
  - SPEC-oplog: a new section, "The rename's move" (folder, hooks, refs, each with its own trigger; oplog gives the
    folder and refs steps, land the hook step, cli runs them); the lock `rename`; old trailers read as the new ones
    (WO-oplog-4).
  - SPEC-land 06: the old guard script counts as Wuji's own, and land's hook step for the move.
  - SPEC-join: `merge=mortar-regenerate` is read as `wuji-regenerate`.
  - ACCEPT 00 and 04: the drive runs one `ccwuji` wrapper.
  - SPEC-platforms: the Windows run's setting `MORTAR_REPO` is `WUJI_REPO`.
  - Prose lines the longer name pushed past 118 characters are re-wrapped; no other words change in them. The
    WO-folders-3 paragraph from ADR 0026 is re-wrapped the same way.

## The names
| Before | After |
|---|---|
| `mr`, `mortar` (binary), `mortar.exe` | `ccwuji`, `ccwuji.exe` |
| `exec mortar guard-hook <name>` | `exec ccwuji guard-hook <name>` |
| `Mortar-Change-Id`, `Mortar-Request`, `Mortar-Zone`, `Mortar-Squash-Of` | `Wuji-Change-Id`, `Wuji-Request`, `Wuji-Zone`, `Wuji-Squash-Of` |
| `<git-common-dir>/mortar/`, `mortar-folder.json`, `mortar-join.json`, `mortar-commit-files-pending` | `<git-common-dir>/wuji/`, `wuji-folder.json`, `wuji-join.json`, `wuji-commit-files-pending` |
| `refs/mortar/*`, `refs/mortar-backup/*` | `refs/wuji/*`, `refs/wuji-backup/*` |
| `MORTAR_OP`, `MORTAR_MARKER`, `MORTAR_REPO` | `WUJI_OP`, `WUJI_MARKER`, `WUJI_REPO` |
| `merge=mortar-regenerate` | `merge=wuji-regenerate` |
| `~/.local/bin/mortar`, `~/.local/state/mortar`, `~/.config/mortar`, skill folder `mortar` | `ccwuji` in each |

## Why
- **What is installed is named for the binary; what sits in a repository is named for the product.** That is the
  form Jin already uses: `ccjin` installs as `ccjin` with its state in `~/.local/state/ccjin`, and its files in a
  repository are `jin.toml` and `validation/jin/`. The repository on GitHub is now `codedaptive/wuji`.
- **The state moves; the old names are not kept inside.** The plan asks for one rename with no second name, and for a
  search for leftovers. Keeping `refs/mortar/*` and `<common>/mortar/` would leave the old name in every repository
  for good and make that search answer with exceptions forever. The move is small: one folder rename, which is atomic,
  three files per git dir, a rewrite of Wuji's own old hooks, and the refs in one op that the op log already knows how
  to recover. Each of its three steps has its own trigger and runs before any verb that reads the store, so a
  repository made by `mr` 0.3.0 works under `ccwuji` with no step by hand, which the plan says the tests must show.
- **The guard's own old hooks are rewritten before the refs move.** Once `mortar` leaves PATH, an old hook fails, and
  git aborts every ref transaction, the move's own included (Kong #7453). Rewriting only a hook whose text is exactly
  Wuji's old script is safe, and leaves a user's hook alone. `ccwuji guard install` also takes the old script as its
  own, as the plan asks.
- **Old trailers are read, never written.** History is not rewritten, so commits made before the rename keep
  `Mortar-*`. Reading them as their `Wuji-` trailers keeps change IDs, requests and zones of earlier work. A
  `merge=mortar-regenerate` line is the user's own file, so it is read the same way rather than edited. A replay
  copies a message as it is (SPEC-join), so a request open across the switch keeps its old trailers on its replayed
  commits; rewriting them there would be new logic in replay for a case the readers already cover (Coord-join
  #7477).
- **One name ends the clash.** The second name existed because Homebrew's `mr` (myrepos) can come first on PATH
  (S-133). `ccwuji` has no such clash, so the short link, `--short-name` and the "use `mortar`" advice go.
- **Not chosen:**
  - Keeping the old names as internal names: no migration code, but a second name in every repository for good.
  - Moving every ref in one transaction with the folder: a folder rename and a ref transaction cannot be one atomic
    step. The order is folder (atomic), hooks, then refs (a recoverable op). Each step looks for its own leftovers
    whatever the others found, so a kill after any step is finished by the next verb.
  - One trigger for all three (the old folder present): a kill after the folder step would leave old hooks and refs
    that no later verb looks at (Kong #7453).
  - Rewriting trailers on old commits: it would rewrite published history.
