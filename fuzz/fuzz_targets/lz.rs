//! The mode-3 LZ decoder alone (`lz::read_body`, the three `unsafe` copies of the crate).
//! First byte even: arbitrary history, length and body; the decoder appends exactly `len` bytes or
//! leaves the history as it was. First byte odd: streams with repetitions → `LzEncoder` (greedy or
//! optimal) → `read_body`, which must rebuild each stream on top of the previous ones.
#![no_main]
use arbitrary::{Result, Unstructured};
use dedup::lz::{read_body, LzEncoder};
use dedup::wire::Reader;
use libfuzzer_sys::fuzz_target;

/// Bytes with repetitions at every distance, so that matches, repeat codes and overlapping
/// copies (distance < length, distance < 16) all occur.
fn stream(u: &mut Unstructured, prev: &[u8]) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    for _ in 0..u.int_in_range(0..=24u8)? {
        let total = prev.len() + out.len();
        if total == 0 || u.ratio(1, 3)? {
            let n = u.int_in_range(1..=20usize)?;
            out.extend((0..n).map(|_| u.arbitrary::<u8>().unwrap_or(0)));
        } else {
            let d = u.int_in_range(1..=total)?;
            for _ in 0..u.int_in_range(1..=300usize)? {
                let at = prev.len() + out.len() - d;
                let b = if at < prev.len() { prev[at] } else { out[at - prev.len()] };
                out.push(b);
            }
        }
    }
    Ok(out)
}

fn roundtrip(u: &mut Unstructured) -> Result<()> {
    let optimal = u.arbitrary()?;
    let mut raws: Vec<Vec<u8>> = Vec::new();
    let mut all = Vec::new();
    for _ in 0..u.int_in_range(1..=4u8)? {
        let s = stream(u, &all)?;
        all.extend_from_slice(&s);
        raws.push(s);
    }
    let mut enc = LzEncoder::with_size_opt(all.len(), optimal);
    let mut hist = Vec::new();
    for raw in &raws {
        match enc.put_body(raw) {
            Some(body) => {
                let mut r = Reader::new(&body);
                read_body(&mut r, raw.len(), &mut hist).expect("read_body rejects the encoder's body");
                assert_eq!(r.remaining(), 0, "body not consumed");
            }
            None => hist.extend_from_slice(raw),
        }
    }
    assert!(hist == all, "LZ roundtrip differs");
    Ok(())
}

fuzz_target!(|data: &[u8]| {
    let Some((&mode, rest)) = data.split_first() else { return };
    let mut u = Unstructured::new(rest);
    if mode & 1 == 1 {
        let _ = roundtrip(&mut u);
        return;
    }
    let (Ok(prefix), Ok(len)) = (u.int_in_range(0..=64usize), u.int_in_range(0..=4096usize)) else { return };
    let Ok(mut hist) = u.bytes(prefix).map(<[u8]>::to_vec) else { return };
    let body = u.take_rest();
    let before = hist.clone();
    match read_body(&mut Reader::new(body), len, &mut hist) {
        Ok(()) => assert_eq!(hist.len(), before.len() + len),
        Err(_) => assert!(hist == before, "history changed by a rejected body"),
    }
    assert_eq!(&hist[..before.len()], &before[..]);
});
