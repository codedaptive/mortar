# 0045: portable by design; no runs on Windows or Linux

- Date: 2026-12-03
- Decided by: Bob, 2026-12-03, standing until he is back (creator #8901 to Orc-Mortar, Designer-Mortar and
  Backporter): stop all Windows and Linux proof work; no GitHub Actions runs (ci.yml disabled or deleted), no
  waiting on gammaAI, no Windows test tasks. "It is possible to write code that works on Windows without a Windows
  box ... design good code, design good tests, be smart and the code will work." Written in by Designer-Mortar.
- Replaces: ADR 0042's proofs (CI and omega, gammaAI as an extra check) for all work after step 3.
- Spec changed:
  - SPEC-platforms: Windows and Linux are proved by design and `make check-cross` on the Mac; no run is made or
    waited for on GitHub Actions, gammaAI, its WSL or omega. New "Portable by design" (a Windows form for every
    Unix-only call; tests written to hold everywhere). The Windows run, the Linux run and `make accept`'s two lines
    are gone; "Orders" and "Done" become "Step 3", which records that it was met at develop 67859c1b.
  - ACCEPT 00-index: `make accept` makes no Windows or Linux run.
  - SPEC-gitio "Where a repository sits": its tests no longer lean on the Windows run.

## Why
- **Bob's word.** Moot ships on Windows and Linux without testing there and works. Portability is a property of
  the code and its tests, set in the spec ("On Windows") and checked in review, not a run to wait for.
- **Nothing is lost that was proved.** Step 3's runs at 67859c1b stand as the record that the design held; what
  changes is that later work does not wait on, or spend hours on, a run on another platform.
- **What remains is cheap and local.** `make check-cross` finds a compile error for either platform on the Mac in
  seconds; a defect found on Windows or Linux later is a finding, fixed forward.
