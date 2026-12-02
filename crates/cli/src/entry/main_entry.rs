//! main_entry: the body of the `ccwuji` binary: reads the arguments and the
//! current directory, runs the verb, prints its report unless it prints nothing, and returns the exit code.
//! `--version` (alone or with `--json`) prints its one line, `ccwuji <version> <commit>` or the JSON object, with no
//! `next:` line, and returns 0 without running a verb.
//! Help is answered next (help::help_asked): after --version and before the current directory, config,
//! folder context, lock, recover or snapshot are read, from the help's data alone, so it changes nothing and works
//! in any directory.
//! After the verb runs, an answer carrying savings is logged, with CODETEAM_SESSION set, to the user's savings.jsonl
//! with that session (savings_record) and, plain with the user's switch off, printed without its
//! "[ccwuji] tokens saved" line.
//! No sibling unit test: it reads the process's arguments and directory and prints; cli's unit tests
//! cover the reports. Integration tests to write (not written here), with the binary as a child process in a throwaway
//! repository: `ccwuji init --actor h --origin main --integration integration --remote origin --require-none`
//! writes the config, exit 0, stdout ending "next: ccwuji folder zone <zone> <path>"; the same again is exit 0
//! "already-done" with the file byte-identical; other values are exit 3 naming the keys; --replace rewrites,
//! exit 0; init without --actor is exit 2; an unknown verb is exit 2 listing the verbs; --json prints one JSON
//! object on one line and nothing else; run outside a git repository init is exit 2, outcome "not-a-repository"; a non-UTF-8
//! argument is exit 2; a held lock is exit 4 naming the holder and since, and recover runs before the act (with
//! ccwuji join, the first ref-moving verb); an agent verb in a git worktree with no Wuji record is refused, exit 3,
//! outcome "not-a-folder", and outside any git repository exit 2, outcome "not-a-repository" (with ccwuji join, the
//! first agent verb); `ccwuji guard-hook` allowing a move prints nothing on stdout or stderr,
//! exit 0, also with --json; `ccwuji --version` prints one line "ccwuji <crate version>
//! <12 hex or unknown>" and nothing else, exit 0, and with --json (either order) one object {verb: "version", ok,
//! version, commit} on one line, exit 0; `ccwuji help`, `ccwuji --help` and `ccwuji resolve --help` outside any
//! repository are exit 0; `ccwuji help` in a directory that has been removed is exit 0; `ccwuji save --help` in a
//! request folder with unsaved work is exit 0, saves nothing and writes no op; `ccwuji help nosuch` is exit 2.

use std::ffi::OsString;
use std::io::Write;

use crate::help::{help_asked, help_report};
use crate::report::Report;
use crate::savings_record::record_savings;
use crate::version::{version_asked, version_text};
use crate::{failure_report, prints_nothing, render_json, render_plain, run, usage_report, UsageError};

pub fn main_entry() -> i32 {
    // Keeps WUJI_MARKER's bytes in the binary, debug and release, so `ccwuji guard install` can find them.
    std::hint::black_box(&crate::path::WUJI_MARKER);
    let words = std::env::args_os().skip(1).collect::<Vec<OsString>>();
    // Read before anything else, so that a word that is not UTF-8 is reported in the form asked for.
    let json = words.iter().take_while(|word| *word != "--").any(|word| word == "--json");
    let argv = words.iter().map(|word| word.clone().into_string()).collect::<Result<Vec<String>, OsString>>();
    if let Ok(Some(json)) = argv.as_deref().map(version_asked) {
        let text = version_text(env!("CARGO_PKG_VERSION"), env!("WUJI_COMMIT"), json);
        // As for a report below: when stdout cannot be written there is no one left to tell.
        let mut stdout = std::io::stdout().lock();
        let _ = stdout.write_all(text.as_bytes()).and_then(|()| stdout.flush());
        return 0;
    }
    if let Ok(Some(request)) = argv.as_deref().map(help_asked) {
        let report = help_report(&request);
        write_report(&report, request.json);
        return report.exit as i32;
    }
    let (report, json) = match (argv, std::env::current_dir()) {
        (Err(word), _) => {
            let reason = format!("the argument {:?} is not UTF-8", word.to_string_lossy());
            (usage_report(&UsageError { verb: None, reason, json }), json)
        }
        (Ok(_), Err(error)) => (failure_report("", &format!("cannot read the current directory: {error}")), json),
        (Ok(argv), Ok(cwd)) => {
            let (report, json) = run(&argv, &cwd);
            (record_savings(report, json, &cwd), json)
        }
    };
    if !prints_nothing(&report) {
        write_report(&report, json);
    }
    report.exit as i32
}

fn write_report(report: &Report, json: bool) {
    let text = if json { render_json(report) } else { render_plain(report) };
    // Nothing is left to tell anyone when stdout itself cannot be written; the exit code still says the outcome.
    let mut stdout = std::io::stdout().lock();
    let _ = stdout.write_all(text.as_bytes()).and_then(|()| stdout.flush());
}
