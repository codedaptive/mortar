//! help_topic: what a help request asks for.
//! A bare type; help_asked_tests and help_report_tests exercise it.

use super::{HelpEntry, HelpGroup};

/// Program: the program help. Operator: `ccwuji help operator`: the operator's flow. Verb: one verb's help, with the
/// group its row is in. Unknown: `ccwuji help <word>` for a word that is no verb (exit 2). TooMany: `ccwuji help`
/// with more than one argument (exit 2).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum HelpTopic {
    Program,
    Operator,
    Verb(&'static HelpGroup, &'static HelpEntry),
    Unknown(String),
    TooMany,
}
