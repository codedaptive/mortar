//! CLI run_guard_install/path_warning_for -> real Land guard_install and Gitio,
//! with actual Cargo binaries, PATH lookup and marker-file reads. Each Fixture owns/removes its whole repository
//! and scratch executables. The expected full plain reports and hook bytes are independent protocol literals.
use crate::support::Fixture;
use std::{env::consts::EXE_SUFFIX, fs, path::{Path, PathBuf}, process::{Command, Stdio}};
use testkit::path_with_first;

fn ccwuji() -> PathBuf { Path::new(env!("CARGO_BIN_EXE_ccwuji")).canonicalize().unwrap() }

fn bin(f: &Fixture, name: &str) -> PathBuf {
    let dir = f.root.join(name); fs::create_dir(&dir).unwrap(); dir
}

// An exec bit: the foreign ccwuji is a script made executable by its mode bits.
#[cfg(unix)]
fn foreign_ccwuji(dir: &Path) {
    // If production probes this candidate by running it, the sentinel makes the test fail even if it ignores exit 97.
    crate::support::script(&dir.join("ccwuji"), b"#!/bin/sh\nprintf 'foreign ccwuji ran\\n' >\"$WUJI_VALIDATION_FOREIGN_RAN\"\nexit 97\n");
}

fn copied_ccwuji(dir: &Path, name: &str) -> PathBuf {
    let copied = dir.join(name); fs::copy(ccwuji(), &copied).unwrap();
    assert!(!fs::symlink_metadata(&copied).unwrap().file_type().is_symlink());
    assert_ne!(copied.canonicalize().unwrap(), ccwuji()); copied
}

fn install(f: &Fixture, program: &Path, first: &Path, warns: bool) {
    let program = program.canonicalize().unwrap();
    let before = f.observe();
    // Reuse the shared fixture's isolated environment/arguments even when running a relocated ccwuji binary.
    let template = f.command(&f.request, &["--actor", "guard-install-path-lookup-harness", "guard", "install"]);
    let output = Command::new(&program).current_dir(template.get_current_dir().unwrap())
        .args(template.get_args()).env_clear()
        .envs(template.get_envs().filter_map(|(key, value)| value.map(|value| (key, value))))
        .env("PATH", path_with_first(first)).env("WUJI_VALIDATION_FOREIGN_RAN", f.root.join("foreign-ran"))
        .stdin(Stdio::null()).output().unwrap();
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert!(output.stderr.is_empty(), "{output:?}");
    let (warning, next) = if warns {
        (format!("the first ccwuji on PATH is {}, not Wuji: the guard hooks would run that program; this binary is {}\n",
            first.join("ccwuji").display(), program.display()), "put this binary on PATH as ccwuji")
    } else { (String::new(), "nothing to do: git now refuses moves of integration and main that Wuji did not make") };
    assert_eq!(String::from_utf8(output.stdout).unwrap(), format!(
        "the guard is installed in {}\nit guards refs/heads/integration and refs/heads/main, and pushes of them to origin\n{}next: {}\n",
        f.common.join("hooks").display(), warning, next));
    assert_eq!(fs::read(f.common.join("wuji/guard.json")).unwrap(),
        b"{\"origin_branch\":\"main\",\"integration_branch\":\"integration\",\"remote\":\"origin\"}\n");
    assert_eq!(fs::read(f.common.join("hooks/reference-transaction")).unwrap(),
        b"#!/bin/sh\nexec ccwuji guard-hook reference-transaction \"$@\"\n");
    assert_eq!(fs::read(f.common.join("hooks/pre-push")).unwrap(),
        b"#!/bin/sh\nexec ccwuji guard-hook pre-push \"$@\"\n");
    assert_eq!(f.observe(), before, "install must not move refs or alter the request/index/op log");
    assert!(!f.root.join("foreign-ran").exists(), "the PATH candidate must be read, never executed");
}

// An exec bit: the foreign ccwuji is a script made executable by its mode bits.
#[cfg(unix)]
#[test]
fn foreign_ccwuji_first_warns_last_before_next_but_installs_the_real_guard_without_running_the_candidate() {
    let f = Fixture::plain(); let first = bin(&f, "foreign-bin"); foreign_ccwuji(&first);
    install(&f, &ccwuji(), &first, true);
}

#[test]
fn this_builds_own_bin_first_installs_without_a_path_warning() {
    let f = Fixture::plain();
    let built = ccwuji();
    install(&f, &built, built.parent().unwrap(), false);
}

#[test]
fn a_copied_ccwuji_at_another_path_is_recognized_by_its_actual_marker_without_warning() {
    let f = Fixture::plain(); let first = bin(&f, "copied-bin");
    let copied = copied_ccwuji(&first, &format!("ccwuji{EXE_SUFFIX}")); assert_ne!(copied, ccwuji());
    install(&f, &ccwuji(), &first, false);
}

// An exec bit: the foreign ccwuji is a script made executable by its mode bits.
#[cfg(unix)]
#[test]
fn a_foreign_ccwuji_beside_a_relocated_running_ccwuji_warns_last_before_next() {
    let f = Fixture::plain(); let first = bin(&f, "neighbor-bin");
    let relocated = copied_ccwuji(&first, "relocated-ccwuji"); foreign_ccwuji(&first);
    assert_eq!(relocated.parent(), Some(first.as_path()));
    install(&f, &relocated, &first, true);
}
