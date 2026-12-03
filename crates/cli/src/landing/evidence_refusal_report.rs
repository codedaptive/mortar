//! evidence_refusal_report: the report of a `ccwuji land` or `ccwuji publish` that land refused under the
//! repository's evidence rule (SPEC-land 10, "The rule" and "Where it is checked").

use land::LandRefs;

use super::{EvidenceRefusal, NO_RULE_NEXT, NO_RULE_SET};
use crate::report::{ExitCode, OutValue, Report};

/// Who sets the config's rule, as the config refusal names them.
const RULE_OWNER: &str = "whoever sets up Wuji in this repository";

/// `publish` is None for `ccwuji land`, and Some(push) for `ccwuji publish`, push false under --no-push; a publish
/// report also ends its fields with `pushed`, false, since nothing was pushed. Every refusal is exit 3 (Refused):
/// - NoRule: outcome "no-evidence-rule", NO_RULE_SET then that nothing was landed (or published); next NO_RULE_NEXT;
///   no other fields.
/// - EvidenceMissing: outcome "evidence-missing", the commit and its missing names, and that nothing was landed with
///   integration not moved (publish: nothing was pushed or moved); owned by whoever proves and reviews the commit;
///   next records each name with `ccwuji evidence add` for that commit, then the same verb again (land names the
///   commit; publish keeps --no-push when given). Fields commit and missing (the names).
/// - OriginUnevidenced: outcome "origin-unevidenced", the remote's origin branch moved to `found` without the
///   names, the local origin branch kept, nothing backed out and the landing still in flight; owned by whoever
///   pushed `found`; next records the names for `found` or asks that pusher, then publishes again. Fields found and
///   missing.
pub(crate) fn evidence_refusal_report(refusal: &EvidenceRefusal, publish: Option<bool>, refs: &LandRefs) -> Report {
    let (verb, not_done, not_moved) = match publish {
        None => ("land", "nothing was landed", "nothing was landed and integration was not moved"),
        Some(_) => ("publish", "nothing was published", "nothing was pushed or moved"),
    };
    let repeat = |commit: String| match publish {
        None => format!("ccwuji land {commit} --actor <name>"),
        Some(true) => "ccwuji publish --actor <name>".to_string(),
        Some(false) => "ccwuji publish --no-push --actor <name>".to_string(),
    };
    let mut report = match refusal {
        EvidenceRefusal::NoRule => Report {
            outcome: "no-evidence-rule".to_string(),
            lines: vec![NO_RULE_SET.to_string(), not_done.to_string()],
            owner: Some(RULE_OWNER.to_string()),
            next: NO_RULE_NEXT.to_string(),
            ..refused(verb)
        },
        EvidenceRefusal::EvidenceMissing { commit, names } => Report {
            outcome: "evidence-missing".to_string(),
            lines: vec![format!("{commit} lacks the evidence {}, so {not_moved}", names.join(", "))],
            owner: Some(format!("whoever proves and reviews {commit}")),
            next: format!(
                "record each with ccwuji evidence add <name> {commit} --actor <name> once it is proven, then {}",
                repeat(commit.to_string())
            ),
            fields: vec![("commit".to_string(), OutValue::Text(commit.to_string())), missing(names)],
            ..refused(verb)
        },
        EvidenceRefusal::OriginUnevidenced { found, names } => {
            let (remote, origin_branch) = (&refs.remote, &refs.origin_branch);
            Report {
                outcome: "origin-unevidenced".to_string(),
                lines: vec![
                    format!(
                        "{remote}'s {origin_branch} was moved to {found}, published without the evidence {}",
                        names.join(", ")
                    ),
                    format!(
                        "the local {origin_branch} stays where it was and nothing was backed out, so the landing is \
                         still in flight"
                    ),
                ],
                owner: Some(format!("whoever pushed {found} to {remote}")),
                next: format!(
                    "record them with ccwuji evidence add <name> {found} --actor <name> once it is proven, or ask \
                     whoever pushed it, then {} again",
                    repeat(found.to_string())
                ),
                fields: vec![("found".to_string(), OutValue::Text(found.to_string())), missing(names)],
                ..refused(verb)
            }
        }
    };
    if publish.is_some() {
        report.fields.push(("pushed".to_string(), OutValue::Bool(false)));
    }
    report
}

/// The shape every evidence refusal shares; each arm sets its outcome, lines, owner, next and fields.
fn refused(verb: &str) -> Report {
    Report {
        verb: verb.to_string(),
        exit: ExitCode::Refused,
        outcome: String::new(),
        lines: Vec::new(),
        owner: None,
        next: String::new(),
        fields: Vec::new(),
    }
}

fn missing(names: &[String]) -> (String, OutValue) {
    ("missing".to_string(), OutValue::Texts(names.to_vec()))
}
