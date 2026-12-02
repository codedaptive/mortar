//! operator_help_lines: the spec's seven steps, in order, one line each.
//! Unit test: the text is pure data.

use super::operator_help_lines;

#[test]
fn the_seven_steps_in_order() {
    let lines = operator_help_lines();
    assert_eq!(lines.len(), 7);
    for (line, number) in lines.iter().zip(["1. ", "2. ", "3. ", "4. ", "5. ", "6. ", "7. "]) {
        assert!(line.starts_with(number), "{line}");
    }
    assert_eq!(
        lines[0],
        "1. Set up once: ccwuji init --origin main --integration integration --remote origin --zone <zone>=<path>... \
         --require-land approval --require-publish tests-passed --actor <you>, then ccwuji guard install --actor <you>."
    );
    assert_eq!(lines[1], "2. One folder per zone: ccwuji folder zone <zone> <path> --actor <you>.");
    assert_eq!(
        lines[2],
        "3. One folder per piece of work, handed to an agent: ccwuji folder request <zone> <request> <path> --paths \
         <path>... --actor <you>. The agent then runs only its six verbs."
    );
    assert_eq!(
        lines[3],
        "4. Review a zone's work as one change: ccwuji squash <zone> --actor <you>; read it; ccwuji evidence add \
         approval <change ID> --actor <you>."
    );
    assert_eq!(
        lines[4],
        "5. Land it: ccwuji would-merge <change ID> --actor <you>, then ccwuji land <commit> --actor <you>."
    );
    assert_eq!(
        lines[5],
        "6. Test integration, record it, publish: run your tests on integration; ccwuji evidence add tests-passed \
         <commit> --actor <you>; ccwuji publish --actor <you>; ccwuji after-publish <zone> --actor <you>."
    );
    assert_eq!(
        lines[6],
        "7. When something goes wrong: tests failed, ccwuji back-out --actor <you>; a ref in the wrong place, ccwuji \
         log then ccwuji restore <op id> <ref> --actor <you>; a command killed part way, run it again; another \
         machine's work, ccwuji backup and ccwuji restore-backup <host>."
    );
}
