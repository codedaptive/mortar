//! A Crash as its name. Covered by the shell step (steps/shell.rs), whose before and after kills each name it in their
//! line, on every drive.

use super::Crash;

impl Crash {
    /// The word for this Crash in a check line (the shell step writes it into its line).
    pub fn as_str(self) -> &'static str {
        match self {
            Crash::Before => "before",
            Crash::After => "after",
        }
    }
}
