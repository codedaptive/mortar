use crate::hooked_refusal_text::hooked_refusal_text;
use gitio::HookedCommitRefusal;

#[test]
fn hooked_refusal_text_names_the_hook_and_its_exit_code_and_leaves_out_its_output() {
    let rows: [(&'static str, i32, &str); 3] = [
        ("pre-commit", 1, "the pre-commit hook refused the commit with exit code 1"),
        ("commit-msg", 3, "the commit-msg hook refused the commit with exit code 3"),
        ("pre-commit", 137, "the pre-commit hook refused the commit with exit code 137"),
    ];
    for (hook, code, expected) in rows {
        let refusal = HookedCommitRefusal { hook, code, output: "lint: out\nlint: err\n".into() };
        assert_eq!(hooked_refusal_text(&refusal), expected, "hook {hook}, code {code}");
    }
}
