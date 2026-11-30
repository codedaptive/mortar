use super::Prepared;
use oplog::MarkedRecord;

impl Prepared {
    pub fn pushes(&self) -> Vec<MarkedRecord> {
        oplog::read_marked_log(&self.f.common).unwrap().records.into_iter()
            .filter(|m| m.record.kind == "publish-push").collect()
    }
}
