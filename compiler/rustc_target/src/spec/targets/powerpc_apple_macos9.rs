use rustc_abi::Endian;

use crate::spec::{
    Arch, BinaryFormat, LinkerFlavor, Os, PanicStrategy, StdCrate, StdSupport, Target,
    TargetMetadata, TargetOptions, cvs,
};

// Classic Mac OS on PowerPC (System 7.1.2 to Mac OS 9).
//
// The ABI is that of 32-bit AIX, as Apple's MrC and Metrowerks CodeWarrior used it: the TOC in
// r2, function descriptors ("TVectors"), and XCOFF objects. LLVM's `powerpc-apple-macos9` triple
// (from the clang-retro fork) compiles for it. LLD's PEF linker (`lld -flavor pef`, or `pef-ld`,
// of the same fork) turns the objects into a Code Fragment Manager application. A program that
// is its stand-in, such as `peflink.py` of the clang-retro Mac SDK, takes the same arguments.
pub(crate) fn target() -> Target {
    Target {
        llvm_target: "powerpc-apple-macos9".into(),
        metadata: TargetMetadata {
            description: Some("PowerPC classic Mac OS (System 7.1.2 to Mac OS 9)".into()),
            tier: Some(3),
            host_tools: Some(false),
            std: Some(true),
            standard_library_support: StdSupport::from_crate(StdCrate::Std),
        },
        pointer_width: 32,
        data_layout: "E-m:a-p:32:32-Fi32-i64:64-n32-f64:32:64".into(),
        arch: Arch::PowerPC,
        options: TargetOptions {
            // The target is named as the Clang Retro LLVM fork (and Retro68) name it, but the
            // vendor stays `unknown`: `target_vendor = "apple"` selects code for Darwin.
            os: Os::MacOsClassic,
            // `std` sits on the clang-retro Mac SDK's C library (picolibc and the SDK's Mac
            // layer), which is POSIX enough for std's unix layer.
            families: cvs!["unix"],
            endian: Endian::Big,
            // The 601 is the first PowerPC Mac's CPU, so the code runs on all of them.
            cpu: "601".into(),
            max_atomic_width: Some(32),
            binary_format: BinaryFormat::Xcoff,
            // Not AIX, but its object format and ABI: rustc reads and writes crate metadata in
            // XCOFF objects, and reserves r2 in inline assembly, when this is set.
            is_like_aix: true,
            linker_flavor: LinkerFlavor::PefLld,
            linker: Some("pef-ld".into()),
            executables: true,
            // The C library's start-up (`__crt_main`) calls `main(1, argv)`, with the
            // application's name as argv[0].
            main_needs_argc_argv: true,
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
