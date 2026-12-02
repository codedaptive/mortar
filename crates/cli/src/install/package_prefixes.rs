//! PACKAGE_PREFIXES: the package-manager prefixes under which install skips placement.
//! No sibling test: a bare static with no behaviour. run_install reads it into InstallEnv.prefixes;
//! placement_skip_tests test placement_skip with prefixes of their own.

/// Homebrew's prefixes on Apple silicon and Intel: a binary under one is the package manager's to place.
#[cfg(unix)]
pub const PACKAGE_PREFIXES: &[&str] = &["/opt/homebrew", "/usr/local"];

/// None on Windows: `/opt/homebrew` and `/usr/local` are Unix folders.
#[cfg(not(unix))]
pub const PACKAGE_PREFIXES: &[&str] = &[];
