//! Wuji's trailers. All four, Wuji-Change-Id, Wuji-Request, Wuji-Zone and Wuji-Squash-Of, are read and
//! written through gitio here. A commit from before the rename carries their old Mortar- spelling: it is
//! read here as the old spelling of its Wuji- trailer, a Wuji- one winning when both are there, and never
//! written. Change-Id, Request and Zone are fields of WujiTrailers; Squash-Of is not: squash_of_value reads it
//! from the pairs gitio's trailers gives, and squash_of_pair makes its pair for gitio's with_trailers.

mod old_change_id_key;
mod old_request_key;
mod old_squash_of_key;
mod old_zone_key;
mod pick_wuji_trailers;
mod read_wuji_trailers;
mod squash_of_pair;
mod squash_of_value;
mod trailer_value;
mod wuji_trailer_error;
mod wuji_trailer_error_display;
mod wuji_trailer_error_source;
mod wuji_trailer_keys;
mod wuji_trailer_pairs;
mod wuji_trailers;
mod write_wuji_trailers;

#[cfg(test)]
mod old_change_id_key_tests;
#[cfg(test)]
mod old_request_key_tests;
#[cfg(test)]
mod old_squash_of_key_tests;
#[cfg(test)]
mod old_zone_key_tests;
#[cfg(test)]
mod pick_wuji_trailers_tests;
#[cfg(test)]
mod squash_of_pair_tests;
#[cfg(test)]
mod squash_of_value_tests;
#[cfg(test)]
mod trailer_value_tests;
#[cfg(test)]
mod wuji_trailer_error_display_tests;
#[cfg(test)]
mod wuji_trailer_error_source_tests;
#[cfg(test)]
mod wuji_trailer_keys_tests;
#[cfg(test)]
mod wuji_trailer_pairs_tests;

pub use old_change_id_key::OLD_CHANGE_ID_KEY;
pub use old_request_key::OLD_REQUEST_KEY;
pub use old_squash_of_key::OLD_SQUASH_OF_KEY;
pub use old_zone_key::OLD_ZONE_KEY;
pub use pick_wuji_trailers::pick_wuji_trailers;
pub use read_wuji_trailers::read_wuji_trailers;
pub use squash_of_pair::squash_of_pair;
pub use squash_of_value::squash_of_value;
pub use trailer_value::trailer_value;
pub use wuji_trailer_error::WujiTrailerError;
pub use wuji_trailer_keys::{WUJI_CHANGE_ID_KEY, WUJI_SQUASH_OF_KEY, WUJI_ZONE_KEY};
pub use wuji_trailer_pairs::wuji_trailer_pairs;
pub use wuji_trailers::WujiTrailers;
pub use write_wuji_trailers::write_wuji_trailers;

pub(crate) use wuji_trailer_keys::WUJI_REQUEST_KEY;

/// Removed in rename set 2: the old name of WUJI_CHANGE_ID_KEY.
pub use wuji_trailer_keys::WUJI_CHANGE_ID_KEY as MORTAR_CHANGE_ID_KEY;
/// Removed in rename set 2: the old name of WUJI_ZONE_KEY.
pub use wuji_trailer_keys::WUJI_ZONE_KEY as MORTAR_ZONE_KEY;
/// Removed in rename set 2: the old name of WUJI_SQUASH_OF_KEY; its value is the new spelling Wuji-Squash-Of
/// (the old spelling is OLD_SQUASH_OF_KEY).
pub use wuji_trailer_keys::WUJI_SQUASH_OF_KEY as MORTAR_SQUASH_OF_KEY;
/// Removed in rename set 2: the old name of WujiTrailers.
pub use wuji_trailers::WujiTrailers as MortarTrailers;
/// Removed in rename set 2: the old name of WujiTrailerError.
pub use wuji_trailer_error::WujiTrailerError as MortarTrailerError;
/// Removed in rename set 2: the old name of wuji_trailer_pairs.
pub use wuji_trailer_pairs::wuji_trailer_pairs as mortar_trailer_pairs;
/// Removed in rename set 2: the old name of pick_wuji_trailers.
pub use pick_wuji_trailers::pick_wuji_trailers as pick_mortar_trailers;
/// Removed in rename set 2: the old name of read_wuji_trailers.
pub use read_wuji_trailers::read_wuji_trailers as read_mortar_trailers;
/// Removed in rename set 2: the old name of write_wuji_trailers.
pub use write_wuji_trailers::write_wuji_trailers as write_mortar_trailers;
