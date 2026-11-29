use gitio::{Git, Oid, Person, RunOpts};

/// Builds a real commit with the exact parents supplied by the test, without touching refs or the index. Author and
/// committer are one fixed identity and date passed through gitio's identity arguments, and the tree is always the
/// empty one, so the same label and parents give the same commit id in a repository of the same object format.
pub fn commit(git: &Git, label: &str, parents: &[&Oid]) -> Oid {
    let tree = git.run(&["mktree"], &RunOpts {
        stdin: Some(Vec::new()), ..RunOpts::default()
    }).unwrap();
    let tree = Oid::parse(String::from_utf8(tree.stdout).unwrap().trim()).unwrap();
    let parents: Vec<Oid> = parents.iter().map(|parent| (*parent).clone()).collect();
    let person = Person {
        name: "Integration".into(),
        email: "integration@example.invalid".into(),
        date: Some("2000-01-01T00:00:00+00:00".into()),
    };
    git.commit_tree(&tree, &parents, label, Some(&person), Some(&person)).unwrap()
}
