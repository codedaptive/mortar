//! floor_command: the command the git floor's refusals name in their next step, `ccwuji <command> again`.

use crate::args::{sub_verb_reader, ParsedArgs};

/// The verb's name, with its sub-verb added for a verb that takes one (sub_verb_reader: folder and guard), since
/// `ccwuji guard` or `ccwuji folder` alone is not a step anyone can run (SPEC-cli 01, Folder context): `guard install`,
/// `folder request`. parse_args has already refused a folder or guard line whose first word after the verb is no
/// sub-verb, so that word is the sub-verb.
pub(crate) fn floor_command(args: &ParsedArgs) -> String {
    let verb = args.verb.name;
    match sub_verb_reader(verb).and(args.rest.first()) {
        Some(sub) => format!("{verb} {sub}"),
        None => verb.to_string(),
    }
}
