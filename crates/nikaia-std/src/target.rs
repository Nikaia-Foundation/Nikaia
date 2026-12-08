//! **What the CPU level a program is built for has**
//! ([ADR-371](../../../docs/specification/adr/adr-371.md) D6).
//!
//! `target::has(target::Instruction::Crc32c)` answers for the level the build names
//! (`--cpu`), not for the machine the program runs on. A program compiled at
//! that level reads it off its own compilation (`cfg!(target_feature)`); a
//! build-time run is compiled for the machine that builds, so the compiler
//! passes the level in [`LEVEL_VAR`] and the target's architecture in
//! [`ARCH_VAR`], and the answer is read from these.

/// The variable the compiler hands a build-time run: the build's CPU level
/// (`x86-64-v3`, `native`), empty or absent for the baseline.
pub const LEVEL_VAR: &str = "NIKAIA_COMPTIME_CPU";

/// The variable the compiler hands a build-time run: the architecture of the
/// target the program is built for (`x86_64`, `aarch64`), the first part of
/// its triple. Absent, the run's own architecture: the build is for this
/// machine.
pub const ARCH_VAR: &str = "NIKAIA_COMPTIME_ARCH";

/// An instruction a CPU level may have: its Nikaia half,
/// `runtime/target.nika`, with the table of what each named level has.
pub use crate::runtime::Instruction;

/// **Whether the CPU level the program is built for has `i`**.
#[inline]
pub fn has(i: Instruction) -> bool {
    if crate::build_time::running() {
        let arch = std::env::var(ARCH_VAR).unwrap_or_else(|_| std::env::consts::ARCH.to_string());
        return at_level(&std::env::var(LEVEL_VAR).unwrap_or_default(), &arch, i);
    }
    compiled_with(i)
}

/// What the level this code was compiled at has.
#[inline]
fn compiled_with(i: Instruction) -> bool {
    match i {
        Instruction::Crc32c => {
            cfg!(all(target_arch = "x86_64", target_feature = "sse4.2"))
                || cfg!(all(target_arch = "aarch64", target_feature = "crc"))
        }
        Instruction::Bmi2 => cfg!(all(target_arch = "x86_64", target_feature = "bmi2")),
        Instruction::Avx2 => cfg!(all(target_arch = "x86_64", target_feature = "avx2")),
        Instruction::Sha256 => {
            cfg!(all(
                target_arch = "x86_64",
                target_feature = "sha",
                target_feature = "ssse3",
                target_feature = "sse4.1"
            )) || cfg!(all(target_arch = "aarch64", target_feature = "sha2"))
        }
        Instruction::ByteLookup => {
            cfg!(all(target_arch = "x86_64", target_feature = "ssse3"))
                || cfg!(target_arch = "aarch64")
        }
    }
}

/// What the named level of the architecture `arch` has; `native` is this
/// machine's, every other name is `runtime/target.nika`'s table.
fn at_level(level: &str, arch: &str, i: Instruction) -> bool {
    match level {
        "native" => on_this_machine(i),
        _ => crate::runtime::level_has(level, arch, &i),
    }
}

/// What the machine this process runs on has.
#[allow(unreachable_code)]
fn on_this_machine(i: Instruction) -> bool {
    #[cfg(target_arch = "x86_64")]
    return match i {
        Instruction::Crc32c => std::arch::is_x86_feature_detected!("sse4.2"),
        Instruction::Bmi2 => std::arch::is_x86_feature_detected!("bmi2"),
        Instruction::Avx2 => std::arch::is_x86_feature_detected!("avx2"),
        Instruction::Sha256 => {
            std::arch::is_x86_feature_detected!("sha")
                && std::arch::is_x86_feature_detected!("ssse3")
                && std::arch::is_x86_feature_detected!("sse4.1")
        }
        Instruction::ByteLookup => std::arch::is_x86_feature_detected!("ssse3"),
    };
    #[cfg(target_arch = "aarch64")]
    return match i {
        Instruction::Crc32c => std::arch::is_aarch64_feature_detected!("crc"),
        Instruction::Sha256 => std::arch::is_aarch64_feature_detected!("sha2"),
        Instruction::ByteLookup => true,
        Instruction::Bmi2 | Instruction::Avx2 => false,
    };
    let _ = i;
    false
}
