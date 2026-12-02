//! read_list_flag: --zone (through parse_zone_flag), --root-file, --build-dir and --formatter each read the next word
//! in order, --replace is read once and refused the second time, a missing value is refused, and any other flag is
//! left unread.
//! Unit test: read_list_flag, parse_zone_flag and init_flag_value are pure.

use std::collections::BTreeMap;

use super::{read_list_flag, InitRead};
use crate::config::ZoneConfig;

/// One row: the flag, the words after it, the answer, and the words left unread.
type Row = (&'static str, &'static [&'static str], Result<bool, String>, &'static [&'static str]);

fn strings(words: &[&str]) -> Vec<String> {
    words.iter().map(|word| (*word).to_string()).collect()
}

/// The answer for `flag` followed by `rest`, read into `read`, and the words left unread.
fn read_into(read: &mut InitRead, flag: &str, rest: &[&str]) -> (Result<bool, String>, Vec<String>) {
    let rest = strings(rest);
    let mut words = rest.iter();
    let answer = read_list_flag(flag, &mut words, read);
    (answer, words.cloned().collect())
}

#[test]
fn each_list_flag_is_read_in_order_and_others_are_not() {
    let rows: [Row; 12] = [
        ("--zone", &["cli=crates/cli,Makefile", "next"], Ok(true), &["next"]),
        ("--root-file", &["Cargo.toml", "next"], Ok(true), &["next"]),
        ("--build-dir", &["target", "next"], Ok(true), &["next"]),
        ("--formatter", &["rustfmt", "next"], Ok(true), &["next"]),
        ("--replace", &["next"], Ok(true), &["next"]),
        ("--zone", &["gitio=crates/gitio"], Ok(true), &[]),
        ("--root-file", &["Makefile"], Ok(true), &[]),
        ("--build-dir", &["out"], Ok(true), &[]),
        ("--formatter", &["--edition"], Ok(true), &[]),
        ("--replace", &["next"], Err("--replace is given twice".to_string()), &["next"]),
        ("--zone", &["cli=other"], Err("--zone \"cli\" is given twice".to_string()), &[]),
        ("--origin", &["main"], Ok(false), &["main"]),
    ];
    let mut read = InitRead::default();
    for (flag, rest, answer, left) in rows {
        assert_eq!(read_into(&mut read, flag, rest), (answer, strings(left)), "{flag} {rest:?}");
    }
    let zones = BTreeMap::from([
        ("cli".to_string(), ZoneConfig { paths: strings(&["crates/cli", "Makefile"]) }),
        ("gitio".to_string(), ZoneConfig { paths: strings(&["crates/gitio"]) }),
    ]);
    assert_eq!(read.zones, zones);
    assert_eq!(read.root_files, strings(&["Cargo.toml", "Makefile"]));
    assert_eq!(read.build_dirs, strings(&["target", "out"]));
    assert_eq!(read.formatter, strings(&["rustfmt", "--edition"]));
    assert!(read.replace);
    assert!(read.once.is_empty() && read.lists.is_empty() && read.nones.is_empty());

    for flag in ["--zone", "--root-file", "--build-dir", "--formatter"] {
        let missing = read_into(&mut InitRead::default(), flag, &[]);
        assert_eq!(missing, (Err(format!("{flag} needs a value")), vec![]), "{flag} missing");
    }
}
