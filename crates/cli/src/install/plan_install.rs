//! plan_install: Install's whole plan: placement, the skills, every refusal before any step.
//! Pure: it decides from the facts install read. Placement is planned first and its refusal ends the plan there;
//! then the skills, whose refusal ends it.

use super::{plan_placement, plan_skills, skill_text, HarnessSpec, InstallFacts, InstallItem, InstallPaths, InstallPlan};
use crate::report::Report;

/// What an install left unreachable by name costs (SPEC-cli 07 item 6).
const UNREACHABLE: &str = "ccwuji cannot be found by name, and the guard hooks, which exec ccwuji, refuse every move \
                           they guard";

/// The plan, or the first refusal: placement's, then the skills'. Steps and items in that order. Then, when the
/// binary is placed and `~/.local/bin` is not on PATH, a "not on PATH" item for it and the next step to add it to
/// PATH; when placement is skipped and no `ccwuji` on PATH is this binary, a "not on PATH" item for the running
/// binary's folder and the next step to add that folder (the package's bin folder) to PATH. Else the next step is
/// "ccwuji init" in the repository Wuji is to keep.
pub fn plan_install(
    facts: &InstallFacts,
    paths: &InstallPaths,
    skip: Option<String>,
    chosen: &[&'static HarnessSpec],
    wiring_note: Option<String>,
) -> Result<InstallPlan, Report> {
    let (place_step, place_item) = plan_placement(facts, paths, skip.as_deref())?;
    let (skill_steps, skill_items) = plan_skills(facts, chosen, skill_text(), wiring_note)?;
    let unreachable = if skip.is_none() { placed_off_path(facts, paths) } else { unplaced_off_path(facts) };
    let steps = place_step.into_iter().chain(skill_steps).collect();
    let mut items = vec![place_item];
    items.extend(skill_items);
    let next = match unreachable {
        Some((item, next)) => {
            items.push(item);
            next
        }
        None => "ccwuji init, in the repository Wuji is to keep".to_string(),
    };
    Ok(InstallPlan { steps, items, next })
}

/// The binary is placed in `~/.local/bin`: its item and next step when that folder is not on PATH.
fn placed_off_path(facts: &InstallFacts, paths: &InstallPaths) -> Option<(InstallItem, String)> {
    facts.bin_at.is_none().then(|| {
        let item = InstallItem {
            action: "not on PATH".to_string(),
            path: paths.bin_dir.clone(),
            to: None,
            note: UNREACHABLE.to_string(),
        };
        (item, format!("add {} to PATH", paths.bin_dir.display()))
    })
}

/// Placement is skipped: the item and next step when no `ccwuji` on PATH is this binary. The folder named is the
/// running binary's, as given; unknown, the next step names the package's bin folder in words.
fn unplaced_off_path(facts: &InstallFacts) -> Option<(InstallItem, String)> {
    if matches!(facts.first_ccwuji, Some((_, true))) {
        return None;
    }
    let next = facts.exe_dir.as_ref().map_or_else(
        || "add the package's bin folder to PATH".to_string(),
        |dir| format!("add {} to PATH", dir.display()),
    );
    let item = InstallItem {
        action: "not on PATH".to_string(),
        path: facts.exe_dir.clone().unwrap_or_default(),
        to: None,
        note: format!("no ccwuji on PATH is this binary: {UNREACHABLE}"),
    };
    Some((item, next))
}
