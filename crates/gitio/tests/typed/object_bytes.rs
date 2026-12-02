use crate::fixture::repo;
use crate::support::raw_opts;
use gitio::{Git, Oid};
use std::panic::catch_unwind;
use testkit::{raw_git, RawGitOpts};

fn blob(git: &Git, bytes: &[u8]) -> Oid {
    let written = raw_git(&git.repo, &["hash-object", "-w", "--stdin"], &RawGitOpts {
        stdin: Some(bytes.to_vec()), ..raw_opts()
    });
    Oid::parse(String::from_utf8(written.stdout).unwrap().trim_end()).unwrap()
}

#[test]
fn object_bytes_returns_stored_bytes() {
    let cases = ["non_utf8", "order_and_repeats", "empty", "absent"];
    let mut failed = Vec::new();
    for name in cases {
        let result = catch_unwind(|| {
            let r = repo();
            match name {
                "non_utf8" => {
                    let id = blob(&r.git, &[0xff, 0x00, 0xfe, b'\n', 0x80]);
                    assert_eq!(r.git.object_bytes(&[id]).unwrap(), vec![vec![0xff, 0x00, 0xfe, b'\n', 0x80]]);
                }
                "order_and_repeats" => {
                    let a = blob(&r.git, b"A");
                    let b = blob(&r.git, b"B");
                    assert_eq!(r.git.object_bytes(&[b.clone(), a, b]).unwrap(), vec![b"B".to_vec(), b"A".to_vec(), b"B".to_vec()]);
                }
                "empty" => assert_eq!(r.git.object_bytes(&[]).unwrap(), Vec::<Vec<u8>>::new()),
                "absent" => {
                    let id = Oid::parse(&"1".repeat(40)).unwrap();
                    let answer = r.git.object_bytes(&[id]);
                    assert!(matches!(&answer, Err(error) if !error.stderr.is_empty()), "{name}: {answer:?}");
                }
                _ => unreachable!(),
            }
        });
        if result.is_err() { failed.push(name); }
        else { eprintln!("PASS row: {name}"); }
    }
    assert!(failed.is_empty(), "failed rows: {}", failed.join(", "));
}
