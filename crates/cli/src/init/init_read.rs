//! What parse_init_args has read of init's flags so far, before the defaults and cross-flag rules are applied.
//! No sibling test: it holds no behaviour of its own; read_list_flag_tests and parse_init_args_tests exercise it.

use std::collections::{BTreeMap, BTreeSet};

use crate::config::ZoneConfig;

#[derive(Default)]
pub(crate) struct InitRead {
    /// The once-valued flags' values, keyed by flag (read_once_flag).
    pub(crate) once: BTreeMap<String, String>,
    /// The zones of --zone, by name (read_list_flag through parse_zone_flag).
    pub(crate) zones: BTreeMap<String, ZoneConfig>,
    /// --root-file, --build-dir and --formatter values, each in the order given (read_list_flag).
    pub(crate) root_files: Vec<String>,
    pub(crate) build_dirs: Vec<String>,
    pub(crate) formatter: Vec<String>,
    /// The values of --require-land, --require-publish and --save-refuse, keyed by flag, in the order given.
    pub(crate) lists: BTreeMap<String, Vec<String>>,
    /// --require-none and --save-refuse-none, when given.
    pub(crate) nones: BTreeSet<String>,
    /// --replace was given (read_list_flag).
    pub(crate) replace: bool,
}
