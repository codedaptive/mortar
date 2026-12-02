//! One of init's once-valued flags, read into the once map parse_init_args keeps.

use std::collections::BTreeMap;
use std::slice::Iter;

use super::init_flag_value;

/// Ok(true) when `flag` is one of the six once-valued flags (--origin, --integration, --remote, --cap-bytes,
/// --floor-bytes, --formatter-timeout) and was read; Ok(false), with nothing read, for any other. The value is the
/// next word of `words`, read by init_flag_value, and goes into `once` under its flag; a second one is refused with
/// "<flag> is given twice".
pub(crate) fn read_once_flag(
    flag: &str,
    words: &mut Iter<'_, String>,
    once: &mut BTreeMap<String, String>,
) -> Result<bool, String> {
    match flag {
        "--origin" | "--integration" | "--remote" | "--cap-bytes" | "--floor-bytes" | "--formatter-timeout" => {
            let value = init_flag_value(flag, words.next())?;
            if once.insert(flag.to_string(), value).is_some() {
                return Err(format!("{flag} is given twice"));
            }
            Ok(true)
        }
        _ => Ok(false),
    }
}
