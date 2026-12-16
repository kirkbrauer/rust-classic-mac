//! Classic Mac OS built with panic=abort (the targets' default) has no unwinder: panics abort, and
//! the program links no libunwind (a panic=unwind build links LLVM's libunwind instead, and this
//! module is left out). std's copy
//! of backtrace-rs takes libunwind's calls on every unix target. std itself does not walk the
//! stack on this target (`Backtrace::capture` is `Unsupported`, a panic's backtrace says so), but
//! its frame code still names `_Unwind_GetIP` and friends when a program uses `Backtrace`, so
//! these stand-ins satisfy the linker: an empty stack, as backtrace-rs's `noop` tracer gives.
//! They are weak, so a real unwinder linked into the program takes their place.

use core::ffi::{c_int, c_void};

/// `_URC_END_OF_STACK`: the walk is over before the first frame.
const END_OF_STACK: c_int = 5;

#[unsafe(no_mangle)]
#[linkage = "weak"]
pub extern "C" fn _Unwind_Backtrace(_trace: *mut c_void, _arg: *mut c_void) -> c_int {
    END_OF_STACK
}

#[unsafe(no_mangle)]
#[linkage = "weak"]
pub extern "C" fn _Unwind_GetIP(_ctx: *mut c_void) -> usize {
    0
}

#[unsafe(no_mangle)]
#[linkage = "weak"]
pub extern "C" fn _Unwind_GetCFA(_ctx: *mut c_void) -> usize {
    0
}

#[unsafe(no_mangle)]
#[linkage = "weak"]
pub extern "C" fn _Unwind_FindEnclosingFunction(pc: *mut c_void) -> *mut c_void {
    pc
}
