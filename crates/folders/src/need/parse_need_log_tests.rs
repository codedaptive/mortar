use super::need_log::NeedLog;
use super::need_record::NeedRecord;
use super::parse_need_log::parse_need_log;

#[test]
fn parse_need_log_cases() {
    let first = r#"{"time":1,"zone":"red","request":"one","path":"needed","gap":true,"actor":"bilby"}"#;
    let second = r#"{"time":2,"zone":"blue","request":null,"path":"Cargo.toml","gap":false,"actor":"simms"}"#;
    let records = vec![
        NeedRecord { time: 1, zone: "red".into(), request: Some("one".into()), path: "needed".into(), gap: true, actor: "bilby".into() },
        NeedRecord { time: 2, zone: "blue".into(), request: None, path: "Cargo.toml".into(), gap: false, actor: "simms".into() },
    ];
    let bad = [
        ("bad JSON", "garbage"),
        ("torn", r#"{"time":1,"zone":"red""#),
        ("gap type", r#"{"time":1,"zone":"red","request":"one","path":"needed","gap":"yes","actor":"bilby"}"#),
        ("negative time", r#"{"time":-1,"zone":"red","request":"one","path":"needed","gap":true,"actor":"bilby"}"#),
        ("string time", r#"{"time":"1","zone":"red","request":"one","path":"needed","gap":true,"actor":"bilby"}"#),
        ("missing", r#"{"time":1,"zone":"red","request":"one","path":"needed","gap":true}"#),
        ("extra", r#"{"time":1,"zone":"red","request":"one","path":"needed","gap":true,"actor":"bilby","extra":1}"#),
        ("repeated", r#"{"time":1,"zone":"red","request":"one","path":"needed","gap":true,"actor":"bilby","zone":"red"}"#),
    ];
    for (name, line) in bad {
        let text = format!("{first}\n{line}\n{second}\n");
        assert_eq!(parse_need_log(&text), NeedLog { records: records.clone(), unreadable: 1 }, "{name}");
    }
    for (name, text, expected) in [
        ("empty", String::new(), NeedLog::default()),
        ("good and blank", format!("\n  \t\n{first}\n{second}\n\n"), NeedLog { records: records.clone(), unreadable: 0 }),
        ("torn tail", format!("{first}\n{{\"time\":2"), NeedLog { records: vec![records[0].clone()], unreadable: 1 }),
    ] {
        assert_eq!(parse_need_log(&text), expected, "{name}");
    }
}
