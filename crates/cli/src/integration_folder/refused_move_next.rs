//! How the next of a refused integration folder move ends, after its clear step, as folder_move_refusal_report shows
//! it. A bare type: folder_move_refusal_report_tests exercises both variants.

/// The tail of a refused move's next, after the step that clears the folder.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RefusedMoveNext {
    /// The next ends by repeating the same command.
    Repeat,
    /// For ccwuji land's own move after its landing, where another zone may append to the batch before a repeat (SPEC-cli
    /// 06, ccwuji land row): the next ends by backing out the batch and landing again each squash that stands.
    BackOutThenLandAgain,
}
