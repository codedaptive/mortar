//! A new change ID from 16 bytes of the system's random source (through getrandom); ChangeId::from_bytes
//! does the encoding.
//! No unit test: it asks the operating system for random bytes, which is not pure code. Integration tests
//! should cover: "new_change_id twice gives two different IDs" and "new_change_id gives 32 chars of k..z".

use super::{ChangeId, ChangeIdError};

/// A fresh random change ID, or Random when the system's random source (through getrandom) gives no bytes.
pub fn new_change_id() -> Result<ChangeId, ChangeIdError> {
    let mut bytes = [0u8; 16];
    getrandom::fill(&mut bytes).map_err(|e| ChangeIdError::Random { source: e.into() })?;
    Ok(ChangeId::from_bytes(bytes))
}
