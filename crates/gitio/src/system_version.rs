//! SystemVersion: the installed git's version as Git::system_version answers it (ccvcslib's question 71). Plain
//! data with no logic, so no unit tests.

/// What `git version` reports and whether it meets the write floor. gitio refuses nothing on it: a caller that needs the floor
/// refuses a git whose `meets_write_floor` is false.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SystemVersion {
    /// The version as git reports it (`2.46.0`), vendor suffixes kept (`2.39.5 (Apple Git-154)`, `2.46.0.windows.1`).
    pub found: String,
    /// Whether `found` is at least 2.46.0, compared on its major, minor and patch numbers with suffixes ignored.
    pub meets_write_floor: bool,
}
