//! marker_in_chunks: whether the marker occurs in the chunks read end to end, wherever the chunk boundaries fall.
//! Pure: each case is a list of chunks and the answer, written out by hand.

use super::marker_in_chunks;

const MARKER: &[u8] = b"[ccwuji]";

fn found(chunks: &[&[u8]]) -> bool {
    marker_in_chunks(chunks.iter().copied(), MARKER)
}

#[test]
fn the_marker_inside_one_chunk_is_found() {
    assert!(found(&[b"abc[ccwuji]def"]));
}

#[test]
fn the_marker_split_across_two_chunks_is_found() {
    assert!(found(&[b"abc[cc", b"wuji]def"]));
}

#[test]
fn the_marker_split_across_three_chunks_is_found() {
    assert!(found(&[b"abc[c", b"cwu", b"ji]def"]));
}

#[test]
fn the_marker_in_one_byte_chunks_is_found() {
    let bytes = b"xx[ccwuji]yy";
    assert!(marker_in_chunks(bytes.chunks(1), MARKER));
}

#[test]
fn the_marker_split_one_byte_before_a_boundary_is_found() {
    assert!(found(&[b"abc[ccwuji", b"]def"]));
    assert!(found(&[b"abc[", b"ccwuji]def"]));
}

#[test]
fn an_absent_marker_is_not_found() {
    assert!(!found(&[b"abc[ccwu", b"ji def", b"[ccwuji"]));
}

#[test]
fn only_a_prefix_of_the_marker_at_the_end_is_not_found() {
    assert!(!found(&[b"abcdef", b"[ccwuji"]));
}

#[test]
fn empty_input_is_not_found() {
    assert!(!found(&[]));
    assert!(!found(&[b"", b""]));
}

#[test]
fn a_partial_match_does_not_hide_a_full_one_after_it() {
    assert!(found(&[b"[cc[cc", b"wuji]"]));
}

/// file_has_marker reads 64 KiB at a time: 65533 filler bytes put `[cc` before the first boundary and `wuji]` after.
#[test]
fn the_marker_straddling_a_64_kib_boundary_is_found() {
    let bytes = [vec![b'x'; 65533], MARKER.to_vec(), vec![b'y'; 100]].concat();
    assert!(marker_in_chunks(bytes.chunks(65536), MARKER));
}

/// 65529 filler bytes leave only the closing `]` past the boundary: found only if all 7 bytes before it are kept.
#[test]
fn the_marker_with_one_byte_past_a_64_kib_boundary_is_found() {
    let bytes = [vec![b'x'; 65529], MARKER.to_vec(), vec![b'y'; 100]].concat();
    assert!(marker_in_chunks(bytes.chunks(65536), MARKER));
}
