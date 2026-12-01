use super::GitRepo;
use gitio::Git;

impl GitRepo {
    pub fn new() -> Self {
        let repository = testkit::TestRepo::new().unwrap();
        Self { git: Git::new(&repository.path), repository }
    }
}
