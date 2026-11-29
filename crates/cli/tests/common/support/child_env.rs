//! CHILD_ENV: no global or system git config for a mortar or git child started with `.env_clear()`, which drops the
//! GIT_CONFIG_GLOBAL and GIT_CONFIG_NOSYSTEM that make exports to the test process.
pub const CHILD_ENV: [(&str, &str); 2] = [("GIT_CONFIG_GLOBAL", "/dev/null"), ("GIT_CONFIG_NOSYSTEM", "1")];
