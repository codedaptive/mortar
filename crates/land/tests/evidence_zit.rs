//! Zone integration tests of evidence: recording (a record written and read back, a repeat already recorded, a
//! differing repeat refused, records that are not evidence listed as unreadable, and the gaps missing_evidence finds),
//! each in a throwaway repository; plain_git is the fixture's plain git.

#[path = "evidence_zit/fixture.rs"]
mod fixture;
#[path = "support/plain_git/mod.rs"]
mod plain_git;
#[path = "evidence_zit/recording.rs"]
mod recording;
