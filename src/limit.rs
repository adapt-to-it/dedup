//! Memory budget of `decode_with_limit` (SPEC §14). A compressed message can describe far more
//! data than it takes: a 12-byte stream in mode 2 holds 2²⁸ null tags, that is 8 GiB of `Value`.
//! With a budget, every allocation that grows with the decoded data is charged *before* it is
//! made, and the decode stops with `Error::Limit` as soon as the budget runs out.
//!
//! What is charged (an estimate, counted cumulatively): the decoded length of every stream,
//! one `Value` per list element and root, one `(Key, Value)` per map pair, the bytes of strings,
//! byte strings, keys and tokens, and the whole size of a legend value copied by a reference.
use std::cell::Cell;
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::value::{Error, Key, Value};

/// Decodes running with a budget, on any thread: while zero, `charge` costs a single load.
static ACTIVE: AtomicUsize = AtomicUsize::new(0);

thread_local! {
    /// Bytes left to the decode running on this thread; `None` without a budget.
    static LEFT: Cell<Option<u64>> = const { Cell::new(None) };
}

pub(crate) const VALUE: u64 = std::mem::size_of::<Value>() as u64;
pub(crate) const PAIR: u64 = std::mem::size_of::<(Key, Value)>() as u64;

/// Runs `f` with a budget of `max_bytes`; budgets nest, the inner one applies.
pub(crate) fn with<T>(max_bytes: u64, f: impl FnOnce() -> Result<T, Error>) -> Result<T, Error> {
    struct Restore(Option<u64>);
    impl Drop for Restore {
        fn drop(&mut self) {
            LEFT.with(|l| l.set(self.0));
            ACTIVE.fetch_sub(1, Ordering::Relaxed);
        }
    }
    let _restore = Restore(LEFT.with(|l| l.replace(Some(max_bytes))));
    ACTIVE.fetch_add(1, Ordering::Relaxed);
    f()
}

/// Charges `bytes` to the budget, if there is one.
#[inline]
pub(crate) fn charge(bytes: u64) -> Result<(), Error> {
    if ACTIVE.load(Ordering::Relaxed) == 0 {
        return Ok(());
    }
    take(bytes, true)
}

/// Charges `n` elements of `size` bytes.
#[inline]
pub(crate) fn charge_n(n: u64, size: u64) -> Result<(), Error> {
    charge(n.saturating_mul(size))
}

/// Fails if `bytes` exceed the budget left, without charging them.
pub(crate) fn check(bytes: u64) -> Result<(), Error> {
    if ACTIVE.load(Ordering::Relaxed) == 0 {
        return Ok(());
    }
    take(bytes, false)
}

/// Charges the copy of `v` made by a value reference (tag `A`, SPEC §6), if there is a budget.
pub(crate) fn charge_clone(v: &Value) -> Result<(), Error> {
    if ACTIVE.load(Ordering::Relaxed) == 0 || LEFT.with(Cell::get).is_none() {
        return Ok(());
    }
    charge(heap_size(v))
}

#[inline(never)]
fn take(bytes: u64, consume: bool) -> Result<(), Error> {
    LEFT.with(|left| match left.get() {
        None => Ok(()),
        Some(l) if bytes <= l => {
            if consume {
                left.set(Some(l - bytes));
            }
            Ok(())
        }
        Some(_) => Err(Error::Limit),
    })
}

/// Bytes `v` owns on the heap: what a deep copy allocates. Keys are shared, not copied.
fn heap_size(v: &Value) -> u64 {
    match v {
        Value::Str(s) => s.len() as u64,
        Value::Bytes(b) => b.len() as u64,
        Value::List(items) => items.iter().fold(items.len() as u64 * VALUE, |acc, x| acc.saturating_add(heap_size(x))),
        Value::Map(pairs) => pairs.iter().fold(pairs.len() as u64 * PAIR, |acc, (_, x)| acc.saturating_add(heap_size(x))),
        _ => 0,
    }
}
