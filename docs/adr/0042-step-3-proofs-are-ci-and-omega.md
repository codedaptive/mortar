# 0042: step 3's proofs are CI and omega; gammaAI is an extra check

- Date: 2026-12-03
- Decided by: Bob, 2026-12-02 (creator #8177 to Orc-Mortar: gammaAI is down until Monday, move forward without it,
  nothing waits for it; Windows and Linux proofs come from GitHub Actions and the Linux VM on omega; gammaAI comes
  back as an extra check), and 2026-11-27 (gammaAI is a luxury test, not a gate). Relayed to Designer-Mortar by
  creator #8859; written in by Designer-Mortar.
- Spec changed (SPEC-platforms):
  - "What runs where": Windows is proved by CI's windows-latest job, Linux by CI's ubuntu-latest job and omega's
    whole suite; gammaAI's Windows run and Linux run are an extra row.
  - New "The proofs: CI and omega": what one CI run at a commit proves, and omega's run beside it.
  - `make accept`: the two gammaAI lines are an extra check; a FAIL there is a finding fixed forward and reopens no
    step; a NOT RUN changes no exit code (it was exit 3).
  - "The type-check": CI and omega are the proof, not the gammaAI runs.
  - "Done": one CI run green on all three platforms, omega's suite passing and check-cross clean at one develop
    commit, with the gate lists and Kong's clears as before; met at develop 67859c1b.

## Why
- **The machine is down and the proof is not.** CI runs the same cargo command and git isolation as the Windows run
  on real Windows, Linux and macOS runners at every push, and omega runs the whole suite on Linux hardware. That is
  the evidence the done line asked gammaAI for.
- **An extra check must not gate.** With gammaAI's NOT RUN as exit 3, `make accept` would fail on every Mac run while
  the machine is away, and every gate that reads `make accept` would wait on it. A NOT RUN now holds nothing, as the
  drive's request-only steps hold nothing; a FAIL still fails, since a test that fails on gammaAI is a real failure.
- **The README rests on CI.** Its platforms line names what CI proves at each push.
