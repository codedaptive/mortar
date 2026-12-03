//! The move of the old mortar-named store, files, refs and hooks to the wuji names, through the built ccwuji
//! binary, against throwaway repositories with real Git. old_layout is the fixture; it uses unix symlinks.
#![cfg(unix)]
#[allow(dead_code)]
#[path = "../common/json.rs"]
mod json;
#[allow(dead_code)]
#[path = "../common/support/mod.rs"]
mod support;
pub(crate) mod old_layout;
mod rename_move_tests;
