use rustc_abi::Endian;

use crate::spec::{
    Arch, Cc, CodeModel, LinkerFlavor, Lld, Os, PanicStrategy, RelocModel, StdCrate, StdSupport,
    Target, TargetMetadata, TargetOptions, cvs,
};

// A/UX 2 and 3: Apple's UNIX (System V with BSD additions) for 68020, 68030 and 68040 Macs.
//
// The objects are those of the 68k classic Mac OS target: LLVM's `m68k-apple-macos` triple
// (from the clang-retro fork) writes ELF with everything of two bytes or more aligned to 2,
// which is A/UX's layout as well, keeps A5 free (the Macintosh environment's globals, for a
// program that also calls the Toolbox) and returns pointers in A0 as A/UX's C library
// expects. A linker that knows A/UX's COFF format and its shared C library turns them into
// a program.
//
// A/UX has processes but no threads, so `std` is built single-threaded.
pub(crate) fn target() -> Target {
    Target {
        llvm_target: "m68k-apple-macos".into(),
        metadata: TargetMetadata {
            description: Some("A/UX 2 and 3 (Apple's UNIX for 68k Macs)".into()),
            tier: Some(3),
            host_tools: Some(false),
            std: Some(true),
            standard_library_support: StdSupport::from_crate(StdCrate::Std),
        },
        pointer_width: 32,
        data_layout: "E-m:e-p:32:16:32-i8:8:8-i16:16:16-i32:16:32-i64:16:32-f32:16:32-f64:16:32-\
                      n8:16:32-a:0:16-S16"
            .into(),
        arch: Arch::M68k,
        options: TargetOptions {
            // The target is named as the Clang Retro LLVM fork (and Retro68) name it, but the
            // vendor stays `unknown`: `target_vendor = "apple"` selects code for Darwin.
            os: Os::Aux,
            families: cvs!["unix"],
            endian: Endian::Big,
            // A/UX needs a 68020 with a 68851, or a 68030 or 68040.
            cpu: "M68020".into(),
            max_atomic_width: Some(32),
            singlethread: true,
            linker_flavor: LinkerFlavor::Gnu(Cc::No, Lld::No),
            linker: Some("aux-link".into()),
            executables: true,
            dynamic_linking: false,
            has_rpath: false,
            has_thread_local: false,
            eh_frame_header: false,
            function_sections: true,
            panic_strategy: PanicStrategy::Abort,
            // A program is linked at fixed addresses, and its data is 4 MB from its code.
            relocation_model: RelocModel::Static,
            code_model: Some(CodeModel::Large),
            ..
        },
    }
}
