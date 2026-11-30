use super::assert_clean;
use crate::history::History;
use land::BisectReport;

/// Every probe's folder is gone, and the repository is clean.
pub fn assert_probes_removed(history: &History, report: &BisectReport) {
    assert!(!report.probes.is_empty());
    for probe in &report.probes {
        assert!(!probe.folder.exists(), "{} still exists", probe.folder.display());
    }
    assert_clean(history);
}
