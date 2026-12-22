# ADR-hint-here-v1: `hint::here(value)` keeps a value's computation where the program writes it

**Status:** Accepted
**Date:** December 22, 2026 (owner's decision on
[#4603](https://github.com/Nikaia-Foundation/Nikaia/issues/4603); built by [#4651](https://github.com/Nikaia-Foundation/Nikaia/issues/4651))
**Answers:** how a program keeps one computation before a loop when the code
generator would move it after the loop and pay for that with copies, without
changing how any other place is compiled
**Related:**
[ADR-platform-layer-v1](adr-platform-layer-v1.md) - the hint is a platform primitive, declared in `std.contracts`;
[ADR-377](adr-377.md) - `simd::Fixed`, whose values the hint takes in one vector register;
[ADR-258](adr-258.md) - the four weights

## 1. Question

`benches/game/fannkuch-redux/speed.nika` works out the next permutation
before its flip loop, as C gcc #6 does, so the processor computes it while
the flips run. The LLVM IR keeps it there. LLVM's backend pass MachineSink
then moves it after the loop, since only the code after the loop uses it.
The value must then stay alive across the flips, which costs a register copy
a permutation; at aarch64 the next permutation's load and table lookup move
too. A switch that turns MachineSink off for the whole build saves the same
instructions in fannkuch-redux and costs up to 2.5 % in k-nucleotide and
1.5 % in json-deep (#4603). The owner: the switch is too coarse; the control
belongs at the one place (2026-12-22).

## 2. How others do it

* Rust: `core::hint::black_box(x)` hides a value from the optimizer. It
  forces the computation, but may store the value to memory and keeps
  optimizations around it from happening: in fannkuch-redux it costs 1.7 %
  more instructions instead of saving them (#4603).
* C and C++: an empty `asm volatile("" : : "r"(x))`, the "value barrier" of
  benchmark and cryptography code. It emits no instruction and only requires
  the value to be in a register at that point.
* Zig: `std.mem.doNotOptimizeAway`, the same barrier.

## 3. Options, weighed

1. **A global LLVM flag** (`-disable-machine-sink`): refused, it changes
   every program (#4603's table).
2. **`black_box`**: refused, it costs more than it saves.
3. **An empty barrier at the place, as a `std` primitive**: no instruction of
   its own, one place changed, the same saving as the global flag (1.0
   instructions a permutation at x86-64-v3, 0.9 at aarch64).

## 4. Decision

### D1: The form.

`hint::here(value)` in a new module `std::hint`. It returns nothing and
changes no value. It says: `value` is computed by this point of the program.
The code generator may not move the computation of `value` after it. It is
meant for a hot loop where a count (`docs/measuring.md`) shows the gain; it
is never needed for a program's meaning.

### D2: A platform primitive.

It is declared in `crates/nikaia-std/std.contracts` as
`[fn."hint::here"] pub = true, sync = true, touches = [], signature =
"(value: ?)"`, and implemented in Rust as one `#[inline(always)]` empty
`asm!` that takes the value as a register input of its type's class (`reg`
for an integer or a `bool`; the vector register class for a float, which
lives there, and for a `simd::Fixed`) with `options(nomem, nostack, preserves_flags)`
(ADR-platform-layer-v1 D1, D2, D6).

### D3: One register, or refused.

The value must fit one register of the target: an integer, a float, a
`bool`, or a `simd::Fixed` the target holds in one vector register (16
bytes at x86-64 and aarch64, 32 at x86-64-v3). Anything wider, a `String`, a
list, a struct, a tuple, is refused at compile time with `NK1420`, whose help
names the width the target holds and asks for one value of it (for a pair,
two calls).

### D4: No effect on wasm.

A target without inline assembly (wasm32) compiles `hint::here` to nothing.
This is not a silent fallback in the sense of ADR-platform-layer-v1 D3: the
hint never changes what a program computes, only where the code generator
places the work, so doing nothing there is the whole of its meaning on that
target. The width check of D3 still applies there.

## 5. What it costs

* One more primitive in the Rust layer, listed for #557 / #125.
* A program can place the hint where it costs instructions; a count decides
  where it stays, as for any other change of a hot loop.
