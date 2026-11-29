use crate::read_configured_value::read_configured_value;
use crate::Output;

fn output(status: i32, stdout: &[u8]) -> Output {
    Output { status, stdout: stdout.to_vec(), stderr: Vec::new() }
}

/// The answer a row expects: Some(value read), or None for a refusal.
type Want = Option<Option<&'static str>>;

#[test]
fn the_value_comes_back_as_written_and_unset_is_none() {
    let rows: [(i32, &[u8], Want); 7] = [
        (1, b"", Some(None)),
        (0, b"\n", Some(Some(""))),
        (0, b"rel/h\n", Some(Some("rel/h"))),
        (0, b"~/x\n", Some(Some("~/x"))),
        (0, b"/a/b\n", Some(Some("/a/b"))),
        (0, b"my hooks dir\n", Some(Some("my hooks dir"))),
        (0, b"bad\xff\n", None),
    ];
    for (status, stdout, want) in rows {
        let result = read_configured_value(&output(status, stdout));
        match want {
            Some(want) => assert_eq!(result.unwrap().as_deref(), want, "{stdout:?}"),
            None => {
                let err = result.unwrap_err();
                assert_eq!(err.code, None, "{stdout:?}");
                assert!(err.stderr.contains("bad"), "{stdout:?}: {}", err.stderr);
            }
        }
    }
}
