use super::Fixture;
use testkit::{raw_git, RawGitOpts};

pub fn refs(fixture: &Fixture) -> String {
    let output = raw_git(
        &fixture.repo.path,
        &["for-each-ref", "--sort=refname", "--format=%(refname) %(objectname)", "refs/wuji/"],
        &RawGitOpts::default(),
    );
    String::from_utf8(output.stdout).unwrap()
}
