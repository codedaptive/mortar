//! Which of guard's sub-verbs a `ccwuji guard` line names.
//! A bare type; guard_sub_verb_tests exercises it.

/// `Install`: put guard.json and both guard hooks in place. `Status`: say whether they are, writing nothing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GuardSub {
    Install,
    Status,
}
