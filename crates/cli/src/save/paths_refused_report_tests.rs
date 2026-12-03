//! paths_refused_report: exit 3 refused, owned by this request; the moved line first, a line per refused path with
//! why, then nothing committed, the same line for join; next names need, save --path and taking it out, for join too;
//! --json refused_paths [{path, why}]. Unit tests: the report module is pure and used directly.

use std::path::PathBuf;

use snapshot::RefusedPath;

use super::paths_refused_report;
use crate::report::{ExitCode, OutValue, Report};

const NEXT: &str = "ccwuji need <path> when the request needs it, ccwuji save \"<sentence>\" --path <path> to save it \
                    as it is, or take it out of the folder";
const KEPT: &str = "nothing was committed and the branch did not move; the work is kept in the snapshot ref";
const MOVED: &str = "the snapshot ref moved as the work was saved first";

fn refused(path: &str, why: &str) -> RefusedPath {
    RefusedPath { path: PathBuf::from(path), why: why.to_string() }
}

#[test]
fn each_refused_path_is_a_line_and_an_object() {
    let two = vec![refused("new-root", "outside the request's paths"), refused("src/.env", "matches **/.env")];
    let rows: [(&str, Option<&str>, Vec<&str>); 3] = [
        (
            "save",
            None,
            vec!["refused: new-root (outside the request's paths)", "refused: src/.env (matches **/.env)", KEPT],
        ),
        (
            "save",
            Some(MOVED),
            vec![MOVED, "refused: new-root (outside the request's paths)", "refused: src/.env (matches **/.env)", KEPT],
        ),
        (
            "join",
            Some(MOVED),
            vec![MOVED, "refused: new-root (outside the request's paths)", "refused: src/.env (matches **/.env)", KEPT],
        ),
    ];
    for (verb, moved, lines) in rows {
        assert_eq!(
            paths_refused_report(verb, &two, moved),
            Report {
                verb: verb.to_string(),
                exit: ExitCode::Refused,
                outcome: "refused".to_string(),
                lines: lines.iter().map(|line| line.to_string()).collect(),
                owner: Some("this request".to_string()),
                next: NEXT.to_string(),
                fields: vec![(
                    "refused_paths".to_string(),
                    OutValue::Raw(vec![
                        r#"{"path":"new-root","why":"outside the request's paths"}"#.to_string(),
                        r#"{"path":"src/.env","why":"matches **/.env"}"#.to_string(),
                    ])
                )],
            },
            "{verb} {moved:?}"
        );
    }
}
