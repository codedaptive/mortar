//! stats_zone_arg: no words is every zone, one --zone in either form is that zone, anything else is a usage reason
//! naming what is wrong. Unit test: a plain function.

use super::stats_zone_arg;

/// The words, and the zone or the reason expected.
type Row = (&'static [&'static str], Result<Option<&'static str>, &'static str>);

#[test]
fn stats_zone_arg_reads_one_optional_zone() {
    let rows: &[Row] = &[
        (&[], Ok(None)),
        (&["--zone", "core"], Ok(Some("core"))),
        (&["--zone=core"], Ok(Some("core"))),
        (&["--zone"], Err("--zone needs a value")),
        (&["--zone="], Err("--zone needs a zone name, not \"\"")),
        (&["--zone", ""], Err("--zone needs a zone name, not \"\"")),
        (&["--zone", "--json"], Err("--zone needs a zone name, not \"--json\"")),
        (&["--zone=-x"], Err("--zone needs a zone name, not \"-x\"")),
        (&["--zone", "core", "--zone=web"], Err("--zone is given twice")),
        (&["core"], Err("unknown word \"core\"")),
        (&["--zone", "core", "extra"], Err("unknown word \"extra\"")),
    ];
    for (words, expected) in rows {
        let words: Vec<String> = words.iter().map(ToString::to_string).collect();
        let expected = expected.map(|zone| zone.map(ToString::to_string)).map_err(ToString::to_string);
        assert_eq!(stats_zone_arg(&words), expected, "{words:?}");
    }
}
