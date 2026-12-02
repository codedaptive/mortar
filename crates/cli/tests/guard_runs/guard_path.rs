//! `ccwuji guard install` joins CLI PATH/marker reads with Land's real guard installation,
//! Gitio and Oplog locks. Each Fixture owns/removes its repository and candidates. Only child PATH changes.
//! The lookup cases need symlinks or exec bits, which Windows lacks, so they are Unix-only; the empty-PATH,
//! unset-PATH and no-git sub-verb rows run everywhere.
//! The 22-case inventory's directory/missing-path marker-reader cases cannot reach that reader through the binary:
//! PATH lookup rejects them first. The marked-symlink case proves recognition after canonicalization, not that
//! file_has_marker follows a symlink itself. An empty or unset PATH holds no absolute entry, so no git runs and the
//! git floor refuses before guard install (SPEC-cli 01, Folder context): those rows assert the refusal and that nothing
//! was written. With PATH unset, guard or folder with no sub-verb or an unknown one is a usage error before the floor.
use crate::support::Fixture;
use std::{ffi::OsStr, path::Path};
// A symlink and an exec bit: only the lookup cases, gated below, use these.
#[cfg(unix)]
use {
    crate::support::script,
    std::{ffi::OsString, fs, os::unix::fs::{symlink, PermissionsExt}, path::PathBuf},
    testkit::real_git,
};

// An exec bit: only the lookup cases' candidates, written with mode bits, carry these.
#[cfg(unix)]
// The binary's actual 35-byte signature is protocol input, not an import of CLI's private marker implementation.
const MARKER: &[u8] = b"\0wuji-binary-marker/5e3a9d7c1e4b9a\0";
// A foreign ccwuji: the lookup cases write it as a candidate, the unset-PATH row as a plain file in cwd.
const FOREIGN: &[u8] = b"#!/bin/sh\nprintf 'candidate ran\\n' >\"$GUARD_PATH_CANDIDATE_RAN\"\nexit 97\n";

/// The verb table's usage lines for guard and folder (args/verbs.rs, args/folder_spec.rs), each usage report's next.
const GUARD_USAGE: &str = "ccwuji guard (install | status) --actor <name> [--key <operation key>] [--json]";
const FOLDER_USAGE: &str = "ccwuji folder (zone <zone> <path> [--start <commit>] | request <zone> <request> <path> --paths \
    <path>... [--with <zone>]... | remove <path> | attempts <n> <dir> | keep <k> | drop | refresh <zone folder path>) \
    --actor <name> [--key <operation key>] [--json]";

// A symlink and an exec bit: only install, used by the lookup cases alone, reads it.
#[cfg(unix)]
enum Warning<'a> { Recognized, Missing, Foreign(&'a Path) }

// A symlink: git and hostname are linked into the entry (Windows: Developer Mode or admin only).
#[cfg(unix)]
// Keep git and the lock's real hostname program reachable without appending ambient PATH (and an ambient ccwuji).
fn tools(dir: &Path) {
    symlink(real_git(), dir.join("git")).unwrap();
    let hostname = std::env::split_paths(&std::env::var_os("PATH").unwrap())
        .map(|entry| entry.join("hostname")).find(|p| p.is_file()).unwrap().canonicalize().unwrap();
    symlink(hostname, dir.join("hostname")).unwrap();
}

// A symlink: each PATH entry reaches git and hostname by symlink (Windows: Developer Mode or admin only).
#[cfg(unix)]
fn bin(f: &Fixture, name: &str) -> PathBuf {
    let dir = f.root.join(name);
    fs::create_dir(&dir).unwrap();
    tools(&dir);
    dir
}

// A symlink: only the lookup cases, whose entries come from bin, join a PATH.
#[cfg(unix)]
fn path(entries: &[&Path]) -> OsString { std::env::join_paths(entries).unwrap() }

// An exec bit: the lookup skips a candidate by its mode bits, which Windows does not have.
#[cfg(unix)]
fn candidate(file: &Path, bytes: &[u8], executable: bool) {
    fs::write(file, bytes).unwrap();
    fs::set_permissions(file, fs::Permissions::from_mode(if executable { 0o755 } else { 0o644 })).unwrap();
}

// An exec bit: the lookup skips a candidate by its mode bits, which Windows does not have.
#[cfg(unix)]
fn foreign(dir: &Path, executable: bool) -> PathBuf {
    let file = dir.join("ccwuji");
    candidate(&file, FOREIGN, executable);
    file
}

fn run_install(f: &Fixture, child_path: Option<&OsStr>, sentinel: &Path) -> std::process::Output {
    let mut command = f.command(&f.request, &["--actor", "guard-path-harness", "guard", "install"]);
    command.env("GUARD_PATH_CANDIDATE_RAN", sentinel);
    match child_path {
        Some(value) => { command.env("PATH", value); }
        None => { command.env_remove("PATH"); }
    }
    command.output().unwrap()
}

// An exec bit: it checks the installed hooks' exec bits; every caller is a lookup case.
#[cfg(unix)]
fn install(f: &Fixture, child_path: Option<&OsStr>, expected: Warning<'_>) {
    let program = Path::new(env!("CARGO_BIN_EXE_ccwuji")).canonicalize().unwrap();
    let before = f.observe();
    let sentinel = f.root.join("candidate-ran");
    let output = run_install(f, child_path, &sentinel);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
    let this = format!("this binary is {}", program.display());
    let installed = "nothing to do: git now refuses moves of integration and main that Wuji did not make";
    let on_path = "put this binary on PATH as ccwuji";
    let (warning, next) = match expected {
        Warning::Recognized => (String::new(), installed),
        Warning::Missing => (format!("no ccwuji is on PATH: the guard hooks would find none; {this}\n"), on_path),
        Warning::Foreign(first) => (format!("the first ccwuji on PATH is {}, not Wuji: the guard hooks would run that \
            program; {this}\n", first.display()), on_path),
    };
    assert_eq!(String::from_utf8(output.stdout).unwrap(), format!(
        "the guard is installed in {}\nit guards refs/heads/integration and refs/heads/main, and pushes of them to origin\n{}next: {}\n",
        f.common.join("hooks").display(), warning, next));
    assert_eq!(fs::read(f.common.join("wuji/guard.json")).unwrap(),
        b"{\"origin_branch\":\"main\",\"integration_branch\":\"integration\",\"remote\":\"origin\"}\n");
    for (name, bytes) in [
        ("reference-transaction", b"#!/bin/sh\nexec ccwuji guard-hook reference-transaction \"$@\"\n".as_slice()),
        ("pre-push", b"#!/bin/sh\nexec ccwuji guard-hook pre-push \"$@\"\n".as_slice()),
    ] {
        let hook = f.common.join("hooks").join(name);
        assert_eq!(fs::read(&hook).unwrap(), bytes);
        assert_ne!(fs::metadata(hook).unwrap().permissions().mode() & 0o111, 0);
    }
    assert_eq!(f.observe(), before, "guard installation must preserve refs, index, work and op log");
    assert!(!sentinel.exists(), "foreign PATH candidates must never run, even if their failure is ignored");
}

// With no git on an absolute PATH entry the git floor refuses (exit 3) before guard install writes anything.
fn refused_by_the_floor(f: &Fixture, child_path: Option<&OsStr>) {
    let before = f.observe();
    let sentinel = f.root.join("candidate-ran");
    let output = run_install(f, child_path, &sentinel);
    assert_eq!(output.status.code(), Some(3), "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
    assert_eq!(String::from_utf8(output.stdout).unwrap(), concat!(
        "git could not be run: Wuji runs only the first git on an absolute PATH entry, and none was there, or it ",
        "did not start or did not answer in time\n",
        "owner: this machine's git\n",
        "next: put a working git 2.46 or newer first among PATH's absolute entries, ",
        "then run ccwuji guard install again\n"));
    assert!(!f.common.join("wuji/guard.json").exists());
    for name in ["reference-transaction", "pre-push"] {
        assert!(!f.common.join("hooks").join(name).exists(), "{name}");
    }
    assert_eq!(f.observe(), before, "a refused install must preserve refs, index, work and op log");
    assert!(!sentinel.exists(), "foreign PATH candidates must never run");
}

// A symlink: each PATH entry reaches git and hostname by symlink (Windows: Developer Mode or admin only).
#[cfg(unix)]
#[test]
fn a_file_holding_the_marker_has_it() {
    let f = Fixture::plain(); let a = bin(&f, "a");
    candidate(&a.join("ccwuji"), &[b"head ".as_slice(), MARKER, b" tail"].concat(), true);
    install(&f, Some(a.as_os_str()), Warning::Recognized);
}

// A symlink: each PATH entry reaches git and hostname by symlink (Windows: Developer Mode or admin only).
#[cfg(unix)]
#[test]
fn a_file_without_the_marker_does_not_have_it() {
    let f = Fixture::plain(); let a = bin(&f, "a"); let first = foreign(&a, true);
    install(&f, Some(a.as_os_str()), Warning::Foreign(&first));
}

// A symlink: each PATH entry reaches git and hostname by symlink (Windows: Developer Mode or admin only).
#[cfg(unix)]
#[test]
fn the_marker_straddling_the_64_kib_boundary_is_found() {
    let f = Fixture::plain(); let a = bin(&f, "a");
    candidate(&a.join("ccwuji"), &[vec![b'x'; 65533], MARKER.to_vec(), vec![b'y'; 100]].concat(), true);
    install(&f, Some(a.as_os_str()), Warning::Recognized);
}

// A symlink: each PATH entry reaches git and hostname by symlink (Windows: Developer Mode or admin only).
#[cfg(unix)]
#[test]
fn a_file_shorter_than_one_read_with_the_marker_near_the_start_has_it() {
    let f = Fixture::plain(); let a = bin(&f, "a");
    candidate(&a.join("ccwuji"), &[b"ab".as_slice(), MARKER].concat(), true);
    install(&f, Some(a.as_os_str()), Warning::Recognized);
}

// A symlink: each PATH entry reaches git and hostname by symlink (Windows: Developer Mode or admin only).
#[cfg(unix)]
#[test]
fn a_symlink_to_a_file_holding_the_marker_has_it() {
    // Partial inventory case 7: the binary canonicalizes the candidate before the marker reader receives its path.
    let f = Fixture::plain(); let a = bin(&f, "a"); let target = f.root.join("marked-target");
    candidate(&target, &[b"head ".as_slice(), MARKER, b" tail"].concat(), true);
    symlink(&target, a.join("ccwuji")).unwrap();
    install(&f, Some(a.as_os_str()), Warning::Recognized);
}

// A symlink: each PATH entry reaches git and hostname by symlink (Windows: Developer Mode or admin only).
#[cfg(unix)]
#[test]
fn the_first_of_two_dirs_holding_an_executable_wins() {
    let f = Fixture::plain(); let a = bin(&f, "a"); let b = bin(&f, "b");
    let first = foreign(&a, true); foreign(&b, true);
    install(&f, Some(&path(&[&a, &b])), Warning::Foreign(&first));
}

// A symlink: each PATH entry reaches git and hostname by symlink (Windows: Developer Mode or admin only).
#[cfg(unix)]
#[test]
fn a_non_executable_file_is_skipped() {
    let f = Fixture::plain(); let a = bin(&f, "a"); let b = bin(&f, "b");
    foreign(&a, false); let first = foreign(&b, true);
    install(&f, Some(&path(&[&a, &b])), Warning::Foreign(&first));
}

// A symlink: each PATH entry reaches git and hostname by symlink (Windows: Developer Mode or admin only).
#[cfg(unix)]
#[test]
fn only_non_executables_give_none() {
    let f = Fixture::plain(); let a = bin(&f, "a"); foreign(&a, false);
    install(&f, Some(a.as_os_str()), Warning::Missing);
}

// A symlink: each PATH entry reaches git and hostname by symlink (Windows: Developer Mode or admin only).
#[cfg(unix)]
#[test]
fn empty_entries_without_the_name_in_cwd_fall_through_to_the_next_entry() {
    let f = Fixture::plain(); let a = bin(&f, "a"); let first = foreign(&a, true);
    install(&f, Some(&path(&[Path::new(""), Path::new(""), &a, Path::new("")])), Warning::Foreign(&first));
}

// A symlink: each PATH entry reaches git and hostname by symlink (Windows: Developer Mode or admin only).
#[cfg(unix)]
#[test]
fn a_leading_empty_entry_finds_the_cwd_executable_before_a_later_dir() {
    let f = Fixture::plain(); let safe = bin(&f, "safe"); foreign(&safe, true);
    let first = foreign(&f.request, true);
    install(&f, Some(&path(&[Path::new(""), &safe])), Warning::Foreign(&first));
}

// A symlink: each PATH entry reaches git and hostname by symlink (Windows: Developer Mode or admin only).
#[cfg(unix)]
#[test]
fn a_trailing_empty_entry_finds_the_cwd_executable_when_no_dir_has_one() {
    let f = Fixture::plain(); let a = bin(&f, "a"); let first = foreign(&f.request, true);
    install(&f, Some(&path(&[&a, Path::new("")])), Warning::Foreign(&first));
}

// A symlink: each PATH entry reaches git and hostname by symlink (Windows: Developer Mode or admin only).
#[cfg(unix)]
#[test]
fn a_relative_entry_is_looked_up_under_cwd() {
    // Git runs only from absolute entries, so the later tools entry supplies git and hostname, and no ccwuji.
    let f = Fixture::plain(); let tools = bin(&f, "tools"); let sub = f.request.join("sub"); let first = foreign(&sub, true);
    install(&f, Some(&path(&[Path::new("sub"), &tools])), Warning::Foreign(&first));
}

#[test]
fn an_empty_path_is_refused_by_the_floor_with_nothing_written() {
    // An empty PATH holds no absolute entry, so no git runs and the floor refuses before guard install (SPEC-cli 01,
    // Folder context).
    refused_by_the_floor(&Fixture::plain(), Some(OsStr::new("")));
}

// A symlink: each PATH entry reaches git and hostname by symlink (Windows: Developer Mode or admin only).
#[cfg(unix)]
#[test]
fn a_symlink_to_an_executable_counts_and_is_named_by_its_path_entry() {
    let f = Fixture::plain(); let a = bin(&f, "a"); let target = f.root.join("foreign-target");
    script(&target, FOREIGN); let first = a.join("ccwuji"); symlink(&target, &first).unwrap();
    assert_ne!(first, first.canonicalize().unwrap());
    install(&f, Some(a.as_os_str()), Warning::Foreign(&first));
}

// A symlink: each PATH entry reaches git and hostname by symlink (Windows: Developer Mode or admin only).
#[cfg(unix)]
#[test]
fn a_symlink_to_a_non_executable_is_skipped() {
    let f = Fixture::plain(); let a = bin(&f, "a"); let b = bin(&f, "b");
    let target = f.root.join("not-executable"); candidate(&target, FOREIGN, false);
    symlink(&target, a.join("ccwuji")).unwrap(); let first = foreign(&b, true);
    install(&f, Some(&path(&[&a, &b])), Warning::Foreign(&first));
}

// A symlink: each PATH entry reaches git and hostname by symlink (Windows: Developer Mode or admin only).
#[cfg(unix)]
#[test]
fn a_dangling_symlink_is_skipped() {
    let f = Fixture::plain(); let a = bin(&f, "a");
    symlink(f.root.join("missing-target"), a.join("ccwuji")).unwrap();
    install(&f, Some(a.as_os_str()), Warning::Missing);
}

// A symlink: each PATH entry reaches git and hostname by symlink (Windows: Developer Mode or admin only).
#[cfg(unix)]
#[test]
fn a_directory_with_the_name_is_skipped() {
    let f = Fixture::plain(); let a = bin(&f, "a"); let b = bin(&f, "b");
    fs::create_dir(a.join("ccwuji")).unwrap(); let first = foreign(&b, true);
    install(&f, Some(&path(&[&a, &b])), Warning::Foreign(&first));
}

// A symlink: each PATH entry reaches git and hostname by symlink (Windows: Developer Mode or admin only).
#[cfg(unix)]
#[test]
fn an_executable_with_another_name_does_not_match() {
    let f = Fixture::plain(); let a = bin(&f, "a");
    script(&a.join("wuji"), FOREIGN); script(&a.join("ccwujix"), FOREIGN);
    install(&f, Some(a.as_os_str()), Warning::Missing);
}

// A symlink: each PATH entry reaches git and hostname by symlink (Windows: Developer Mode or admin only).
#[cfg(unix)]
#[test]
fn a_dir_that_does_not_exist_is_skipped() {
    let f = Fixture::plain(); let a = bin(&f, "a"); let first = foreign(&a, true);
    install(&f, Some(&path(&[&f.root.join("missing-dir"), &a])), Warning::Foreign(&first));
}

#[test]
fn an_unset_path_is_refused_by_the_floor_with_nothing_written() {
    // An unset PATH holds no absolute entry, so no git runs and the floor refuses before guard install (SPEC-cli 01,
    // Folder context); the foreign ccwuji in cwd, under the platform's program name, is never run.
    let f = Fixture::plain();
    std::fs::write(f.request.join(format!("ccwuji{}", std::env::consts::EXE_SUFFIX)), FOREIGN).unwrap();
    refused_by_the_floor(&f, None);
}

#[test]
fn a_missing_or_unknown_sub_verb_is_usage_before_the_floor_with_no_git_on_path() {
    // With PATH unset no git runs, yet guard or folder naming none of its sub-verbs is a usage error (exit 2, the
    // verb's usage forms as next), answered before the floor (SPEC-cli 01, Folder context).
    let f = Fixture::plain();
    for (words, verb, reason, usage) in [
        (&["guard"][..], "guard", "guard needs a sub-verb: install or status", GUARD_USAGE),
        (&["guard", "bogus"][..], "guard", "unknown guard sub-verb \"bogus\"", GUARD_USAGE),
        (
            &["folder"][..],
            "folder",
            "folder needs a sub-verb: zone, request, remove, refresh, attempts, keep or drop",
            FOLDER_USAGE,
        ),
    ] {
        let before = f.observe();
        let mut command = f.command(&f.request, &["--json", "--actor", "guard-path-harness"]);
        command.args(words).env_remove("PATH");
        let report = crate::json::check(command.output().unwrap(), verb, 2, "usage");
        assert_eq!(report.strings("lines")[0], reason, "{words:?}");
        assert_eq!(report.text("next"), usage, "{words:?}");
        assert_eq!(f.observe(), before, "{words:?}: a usage error writes nothing");
    }
}

// A symlink: each PATH entry reaches git and hostname by symlink (Windows: Developer Mode or admin only).
#[cfg(unix)]
#[test]
fn an_unknown_sub_verb_is_answered_before_a_missing_actor_with_git_working() {
    // A missing or unknown sub-verb is a usage error before the floor (SPEC-cli 01, Folder context), and
    // run_in reads the actor and the config after the floor (shell_context), so `ccwuji guard bogus` without --actor
    // names the sub-verb, not the missing --actor.
    let f = Fixture::plain(); let a = bin(&f, "a");
    let before = f.observe();
    let mut command = f.command(&f.request, &["--json", "guard", "bogus"]);
    command.env("PATH", a.as_os_str());
    let report = crate::json::check(command.output().unwrap(), "guard", 2, "usage");
    assert_eq!(report.strings("lines")[0], "unknown guard sub-verb \"bogus\"");
    assert_eq!(report.text("next"), GUARD_USAGE);
    assert_eq!(f.observe(), before, "a usage error writes nothing");
}
