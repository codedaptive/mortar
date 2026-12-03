//! evidence_refusal_report: each refusal for land, publish and publish --no-push, with the exit, outcome, lines,
//! owner, next and fields written out from SPEC-land 10 and the function's contract.

use gitio::Oid;
use land::LandRefs;

use super::{evidence_refusal_report, EvidenceRefusal};
use crate::report::{ExitCode, OutValue, Report};

const C: &str = "cccccccccccccccccccccccccccccccccccccccc";
const F: &str = "ffffffffffffffffffffffffffffffffffffffff";
const RULE_NEXT: &str = "set one with ccwuji init --require-land <name> --require-publish <name> --replace, or \
                         --require-none";

fn refs() -> LandRefs {
    LandRefs { origin_branch: "main".into(), integration_branch: "integration".into(), remote: "origin".into() }
}

fn names() -> Vec<String> {
    vec!["approval".to_string(), "ccjin-proven".to_string()]
}

fn text(name: &str, value: &str) -> (String, OutValue) {
    (name.to_string(), OutValue::Text(value.to_string()))
}

fn missing() -> (String, OutValue) {
    ("missing".to_string(), OutValue::Texts(names()))
}

fn pushed() -> (String, OutValue) {
    ("pushed".to_string(), OutValue::Bool(false))
}

fn want(
    verb: &str,
    outcome: &str,
    lines: &[&str],
    owner: &str,
    next: &str,
    fields: Vec<(String, OutValue)>,
) -> Report {
    Report {
        verb: verb.to_string(),
        exit: ExitCode::Refused,
        outcome: outcome.to_string(),
        lines: lines.iter().map(|line| line.to_string()).collect(),
        owner: Some(owner.to_string()),
        next: next.to_string(),
        fields,
    }
}

#[test]
fn each_refusal_is_reported_for_its_verb() {
    let gap = EvidenceRefusal::EvidenceMissing { commit: Oid::parse(C).unwrap(), names: names() };
    let unevidenced = EvidenceRefusal::OriginUnevidenced { found: Oid::parse(F).unwrap(), names: names() };
    let owner = "whoever sets up Wuji in this repository";
    let rule_set = "no evidence rule is set";
    let reviewer = format!("whoever proves and reviews {C}");
    let gap_line = |so: &str| format!("{C} lacks the evidence approval, ccjin-proven, so {so}");
    let gap_next = |then: &str| {
        format!("record each with ccwuji evidence add <name> {C} --actor <name> once it is proven, then {then}")
    };
    let gap_fields = |extra: Vec<(String, OutValue)>| {
        let mut fields = vec![text("commit", C), missing()];
        fields.extend(extra);
        fields
    };
    let moved = format!("origin's main was moved to {F}, published without the evidence approval, ccjin-proven");
    let stays = "the local main stays where it was and nothing was backed out, so the landing is still in flight";
    let unevidenced_next = |then: &str| {
        format!(
            "record them with ccwuji evidence add <name> {F} --actor <name> once it is proven, or ask whoever pushed \
             it, then {then} again"
        )
    };
    let pusher = format!("whoever pushed {F} to origin");
    let rows: Vec<(&str, EvidenceRefusal, Option<bool>, Report)> = vec![
        (
            "land, no rule",
            EvidenceRefusal::NoRule,
            None,
            want("land", "no-evidence-rule", &[rule_set, "nothing was landed"], owner, RULE_NEXT, Vec::new()),
        ),
        (
            "publish, no rule",
            EvidenceRefusal::NoRule,
            Some(true),
            want("publish", "no-evidence-rule", &[rule_set, "nothing was published"], owner, RULE_NEXT, vec![pushed()]),
        ),
        (
            "land, evidence missing",
            gap.clone(),
            None,
            want(
                "land",
                "evidence-missing",
                &[&gap_line("nothing was landed and integration was not moved")],
                &reviewer,
                &gap_next(&format!("ccwuji land {C} --actor <name>")),
                gap_fields(Vec::new()),
            ),
        ),
        (
            "publish, evidence missing",
            gap.clone(),
            Some(true),
            want(
                "publish",
                "evidence-missing",
                &[&gap_line("nothing was pushed or moved")],
                &reviewer,
                &gap_next("ccwuji publish --actor <name>"),
                gap_fields(vec![pushed()]),
            ),
        ),
        (
            "publish --no-push, evidence missing",
            gap,
            Some(false),
            want(
                "publish",
                "evidence-missing",
                &[&gap_line("nothing was pushed or moved")],
                &reviewer,
                &gap_next("ccwuji publish --no-push --actor <name>"),
                gap_fields(vec![pushed()]),
            ),
        ),
        (
            "publish, origin unevidenced",
            unevidenced,
            Some(true),
            want(
                "publish",
                "origin-unevidenced",
                &[&moved, stays],
                &pusher,
                &unevidenced_next("ccwuji publish --actor <name>"),
                vec![text("found", F), missing(), pushed()],
            ),
        ),
    ];
    for (name, refusal, publish, expected) in rows {
        assert_eq!(evidence_refusal_report(&refusal, publish, &refs()), expected, "{name}");
    }
}
