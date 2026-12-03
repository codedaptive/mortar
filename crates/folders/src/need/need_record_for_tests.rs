use gitio::Oid;
use super::need_record::NeedRecord;
use super::need_record_for::need_record_for;
use crate::record::{FolderKind, FolderRecord};

#[test]
fn need_record_for_cases() {
    for (request, path, gap) in [(Some("one"), "kit/zone", false), (Some("one"), "needed", true), (None, "needed", true)] {
        let folder = FolderRecord {
            kind: if request.is_some() { FolderKind::Request } else { FolderKind::Zone },
            zone: "red".into(), request: request.map(str::to_owned),
            base: Oid::parse("489d82745705a031306253da29bdad7aee19d2e5").unwrap(),
            work_order_paths: vec!["kit/zone".into()], needed_paths: vec![], parent: None,
        };
        let expected = NeedRecord { time: 1764633600, zone: "red".into(), request: request.map(str::to_owned),
            path: path.into(), gap, actor: "bilby".into() };
        assert_eq!(need_record_for(&folder, path, "bilby", 1764633600), expected, "{request:?} {path}");
    }
}
