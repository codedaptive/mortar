use super::Prepared;
use std::path::PathBuf;

impl Prepared {
    /// The folder of the push kill shim (testkit's verb kill shim for `push`, killing at the first push).
    pub fn kill_shim(&self) -> PathBuf { self.f.git.repo.join("rit3-kill-shim") }
}
