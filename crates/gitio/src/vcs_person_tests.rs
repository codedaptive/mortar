use crate::vcs_person::vcs_person;
use crate::Person;
use std::time::{Duration, UNIX_EPOCH};

#[test]
fn converts_people() {
    let now = UNIX_EPOCH + Duration::from_secs(1_700_000_123);
    let cases = [
        ("a date given passes through", Some("1600000000 +0200"), "1600000000 +0200"),
        ("an empty date passes through", Some(""), ""),
        ("a date in another form passes through", Some("2020-01-02T03:04:05Z"), "2020-01-02T03:04:05Z"),
        ("no date is the current instant in UTC", None, "1700000123 +0000"),
    ];
    for (name, date, expected) in cases {
        let person =
            Person { name: "Ada Lovelace".into(), email: "ada@example.com".into(), date: date.map(String::from) };
        let want = ccvcslib::Person {
            name: "Ada Lovelace".into(),
            email: "ada@example.com".into(),
            date: expected.into(),
        };
        assert_eq!(vcs_person(&person, now), want, "{name}");
    }
}
