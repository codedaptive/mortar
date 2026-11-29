use super::{set_ref, Fixture};
use gitio::{Git, Oid};
use testkit::{raw_git, RawGitOpts, TestRepo};

impl Fixture {
    pub fn new() -> Self {
        let repo = TestRepo::new().unwrap();
        let git = Git::new(&repo.path);
        // Non-branch refs may point at blobs: no author identity, clocks, or working index needed.
        let objects = ["old\n", "new\n", "foreign\n"].map(|content| {
            let output = raw_git(&repo.path, &["hash-object", "-w", "--stdin"], &RawGitOpts {
                stdin: Some(content.as_bytes().to_vec()),
                ..RawGitOpts::default()
            });
            Oid::parse(String::from_utf8(output.stdout).unwrap().trim_end()).unwrap()
        });
        for name in ["refs/mortar/a", "refs/mortar/b"] {
            set_ref(&git, name, &objects[0]);
        }
        let common = repo.path.join(".git");
        Self { repo, git, common, objects }
    }
}
