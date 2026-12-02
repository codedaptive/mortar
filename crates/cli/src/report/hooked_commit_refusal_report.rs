//! hooked_commit_refusal_report: the report of a verb whose commit, made through gitio's Git::commit_with_hooks, a
//! pre-commit or commit-msg hook refused.

use super::{ExitCode, OutValue, Report};

/// Exit Refused, outcome "refused". The lines are the refusal (the hook and its exit code), then `nothing_moved`,
/// then one "output: " line per line of the hook's output (its stdout then its stderr, as gitio gives them). The
/// owner is whoever maintains the hook; the next is to fix what it reports and run the verb again. The --json fields
/// are hook, code and the whole output. The code is always a number: gitio gives the hook's exit code, or 128 plus
/// the signal for a hook killed by one, so it is never negative.
pub(crate) fn hooked_commit_refusal_report(
    verb: &str,
    refusal: &gitio::HookedCommitRefusal,
    nothing_moved: &str,
) -> Report {
    let hook = refusal.hook;
    let code = refusal.code;
    let mut lines = vec![format!("the {hook} hook refused the commit, exit {code}"), nothing_moved.to_string()];
    lines.extend(refusal.output.lines().map(|line| format!("output: {line}")));
    // gitio gives no negative code; 0 only satisfies the type.
    let code = u64::try_from(code).unwrap_or(0);
    Report {
        verb: verb.to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines,
        owner: Some(format!("whoever maintains the {hook} hook")),
        next: format!("fix what the {hook} hook reports, then ccwuji {verb} again"),
        fields: vec![
            ("hook".to_string(), OutValue::Text(hook.to_string())),
            ("code".to_string(), OutValue::Number(code)),
            ("output".to_string(), OutValue::Text(refusal.output.clone())),
        ],
    }
}
