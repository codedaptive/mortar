use crate::folder_excludes::folder_excludes;
use crate::refused_file::RefusedFile;
use crate::snapshot_error::SnapshotError;
use gitio::Exclude;
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::PathBuf;

fn refused(path: PathBuf) -> RefusedFile {
    RefusedFile { path, size: 200, cap: 100 }
}

/// (case, folders, refused paths, the excludes, or the path PathNotUtf8 names).
type Row = (&'static str, Vec<&'static str>, Vec<PathBuf>, Result<Vec<Exclude>, PathBuf>);

fn folder(name: &str) -> Exclude {
    Exclude::Folder(name.to_string())
}

#[test]
fn folder_excludes_lists_built_ins_then_folders_then_refused_paths() {
    let bad = || PathBuf::from(OsStr::from_bytes(b"a\xffb"));
    let rows: Vec<Row> = vec![
        ("nothing extra", vec![], vec![], Ok(vec![folder("target"), folder("node_modules"), folder(".build")])),
        (
            "folders in order after the built-ins",
            vec!["gen", "build/out"],
            vec![],
            Ok(vec![folder("target"), folder("node_modules"), folder(".build"), folder("gen"), folder("build/out")]),
        ),
        (
            "a name already listed is skipped",
            vec!["node_modules", "gen", "gen"],
            vec![],
            Ok(vec![folder("target"), folder("node_modules"), folder(".build"), folder("gen")]),
        ),
        (
            "refused files as exact paths after the folders, in order",
            vec!["gen"],
            vec![PathBuf::from("big[1].bin"), PathBuf::from("sub/target")],
            Ok(vec![
                folder("target"),
                folder("node_modules"),
                folder(".build"),
                folder("gen"),
                Exclude::Path("big[1].bin".to_string()),
                Exclude::Path("sub/target".to_string()),
            ]),
        ),
        ("a refused path not UTF-8 is named", vec![], vec![PathBuf::from("ok.bin"), bad()], Err(bad())),
    ];
    for (name, folders, paths, expected) in rows {
        let folders: Vec<String> = folders.into_iter().map(String::from).collect();
        let refused: Vec<RefusedFile> = paths.into_iter().map(refused).collect();
        match (folder_excludes(&folders, &refused), expected) {
            (Ok(got), Ok(want)) => assert_eq!(got, want, "{name}"),
            (Err(SnapshotError::PathNotUtf8 { path }), Err(want)) => assert_eq!(path, want, "{name}"),
            (got, want) => panic!("{name}: got {got:?}, expected {want:?}"),
        }
    }
}
