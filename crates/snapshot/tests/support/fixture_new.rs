use super::{fixture_target, run, write, Fixture};
use gitio::{Git, Oid};
use oplog::{acquire_lock, host_name, recover, KillPidProbe, LockName, LockRecord};
use testkit::TestRepo;

impl Fixture {
    pub fn new(files: &[(&str, &[u8])]) -> Self {
        let repo = TestRepo::new().unwrap();
        let git = Git::new(&repo.path);
        // TestRepo writes the identity "Mortar Test"; this repo config replaces it and turns signing off, so the
        // commits gitio makes in the fixture use this identity and are never signed.
        for (key, value) in [("user.name", "Fixture Author"), ("user.email", "author@example.invalid"), ("commit.gpgsign", "false")] {
            run(&git, &["config", key, value]);
        }
        write(&repo.path, "root.txt", b"base\n");
        for (path, bytes) in files { write(&repo.path, path, bytes); }
        run(&git, &["add", "-A"]);
        run(&git, &["commit", "-m", "fixture"]);
        let head = Oid::parse(std::str::from_utf8(&run(&git, &["rev-parse", "HEAD"])).unwrap().trim()).unwrap();
        let common = git.common_dir().unwrap();
        let target = fixture_target();
        let refname = "refs/mortar/snap/snapshot-zone/request-17".into();
        let holder = LockRecord { pid: std::process::id(), host: host_name().unwrap(), key: "snapshot-integration".into(), since: 100 };
        let lock = acquire_lock(&common, &LockName::Join(target.zone.clone()), &holder, &KillPidProbe).unwrap();
        assert!(recover(&git, &common).unwrap().is_empty());
        Self { repo, git, head, common, target, refname, lock }
    }
}

