use crate::support::raw_opts;
use gitio::{Git, Oid};
use testkit::raw_git;

pub fn set_ref(git: &Git, name: &str, oid: &Oid) {
    raw_git(&git.repo, &["update-ref", name, oid.as_str()], &raw_opts());
}
