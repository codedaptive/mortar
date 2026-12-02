//! One of init's repeatable flags, or --replace, read into the InitRead parse_init_args keeps.

use std::slice::Iter;

use super::{init_flag_value, parse_zone_flag, InitRead};

/// Ok(true) when `flag` is --replace, --zone, --root-file, --build-dir or --formatter and was read; Ok(false), with
/// nothing read, for any other. --replace takes no value and sets `read.replace`; a second one is refused with
/// "--replace is given twice". The others take the next word of `words`, read by init_flag_value: --zone's goes to
/// parse_zone_flag, and --root-file's, --build-dir's and --formatter's are pushed onto their lists, in order.
pub(crate) fn read_list_flag(flag: &str, words: &mut Iter<'_, String>, read: &mut InitRead) -> Result<bool, String> {
    match flag {
        "--replace" if read.replace => return Err("--replace is given twice".to_string()),
        "--replace" => read.replace = true,
        "--zone" => parse_zone_flag(&mut read.zones, &init_flag_value(flag, words.next())?)?,
        "--root-file" => read.root_files.push(init_flag_value(flag, words.next())?),
        "--build-dir" => read.build_dirs.push(init_flag_value(flag, words.next())?),
        "--formatter" => read.formatter.push(init_flag_value(flag, words.next())?),
        _ => return Ok(false),
    }
    Ok(true)
}
