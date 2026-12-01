# 0019: a missing or unknown subcommand is a usage error before the git floor

- Date: 2026-11-30
- Decided by: Designer-Mortar, on Coord-cli #6667 (Kong's check on cli's yyqpnuvy rework).
- Spec changed: SPEC-cli 01, Folder context. `mr folder` or `mr guard` with no subcommand, or with a word that is
  not one of its subcommands, is exit 2 with that verb's usage forms, answered before the git floor, whatever git is
  on PATH.

## Why
- **The floor's next step must be a step.** ADR 0017 made both floor refusals name the command run, subcommand
  included, because `mr guard` alone is a usage error. For `mr guard` or `mr guard bogus` there is no subcommand to
  name, so the floor had nothing correct to say.
- **There is nothing for the floor to check.** The floor runs before any verb that runs git (SPEC-cli 01). Without
  a known subcommand, `folder` and `guard` name no verb at all, so the command line could not be read: exit 2 in the
  exit table. With a working git cli already answers these two cases that way
  (`crates/cli/tests/guard_runs/run_guard_install_tests.rs:152`, `:160`), so the answer no longer depends on git.
- **Not chosen:** Coord-cli's pick, a floor refusal whose next names the choice (`mr guard (install | status)`). It
  gives a person two round trips (mend git, then fix the command) and a next that is a choice, not one step
  (SPEC-cli 01, Output).
- **Scope.** Only the subcommand moves ahead of the floor, because it alone decides which verb runs. A known verb's
  other bad arguments are unchanged.
