//! Who a verb acts as: an agent verb's request, a harness verb's --actor, "git" for a hook verb, or nobody for a
//! read-only or setup verb.

use folders::FolderRecord;

use crate::args::{usage_report, UsageError, VerbKind, VerbSpec};
use crate::report::{ExitCode, Report};

/// Agent verbs act as "<zone>/<request>" from the folder record and refuse --actor (usage, exit 2). A zone
/// folder is refused (exit 3) naming its kind and zone; no record is refused (exit 3) as not a Wuji
/// folder; both say to run the verb in a request folder. Harness verbs act as --actor, which they require (usage,
/// exit 2). Hook verbs, run by git, act as "git" and refuse --actor (usage, exit 2). Read-only verbs act as nobody
/// (""): a --actor the verb takes (log's) is a filter it reads, not who it acts as; run_stats refuses it. Setup
/// verbs (install, uninstall; help never gets here) act as nobody ("") and refuse --actor (usage, exit 2). A usage
/// report's next step is `verb`'s own usage line.
pub fn actor_for(verb: &VerbSpec, record: Option<&FolderRecord>, flag: Option<&str>) -> Result<String, Report> {
    let usage = |reason: &str| Report {
        next: verb.usage.to_string(),
        ..usage_report(&UsageError { verb: Some(verb.name.to_string()), reason: reason.to_string(), json: false })
    };
    match (verb.kind, flag) {
        (VerbKind::Agent, Some(_)) => Err(usage("agent verbs take the actor from the folder record")),
        (VerbKind::Agent, None) => match record {
            Some(FolderRecord { zone, request: Some(request), .. }) => Ok(format!("{zone}/{request}")),
            Some(FolderRecord { zone, .. }) => Err(not_a_request_folder(
                verb.name,
                format!("this is a zone folder (zone {zone}): agent verbs run in a request folder"),
            )),
            None => Err(not_a_request_folder(verb.name, "this directory is not in a Wuji folder".to_string())),
        },
        (VerbKind::Harness, Some(actor)) if !actor.is_empty() => Ok(actor.to_string()),
        (VerbKind::Harness, _) => Err(usage("--actor <name> is required")),
        (VerbKind::Hook, None) => Ok("git".to_string()),
        (VerbKind::Hook, Some(_)) => Err(usage("hook verbs are run by git and take no --actor")),
        (VerbKind::ReadOnly, _) | (VerbKind::Setup, None) => Ok(String::new()),
        (VerbKind::Setup, Some(_)) => Err(usage("install and uninstall take no --actor")),
    }
}

fn not_a_request_folder(verb: &str, why: String) -> Report {
    Report {
        verb: verb.to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines: vec![why, "nothing ran".to_string()],
        owner: Some("the harness that makes Wuji folders".to_string()),
        next: format!("run ccwuji {verb} inside a request folder Wuji made"),
        fields: Vec::new(),
    }
}
