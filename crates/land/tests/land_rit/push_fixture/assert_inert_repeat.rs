use super::Prepared;
use land::PublishAnswer;

impl Prepared {
    pub fn assert_inert_repeat(&self) {
        let log = oplog::read_marked_log(&self.f.common).unwrap().records;
        let pushes = self.push_count(); let remote = self.remote_tip();
        let before_refs = self.f.git.list_refs("").unwrap();
        self.publish_in_child(Ok(PublishAnswer::NothingToPublish));
        assert_eq!(self.f.git.list_refs("").unwrap(), before_refs); assert!(!self.state().exists());
        assert_eq!(oplog::read_marked_log(&self.f.common).unwrap().records, log);
        assert_eq!(self.push_count(), pushes); assert_eq!(self.remote_tip(), remote);
    }
}
