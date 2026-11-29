//! git_env: the environment of the fixtures' own git runs, and the identity and date it fixes.

use std::ffi::OsString;

/// The author and committer name of the fixture's own commits and the repository's configured user.name.
pub(super) const NAME: &str = "Zit";
/// The author and committer email of the fixture's own commits and the repository's configured user.email.
pub(super) const EMAIL: &str = "zit@example.invalid";
/// The author and committer date of the fixture's own commits.
pub(super) const DATE: &str = "2000-01-01T00:00:00+00:00";

/// Git's config isolated and the fixed identity with `date`, for the fixtures' own git runs.
pub fn git_env(date: &str) -> Vec<(OsString, OsString)> {
    [
        ("GIT_CONFIG_NOSYSTEM", "1"),
        ("GIT_CONFIG_GLOBAL", "/dev/null"),
        ("GIT_AUTHOR_NAME", NAME),
        ("GIT_AUTHOR_EMAIL", EMAIL),
        ("GIT_AUTHOR_DATE", date),
        ("GIT_COMMITTER_NAME", NAME),
        ("GIT_COMMITTER_EMAIL", EMAIL),
        ("GIT_COMMITTER_DATE", date),
    ]
    .map(|(key, value)| (key.into(), value.into()))
    .to_vec()
}
