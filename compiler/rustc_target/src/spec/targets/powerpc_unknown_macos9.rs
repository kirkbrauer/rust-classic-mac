use rustc_abi::Endian;

use crate::spec::{
    Arch, BinaryFormat, Cc, LinkerFlavor, PanicStrategy, StdCrate, StdSupport, Target,
    TargetMetadata, TargetOptions,
};

// Classic Mac OS on PowerPC (System 7.1.2 to Mac OS 9).
//
// The ABI is that of 32-bit AIX, as Apple's MrC and Metrowerks CodeWarrior used it: the TOC in
// r2, function descriptors ("TVectors"), and XCOFF objects. LLVM's `powerpc-apple-macos9` triple
// (from the clang-retro fork) compiles for it. A PEF linker, such as `peflink.py` of the
// clang-retro Mac SDK, turns the objects into a Code Fragment Manager application.
pub(crate) fn target() -> Target {
    Target {
        llvm_target: "powerpc-apple-macos9".into(),
        metadata: TargetMetadata {
            description: Some("PowerPC classic Mac OS (System 7.1.2 to Mac OS 9)".into()),
            tier: Some(3),
            host_tools: Some(false),
            std: Some(false),
            standard_library_support: StdSupport::from_crate(StdCrate::Core),
        },
        pointer_width: 32,
        data_layout: "E-m:a-p:32:32-Fi32-i64:64-n32-f64:32:64".into(),
        arch: Arch::PowerPC,
        options: TargetOptions {
            endian: Endian::Big,
            // The 601 is the first PowerPC Mac's CPU, so the code runs on all of them.
            cpu: "601".into(),
            max_atomic_width: Some(32),
            binary_format: BinaryFormat::Xcoff,
            // Not AIX, but its object format and ABI: rustc reads and writes crate metadata in
            // XCOFF objects, and reserves r2 in inline assembly, when this is set.
            is_like_aix: true,
            linker_flavor: LinkerFlavor::Unix(Cc::No),
            linker: Some("peflink".into()),
            executables: true,
            dynamic_linking: false,
            has_rpath: false,
            has_thread_local: false,
            eh_frame_header: false,
            function_sections: true,
            panic_strategy: PanicStrategy::Abort,
            ..
        },
    }
}
