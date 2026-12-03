use super::encode_need_line::encode_need_line;
use super::need_record::NeedRecord;
use super::parse_need_log::parse_need_log;

#[test]
fn encode_need_line_cases() {
    let rows = [
        (Some("req-1"), "needed", "bilby", r#"{"time":1764633600,"zone":"kit/zone","request":"req-1","path":"needed","gap":true,"actor":"bilby"}"#),
        (None, "needed", "bilby", r#"{"time":1764633600,"zone":"kit/zone","request":null,"path":"needed","gap":true,"actor":"bilby"}"#),
        (Some("req-1"), "a\"b\nc", "bilby", r#"{"time":1764633600,"zone":"kit/zone","request":"req-1","path":"a\"b\nc","gap":true,"actor":"bilby"}"#),
    ];
    let mut records = Vec::new();
    let mut lines = Vec::new();
    for (request, path, actor, expected) in rows {
        let record = NeedRecord { time: 1764633600, zone: "kit/zone".into(), request: request.map(str::to_owned),
            path: path.into(), gap: true, actor: actor.into() };
        let line = encode_need_line(&record);
        assert_eq!(line, expected, "path {path:?}");
        records.push(record);
        lines.push(line);
    }
    let parsed = parse_need_log(&(lines.join("\n") + "\n"));
    assert_eq!(parsed.records, records);
    assert_eq!(parsed.unreadable, 0);
}
