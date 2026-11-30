//! vcs_person: gitio's Person as the Person ccvcslib's question 54 (`commit_tree`) records.

use crate::Person;
use std::time::{SystemTime, UNIX_EPOCH};

/// Name and email unchanged; a date given is passed through as given, empty included. ccvcslib needs a date, so None
/// gets the instant `now` in git's raw form as UTC, `<unix seconds> +0000`; git choosing the date itself would write
/// the local offset instead. A `now` before 1970 counts as second 0.
pub(crate) fn vcs_person(person: &Person, now: SystemTime) -> ccvcslib::Person {
    ccvcslib::Person {
        name: person.name.clone(),
        email: person.email.clone(),
        date: person.date.clone().unwrap_or_else(|| {
            format!("{} +0000", now.duration_since(UNIX_EPOCH).map_or(0, |since| since.as_secs()))
        }),
    }
}
