//! The fixtures' config with the operator's explicit "require nothing" evidence rule: land and publish refuse a
//! config with no rule, and most fixtures land or publish without recording evidence.
use std::path::Path;
use super::{write_fixture_rule, Config};

/// write_fixture_rule with `--require-none` (both lists empty).
pub fn write_fixture_config(root: &Path, config: &Config) -> Result<(), String> {
    write_fixture_rule(root, config, &["--require-none"])
}
