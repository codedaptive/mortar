//! The words of `ccwuji stats`: the optional `--zone <zone>`. Tested by stats_zone_arg_tests.

/// `rest` may hold `--zone <z>` or `--zone=<z>`, once; no words is None (every zone). A missing, empty or dashed
/// value, a second --zone, or any other word is Err with the reason, which the caller reports as stats' usage
/// (exit 2).
pub fn stats_zone_arg(rest: &[String]) -> Result<Option<String>, String> {
    let mut zone: Option<String> = None;
    let mut words = rest.iter();
    while let Some(word) = words.next() {
        let value = match word.strip_prefix("--zone=") {
            Some(value) => value,
            None if word == "--zone" => words.next().map(String::as_str).ok_or("--zone needs a value")?,
            None => return Err(format!("unknown word {word:?}")),
        };
        if value.is_empty() || value.starts_with('-') {
            return Err(format!("--zone needs a zone name, not {value:?}"));
        }
        if zone.is_some() {
            return Err("--zone is given twice".to_string());
        }
        zone = Some(value.to_string());
    }
    Ok(zone)
}
