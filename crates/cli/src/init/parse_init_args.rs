//! The words of `ccwuji init` after its globals, read into the config it is to write.

use std::collections::BTreeMap;

use folders::{DEFAULT_BUILD_DIR, DEFAULT_FLOOR_BYTES};
use snapshot::DEFAULT_SIZE_CAP;

use super::{read_list_flag, read_once_flag, read_rule_flag, InitOptions, InitRead};
use land::EvidenceRule;

use crate::config::{Config, FormatterConfig};

/// Reads `rest` word by word; each word is offered to read_rule_flag, then read_once_flag, then read_list_flag, and
/// one that none of them reads is refused with "unknown init argument <word>". read_rule_flag reads the five rule
/// flags: --require-land and --require-publish repeat, --require-none at most once and never with them; with none of
/// the three the config has no evidence rule, and --require-none sets both lists empty. --save-refuse repeats,
/// --save-refuse-none at most once and never with it; with neither, save_refuse is None (no list set), and
/// --save-refuse-none sets it empty. read_once_flag reads the six once-valued flags: --origin, --integration and
/// --remote are required; --cap-bytes (default DEFAULT_SIZE_CAP), --floor-bytes (default DEFAULT_FLOOR_BYTES) and
/// --formatter-timeout are whole numbers, and --formatter-timeout comes with --formatter and only with it.
/// read_list_flag reads --replace, at most once, and the repeating --zone, --root-file, --build-dir and --formatter,
/// each value in the order given; build_dirs is [DEFAULT_BUILD_DIR] when no --build-dir is given. Every value is the
/// next word and is non-empty.
pub fn parse_init_args(rest: &[String]) -> Result<InitOptions, String> {
    let mut read = InitRead::default();
    let mut words = rest.iter();
    while let Some(flag) = words.next() {
        if read_rule_flag(flag, &mut words, &mut read.lists, &mut read.nones)?
            || read_once_flag(flag, &mut words, &mut read.once)?
            || read_list_flag(flag, &mut words, &mut read)?
        {
            continue;
        }
        return Err(format!("unknown init argument {flag:?}"));
    }
    finish(read)
}

fn finish(mut read: InitRead) -> Result<InitOptions, String> {
    let mut name = |flag: &str| read.once.remove(flag).ok_or(format!("{flag} is required"));
    let (origin_branch, integration_branch, remote) = (name("--origin")?, name("--integration")?, name("--remote")?);
    let cap_bytes = number(&read.once, "--cap-bytes")?.unwrap_or(DEFAULT_SIZE_CAP);
    let floor_bytes = number(&read.once, "--floor-bytes")?.unwrap_or(DEFAULT_FLOOR_BYTES);
    let (evidence, save_refuse) = rules(&mut read)?;
    let formatter = match (read.formatter.is_empty(), number(&read.once, "--formatter-timeout")?) {
        (true, None) => None,
        (true, Some(_)) => return Err("--formatter-timeout needs --formatter".to_string()),
        (false, None) => return Err("--formatter needs --formatter-timeout <seconds>".to_string()),
        (false, Some(timeout_seconds)) => Some(FormatterConfig { command: read.formatter, timeout_seconds }),
    };
    if read.build_dirs.is_empty() {
        read.build_dirs.push(DEFAULT_BUILD_DIR.to_string());
    }
    let config = Config {
        origin_branch,
        integration_branch,
        remote,
        zones: read.zones,
        root_files: read.root_files,
        build_dirs: read.build_dirs,
        cap_bytes,
        floor_bytes,
        formatter,
        evidence,
        save_refuse,
    };
    Ok(InitOptions { config, replace: read.replace })
}

/// The evidence rule and the save_refuse list from the rule flags read.
fn rules(read: &mut InitRead) -> Result<(Option<EvidenceRule>, Option<Vec<String>>), String> {
    let mut list = |flag: &str| read.lists.remove(flag).unwrap_or_default();
    let (land, publish, patterns) = (list("--require-land"), list("--require-publish"), list("--save-refuse"));
    let evidence = match (read.nones.contains("--require-none"), land.is_empty() && publish.is_empty()) {
        (true, false) => return Err("--require-none is refused with --require-land or --require-publish".to_string()),
        (false, true) => None,
        _ => Some(EvidenceRule { land, publish }),
    };
    let save_refuse = match (read.nones.contains("--save-refuse-none"), patterns.is_empty()) {
        (true, false) => return Err("--save-refuse-none is refused with --save-refuse".to_string()),
        (false, true) => None,
        _ => Some(patterns),
    };
    Ok((evidence, save_refuse))
}

/// The flag's value as a whole number of digits only (no sign), None when the flag was not given.
fn number(once: &BTreeMap<String, String>, flag: &str) -> Result<Option<u64>, String> {
    let Some(value) = once.get(flag) else {
        return Ok(None);
    };
    match value.bytes().all(|b| b.is_ascii_digit()).then(|| value.parse::<u64>()) {
        Some(Ok(number)) => Ok(Some(number)),
        _ => Err(format!("{flag} needs a whole number, not {value:?}")),
    }
}
