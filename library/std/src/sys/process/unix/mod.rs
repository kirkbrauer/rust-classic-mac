#[cfg_attr(
    any(
        target_os = "espidf",
        target_os = "horizon",
        target_os = "nuttx",
        target_os = "l4re",
        target_os = "macosclassic"
    ),
    allow(unused)
)]
mod common;

cfg_select! {
    target_os = "fuchsia" => {
        mod fuchsia;
        use fuchsia as imp;
    }
    target_os = "vxworks" => {
        mod vxworks;
        use vxworks as imp;
    }
    any(
        target_os = "espidf",
        target_os = "horizon",
        target_os = "vita",
        target_os = "nuttx",
        target_os = "l4re",
        // Classic Mac OS runs one application in its partition; the C library has no fork or
        // exec (they fail with ENOSYS), so Command fails with Unsupported here.
        target_os = "macosclassic"
    ) => {
        mod unsupported;
        use unsupported as imp;
        pub use unsupported::output;
    }
    _ => {
        mod unix;
        use unix as imp;
    }
}

#[cfg(target_os = "linux")]
mod pidfd;

pub use imp::{ExitStatus, ExitStatusError, Process};
#[cfg(target_os = "linux")]
pub use pidfd::PidFd;

pub use self::common::{
    ChildPipe, Command, CommandArgs, ExitCode, Stdio, getegid, geteuid, getgid, getpid, getppid,
    getuid, read_output,
};
pub use crate::ffi::OsString as EnvKey;
