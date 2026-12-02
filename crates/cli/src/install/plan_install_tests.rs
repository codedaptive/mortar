//! Tests of plan_install (SPEC-cli 07 items 1 and 6): the order of steps and items, the refusal order (placement,
//! skills), no second name, the "not on PATH" item and the next step.

use std::path::PathBuf;

use super::{plan_install, BinaryAt, InstallFacts, InstallItem, InstallPaths, InstallStep, SkillAt, HARNESSES};

const SKILL: &str = "/h/.claude/skills/ccwuji/SKILL.md";
const INIT: &str = "ccwuji init, in the repository Wuji is to keep";
const UNREACHABLE: &str =
    "ccwuji cannot be found by name, and the guard hooks, which exec ccwuji, refuse every move they guard";

fn paths() -> InstallPaths {
    InstallPaths {
        bin_dir: PathBuf::from("/h/.local/bin"),
        ccwuji: PathBuf::from("/h/.local/bin/ccwuji"),
        state_dir: PathBuf::from("/h/.local/state/ccwuji"),
        record: PathBuf::from("/h/.local/state/ccwuji/install.json"),
    }
}

fn facts() -> InstallFacts {
    InstallFacts {
        this: Some(PathBuf::from("/src/ccwuji")),
        this_hash: Some("0123456789abcdef".to_string()),
        binary_at: BinaryAt::Absent,
        first_ccwuji: None,
        bin_at: Some(0),
        exe_dir: Some(PathBuf::from("/src")),
        detected: vec![&HARNESSES[0]],
        skills: vec![(&HARNESSES[0], PathBuf::from(SKILL), SkillAt::Absent)],
        record: Vec::new(),
    }
}

fn actions(items: &[InstallItem]) -> Vec<&str> {
    items.iter().map(|item| item.action.as_str()).collect()
}

#[test]
fn a_fresh_install_places_the_one_name_and_writes_the_skill() {
    let plan = plan_install(&facts(), &paths(), None, &[&HARNESSES[0]], None).unwrap();
    assert_eq!(
        plan.steps[0],
        InstallStep::PlaceBinary { from: PathBuf::from("/src/ccwuji"), to: PathBuf::from("/h/.local/bin/ccwuji") }
    );
    let [_, InstallStep::WriteSkill { path, text }] = plan.steps.as_slice() else {
        panic!("two steps, placement then the skill: {:?}", plan.steps);
    };
    assert_eq!(*path, PathBuf::from(SKILL));
    assert!(text.contains("`ccwuji status`"), "{text}");
    assert_eq!(actions(&plan.items), ["placed", "written"]);
    assert_eq!(plan.next, INIT);
}

#[test]
fn placement_refuses_before_the_skills() {
    let mut facts = facts();
    facts.binary_at = BinaryAt::Foreign;
    facts.skills[0].2 = SkillAt::NotFile;
    let report = plan_install(&facts, &paths(), None, &[&HARNESSES[0]], None).unwrap_err();
    assert_eq!(report.lines[0], "/h/.local/bin/ccwuji is another program, not Wuji");
}

#[test]
fn the_skills_refuse_last() {
    let mut facts = facts();
    facts.skills[0].2 = SkillAt::NotFile;
    let report = plan_install(&facts, &paths(), None, &[&HARNESSES[0]], None).unwrap_err();
    assert_eq!(report.lines[0], format!("{SKILL} is not Wuji's skill file"));
}

#[test]
fn local_bin_off_path_adds_the_item_and_the_next_step() {
    let mut facts = facts();
    facts.bin_at = None;
    let note = Some("none picked".to_string());
    let plan = plan_install(&facts, &paths(), None, &[&HARNESSES[0]], note).unwrap();
    assert_eq!(actions(&plan.items), ["placed", "written", "wiring skipped", "not on PATH"]);
    let last = plan.items.last().unwrap();
    assert_eq!(last.path, PathBuf::from("/h/.local/bin"));
    assert_eq!(last.note, UNREACHABLE);
    assert_eq!(plan.next, "add /h/.local/bin to PATH");
}

/// One case of a skipped placement: what install found, then the report it gives.
struct Skipped {
    first_ccwuji: Option<(&'static str, bool)>,
    exe_dir: Option<&'static str>,
    actions: &'static [&'static str],
    last_path: &'static str,
    last_note: String,
    next: &'static str,
}

#[test]
fn a_skipped_placement_names_the_package_bin_folder_unless_ccwuji_on_path_is_this_binary() {
    let off = format!("no ccwuji on PATH is this binary: {UNREACHABLE}");
    let not_on_path: &[&str] = &["skipped", "written", "not on PATH"];
    let rows = [
        Skipped { first_ccwuji: None, exe_dir: Some("/src"), actions: not_on_path, last_path: "/src",
            last_note: off.clone(), next: "add /src to PATH" },
        Skipped { first_ccwuji: Some(("/usr/bin/ccwuji", false)), exe_dir: Some("/src"), actions: not_on_path,
            last_path: "/src", last_note: off.clone(), next: "add /src to PATH" },
        Skipped { first_ccwuji: None, exe_dir: None, actions: not_on_path, last_path: "", last_note: off.clone(),
            next: "add the package's bin folder to PATH" },
        Skipped { first_ccwuji: Some(("/opt/homebrew/bin/ccwuji", true)), exe_dir: Some("/opt/homebrew/bin"),
            actions: &["skipped", "written"], last_path: SKILL, last_note: "claude".to_string(), next: INIT },
    ];
    for row in rows {
        let mut facts = facts();
        // `~/.local/bin` off PATH is no matter when nothing is placed there.
        facts.bin_at = None;
        facts.first_ccwuji = row.first_ccwuji.map(|(path, this)| (PathBuf::from(path), this));
        facts.exe_dir = row.exe_dir.map(PathBuf::from);
        let plan = plan_install(&facts, &paths(), Some("--no-place".to_string()), &[&HARNESSES[0]], None).unwrap();
        let case = format!("{:?} {:?}", row.first_ccwuji, row.exe_dir);
        assert!(matches!(plan.steps.as_slice(), [InstallStep::WriteSkill { .. }]), "{case}: {:?}", plan.steps);
        assert_eq!(actions(&plan.items), row.actions, "{case}");
        let last = plan.items.last().unwrap();
        assert_eq!((last.path.to_str().unwrap(), last.note.as_str()), (row.last_path, row.last_note.as_str()), "{case}");
        assert_eq!(plan.next, row.next, "{case}");
    }
}

#[test]
fn nothing_to_do_has_no_step() {
    let mut facts = facts();
    facts.binary_at = BinaryAt::Same;
    let plan = plan_install(&facts, &paths(), None, &[], None).unwrap();
    assert!(plan.steps.is_empty());
    assert_eq!(actions(&plan.items), ["unchanged"]);
    assert_eq!(plan.next, INIT);
}
