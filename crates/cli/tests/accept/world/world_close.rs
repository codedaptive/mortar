//! Removes one step's throwaway repositories. Real file I/O: run_step (steps/run_step.rs) records it as a check on
//! every step that ran.

use std::io;

use super::World;

impl World {
    /// Removes the scratch folder and everything the step made in it, then the `tmp` folder, even when the first
    /// removal failed; the first error is the one returned.
    pub fn close(self) -> io::Result<()> {
        let scratch = self.scratch.close();
        let tmp = self.tmp.close();
        scratch.and(tmp)
    }
}
