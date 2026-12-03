use super::block_bytes;

#[test]
fn block_bytes_multiplies_and_saturates_at_u64_max() {
    let rows: [(&str, u64, u64, u64); 6] = [
        ("no blocks", 0, 4096, 0),
        ("a thousand 4 KiB blocks", 1000, 4096, 4_096_000),
        ("u64::MAX one-byte blocks", u64::MAX, 1, u64::MAX),
        ("one past half of u64::MAX times two saturates", u64::MAX / 2 + 1, 2, u64::MAX),
        ("2^32 blocks of 2^32 bytes saturates", 1 << 32, 1 << 32, u64::MAX),
        ("a zero block size", 3, 0, 0),
    ];
    for (name, blocks, block_size, expected) in rows {
        assert_eq!(block_bytes(blocks, block_size), expected, "{name}");
    }
}
