use super::{Prepared, ANSWER};
use land::{PublishAnswer, PublishError};

impl Prepared {
    /// Takes the Land lock, recovers and publishes in a child with the kill shim first on PATH (its count is past
    /// the kill, so every git call runs), and asserts the child's answer is `expected`.
    pub fn publish_in_child(&self, expected: Result<PublishAnswer, PublishError>) {
        let output = self.child("push_kill::rit_publish_worker", &self.kill_shim()).output().unwrap();
        assert!(output.status.success(), "publish worker failed: {output:?}");
        let stdout = String::from_utf8(output.stdout).unwrap();
        let answers = stdout.lines().filter_map(|line| line.strip_prefix(ANSWER)).collect::<Vec<_>>();
        assert_eq!(answers, vec![format!("{expected:?}")]);
    }
}
