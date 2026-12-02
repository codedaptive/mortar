//! Installation upgrades old hooks but refuses a foreign hook before writing.

use super::fixture::{refs, Fixture, NEW, OLD, USER};
use land::{guard_install, GuardError};

#[test]
fn guard_install_old_and_foreign_hooks() {
    for foreign in [None, Some(0), Some(1)] {
        let fixture = Fixture::new();
        for (index, old) in OLD.iter().enumerate() {
            fixture.write(index, if foreign == Some(index) { USER } else { old });
        }
        let result = guard_install(&fixture.git, &refs());
        match foreign {
            None => {
                assert!(result.is_ok(), "{result:?}");
                for (index, expected) in NEW.iter().enumerate() {
                    assert_eq!(fixture.read(index).as_deref(), Some(*expected));
                }
            }
            Some(index) => {
                assert!(matches!(result, Err(GuardError::ForeignHook { path }) if path == fixture.path(index)));
                for (i, old) in OLD.iter().enumerate() {
                    assert_eq!(fixture.read(i).as_deref(), Some(if i == index { USER } else { old }));
                }
                assert!(!fixture.repo.path.join(".git/wuji/guard.json").exists());
            }
        }
    }
}
