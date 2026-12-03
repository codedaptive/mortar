//! file_in_the_way_refusal: install's refusal of something not a folder where a folder it must make, or a parent of
//! one, must be. It reads no disk: the caller passes `kind`, its reading of the disk.

use std::path::Path;

use crate::report::{ExitCode, Report};

use super::{file_in_the_way, InstallStep};

/// The folders install must make are `state_dir`, then the folder of each step's path, in that order. For the first
/// with something not a folder standing at it or at a parent (file_in_the_way, given `kind`: None where nothing
/// stands, Some(true) for a folder, Some(false) for anything else), the refusal (exit 3) naming that path, owned by
/// whoever put it there. None when nothing is in the way.
pub fn file_in_the_way_refusal(
    state_dir: &Path,
    steps: &[InstallStep],
    kind: &dyn Fn(&Path) -> Option<bool>,
) -> Option<Report> {
    let step_dirs = steps.iter().filter_map(|step| match step {
        InstallStep::PlaceBinary { to, .. } => to.parent(),
        InstallStep::WriteSkill { path, .. } => path.parent(),
    });
    std::iter::once(state_dir).chain(step_dirs).find_map(|dir| {
        file_in_the_way(dir, kind).map(|file| {
            let file = file.display();
            Report {
                verb: "install".to_string(),
                exit: ExitCode::Refused,
                outcome: "refused".to_string(),
                lines: vec![
                    format!("{file} is not a folder, so install cannot make {}", dir.display()),
                    "nothing changed".to_string(),
                ],
                owner: Some(format!("whoever put {file} there")),
                next: format!("move {file} aside, then repeat the same command"),
                fields: Vec::new(),
            }
        })
    })
}
