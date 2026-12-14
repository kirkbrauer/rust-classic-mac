//! A/UX has no source of random numbers: no `/dev/random`, nothing in the kernel.
//!
//! These bytes come from the time of day, the process id and two addresses, mixed
//! by a small generator. They are different from one run to the next, which is
//! what `HashMap` wants of them; they are **not** fit for keys or secrets.

use crate::sync::atomic::{AtomicU32, Ordering};

static STATE: AtomicU32 = AtomicU32::new(0);

pub fn fill_bytes(bytes: &mut [u8]) {
    let mut state = STATE.load(Ordering::Relaxed);
    if state == 0 {
        let mut now = libc::timeval { tv_sec: 0, tv_usec: 0 };
        unsafe { libc::gettimeofday(&mut now, crate::ptr::null_mut()) };
        let stack = 0u8;
        state = (now.tv_sec as u32)
            ^ (now.tv_usec as u32).rotate_left(12)
            ^ (unsafe { libc::getpid() } as u32).rotate_left(24)
            ^ (crate::ptr::from_ref(&stack).addr() as u32).rotate_left(7)
            ^ (crate::ptr::from_ref(&STATE).addr() as u32);
    }
    for byte in bytes {
        // xorshift32, with a multiply so that the low byte is well mixed.
        if state == 0 {
            state = 0x9e37_79b9;
        }
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        *byte = (state.wrapping_mul(0x2545_f491) >> 24) as u8;
    }
    STATE.store(state, Ordering::Relaxed);
}
