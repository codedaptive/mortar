//! evidence_list_report: the answer of `ccwuji evidence list`: a commit's evidence, then what the config's rule still
//! needs for it (SPEC-cli 06; SPEC-land 10 "The rule").

use gitio::Oid;
use land::{missing_names, EvidenceEntry, EvidenceRule};
use oplog::write_json_string;

use super::record_json;
use crate::landing::{NO_EVIDENCE_REQUIRED, NO_RULE_NEXT, NO_RULE_SET};
use crate::report::{ExitCode, OutValue, Report};

/// Exit 0, outcome "listed". Lines: "evidence for <commit>"; one per readable record (name, actor, time, and the
/// detail when it has one), one per unreadable entry (name and why; it counts as missing), or a line saying there is
/// none; then:
/// - no rule: NO_RULE_SET, next NO_RULE_NEXT, field `missing` null;
/// - both lists empty: NO_EVIDENCE_REQUIRED, `missing` [];
/// - else each name of the rule's `land` list, then of its `publish` list, that no readable record carries, a name in
///   both lists once, under land; each line names its stage, and next says how to record one. None missing: a line
///   saying so.
///
/// Field `records`: each readable record's object (record_json), in `entries`' order; `missing`: `{name, stage}`
/// objects, stage "land" or "publish". Next is "nothing to do" when nothing is missing.
pub fn evidence_list_report(commit: &Oid, entries: &[EvidenceEntry], rule: Option<&EvidenceRule>) -> Report {
    let mut lines = vec![format!("evidence for {commit}")];
    lines.extend(entries.iter().map(entry_line));
    if entries.is_empty() {
        lines.push("no evidence is recorded for this commit".to_string());
    }
    let records =
        entries.iter().filter_map(|entry| if let EvidenceEntry::Record(record) = entry { Some(record) } else { None });
    let mut fields = vec![("records".to_string(), OutValue::Raw(records.map(record_json).collect()))];
    let mut next = "nothing to do".to_string();
    match rule {
        None => {
            lines.push(NO_RULE_SET.to_string());
            next = NO_RULE_NEXT.to_string();
            fields.push(("missing".to_string(), OutValue::Null));
        }
        Some(rule) if rule.land.is_empty() && rule.publish.is_empty() => {
            lines.push(NO_EVIDENCE_REQUIRED.to_string());
            fields.push(("missing".to_string(), OutValue::Raw(Vec::new())));
        }
        Some(rule) => {
            let missing = missing_by_stage(rule, entries);
            if missing.is_empty() {
                lines.push("nothing missing: every name the rule asks for is recorded".to_string());
            } else {
                next = format!("record each missing name once it holds: ccwuji evidence add <name> {commit} --actor <name>");
            }
            lines.extend(missing.iter().map(|(name, stage)| format!("missing {name}, which {stage} checks")));
            fields.push(("missing".to_string(), OutValue::Raw(missing.iter().map(missing_json).collect())));
        }
    }
    Report {
        verb: "evidence".to_string(),
        exit: ExitCode::Done,
        outcome: "listed".to_string(),
        lines,
        owner: None,
        next,
        fields,
    }
}

fn entry_line(entry: &EvidenceEntry) -> String {
    match entry {
        EvidenceEntry::Record(record) if record.detail.is_empty() => {
            format!("{}: recorded by {} at {}", record.name, record.actor, record.time)
        }
        EvidenceEntry::Record(record) => {
            format!("{}: recorded by {} at {}; {}", record.name, record.actor, record.time, record.detail)
        }
        EvidenceEntry::Unreadable { name, why, .. } => format!("{name}: unreadable, so counted as missing: {why}"),
    }
}

/// The `land` names missing, then the `publish` names missing that `land` did not already list, with their stage.
fn missing_by_stage(rule: &EvidenceRule, entries: &[EvidenceEntry]) -> Vec<(String, &'static str)> {
    let land = missing_names(&rule.land, entries);
    let publish: Vec<String> =
        missing_names(&rule.publish, entries).into_iter().filter(|name| !land.contains(name)).collect();
    land.into_iter().map(|name| (name, "land")).chain(publish.into_iter().map(|name| (name, "publish"))).collect()
}

fn missing_json((name, stage): &(String, &'static str)) -> String {
    let mut out = String::from("{\"name\":");
    write_json_string(&mut out, name);
    out.push_str(",\"stage\":");
    write_json_string(&mut out, stage);
    out.push('}');
    out
}
