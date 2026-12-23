1. **Most cost:** working out `speed.nika`'s flip through llvm-mca and a scratch rebuild of it in C's register-only form. That variant came out slower, so I had to read `simd.rs` to see why (element-wise ops still build each byte separately). Each scratch `nikaia build` took about 40 s.
2. **Looked up:** how `game.nika` builds and times each entry (`args`, `--cpu`, the `nikaia.toml` it writes); which lookup indices ADR-377 D10 accepts as proved; and that `Fixed` keeps its lanes in an array. The brief could have named `simd.rs` and its `lanewise!`/`bits!` macros, and the `#4302` commit (bcfa6cd2b).
3. **Checks:** callgrind with `--dump-instr` and a per-address sum; llvm-mca; bash timing loops; the C #6 copy with `speed.nika`'s flip (the decisive one); two small probes. Wasted: the first `awk` script (`mawk` has no `strtonum`), a `sed` that missed because of tab indentation, and the reorder variant (it only ruled a cause out).
4. **One change:** issues of the form "fewer instructions, more time" should ask for the cross-check first: put the suspect loop into the reference program and time it. That settles the cause in one step.
5. **What the issue lacked:**
   - `broke I9`: item 3 asks the builder to file issues with labels and run `scripts/issue-check.nika`, which needs GitHub.
   - `knowledge: Measuring | the game builds C #6 with -march=ivybridge and Nikaia at x86-64-v3, and both runs use n 10 (game.args)`.
   - `knowledge: Measuring | callgrind's per-instruction counts need --dump-instr=yes and a parser; mawk has no strtonum, so use python3 -I`.
6. `Fact: Measuring | llvm-mca 18 is at /usr/bin/llvm-mca and the host is Sapphire Rapids (AMX, AVX-512), so use -mcpu=sapphirerapids.`
   `Fact: Measuring | the benches' perf and valgrind binaries are absent; to find cycles without a clock, use llvm-mca on objdump of the hot loop plus a cross-check in the reference program.`
   `Fact: Probes | a scratch game program is built with game.nika's nikaia.toml plus RUSTFLAGS='-C overflow-checks=off' nikaia build --cpu=x86-64-v3, and the binary is target/nikaia/bin/game.`
7. `Fact: Benchmarks Game | the fannkuch-redux files are benches/game/fannkuch-redux/speed.nika and c-6.c, and the game binary is target/game-bench/bin/fannkuch-redux-safe.x86-64-v3.`
   `Fact: Benchmarks Game | flip loop cycles (llvm-mca sapphirerapids, 2026-12-20, e5000accd): speed.nika 14.0 a flip, C #6 3.5, a C-style Nikaia flip 26.0 (48 instructions); 6.11 flips a permutation at n 10.`
   `Fact: Benchmarks Game | at n 12 on 4 cores (2026-12-20, e5000accd): C #6 1.93 s, C #6 with speed.nika's flip 3.61 s, speed.nika 4.03 s.`
   `Fact: Benchmarks Game | a loop-carried Fixed[u8, 16] with wrapping_sub and & costs 11.5 instructions a turn, with compare and select 2.25 (2026-12-20, e5000accd).`
