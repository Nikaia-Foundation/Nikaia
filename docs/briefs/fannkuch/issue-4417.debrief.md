1. **Most cost:** the aarch64 instruction count. First the cross-link failed (rust-lld). Then the build had no opt-level 3. Then a qemu `-d exec` trace filled the disk. Second: the cycle to fix the NK1298 prover limit, plus a second cycle for the dead `lanes_at_most` that clippy found.
2. **Looked up:** how the 67.6 figure was measured. It was callgrind at n 10, x86-64-v3, the game's toml; I found that in the commit `adeaedb31` message. Also D10's proof forms (`check_simd.nika` `lanes_at_most_resting`, `lanes_assigned`) and C #6's flip in `c-6.c`. Also that `perf.baseline`'s `perf-aarch64` row counts the vector path.
3. **Checks:** callgrind old/new, llvm-mca, game `--time`, x86-64 and aarch64 builds, touched tests, clippy, pre-push. Wasted: the qemu exec trace. The first clippy ran before the dead-code removal, but it found the dead code, so it was not wasted.
4. **Brief/builder.md change:** a rule that a Done when holding two criteria (cycles and instructions) is checked for conflict on the smallest change first. That is the stop-threshold rule extended to caps. Also a standing measure recipe for speed.nika at each CPU, including aarch64.
5. **What the issue lacked:**
   - `broke I5`: the Done when's 3.5-cycle target and its 67.6-instruction cap conflict, and the issue's own trace already says C #6 counts more instructions.
   - `rules-gap`: the issue did not name the perf-aarch64 baseline row that the change moves.
   - `knowledge: Measuring | speed.nika's "instructions a permutation" is callgrind Ir at n 10 (x86-64-v3, opt-level 3, codegen-units 1, overflow checks off) divided by 10!.`
   - `knowledge: Probes | D10's let-mut bound refused an assignment resting on another let-mut vector (fixed f224ef77).`
6. **Traps:**
   - Fact: Measuring | A scratch aarch64 build needs `CARGO_TARGET_AARCH64_UNKNOWN_LINUX_GNU_LINKER=aarch64-linux-gnu-gcc` and a `[build.aarch64-linux]` table, else the link fails or the build is unoptimized.
   - Fact: Core | Never trace instructions with `qemu -d exec`: it fills the disk in minutes; compare loops statically with `aarch64-linux-gnu-objdump`.
7. **Next builder in fannkuch / Measuring:**
   - Fact: Measuring | speed.nika at x86-64-v3, n 10: 245,398,725 Ir (67.6 a permutation) at 2bbb62660 with the table flip; 292,956,182 Ir (80.7) with the register flip (2026-12-20, uncommitted).
   - Fact: Measuring | `game.nika -- --time fannkuch-redux` (2026-12-20, f224ef77 plus the register flip): speed 1359, C #6 1000, Rust #6 1478; 2120 with the table flip.
   - Fact: Measuring | Flip loop by llvm-mca -mcpu=sapphirerapids (2026-12-20): table flip 14.0 cycles, register flip 3.5, C #6's 3.0; aarch64 flip loop 7 instructions (table) against 11 (register).
