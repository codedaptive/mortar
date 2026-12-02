//! skill_text: the skill file install writes as `SKILL.md` (words in 07-install-skill.md), compiled into the
//! binary so it matches the installed version. It holds all of the words, the last Rules bullet (`ccwuji help`,
//! `ccwuji <verb> --help`) included.

/// The words, exactly as 07-install-skill.md gives them.
const TEXT: &str = r#"---
name: ccwuji
description: Wuji (ccwuji) keeps version-control history for agent teams with plain git. Use it when you work in a Wuji request folder (ccwuji status names your request and zone), or when told to save, join or resolve your work with ccwuji.
---

# Wuji: the agent verbs

You work in a request folder: a git worktree Wuji made for one request in one zone. Wuji saves, joins and
resolves your work. You never type a git write command (commit, merge, rebase, reset, checkout, switch, push, pull,
stash, branch, tag, update-ref). Reading with git (status, diff, log, show) is fine.

Every ccwuji command prints where things stand, and its last line is `next:`, the one step to take. When unsure, run
`ccwuji status` and do what its `next:` says.

| Verb | What it does |
|---|---|
| `ccwuji status` | Where you are, what you changed, whether your zone moved, anything conflicted, and the next step |
| `ccwuji save "<sentence>"` | Keeps your work as a commit. The sentence is one line saying what the work does. No staging, no branch names |
| `ccwuji join` | Joins your request to the zone. If the zone moved, your work is rebased onto it: run your unit tests again, then `ccwuji join` again |
| `ccwuji resolve` | Writes the conflicted files into your folder with markers. Fix them, then run it again |
| `ccwuji need <path>` | Adds a path to your folder when the work needs a file outside it. A path outside your work order is recorded as a gap |
| `ccwuji undo` | Takes back your own last step, in your own folder only |

## A request, start to finish

1. `ccwuji status`.
2. Make your change, then `ccwuji save "<what it does>"`.
3. `ccwuji join`.
   - Joined: your part is done. The zone's tests run next.
   - Rebased: run your unit tests, then `ccwuji join` again.
   - Conflicted: `ccwuji join` lists the files and leaves your folder as it was. Run `ccwuji resolve`: it writes each
     conflicted file into your folder with markers (`<<<<<<<`, `=======`, `>>>>>>>`). Fix each file and remove
     every marker, then run `ccwuji resolve` again. It rebases your work and says `next: ccwuji join`.

## Rules

- The six verbs above are yours. The others (`ccwuji folder`, `ccwuji squash`, `ccwuji land`, `ccwuji publish` and the rest) belong
  to the harness and the landing script.
- Unsaved work is never a problem: `ccwuji join` saves it first.
- Every ccwuji command can be repeated safely. A refusal says why, whose the thing is, and what to do.
- `ccwuji help` lists every verb; `ccwuji <verb> --help` shows one verb's usage.
"#;

/// The skill text naming Wuji by its one command name, `ccwuji`.
pub fn skill_text() -> &'static str {
    TEXT
}
