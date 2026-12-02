//! skill_path: Where a harness's Wuji skill file goes (spec 07 item 4's table).

use std::path::{Path, PathBuf};

use super::{HarnessSpec, SkillLocation};

/// (home for Global, project for Local)/`harness.skills`/ccwuji/SKILL.md, joined component by component (the
/// skills folder's `/`-separated parts included), so every separator is the platform's own.
pub fn skill_path(harness: &HarnessSpec, location: SkillLocation, home: &Path, project: &Path) -> PathBuf {
    let mut path = match location {
        SkillLocation::Global => home,
        SkillLocation::Local => project,
    }
    .to_path_buf();
    path.extend(harness.skills.split('/'));
    path.extend(["ccwuji", "SKILL.md"]);
    path
}
