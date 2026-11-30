//! label_for_vcs: gitio's operation label as ccvcslib's, for the writes that take one (questions 52, 53 and 69).

use crate::OperationLabel;
use ccvcslib::OperationLabel as VcsOperationLabel;

/// The same name and value; None stays None. ccvcslib decides which labels it sets (question 73).
pub(crate) fn label_for_vcs(label: Option<&OperationLabel>) -> Option<VcsOperationLabel> {
    label.map(|label| VcsOperationLabel { name: label.name.clone(), value: label.value.clone() })
}
