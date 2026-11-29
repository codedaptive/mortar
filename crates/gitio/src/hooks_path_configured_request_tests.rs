use crate::hooks_path_configured_request::hooks_path_configured_request;
use std::ffi::OsString;

#[test]
fn reads_core_hooks_path_as_written_with_unset_an_answer() {
    let (args, opts) = hooks_path_configured_request();
    let want: Vec<OsString> = ["config", "--get", "core.hooksPath"].map(OsString::from).to_vec();
    assert_eq!(args, want);
    assert!(opts.read_only);
    assert_eq!(opts.answer_codes, vec![1]);
    assert_eq!(opts.cwd, None);
    assert_eq!(opts.stdin, None);
    assert!(opts.env.is_empty());
}
