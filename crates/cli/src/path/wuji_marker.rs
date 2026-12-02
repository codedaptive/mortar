//! WUJI_MARKER: the fixed bytes every Wuji binary carries, so `ccwuji guard install` can tell a copy of Wuji from
//! another program named `ccwuji` by reading the file, never by running it. It is never printed.
//! No sibling test: a bare static with no behaviour; marker_in_chunks_tests cover the search for it, and the
//! read of real files for it is covered by the integration tests crates/cli/tests/guard_runs/guard_path.rs through
//! `ccwuji guard install`. `#[used]` keeps it in the object file; main_entry's black_box keeps it through release and
//! LTO.

/// The marker: NUL-bounded so it reads as no word in a program's text, with a random tail so no other program
/// carries it by chance.
#[used]
pub static WUJI_MARKER: [u8; 35] = *b"\0wuji-binary-marker/5e3a9d7c1e4b9a\0";
