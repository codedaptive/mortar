//! rename_lost_race: only old gone and new there is a lost race; every other layout is a real failure.

use super::rename_lost_race;

#[test]
fn only_old_gone_and_new_there_is_a_lost_race() {
    let rows = [
        ("old gone, new there", false, true, true),
        ("old there, new gone", true, false, false),
        ("both there", true, true, false),
        ("neither there", false, false, false),
    ];
    for (case, old_there, new_there, expected) in rows {
        assert_eq!(rename_lost_race(old_there, new_there), expected, "{case}");
    }
}
