use crate::support::{commit, Fixture};
use oplog::{read_wuji_trailers, ChangeIdError, WujiTrailerError};
use testkit::{raw_git, RawGitOpts};

#[test]
fn read_old_trailers_from_real_commits() {
    let rows = [
        (
            "old spellings",
            "Mortar-Change-Id: kkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkk\nMortar-Zone: z\nMortar-Request: r",
            Some(("kkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkk", Some("z"), Some("r"))),
        ),
        (
            "wuji spellings win",
            "Wuji-Change-Id: kkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkk\nMortar-Change-Id: zzzzzzzzzzzzzzzzzzzzzzzzzzzzzzzz\nWuji-Zone: new-zone\nMortar-Zone: old-zone\nWuji-Request: new-request\nMortar-Request: old-request",
            Some(("kkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkk", Some("new-zone"), Some("new-request"))),
        ),
        (
            "malformed old id loses to wuji",
            "Wuji-Change-Id: kkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkk\nMortar-Change-Id: abc",
            Some(("kkkkkkkkkkkkkkkkkkkkkkkkkkkkkkkk", None, None)),
        ),
        ("malformed old id alone", "Mortar-Change-Id: abc", None),
    ];
    let mut failed = Vec::new();
    for (name, trailers, expected) in rows {
        let result = std::panic::catch_unwind(|| {
            let f = Fixture::new();
            let oid = commit(&f.git, &format!("test commit\n\n{trailers}"), &[]);
            let output = raw_git(&f.repo.path, &["show", "-s", "--format=%B", oid.as_str()], &RawGitOpts::default());
            let message = String::from_utf8(output.stdout).unwrap();
            match (read_wuji_trailers(&f.git, &message), expected) {
                (Ok(actual), Some((id, zone, request))) => {
                    assert_eq!(actual.change_id.as_ref().map(|value| value.as_str()), Some(id), "{name}");
                    assert_eq!(actual.zone.as_deref(), zone, "{name}");
                    assert_eq!(actual.request.as_deref(), request, "{name}");
                }
                (actual, expected) => assert!(
                    expected.is_none()
                        && matches!(&actual, Err(WujiTrailerError::ChangeId(ChangeIdError::Malformed { text, .. })) if text == "abc"),
                    "{name}: got {actual:?}, expected {expected:?}"
                ),
            }
        });
        match result {
            Ok(()) => eprintln!("{name}: passed"),
            Err(_) => {
                eprintln!("{name}: failed");
                failed.push(name);
            }
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
