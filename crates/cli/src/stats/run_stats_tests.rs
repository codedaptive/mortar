//! run_stats: --actor and --key are stats usage before config or git is read; neither leaves the config failure.
//! The context is built by hand and cwd does not exist.

use std::path::Path;

use super::run_stats;
use crate::args::{find_verb, ParsedArgs};
use crate::report::ExitCode;
use crate::shell::ShellContext;

#[test]
fn stats_rejects_log_filters_before_reading_config() {
    let rows = [
        ("actor", Some("alice"), None, Some("--actor")),
        ("key", None, Some("key-1"), Some("--key")),
        ("both", Some("alice"), Some("key-1"), Some("--actor")),
        ("neither", None, None, None),
    ];
    let mut failures = Vec::new();
    for (name, actor, key, flag) in rows {
        let context = ShellContext {
            args: ParsedArgs {
                verb: find_verb("stats").expect("stats is a verb"),
                rest: Vec::new(),
                dash_dash: None,
                json: false,
                key: key.map(str::to_string),
                actor: actor.map(str::to_string),
            },
            actor: String::new(),
            folder: None,
            config: None,
            protected: Vec::new(),
        };
        let report = run_stats(&context, Path::new("/nonexistent/wuji-run-stats-zut"));
        let result = std::panic::catch_unwind(|| {
            assert_eq!(report.verb, "stats", "{name}");
            if let Some(flag) = flag {
                assert_eq!(report.exit, ExitCode::Usage, "{name}");
                assert_eq!(report.outcome, "usage", "{name}");
                assert!(report.lines[0].contains(flag), "{name}: {:?}", report.lines);
                assert_eq!(report.next, "ccwuji stats [--zone <zone>] [--json]", "{name}");
                assert!(report.fields.is_empty(), "{name}");
            } else {
                assert_eq!(report.exit, ExitCode::Failure, "{name}");
            }
        });
        if result.is_err() {
            failures.push(name);
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
