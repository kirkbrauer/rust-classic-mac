//! Classic Mac OS-specific definitions (over the clang-retro Mac SDK's C library).

#![stable(feature = "raw_ext", since = "1.1.0")]
#![forbid(unsafe_op_in_unsafe_fn)]
pub mod fs;
pub(crate) mod raw;
