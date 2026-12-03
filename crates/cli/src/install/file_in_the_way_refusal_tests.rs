//! file_in_the_way_refusal: the state folder first, then each step's folder; the first with a file at it or at a
//! parent is refused, naming that file. The test HOME is `/h`; `kind` is a fake disk read from a literal map.
//! Paths stay literals with `/`: the code only takes parents and prints them, so they print the same on Windows.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use crate::report::{ExitCode, Report};

use super::{file_in_the_way_refusal, InstallStep};

/// A case: its name, what stands where (true for a folder), whether the binary and skill steps are planned, and the
/// report expected back.
type Case<'a> = (&'a str, &'a [(&'a str, bool)], bool, bool, Option<Report>);

/// install's refusal naming `file`, which stands where `dir` or a parent of it must be.
fn refused(file: &str, dir: &str) -> Option<Report> {
    Some(Report {
        verb: "install".to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines: vec![format!("{file} is not a folder, so install cannot make {dir}"), "nothing changed".to_string()],
        owner: Some(format!("whoever put {file} there")),
        next: format!("move {file} aside, then repeat the same command"),
        fields: Vec::new(),
    })
}

#[test]
fn the_first_folder_with_a_file_in_the_way_is_refused() {
    let folders = [("/", true), ("/h", true), ("/h/.local", true), ("/h/.claude", true)];
    let cases: &[Case] = &[
        ("nothing in the way", &folders, true, true, None),
        (
            "a file at the state folder's parent",
            &[("/h/.local/state", false)],
            false,
            false,
            Some(Report {
                verb: "install".to_string(),
                exit: ExitCode::Refused,
                outcome: "refused".to_string(),
                lines: vec![
                    "/h/.local/state is not a folder, so install cannot make /h/.local/state/ccwuji".to_string(),
                    "nothing changed".to_string(),
                ],
                owner: Some("whoever put /h/.local/state there".to_string()),
                next: "move /h/.local/state aside, then repeat the same command".to_string(),
                fields: Vec::new(),
            }),
        ),
        ("a file at the binary's folder", &[("/h/.local/bin", false)], true, false, refused("/h/.local/bin", "/h/.local/bin")),
        (
            "a file at the skill folder's parent",
            &[("/h/.claude/skills", false)],
            false,
            true,
            refused("/h/.claude/skills", "/h/.claude/skills/ccwuji"),
        ),
        (
            "files in the way of the state folder and the skill",
            &[("/h/.local/state", false), ("/h/.claude/skills", false)],
            true,
            true,
            refused("/h/.local/state", "/h/.local/state/ccwuji"),
        ),
    ];

    for (name, entries, binary, skill, expected) in cases {
        let kinds: HashMap<PathBuf, bool> = entries.iter().map(|(path, is_folder)| (PathBuf::from(path), *is_folder)).collect();
        let mut steps = Vec::new();
        if *binary {
            steps.push(InstallStep::PlaceBinary { from: "/src/ccwuji".into(), to: "/h/.local/bin/ccwuji".into() });
        }
        if *skill {
            steps.push(InstallStep::WriteSkill { path: "/h/.claude/skills/ccwuji/SKILL.md".into(), text: "skill".to_string() });
        }
        let got = file_in_the_way_refusal(Path::new("/h/.local/state/ccwuji"), &steps, &|path| kinds.get(path).copied());
        assert_eq!(&got, expected, "{name}");
    }
}
