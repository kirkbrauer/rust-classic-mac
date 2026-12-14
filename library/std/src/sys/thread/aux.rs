//! A/UX has no threads, so the only thing here is `sleep`.

use crate::time::Duration;

pub fn sleep(dur: Duration) {
    // A/UX has no `nanosleep`. `select` with no descriptors waits for its
    // timeout, to the resolution of the system clock (1/60 second).
    let mut secs = dur.as_secs();
    let mut micros = dur.subsec_micros() + if dur.subsec_nanos() % 1_000 > 0 { 1 } else { 0 };
    loop {
        let step = secs.min(1_000_000);
        secs -= step;
        let mut timeout =
            libc::timeval { tv_sec: step as libc::time_t, tv_usec: micros as libc::suseconds_t };
        micros = 0;
        // A signal ends the wait early and A/UX does not say how much was left;
        // that is rare enough here that the remainder is not made up.
        unsafe {
            libc::select(
                0,
                crate::ptr::null_mut(),
                crate::ptr::null_mut(),
                crate::ptr::null_mut(),
                &mut timeout,
            );
        }
        if secs == 0 {
            break;
        }
    }
}
