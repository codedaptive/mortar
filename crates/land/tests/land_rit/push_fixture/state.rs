use super::Prepared;
use std::path::PathBuf;

impl Prepared {
    pub fn state(&self) -> PathBuf { self.f.common.join("mortar/landing.json") }
}
