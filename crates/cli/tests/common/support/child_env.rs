//! CHILD_ENV: the isolation every child of these tests gets, mortar or git: no global or system git config.
pub const CHILD_ENV: [(&str, &str); 2] = [("GIT_CONFIG_GLOBAL", "/dev/null"), ("GIT_CONFIG_NOSYSTEM", "1")];
