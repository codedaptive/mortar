//! Step 1's set-up, shared by steps 1-4. Real repositories and processes: step 1
//! (flow/run_flow.rs) runs it on every drive.

use std::path::PathBuf;

use super::{harness_ccwuji, Stage};
use crate::report::Checks;
use crate::world::World;

const INIT: &[&str] = &[
    "init", "--origin", "main", "--integration", "integration", "--remote", "origin", "--zone", "a=src/a", "--zone",
    "b=src/b", "--root-file", "Cargo.toml", "--require-none",
];

/// In the working repository: `ccwuji init` with the rule that requires no evidence (steps 1-4 land and publish
/// without recording any), `ccwuji guard install`, then the folders of zones a and b at
/// `<root>/zone-a` and `<root>/zone-b`, one check line each. None when init or a zone folder failed; a guard that did
/// not install fails its line and the set-up goes on, since the flow does not rely on it (step 2 tests it).
pub fn stage_new(world: &World, checks: &mut Checks) -> Option<Stage> {
    let init = harness_ccwuji(world, INIT);
    let did = "set-up: ccwuji init --actor accept --origin main --integration integration --remote origin --zone a=src/a \
               --zone b=src/b --root-file Cargo.toml --require-none";
    let initialised = checks.check(did, init.is(0, "written"), &init.saw);
    let guard = harness_ccwuji(world, &["guard", "install"]);
    checks.check("set-up: ccwuji guard install --actor accept", guard.is(0, "installed"), &guard.saw);
    let zone_a = zone_folder(world, checks, "a");
    let zone_b = zone_folder(world, checks, "b");
    initialised.then_some(())?;
    Some(Stage { zone_a: zone_a?, zone_b: zone_b? })
}

/// `ccwuji folder zone <zone> <root>/zone-<zone>`, one check line; the folder when it was made.
/// Init makes no zone branch: folder zone starts it at the origin branch's tip.
fn zone_folder(world: &World, checks: &mut Checks, zone: &str) -> Option<PathBuf> {
    let path = world.root.join(format!("zone-{zone}"));
    let made = harness_ccwuji(world, &["folder", "zone", zone, &path.to_string_lossy()]);
    let did = format!("set-up: ccwuji folder zone {zone} <root>/zone-{zone} --actor accept");
    checks.check(&did, made.is(0, "made"), &made.saw).then_some(path)
}
