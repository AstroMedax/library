use std::cell::Cell;
use std::time::{SystemTime, UNIX_EPOCH};

thread_local! {
    static RNG_STATE: Cell<u64> = Cell::new({
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos() as u64
    });
}

pub(crate) fn xorshift_next() -> u64 {
    let old = RNG_STATE.get();
    let mut x = old;
    x ^= x >> 12;
    x ^= x << 25;
    x ^= x >> 27;
    let new = x.wrapping_mul(0x2545F4914F6CDD1D);
    RNG_STATE.set(new);
    old
}

pub(crate) fn random_index(len: usize) -> usize {
    if len == 0 { return 0; }
    (xorshift_next() as usize) % len
}
