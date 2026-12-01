//! The bisect cases' shared steps, included by the bisect_zit and validation targets: the refs, the check.sh
//! command and the time limit bisect runs with, and the checks that no probe or git bisect state is left behind.
//! assert_probes_removed is unix only: only the culprit cases use it, and their probes run /bin/sh, absent on Windows.

#[path = "steps/assert_clean.rs"]
mod assert_clean;
// Windows lacks /bin/sh, so the culprit cases, this step's only users, do not build there.
#[cfg(unix)]
#[path = "steps/assert_probes_removed.rs"]
mod assert_probes_removed;
#[path = "steps/bisect_in.rs"]
mod bisect_in;
#[path = "steps/check_script.rs"]
mod check_script;
#[path = "steps/limit.rs"]
mod limit;
#[path = "steps/refs.rs"]
mod refs;

pub use assert_clean::assert_clean;
// Windows lacks /bin/sh, so the culprit cases, this step's only users, do not build there.
#[cfg(unix)]
pub use assert_probes_removed::assert_probes_removed;
pub use bisect_in::bisect_in;
pub use check_script::check_script;
pub use limit::LIMIT;
pub use refs::refs;
