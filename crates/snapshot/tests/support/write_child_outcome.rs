use std::fs;

/// The child's half of `shim_child`: writes `text` to the file the parent named in MORTAR_CHILD_OUTCOME.
pub fn write_child_outcome(text: &str) {
    let outcome = std::env::var_os("MORTAR_CHILD_OUTCOME").expect("MORTAR_CHILD_OUTCOME is set only in a shim_child child");
    fs::write(&outcome, text).unwrap_or_else(|e| panic!("write child outcome {outcome:?}: {e}"));
}
