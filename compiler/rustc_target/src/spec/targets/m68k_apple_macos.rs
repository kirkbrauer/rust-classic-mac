use rustc_abi::Endian;

use crate::spec::{
    Arch, CodeModel, LinkerFlavor, Os, PanicStrategy, RelocModel, StdCrate, StdSupport, Target,
    TargetMetadata, TargetOptions, cvs,
};

// Classic Mac OS on the 68000 family (System 1 to Mac OS 8.1).
//
// LLVM's `m68k-apple-macos` triple (from the clang-retro fork) compiles ELF objects for the
// 68000, with everything of two bytes or more aligned to 2, as on a Mac. LLD's linker for it
// (`lld -flavor maccode`, or `code-ld`, of the same fork) puts them in a CODE resource. A program
// that is its stand-in, such as `codelink.py` of the clang-retro Mac SDK, takes the same
// arguments. Toolbox calls are A-line traps with the Pascal calling convention: make them with
// inline assembly.
pub(crate) fn target() -> Target {
    Target {
        llvm_target: "m68k-apple-macos".into(),
        metadata: TargetMetadata {
            description: Some("68k classic Mac OS (System 1 to Mac OS 8.1)".into()),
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
            os: Os::MacOsClassic,
            // `std` sits on the clang-retro Mac SDK's C library (picolibc and the SDK's Mac
            // layer), which is POSIX enough for std's unix layer.
            families: cvs!["unix"],
            endian: Endian::Big,
            cpu: "M68000".into(),
            // The 68000 has no compare-and-swap instruction. Its threads (the C library's
            // pthreads over the Thread Manager) are cooperative: one never runs in the middle of
            // another's atomic operation, so LLVM may lower every atomic operation to plain loads
            // and stores (AtomicExpand, with the module flag `thread-model` = `single`) and no
            // library call is needed. That is not safe against interrupt-time code, which must
            // not touch shared Rust types.
            max_atomic_width: Some(32),
            singlethread: true,
            linker_flavor: LinkerFlavor::MacCodeLld,
            linker: Some("code-ld".into()),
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
            // The start code relocates every absolute address, so a program can be any size.
            relocation_model: RelocModel::Static,
            code_model: Some(CodeModel::Large),
            ..
        },
    }
}
