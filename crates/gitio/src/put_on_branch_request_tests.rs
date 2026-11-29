use crate::put_on_branch_request::put_on_branch_request;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

#[test]
fn argv_points_head_in_the_folder_and_unusable_names_are_refused() {
    let folder = Path::new("/work/linked");
    let rows: [(&str, Option<[&str; 4]>); 6] = [
        ("refs/heads/feature", Some(["symbolic-ref", "--end-of-options", "HEAD", "refs/heads/feature"])),
        ("refs/zones/gitio", Some(["symbolic-ref", "--end-of-options", "HEAD", "refs/zones/gitio"])),
        ("feature", None),
        ("heads/feature", None),
        ("-refs/heads/x", None),
        ("", None),
    ];
    for (full_ref, want) in rows {
        let result = put_on_branch_request(folder, full_ref);
        match want {
            Some(want) => {
                let (args, opts) = result.unwrap();
                assert_eq!(args, want.map(OsString::from).to_vec(), "{full_ref:?}");
                assert_eq!(opts.cwd, Some(PathBuf::from("/work/linked")), "{full_ref:?}");
                assert!(!opts.read_only, "{full_ref:?}");
                assert!(opts.answer_codes.is_empty(), "{full_ref:?}");
                assert!(opts.env.is_empty(), "{full_ref:?}");
                assert_eq!(opts.stdin, None, "{full_ref:?}");
            }
            None => {
                let err = result.unwrap_err();
                assert_eq!(err.code, None, "{full_ref:?}");
                assert!(err.stderr.contains(&format!("{full_ref:?}")), "{full_ref:?}: {}", err.stderr);
            }
        }
    }
}
