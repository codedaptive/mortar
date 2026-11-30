use crate::Exclude;
use crate::excludes_for_vcs::excludes_for_vcs;

#[test]
fn converts_excludes_kind_for_kind() {
    let cases = [
        ("one folder part", Exclude::Folder("target".into()), ccvcslib::Exclude::Folder("target".into())),
        ("two folder parts", Exclude::Folder("build/out".into()), ccvcslib::Exclude::Folder("build/out".into())),
        ("a path", Exclude::Path("src/big.bin".into()), ccvcslib::Exclude::Path("src/big.bin".into())),
        ("pattern characters as text", Exclude::Path("a*[b]?.txt".into()), ccvcslib::Exclude::Path("a*[b]?.txt".into())),
        ("refusable, left to q57", Exclude::Folder("../up".into()), ccvcslib::Exclude::Folder("../up".into())),
    ];
    for (name, exclude, want) in cases {
        assert_eq!(excludes_for_vcs(&[exclude]), vec![want], "{name}");
    }
}

#[test]
fn keeps_exclude_order() {
    let excludes = [Exclude::Path("z".into()), Exclude::Folder("a".into())];
    let want = vec![ccvcslib::Exclude::Path("z".into()), ccvcslib::Exclude::Folder("a".into())];
    assert_eq!(excludes_for_vcs(&excludes), want);
    assert_eq!(excludes_for_vcs(&[]), Vec::<ccvcslib::Exclude>::new());
}
