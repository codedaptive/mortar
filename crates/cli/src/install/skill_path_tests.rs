//! skill_path: spec 07 item 4's table, global under HOME and local under the project.

use std::path::{Path, PathBuf};

use super::{skill_path, SkillLocation, HARNESSES};

fn under(base: &str, parts: &[&str]) -> PathBuf {
    parts.iter().fold(PathBuf::from(base), |path, part| path.join(part))
}

#[test]
fn skill_path_is_under_home_or_the_project() {
    let (home, project) = ("/home/ana", "/work/repo");
    let rows = [
        (0, SkillLocation::Global, under(home, &[".claude", "skills", "ccwuji", "SKILL.md"])),
        (1, SkillLocation::Global, under(home, &[".agents", "skills", "ccwuji", "SKILL.md"])),
        (2, SkillLocation::Global, under(home, &[".cursor", "skills", "ccwuji", "SKILL.md"])),
        (0, SkillLocation::Local, under(project, &[".claude", "skills", "ccwuji", "SKILL.md"])),
        (1, SkillLocation::Local, under(project, &[".agents", "skills", "ccwuji", "SKILL.md"])),
        (2, SkillLocation::Local, under(project, &[".cursor", "skills", "ccwuji", "SKILL.md"])),
    ];
    for (index, location, expected) in rows {
        let got = skill_path(&HARNESSES[index], location, Path::new(home), Path::new(project));
        assert_eq!(got, expected, "harness {index}, {location:?}");
        assert_eq!(got.to_str(), expected.to_str(), "harness {index}, {location:?}: separators");
    }
}
