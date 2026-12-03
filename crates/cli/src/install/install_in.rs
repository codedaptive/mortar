//! install_in: `ccwuji install` against a given environment. Every refusal comes before the first write: a file
//! where the record's folder must be (checked first, so every platform refuses alike), an unreadable record, the
//! harness choice (--target, the picker), the plan's refusals (placement, skills), a file where a step's folder must
//! be, and a path the record cannot hold (its own included). A plan with no step writes nothing. Else the record's
//! folder is made (if it cannot be, those made for it are removed, nothing placed), then the steps are applied. If a
//! step failed before any applied, the made folders are removed again and no record is written. Otherwise, if any
//! folder was made or step applied, the record is written last, even after a failed step, so uninstall finds it all;
//! the failure names each recorded path (apply_failure): a repeat finishes, or `ccwuji uninstall` removes them.
//! Only a failed record write leaves paths unrecorded (it lists them), besides folders a failure left (each named).
//! No sibling test: it touches the disk; the install integration tests in install/integration/ cover it.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use crate::home::HOME_VAR;
use crate::report::{failure_report, ExitCode, Report};

use super::{
    apply_failure, apply_install, choose_harnesses, encode_record, file_in_the_way_refusal, install_paths_for,
    install_report, make_dirs, merge_record, placement_skip, plan_install, random_token, read_install_facts,
    read_record, step_record, write_record, InstallEnv, InstallFacts, InstallOptions, InstallPaths, InstallPlan,
    RecordItem,
};

/// The report: a refusal (exit 3) or usage report (exit 2) before anything is written, a failure (exit 5) when the
/// disk fails, or install's report. `ask` asks the picker's question; it is called only on a terminal with neither
/// --target nor -y. Placement is skipped when this binary's canonical path is under a prefix as canonicalized (a
/// prefix that cannot be canonicalized is taken as given), so a prefix reached through a symlink still counts.
pub fn install_in(env: &InstallEnv, options: &InstallOptions, ask: &mut dyn FnMut(&str) -> Option<String>) -> Report {
    let paths = install_paths_for(&env.home);
    // A link to a folder counts as a folder; no io error kind is read, as those differ by platform.
    let on_disk = |p: &Path| fs::symlink_metadata(p).ok().map(|_| p.is_dir());
    if let Some(report) = file_in_the_way_refusal(&paths.state_dir, &[], &on_disk) {
        return report;
    }
    let old = match read_record(&paths.record) {
        Ok(old) => old.unwrap_or_default(),
        Err(reason) => return refusal(reason, format!("fix or remove {}", paths.record.display())),
    };
    let facts = read_install_facts(env, &paths, options.location, old);
    let prefixes: Vec<_> =
        env.prefixes.iter().map(|prefix| fs::canonicalize(prefix).unwrap_or_else(|_| prefix.clone())).collect();
    let skip = placement_skip(facts.this.as_deref(), &prefixes, options.no_place);
    let planned = choose_harnesses(&facts.detected, options, env.terminal, ask)
        .and_then(|(chosen, note)| plan_install(&facts, &paths, skip, &chosen, note));
    let plan = match planned {
        Ok(plan) => plan,
        Err(report) => return report,
    };
    if let Some(report) = file_in_the_way_refusal(&paths.state_dir, &plan.steps, &on_disk) {
        return report;
    }
    let hash = facts.this_hash.clone().unwrap_or_default();
    let records: Vec<_> = plan.steps.iter().map(|step| step_record(step, &hash)).collect();
    // The record's path holds the state folders' paths too, so it stands for every Dir item install may add for them.
    let recordable = encode_record(&merge_record(&facts.record, &records))
        .and_then(|_| paths.record.to_str().map(drop).ok_or_else(|| paths.record.clone()));
    if let Err(path) = recordable {
        return refusal(
            format!("{} is not UTF-8, so install cannot record it", path.display()),
            format!("install with a {HOME_VAR}, and for --location local a project, whose paths are UTF-8"),
        );
    }
    if plan.steps.is_empty() {
        return install_report(&plan);
    }
    write_install(&plan, &facts, &paths, &hash)
}

/// Makes the record's folder first (on failure, undoes it and places nothing), applies the plan's steps, then writes
/// the record: the earlier record's items with the made folders and applied items merged in; with no such items,
/// nothing is written. On a failure (exit 5): a step failed before any applied, apply_failure with no items, after
/// the made folders are removed again ("left <dir>: <why>" for each that would not go) and with no record written;
/// a later step failed and the record did not fail, apply_failure listing the items (the record was written) for
/// `ccwuji uninstall`; the record could not be written, unrecorded_failure with the step's error (if one failed)
/// and then the record's. Else install's report.
fn write_install(plan: &InstallPlan, facts: &InstallFacts, paths: &InstallPaths, hash: &str) -> Report {
    let (made, state_dir) = make_dirs(&paths.state_dir);
    if let Err(error) = state_dir {
        return state_dir_failure(&paths.state_dir, &error, &made);
    }
    let (applied, result) = apply_install(&plan.steps, hash);
    if let (Err(error), true) = (&result, applied.is_empty()) {
        let mut report = apply_failure(error, &[]);
        report.lines.extend(remove_made(&made));
        return report;
    }
    let items: Vec<RecordItem> = made.into_iter().map(|path| RecordItem::Dir { path }).chain(applied).collect();
    let recorded = if items.is_empty() {
        Ok(())
    } else {
        encode_record(&merge_record(&facts.record, &items))
            .map_err(|path| format!("{} is not UTF-8, so install cannot record it", path.display()))
            .and_then(|text| {
                write_record(&paths.record, &text, &mut random_token)
                    .map_err(|error| format!("cannot write {}: {error}", paths.record.display()))
            })
    };
    match (result, recorded) {
        (Ok(()), Ok(())) => install_report(plan),
        (Err(error), Ok(())) => apply_failure(&error, &items),
        (result, Err(record_error)) => {
            unrecorded_failure(result.err().into_iter().chain([record_error]).collect(), &items)
        }
    }
}

/// The record's folder could not be made: the folders made for it are removed again (remove_made). It prints
/// "cannot make <state_dir>: <error>", then "left <dir>: <why>" for each that would not go.
fn state_dir_failure(state_dir: &Path, error: &io::Error, made: &[PathBuf]) -> Report {
    let mut report = failure_report("install", &format!("cannot make {}: {error}", state_dir.display()));
    report.lines.extend(remove_made(made));
    report
}

/// Removes the folders this run made, deepest first (they are empty and install's own): "left <dir>: <why>" for
/// each that would not go.
fn remove_made(made: &[PathBuf]) -> Vec<String> {
    made.iter()
        .rev()
        .filter_map(|dir| fs::remove_dir(dir).err().map(|why| format!("left {}: {why}", dir.display())))
        .collect()
}

/// The record could not be written, so what was placed and made is not in it: the errors, then each such path for
/// a person to remove, since uninstall cannot find them.
fn unrecorded_failure(errors: Vec<String>, items: &[RecordItem]) -> Report {
    let mut report = failure_report("install", "");
    report.lines = errors;
    report.lines.extend(items.iter().map(|item| {
        let (RecordItem::File { path, .. } | RecordItem::Dir { path }) = item;
        format!("not recorded, so uninstall cannot remove it: {}", path.display())
    }));
    report.next = "remove the paths listed, then repeat the same command".to_string();
    report
}

/// A refusal before anything is written: `reason`, that nothing changed, and `next`.
fn refusal(reason: String, next: String) -> Report {
    Report {
        verb: "install".to_string(),
        exit: ExitCode::Refused,
        outcome: "refused".to_string(),
        lines: vec![reason, "nothing changed".to_string()],
        owner: Some("the person installing Wuji".to_string()),
        next,
        fields: Vec::new(),
    }
}
