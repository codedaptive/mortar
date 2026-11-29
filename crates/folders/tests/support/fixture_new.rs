use super::{run, write, Fixture};
use gitio::{Git, Oid};
use testkit::TestRepo;

impl Fixture {
    pub fn new() -> Self {
        let repo = TestRepo::new().unwrap();
        let git = Git::new(&repo.path);
        for (path, content) in [
            ("Cargo.toml", "# root build file\n"), ("README", "root file\n"),
            ("kit/zone/file", "zone\n"), ("kit/zone/conflict", "base\n"),
            ("kit/dependency/file", "dependency\n"), ("needed/file", "needed\n"), ("other/file", "other\n"),
        ] { write(&repo.path, path, content.as_bytes()); }
        run(&git, &["config", "user.name", "Folder Fixture"]);
        run(&git, &["config", "user.email", "fixture@example.invalid"]);
        run(&git, &["add", "-A"]);
        run(&git, &["commit", "-m", "folder fixture"]);
        let head = Oid::parse(std::str::from_utf8(&run(&git, &["rev-parse", "HEAD"])).unwrap().trim()).unwrap();
        let common = git.common_dir().unwrap();
        assert!(oplog::recover(&git, &common).unwrap().is_empty());
        Self { repo, git, head, common }
    }
}
