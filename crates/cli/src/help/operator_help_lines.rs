//! operator_help_lines: the text of `ccwuji help operator`, the operator's flow (SPEC-cli 08).

/// The seven steps in the spec's order, one line each: setting up, the zone and request folders, review, landing,
/// testing and publishing, and recovery.
const STEPS: [&str; 7] = [
    "1. Set up once: ccwuji init --origin main --integration integration --remote origin --zone <zone>=<path>... \
     --require-land approval --require-publish tests-passed --actor <you>, then ccwuji guard install --actor <you>.",
    "2. One folder per zone: ccwuji folder zone <zone> <path> --actor <you>.",
    "3. One folder per piece of work, handed to an agent: ccwuji folder request <zone> <request> <path> --paths \
     <path>... --actor <you>. The agent then runs only its six verbs.",
    "4. Review a zone's work as one change: ccwuji squash <zone> --actor <you>; read it; ccwuji evidence add approval \
     <change ID> --actor <you>.",
    "5. Land it: ccwuji would-merge <change ID> --actor <you>, then ccwuji land <commit> --actor <you>.",
    "6. Test integration, record it, publish: run your tests on integration; ccwuji evidence add tests-passed \
     <commit> --actor <you>; ccwuji publish --actor <you>; ccwuji after-publish <zone> --actor <you>.",
    "7. When something goes wrong: tests failed, ccwuji back-out --actor <you>; a ref in the wrong place, ccwuji log \
     then ccwuji restore <op id> <ref> --actor <you>; a command killed part way, run it again; another machine's \
     work, ccwuji backup and ccwuji restore-backup <host>.",
];

/// The operator's flow, one line per step.
pub fn operator_help_lines() -> Vec<String> {
    STEPS.iter().map(|step| (*step).to_string()).collect()
}
