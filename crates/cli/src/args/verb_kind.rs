//! Who runs a verb.
//! A bare type; verbs_tests exercises it.

/// Agent: the agent verbs of the feature list's §1, which take their folder and actor from the folder record.
/// Harness: the verbs a harness runs, which take `--actor`.
/// Hook: run by a git hook Wuji installed (`ccwuji guard-hook`): reads no folder, takes no `--actor`, acts as "git".
/// ReadOnly: run by an operator or a harness, reads only: no lock, no op, no actor of its own; a `--actor` or
/// `--key` it takes (log's) is a filter, not who it acts as; stats takes neither.
/// Setup: run by a person on their own machine (install, uninstall, help): reads no folder, config or lock,
/// records no op and acts as nobody (""). Install and uninstall refuse `--actor` (actor_for); help is answered
/// before the line is parsed and ignores `--actor`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VerbKind {
    Agent,
    Harness,
    Hook,
    ReadOnly,
    Setup,
}
