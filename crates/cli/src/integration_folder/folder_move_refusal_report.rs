//! The report of an integration folder that could not move: after a verb moved its branch, or at the finish of a
//! move a stopped run left undone, before the verb's land call. Its next clears the folder, then repeats the
//! command or, for ccwuji land's own move after its landing, backs out the batch and lands it again.

use std::path::Path;

use gitio::Oid;

use super::{MoveBlock, RefusedMoveNext};
use crate::report::{ExitCode, OutValue, Report};

/// Exit 3 "folder-not-moved": `done` (what the verb did, given by the caller), then that the integration folder at
/// `folder` could not move from `old` to `new`, what blocked it, and that `verb` stopped. For
/// MoveBlock::Paths the paths in the way follow one per line, and the next is to move each out or put it back to
/// the folder's index copy, leaving the index as it is; for MoveBlock::Other it is to clear what stops the folder,
/// leaving its index as it is. `then` gives the rest of the next: RefusedMoveNext::Repeat ends with `repeat`, the
/// same command run again, which finishes the move when the folder was cleared as the next says (a clear that resets
/// the index to HEAD leaves no stall for the repeat to see, and the files are then their owner's, unreported);
/// RefusedMoveNext::BackOutThenLandAgain says to back out the batch with ccwuji back-out, then land again each squash
/// that stands, in landing order, this one with `repeat`. The next names no git command.
/// Fields: the folder, old and new as text, and for Paths the paths as texts.
#[allow(clippy::too_many_arguments)] // eight inputs, each a distinct fact of the refusal and its next
pub fn folder_move_refusal_report(
    verb: &str,
    done: &str,
    folder: &Path,
    old: &Oid,
    new: &Oid,
    block: &MoveBlock,
    repeat: &str,
    then: RefusedMoveNext,
) -> Report {
    let shown = folder.display();
    let mut fields = vec![
        ("folder".to_string(), OutValue::Text(shown.to_string())),
        ("old".to_string(), OutValue::Text(old.to_string())),
        ("new".to_string(), OutValue::Text(new.to_string())),
    ];
    let tail = match then {
        RefusedMoveNext::Repeat => format!("then repeat the same command: {repeat}"),
        RefusedMoveNext::BackOutThenLandAgain => format!(
            "then back out the batch: ccwuji back-out --actor <name>; then land again each squash that stands, in landing \
             order, this one with: {repeat}"
        ),
    };
    let mut lines = vec![done.to_string()];
    let next = match block {
        MoveBlock::Paths(paths) => {
            let texts: Vec<String> = paths.iter().map(|path| path.display().to_string()).collect();
            lines.push(format!(
                "the integration folder {shown} could not move from {old} to {new}: local changes are in the way at:"
            ));
            lines.extend(texts.iter().cloned());
            fields.push(("paths".to_string(), OutValue::Texts(texts)));
            format!(
                "move each path listed out of the integration folder {shown}, or put it back to the folder's index \
                 copy, and leave the index as it is; {tail}"
            )
        }
        MoveBlock::Other(why) => {
            lines.push(format!("the integration folder {shown} could not move from {old} to {new}: {why}"));
            format!("clear what stops the integration folder {shown} from moving, leaving its index as it is; {tail}")
        }
    };
    lines.push(format!("{verb} stopped here"));
    Report {
        verb: verb.to_string(),
        exit: ExitCode::Refused,
        outcome: "folder-not-moved".to_string(),
        lines,
        owner: Some(format!("the integration folder {shown}")),
        next,
        fields,
    }
}
