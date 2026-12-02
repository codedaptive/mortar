//! HARNESSES: the harnesses install can wire Wuji's skill into, in the order install lists them.

use super::HarnessSpec;

/// claude, codex and cursor. Each is detected by its folder in HOME; its skills folder is where the harness reads
/// skills from (codex's is `.agents/skills`, not under `.codex`), relative, its parts separated by `/`; skill_path
/// joins those parts one by one, so a printed path carries the platform's own separator.
pub const HARNESSES: &[HarnessSpec] = &[
    HarnessSpec { name: "claude", folder: ".claude", skills: ".claude/skills" },
    HarnessSpec { name: "codex", folder: ".codex", skills: ".agents/skills" },
    HarnessSpec { name: "cursor", folder: ".cursor", skills: ".cursor/skills" },
];
