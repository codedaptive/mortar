//! render_json: one line, keys verb, ok, outcome, exit, next, lines, owner, then the fields in order.

use super::{render_json, ExitCode, OutValue, Report};
use crate::savings::Savings;

fn report(exit: ExitCode, outcome: &str) -> Report {
    Report {
        verb: "init".to_string(),
        exit,
        outcome: outcome.to_string(),
        lines: vec!["one".to_string(), "two \"q\"".to_string()],
        owner: None,
        next: "ccwuji init".to_string(),
        fields: Vec::new(),
    }
}

#[test]
fn done_report_with_null_owner() {
    assert_eq!(
        render_json(&report(ExitCode::Done, "written")),
        "{\"verb\":\"init\",\"ok\":true,\"outcome\":\"written\",\"exit\":0,\"next\":\"ccwuji init\",\
         \"lines\":[\"one\",\"two \\\"q\\\"\"],\"owner\":null}\n"
    );
}

#[test]
fn refusal_shows_owner_and_is_not_ok() {
    let mut refused = report(ExitCode::Refused, "refused");
    refused.lines = Vec::new();
    refused.owner = Some("the existing config".to_string());
    assert_eq!(
        render_json(&refused),
        "{\"verb\":\"init\",\"ok\":false,\"outcome\":\"refused\",\"exit\":3,\"next\":\"ccwuji init\",\
         \"lines\":[],\"owner\":\"the existing config\"}\n"
    );
}

#[test]
fn every_exit_code_is_its_number() {
    let codes = [
        (ExitCode::Done, "0"),
        (ExitCode::Conflict, "1"),
        (ExitCode::Usage, "2"),
        (ExitCode::Refused, "3"),
        (ExitCode::Busy, "4"),
        (ExitCode::Failure, "5"),
    ];
    for (code, number) in codes {
        let text = render_json(&report(code, "x"));
        assert!(text.contains(&format!(",\"exit\":{number},")), "{text}");
    }
}

#[test]
fn fields_follow_owner_in_order_with_each_value_kind() {
    let mut busy = report(ExitCode::Busy, "busy");
    busy.verb = String::new();
    busy.lines = Vec::new();
    busy.fields = vec![
        ("holder_host".to_string(), OutValue::Text("h\n1".to_string())),
        ("holder_pid".to_string(), OutValue::Number(42)),
        ("stale".to_string(), OutValue::Bool(false)),
        ("fresh".to_string(), OutValue::Bool(true)),
        ("key".to_string(), OutValue::Null),
        ("paths".to_string(), OutValue::Texts(vec!["a".to_string(), "b".to_string()])),
        (
            "step".to_string(),
            OutValue::Object(vec![
                ("number".to_string(), OutValue::Number(2)),
                ("commit".to_string(), OutValue::Text("c\"1".to_string())),
            ]),
        ),
    ];
    assert_eq!(
        render_json(&busy),
        "{\"verb\":\"\",\"ok\":false,\"outcome\":\"busy\",\"exit\":4,\"next\":\"ccwuji init\",\"lines\":[],\
         \"owner\":null,\"holder_host\":\"h\\n1\",\"holder_pid\":42,\"stale\":false,\"fresh\":true,\
         \"key\":null,\"paths\":[\"a\",\"b\"],\"step\":{\"number\":2,\"commit\":\"c\\\"1\"}}\n"
    );
}

#[test]
fn a_raw_field_writes_its_values_as_they_are() {
    let mut listed = report(ExitCode::Done, "listed");
    listed.lines = Vec::new();
    listed.fields = vec![
        ("records".to_string(), OutValue::Raw(vec!["{\"op_id\":\"a\"}".to_string(), "[1,null]".to_string()])),
        ("none".to_string(), OutValue::Raw(Vec::new())),
    ];
    assert_eq!(
        render_json(&listed),
        "{\"verb\":\"init\",\"ok\":true,\"outcome\":\"listed\",\"exit\":0,\"next\":\"ccwuji init\",\"lines\":[],\
         \"owner\":null,\"records\":[{\"op_id\":\"a\"},[1,null]],\"none\":[]}\n"
    );
}

#[test]
fn a_saved_field_is_the_savings_object_with_the_body_chars() {
    // Plain body "one\n" + "two \"q\"\n" + "next: ccwuji init\n" is 4 + 8 + 18 = 30 chars.
    let mut done = report(ExitCode::Done, "clean");
    let savings = Savings { baseline: "git status --short over this folder".to_string(), baseline_chars: 400 };
    done.fields = vec![
        ("zone".to_string(), OutValue::Text("z".to_string())),
        ("savings".to_string(), OutValue::Saved(savings)),
    ];
    assert_eq!(
        render_json(&done),
        "{\"verb\":\"init\",\"ok\":true,\"outcome\":\"clean\",\"exit\":0,\"next\":\"ccwuji init\",\
         \"lines\":[\"one\",\"two \\\"q\\\"\"],\"owner\":null,\"zone\":\"z\",\"savings\":{\"baseline\":\
         \"git status --short over this folder\",\"baselineChars\":400,\"outputChars\":30}}\n"
    );
}
