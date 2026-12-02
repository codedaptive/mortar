//! One of init's evidence or save-refuse flags, read into the lists and nones parse_init_args keeps.

use std::collections::{BTreeMap, BTreeSet};
use std::slice::Iter;

use super::{check_require_name, check_save_pattern, init_flag_value};

/// Ok(true) when `flag` is one of the five rule flags and was read; Ok(false), with nothing read, for any other.
/// --require-land and --require-publish take the next word of `words`, checked by check_require_name;
/// --save-refuse takes it checked by check_save_pattern; each is pushed onto `lists` under its flag, in order.
/// --require-none and --save-refuse-none take no value and go into `nones`; a second one is refused.
pub(crate) fn read_rule_flag(
    flag: &str,
    words: &mut Iter<'_, String>,
    lists: &mut BTreeMap<String, Vec<String>>,
    nones: &mut BTreeSet<String>,
) -> Result<bool, String> {
    match flag {
        "--require-land" | "--require-publish" => {
            let name = init_flag_value(flag, words.next())?;
            check_require_name(flag, &name)?;
            lists.entry(flag.to_string()).or_default().push(name);
        }
        "--save-refuse" => {
            let pattern = init_flag_value(flag, words.next())?;
            check_save_pattern(&pattern)?;
            lists.entry(flag.to_string()).or_default().push(pattern);
        }
        "--require-none" | "--save-refuse-none" => {
            if !nones.insert(flag.to_string()) {
                return Err(format!("{flag} is given twice"));
            }
        }
        _ => return Ok(false),
    }
    Ok(true)
}
