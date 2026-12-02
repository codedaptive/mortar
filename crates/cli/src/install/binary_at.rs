//! What stands at `~/.local/bin/ccwuji` (`ccwuji.exe` on Windows) before install places the binary.
//! A bare type; plan_placement_tests exercises it.

/// Absent: nothing there. Same: this binary (its canonical path, or the same bytes). Wuji: another Wuji build
/// (file_has_marker finds WUJI_MARKER in it). Foreign: anything else, which install refuses to replace.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinaryAt {
    Absent,
    Same,
    Wuji,
    Foreign,
}
