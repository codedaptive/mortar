//! Reading `tasklist /FO CSV /NH` output: dead only when tasklist succeeded and no row's PID field is the pid.

use super::tasklist_pid_alive;

#[test]
fn tasklist_pid_alive_reads_the_pid_field() {
    // (case, exit_success, stdout, pid, expected alive)
    let cases: &[(&str, bool, &[u8], u32, bool)] = &[
        ("the pid's row", true, b"\"mortar.exe\",\"4242\",\"Console\",\"1\",\"12,345 K\"\r\n", 4242, true),
        ("another pid's row only", true, b"\"mortar.exe\",\"4243\",\"Console\",\"1\",\"12,345 K\"\r\n", 4242, false),
        ("empty stdout", true, b"", 4242, false),
        (
            "english INFO line",
            true,
            b"INFO: No tasks are running which match the specified criteria.\r\n",
            4242,
            false,
        ),
        ("INFO line with a comma", true, b"INFO: Keine Tasks, \"4242\" laufen.\r\n", 4242, false),
        ("image name with comma and quote, its pid", true, b"\"a,\"\"b\"\".exe\",\"4242\",\"Console\",\"1\",\"1 K\"\r\n", 4242, true),
        ("image name with comma and quote, other pid", true, b"\"a,\"\"b\"\".exe\",\"4242\",\"Console\",\"1\",\"1 K\"\r\n", 4243, false),
        ("leading BOM before the pid's row", true, b"\xEF\xBB\xBF\"mortar.exe\",\"4242\",\"Console\",\"1\",\"1 K\"\r\n", 4242, true),
        ("non-decimal PID field", true, b"\"x.exe\",\"N/A\",\"Console\",\"1\",\"1 K\"\r\n", 4242, true),
        ("PID field too big for u32", true, b"\"x.exe\",\"99999999999\",\"Console\",\"1\",\"1 K\"\r\n", 4242, true),
        ("unterminated quote", true, b"\"x.exe\",\"4243\",\"Console\r\n", 4242, true),
        ("non-zero exit, empty stdout", false, b"", 4242, true),
        ("pid as a prefix of another", true, b"\"x.exe\",\"42420\",\"Console\",\"1\",\"1 K\"\r\n", 4242, false),
        ("non-UTF-8 image name, the pid's row", true, b"\"x\xFF.exe\",\"4242\",\"Console\",\"1\",\"1 K\"\r\n", 4242, true),
        ("row with one field", true, b"\"4242\"\r\n", 4242, false),
        ("pid's row after a blank line and another row", true, b"\r\n\"a.exe\",\"7\"\r\n\"b.exe\",\"4242\"\n", 4242, true),
    ];
    for (case, exit_success, stdout, pid, expected) in cases {
        assert_eq!(tasklist_pid_alive(*exit_success, stdout, *pid), *expected, "case: {case}");
    }
}
