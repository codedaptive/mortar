//! parse_init_args: the required names, each default, --zone forms and refusals, the formatter with and
//! without its timeout, the evidence and save-refuse flags and their refusals, repeats and unknown words.

use std::collections::BTreeMap;

use super::{parse_init_args, InitOptions};
use land::EvidenceRule;

use crate::config::{Config, FormatterConfig, ZoneConfig};

const REQUIRED: [&str; 6] = ["--origin", "main", "--integration", "integration", "--remote", "origin"];

fn words(extra: &[&str]) -> Vec<String> {
    REQUIRED.iter().chain(extra).map(|w| w.to_string()).collect()
}

fn ok(extra: &[&str]) -> InitOptions {
    match parse_init_args(&words(extra)) {
        Ok(options) => options,
        Err(reason) => panic!("{extra:?} gave {reason}"),
    }
}

fn err(all: &[&str]) -> String {
    let all = all.iter().map(|w| w.to_string()).collect::<Vec<_>>();
    match parse_init_args(&all) {
        Err(reason) => reason,
        Ok(options) => panic!("{all:?} gave {options:?}"),
    }
}

fn err_with(extra: &[&str]) -> String {
    err(&REQUIRED.iter().chain(extra).copied().collect::<Vec<_>>())
}

#[test]
fn the_three_names_alone_take_every_default() {
    assert_eq!(
        ok(&[]),
        InitOptions {
            config: Config {
                origin_branch: "main".to_string(),
                integration_branch: "integration".to_string(),
                remote: "origin".to_string(),
                zones: BTreeMap::new(),
                root_files: Vec::new(),
                build_dirs: vec!["target".to_string()],
                cap_bytes: 5_242_880,
                floor_bytes: 10_000_000_000,
                formatter: None,
                evidence: None,
                save_refuse: None,
            },
            replace: false,
        }
    );
}

#[test]
fn every_flag_given() {
    let options = ok(&[
        "--zone", "cli=crates/cli,Makefile", "--zone", "gitio=crates/gitio", "--root-file", "Cargo.toml",
        "--root-file", "Cargo.lock", "--build-dir", "target", "--build-dir", ".build", "--cap-bytes", "1024",
        "--floor-bytes", "0", "--formatter", "cargo", "--formatter", "fmt", "--formatter-timeout", "60", "--replace",
    ]);
    assert!(options.replace);
    let config = options.config;
    assert_eq!(
        config.zones,
        BTreeMap::from([
            ("gitio".to_string(), ZoneConfig { paths: vec!["crates/gitio".to_string()] }),
            ("cli".to_string(), ZoneConfig { paths: vec!["crates/cli".to_string(), "Makefile".to_string()] }),
        ])
    );
    assert_eq!(config.root_files, vec!["Cargo.toml".to_string(), "Cargo.lock".to_string()]);
    assert_eq!(config.build_dirs, vec!["target".to_string(), ".build".to_string()]);
    assert_eq!((config.cap_bytes, config.floor_bytes), (1024, 0));
    assert_eq!(
        config.formatter,
        Some(FormatterConfig { command: vec!["cargo".to_string(), "fmt".to_string()], timeout_seconds: 60 })
    );
}

#[test]
fn flags_may_come_in_any_order() {
    let options = parse_init_args(&["--remote", "up", "--replace", "--origin", "o", "--integration", "i"].map(String::from));
    let config = options.expect("parses").config;
    assert_eq!((config.origin_branch.as_str(), config.integration_branch.as_str(), config.remote.as_str()), ("o", "i", "up"));
}

#[test]
fn each_name_is_required() {
    assert_eq!(err(&["--integration", "i", "--remote", "r"]), "--origin is required");
    assert_eq!(err(&["--origin", "o", "--remote", "r"]), "--integration is required");
    assert_eq!(err(&["--origin", "o", "--integration", "i"]), "--remote is required");
}

#[test]
fn a_name_given_twice_is_refused() {
    assert_eq!(err_with(&["--origin", "trunk"]), "--origin is given twice");
    assert_eq!(err_with(&["--cap-bytes", "1", "--cap-bytes", "2"]), "--cap-bytes is given twice");
    assert_eq!(err_with(&["--replace", "--replace"]), "--replace is given twice");
}

#[test]
fn a_missing_or_empty_value_is_refused() {
    assert_eq!(err_with(&["--root-file"]), "--root-file needs a value");
    assert_eq!(err(&["--origin", "", "--integration", "i", "--remote", "r"]), "--origin needs a non-empty value");
}

#[test]
fn zone_refusals_come_through() {
    assert_eq!(err_with(&["--zone", "cli"]), "--zone needs <zone>=<path>[,<path>...], not \"cli\"");
    assert_eq!(err_with(&["--zone", "cli=a", "--zone", "cli=b"]), "--zone \"cli\" is given twice");
    assert_eq!(err_with(&["--zone", "cli=a,,b"]), "--zone \"cli\" has an empty path");
}

#[test]
fn numbers_are_whole_and_unsigned() {
    assert_eq!(err_with(&["--cap-bytes", "-1"]), "--cap-bytes needs a whole number, not \"-1\"");
    assert_eq!(err_with(&["--floor-bytes", "+5"]), "--floor-bytes needs a whole number, not \"+5\"");
    assert_eq!(err_with(&["--cap-bytes", "1.5"]), "--cap-bytes needs a whole number, not \"1.5\"");
    assert_eq!(
        err_with(&["--cap-bytes", "18446744073709551616"]),
        "--cap-bytes needs a whole number, not \"18446744073709551616\""
    );
    assert_eq!(ok(&["--cap-bytes", "18446744073709551615"]).config.cap_bytes, u64::MAX);
}

#[test]
fn a_formatter_needs_its_timeout() {
    assert_eq!(err_with(&["--formatter", "rustfmt"]), "--formatter needs --formatter-timeout <seconds>");
}

#[test]
fn a_timeout_needs_a_formatter() {
    assert_eq!(err_with(&["--formatter-timeout", "30"]), "--formatter-timeout needs --formatter");
}

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

#[test]
fn the_evidence_rule_from_the_require_flags() {
    let rule = |land: &[&str], publish: &[&str]| Some(EvidenceRule { land: strings(land), publish: strings(publish) });
    let rows: [(&[&str], Option<EvidenceRule>); 5] = [
        (&[], None),
        (&["--require-none"], rule(&[], &[])),
        (&["--require-land", "approval"], rule(&["approval"], &[])),
        (&["--require-publish", "ccjin-proven"], rule(&[], &["ccjin-proven"])),
        (
            &["--require-land", "b", "--require-publish", "ccjin-proven", "--require-land", "approval"],
            rule(&["b", "approval"], &["ccjin-proven"]),
        ),
    ];
    for (extra, expected) in rows {
        assert_eq!(ok(extra).config.evidence, expected, "{extra:?}");
    }
}

#[test]
fn save_refuse_from_its_flags() {
    let rows: [(&[&str], Option<Vec<String>>); 4] = [
        (&[], None),
        (&["--save-refuse-none"], Some(Vec::new())),
        (&["--save-refuse", "**/.env", "--save-refuse", "a b"], Some(strings(&["**/.env", "a b"]))),
        // Order is kept: the last matching pattern decides, so a negation after its pattern must stay after it.
        (
            &["--save-refuse", "**/.env.*", "--save-refuse", "!**/.env.example"],
            Some(strings(&["**/.env.*", "!**/.env.example"])),
        ),
    ];
    for (extra, expected) in rows {
        assert_eq!(ok(extra).config.save_refuse, expected, "{extra:?}");
    }
}

#[test]
fn evidence_and_save_refuse_refusals() {
    let rows: [(&[&str], &str); 8] = [
        (&["--require-none", "--require-land", "a"], "--require-none is refused with --require-land or --require-publish"),
        (&["--require-publish", "a", "--require-none"], "--require-none is refused with --require-land or --require-publish"),
        (&["--require-none", "--require-none"], "--require-none is given twice"),
        (&["--save-refuse-none", "--save-refuse", "*.pem"], "--save-refuse-none is refused with --save-refuse"),
        (&["--save-refuse-none", "--save-refuse-none"], "--save-refuse-none is given twice"),
        (
            &["--require-land", "Bad"],
            "--require-land name \"Bad\": a name is lowercase letters, digits and -, 1 to 40 characters",
        ),
        (&["--save-refuse", "a\nb"], "--save-refuse pattern \"a\\nb\": a pattern is non-empty with no line break"),
        (&["--require-publish"], "--require-publish needs a value"),
    ];
    for (extra, expected) in rows {
        assert_eq!(err_with(extra), expected, "{extra:?}");
    }
}

#[test]
fn an_unknown_word_is_refused() {
    assert_eq!(err_with(&["--zones", "x"]), "unknown init argument \"--zones\"");
    assert_eq!(err_with(&["stray"]), "unknown init argument \"stray\"");
    assert_eq!(err(&["--origin=main"]), "unknown init argument \"--origin=main\"");
}
