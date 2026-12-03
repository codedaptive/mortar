//! Top-level files dropped, nested files replaced by their parent folder, every other path kept, each folder once
//! in the order first met, and the first error returned at once.

use gitio::PathKind;

use super::cone_folders;

fn list(paths: &[&str]) -> Vec<String> {
    paths.iter().map(|p| p.to_string()).collect()
}

/// The kinds of a fixed tree: Cargo.toml, README, kit/zone/file, kit/zone/conflict and a/Cargo.toml files; kit and
/// kit/zone folders; sub and kit/sub gitlinks; anything else absent.
fn kind(path: &str) -> Result<Option<PathKind>, String> {
    Ok(match path {
        "Cargo.toml" | "README" | "kit/zone/file" | "kit/zone/conflict" | "a/Cargo.toml" => Some(PathKind::File),
        "kit" | "kit/zone" => Some(PathKind::Folder),
        "sub" | "kit/sub" => Some(PathKind::Gitlink),
        _ => None,
    })
}

#[test]
fn drops_a_top_level_file() {
    assert_eq!(cone_folders(&list(&["Cargo.toml", "kit"]), kind), Ok(list(&["kit"])));
}

#[test]
fn keeps_a_top_level_folder_gitlink_and_absent_path() {
    assert_eq!(cone_folders(&list(&["kit", "sub", "missing"]), kind), Ok(list(&["kit", "sub", "missing"])));
}

#[test]
fn nested_paths_go_as_folders_once_in_the_order_first_met() {
    let rows: &[(&str, &[&str], &[&str])] = &[
        ("nested file gives its parent", &["kit/zone/file"], &["kit/zone"]),
        ("nested file at depth one", &["a/Cargo.toml"], &["a"]),
        ("two files in one folder", &["kit/zone/file", "kit/zone/conflict"], &["kit/zone"]),
        ("parent listed before its file", &["kit/zone", "sub", "kit/zone/file"], &["kit/zone", "sub"]),
        ("parent listed after its file", &["kit/zone/file", "sub", "kit/zone"], &["kit/zone", "sub"]),
        ("nested folder kept", &["kit/zone"], &["kit/zone"]),
        ("nested gitlink kept", &["kit/sub"], &["kit/sub"]),
        ("nested absent path kept", &["kit/missing/x"], &["kit/missing/x"]),
        ("repeated folder once", &["kit", "sub", "kit"], &["kit", "sub"]),
    ];
    for (name, cone, want) in rows {
        assert_eq!(cone_folders(&list(cone), kind), Ok(list(want)), "{name}");
    }
}

#[test]
fn keeps_the_input_order() {
    let cone = list(&["zeta/x", "README", "kit/zone/file", "sub", "a/Cargo.toml", "Cargo.toml", "alpha", "kit/zone"]);
    assert_eq!(cone_folders(&cone, kind), Ok(list(&["zeta/x", "kit/zone", "sub", "a", "alpha"])));
}

#[test]
fn only_top_level_files_give_an_empty_list() {
    assert_eq!(cone_folders(&list(&["Cargo.toml", "README"]), kind), Ok(Vec::new()));
}

#[test]
fn the_first_error_is_returned_and_nothing_more_is_asked() {
    let mut calls = 0;
    let got = cone_folders(&list(&["kit/zone/file", "bad", "README", "sub"]), |path| {
        calls += 1;
        if path == "bad" { Err("broken".to_string()) } else { kind(path) }
    });
    assert_eq!(got, Err("broken".to_string()));
    assert_eq!(calls, 2);
}
