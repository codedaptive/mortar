# 0018: every exit code in the spec follows SPEC-cli 01's exit table

- Date: 2026-11-30
- Decided by: Designer-Mortar, on Kong's review of ADR 0016 (#6593; Orc #6595), completed on his review of the orc
  squash (#6658; Orc #6659).
- Spec changed: each number below now says what cli builds, which is what 01's table (S-71) gives. 1 is a
  conflict, 2 usage or configuration, 3 a refusal, 4 busy, 5 a failure.
  - SPEC-cli 02: `mr need` on a path the repository lacks, and in an attempt folder, is 3 (was 1). save refused by
    its pending folder move, and save's sentence that breaks the one-line rule, are 3 (were 1).
  - SPEC-cli 03: a set member's PartnersConflicted is 3 (was 1).
  - SPEC-cli 04: undo's refused restore, and its refusal before any snapshot or op, are 3 (were 1). So are a
    completed join the zone owns, a refused pending-move finish, and a ref moved since by someone else (were 1).
  - SPEC-cli 05: `mr folder request`'s conflicting partner merge and unknown partner are 3 (were 1); `--with` naming
    the zone or one partner twice, and an attempts folder inside the request folder, are 2 (were 4).
  - SPEC-cli 06: commit-files' blank `--message` is 2 (was 4) and its refusals are 3 (were 1). The landing verbs'
    refused folder-move finish, withdraw's refusal, after-publish's refused zone-folder move (in its row and in the
    prose under the table) and bisect's not-found are 3 (were 1). would-merge's "no" is 1 (was 2).
  - SPEC-land 06-guard: `mr guard install` refusing a core.hooksPath git resolves per worktree is 3 (was 1), as
    SPEC-cli 06's guard row already said.
  - SPEC-cli 07: install's undetected harness is 3 (was 1); an unknown harness, `--mode mcp` or `both`, and every
    usage error are 2 (were 4).
  - SPEC-cli 08: `mr help <unknown>` and help with more than one argument are 2 (were 4), in the text and its tests.
  - ACCEPT 01-flow: the conflicted join, resolve writing its markers, and would-merge's "no" are 1 (were 2), as the
    drive asserts (`crates/cli/tests/accept/flow/flow_conflict.rs:30`, `:51`). publish refused because origin moved
    is 3 (was 1), as the drive asserts (`crates/cli/tests/accept/flow/flow_publish.rs:25`).
  - ADR 0016: the reason ccvcslib skips empty and relative PATH entries is cited to its `src/git_program.rs:3-5`, not
    to SPEC-gitio, which states only the fact.

## Why
- **The table governs, and the build already follows it.** These lines predate the table or were written against
  an older numbering: 1 for a refusal, 4 for usage, 2 for a conflict. Kong found two of them (08-help, 07-install).
  A sweep of SPEC-cli and ACCEPT against cli's reports found most of the rest; Kong found eight it missed in the
  orc squash's review, and a second sweep, over the whole spec, found SPEC-land 06-guard's. In every case cli
  answers by the table
  (`ExitCode::Conflict` only for join, resolve, squash, land and would-merge conflicts), so the spec changes and
  cli does not.
- **One rule, not exceptions.** A caller reads the exit code to decide what to do next: 1 means fix files, 3 means
  read why, 2 means fix the command. A verb that used another number for the same meaning would break that, and no
  line here had a reason to.
