//! Wuji's settings for one repository.
//! A bare type; decode_config_tests, encode_config_tests and protected_refs_tests exercise it.

use std::collections::BTreeMap;

use land::EvidenceRule;

use super::{FormatterConfig, ZoneConfig};

/// The three branch and remote names are non-empty; Wuji holds no default names. `zones` is keyed
/// by zone name. `cap_bytes` is the snapshot size cap, `floor_bytes` the free-disk floor; `formatter` None
/// means the team runs none. `evidence` None means no evidence rule is set (SPEC-land 10 has land and publish
/// refuse without one). `save_refuse` None means no list is set (SPEC-cli 02 names the default list for that case);
/// Some(empty) is an explicit empty list.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Config {
    pub origin_branch: String,
    pub integration_branch: String,
    pub remote: String,
    pub zones: BTreeMap<String, ZoneConfig>,
    pub root_files: Vec<String>,
    pub build_dirs: Vec<String>,
    pub cap_bytes: u64,
    pub floor_bytes: u64,
    pub formatter: Option<FormatterConfig>,
    pub evidence: Option<EvidenceRule>,
    pub save_refuse: Option<Vec<String>>,
}
