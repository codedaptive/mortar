//! evidence_error_report: the refusals record_evidence makes before git as exit 3, its git failure as exit 5.

use gitio::GitError;
use land::EvidenceError;

use super::evidence_error_report;
use crate::report::ExitCode;

#[test]
fn evidence_error_report_refuses_bad_words_and_fails_on_git() {
    let rows = [
        (
            EvidenceError::BadName { name: "Approval".to_string() },
            ExitCode::Refused,
            "refused",
            "\"Approval\" is not an evidence name (lowercase letters, digits and -, 1 to 40 characters); nothing was \
             recorded",
            "name the evidence with lowercase letters, digits and -, 1 to 40 characters, then repeat",
        ),
        (
            EvidenceError::BadDetail { detail: "a\nb".to_string() },
            ExitCode::Refused,
            "refused",
            "the detail \"a\\nb\" holds a line break, but a detail is one line; nothing was recorded",
            "give the detail as one line, then repeat",
        ),
        (
            EvidenceError::Git(GitError::refusal(Vec::new(), "bad object")),
            ExitCode::Failure,
            "failed",
            "evidence git: git: no exit code: bad object",
            "repeat the same command",
        ),
    ];
    for (error, exit, outcome, line, next) in rows {
        let report = evidence_error_report(&error);
        assert_eq!(
            (report.verb.as_str(), report.exit, report.outcome.as_str(), report.lines, report.owner, report.next),
            ("evidence", exit, outcome, vec![line.to_string()], None, next.to_string()),
            "{error:?}"
        );
        assert!(report.fields.is_empty(), "{error:?}");
    }
}
