//! save, join, recovery and process handling through the built ccwuji binary, against throwaway
//! repositories with real Git.
#[allow(dead_code)]
#[path = "../common/json.rs"]
mod json;
#[allow(dead_code)]
#[path = "../common/support/mod.rs"]
mod support;
mod saves;
mod save_rule_tests;
mod joins;
mod exit_codes_tests;
mod partner_join_tests;
mod plain_base_tests;
// A git shim script: its one test moves the zone from testkit's #!/bin/sh git shim run as `git`.
#[cfg(unix)]
mod zone_moved_sideways_tests;
mod recovery;
// A signal and an exec bit: each test SIGKILLs at testkit's git shim or runs a #!/bin/sh formatter script.
#[cfg(unix)]
mod processes;
