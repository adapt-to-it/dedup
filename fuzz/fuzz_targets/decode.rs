//! Arbitrary bytes → `decode_with_limit`: only `Ok` or `Err`, never a panic, an overflow, a hang
//! or an allocation beyond the budget. Without the budget a few bytes can legitimately expand to
//! gigabytes (SPEC §14), and those inputs would hide every other finding behind timeouts.
#![no_main]
use libfuzzer_sys::fuzz_target;

const LIMIT: u64 = 64 << 20;

fuzz_target!(|data: &[u8]| {
    let _ = dedup::decode_with_limit(data, LIMIT);
});
