//! Arbitrary bytes + block number → `decode_block_with_limit` and `BlockReader::with_limit`.
//! The first byte is the block number, the rest is the message.
#![no_main]
use dedup::Error;
use libfuzzer_sys::fuzz_target;
#[path = "same.rs"]
mod same;

const LIMIT: u64 = 64 << 20;
const SMALL_LIMIT: u64 = 1 << 20;

fuzz_target!(|data: &[u8]| {
    let Some((&n, msg)) = data.split_first() else { return };
    let n = n as usize;
    let one = dedup::decode_block_with_limit(msg, n, LIMIT);
    if let Ok(reader) = dedup::BlockReader::with_limit(msg, LIMIT) {
        let other = reader.block(n);
        // the two paths read the same index: same answer, unless one ran out of budget (the reader
        // gives the legend and the block a budget each, `decode_block` one for both)
        if one != Err(Error::Limit) && other != Err(Error::Limit) {
            assert!(same::same_result(&other, &one), "BlockReader {other:?}\ndecode_block {one:?}");
        }
    }
    // every block, with a small budget each: 64 blocks with 64 MiB each are legitimately seconds
    // of work under ASan, a timeout of the harness rather than of the decoder
    if let Ok(reader) = dedup::BlockReader::with_limit(msg, SMALL_LIMIT) {
        for i in 0..reader.len().min(64) {
            let _ = reader.block(i);
        }
    }
});
