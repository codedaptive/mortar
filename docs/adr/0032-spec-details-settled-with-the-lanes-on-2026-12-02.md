# 0032: Spec details settled with the lanes on 2026-12-02

- Date: 2026-12-02
- Decided by: Designer-Mortar, answering the lanes' questions on the ADR 0027 (rename) and ADR 0031 (the outside
  review's promises) orders, as creator #7704 asks: the designer settles spec details rather than holding them for
  Bob. Bob was away. Written for his review on his return.
- Spec changed:
  - SPEC-oplog, the rename's move, step 3: the refs op has kind `rename-refs` and actor `ccwuji`. After taking the
    `rename` lock and before listing the old refs, the step settles each open `rename-refs` intent as recover
    does, and only those. Every other open intent is left to the holder of its own lock. The line on S-16 names
    this exception (Orc #8229; cli #8149). A Mixed `rename-refs` intent refuses the verb (exit 3), and its next
    asks the operator to settle the op on its first ref. Any other error of the step is exit 5 with repeat as its
    next (cli #8338).
  - SPEC-cli 01, Actor: the rename's refs op records `ccwuji`; `ccwuji log` and `ccwuji stats` take no actor of
    their own (cli #8149, #8325).
  - SPEC-cli 02: a bad `--path` value (none, empty, or starting with `-`) is a usage error, exit 2 (cli #8330).
  - SPEC-cli 05, the header and the stats row: stats is read only with no actor. `--actor` or `--key` given to it
    is exit 2. An unknown `--zone` is unknown_zone_report (exit 3). Zones are listed in name order. `requests`
    counts each distinct `<zone>/<request>` once. The line `unreadable need lines: N` is shown only when some lines
    could not be read, and the JSON always has `unreadable` (cli #8232, #8325, #8330).
  - SPEC-cli 08: stats is last in the upkeep group (cli #8232).
  - SPEC-land 07: the bisect probe's folder is `wuji-bisect-<pid>-<n>` in the system temp dir (cli #8170).

## Why
- **The rename's actor.** The op log's `actor` is who asked. Nobody asks for the rename's move: it runs before
  the verb's folder and config are read, and the read-only verbs that run it have no actor at all. One fixed actor
  names the tool. It also keeps an agent's `ccwuji undo`, which looks for its own actor, from ever picking the move.
- **Recover under `rename`.** The rename's lock covers only the rename's refs. A full recover there could read
  another zone's intent while that zone's op still runs under its own lock, and close it wrongly. Settling only
  `rename-refs` intents, which nothing but this step writes, finishes a killed move. It touches nothing it does not
  own. Not chosen: settling by actor (`ccwuji` names who asked, not which op, and is less exact than the kind).
  A Mixed intent needs a person: repeating meets it again, so the exit table (SPEC-cli 01) makes it a refusal, not
  a failure, whose "repeat is safe" would send the caller round in a loop. Its next is worded for whoever ran the
  verb, which may be an agent with only its six verbs, as undo already words its Mixed refusal ("ask the zone's
  coordinator to settle op ..."). The rename's op belongs to no zone, so the operator settles it. Not chosen: cli's
  pick of exit 5 with `ccwuji log` as the next step, since exit 5 says a repeat is safe and an agent cannot run log.
- **stats.** It is a report, so a flag it would ignore is a mistake, and the caller is told so, as for any verb.
  It counts requests by the same key as the requests that needed a path, so the two numbers can be compared. A
  count may come out low, but is never made up (SPEC-folders says the same of the needs count). Lines that could
  not be read would quietly lower the counts, so stats says how many there were.
- **The bisect folder** is named as land builds it, so a test that checks nothing is left behind can look for the
  name the spec gives.
- **Not changed:** in a sparse request folder, a new file outside the cone stops at snapshot's `git add` (exit 5)
  before save's "outside the request's paths" refusal (exit 3). The spec keeps the promise. Snapshot's fix-forward
  brings the code to it, and the spec does not describe the gap.
