1. **Cost:** the 48 builds and 96 callgrind runs of item 1 took the most time, about 25 minutes in the background. The most avoidable turns went on reproducing the issue's figures (a sysroot from 96fd6571f does not fit HEAD's compiler, NK1343) and on a `std` prototype that could not work from a scratch sysroot.
2. **Looked up:** that `speed.nika`'s new order and the simd change are only on `queue/fannkuch`, not on HEAD; how `game.nika` builds and runs a program; ADR-371 D1 (the prefetch hint) as precedent; that `std::hint` does not exist.
3. **Checks:** same output (md5) in all builds, two counts each, per-address counts for three variants, assembly at both architectures. Wasted: the second count of the single-threaded programs (always identical), three failed 96fd6571f builds, three failed prototype builds.
4. **One change:** the brief should name the branch and compiler the issue's figures were measured with, and say whether they must be reproduced or HEAD is enough.
5. **Issue:**
   - `broke I8a`: it names the commit but not that HEAD lacks it, nor that its figures need that lane's compiler.
   - `wrong I4a`: it names a `std` hint module; there is none (NK1186).
   - `wrong I7`: on HEAD's compiler the global switch recovers the whole difference, not half, and the hot loop has no extra `jmp`. I did not build 96fd6571f's compiler, so its own figures are not refuted.
   - `knowledge: Measuring | A barrier against MachineSink must hold a value the sunk code computes (digits), not its input (i).`
6. `Fact: Probes | The compiler has std.contracts built in, so a function added to a scratch NIKAIA_SYSROOT is still NK1171; call it from the lowered Rust (target/nikaia/gen/NAME/NAME.rs) built with plain cargo instead.`
   `Fact: Measuring | Callgrind counts executed alignment nops, so two variants can differ by one instruction per loop entry from padding alone; compare per address with --dump-instr=yes.`
7. `Fact: Measuring | aarch64 instructions are counted with qemu-aarch64 -one-insn-per-tb -d exec,nochain, keeping the trace lines of one symbol (n 7 took about 2 s a variant, 2026-12-22, run of #4603).`
   `Fact: Measuring | fannkuch-redux n 10 at x86-64-v3, hot function: 252,540,817 instructions, 248,912,017 with the barrier (2026-12-22, HEAD 0d6a1bb991 plus simd of 6eafbb1483 and speed.nika of 96fd6571f).`
   `Fact: Measuring | -disable-machine-sink on the whole build raises spectral-norm's mispredicts at x86-64 from 24,946 to 5,004,888 while its instructions fall 0.74 % (2026-12-22, same tree).`
