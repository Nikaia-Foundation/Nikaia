1. **What cost the most:** rebuilding run 1's hybrid A/B setup by hand. Its report described the method but kept no script or paths. Writing the scalars input, rewriting the build manifests and the callgrind per-instruction parser took several turns. Each hybrid build then took 3 to 5 minutes.
2. **What I looked up:** where a program build keeps its generated Rust (`target/nikaia/gen/*/*.rs`) and its workspace (`target/nikaia/build`). Also allocator-api2's `Vec`/`RawVec` definitions and the old `Place` enum at d9e348a50^. The brief could have named all three.
3. **Checks:**
   - Useful: the real-pipeline build plus callgrind (90.35 M reproduced), a layout probe in Rust, three hybrids (HEAD control, allocator-api2 patched to put len first, d9e348a50^), and an objdump of the hot loop with per-instruction counts.
   - Wasted: none really. The control hybrid only repeated the real-pipeline figure, but it validated the method.
4. **One change:** keep run 1's A/B script (`ab.sh` plus the callgrind per-instruction parser) as `scripts/` or `benches/yaml` tooling, so a cost bisect of the runtime is one command.
5. **What the issue lacked:**
   - `wrong I7`: the field order explains only 2.36 M of the 3.6 M; the other 1.25 M is a separate block placement (`jle`+`jmp`) at the loop's tab/newline test.
   - `rules-gap`: a cost issue whose likely fix is a layout or design change has no rule asking it to say which fixes are allowed (patching an external crate, changing Text's representation), so the run ended needing a decision.
   - `knowledge: Measuring | a program build's generated Rust is in target/nikaia/gen/<pkg>/<pkg>.rs and its Cargo workspace in target/nikaia/build, whose [[bin]]/[lib] path points at the .nika and must be redirected to the .rs for a plain cargo build.`
6. Facts:
   - `Fact: Measuring | a [patch.crates-io] entry pointing at a patched copy of a registry crate, in a hybrid build's root Cargo.toml, tests a layout or code change of a dependency without touching the repository.`
   - `Fact: Measuring | callgrind --dump-instr=yes output gives the address on each cost line (absolute 0x.. or a +/- offset from the last), so a short script plus objdump --start-address shows per-instruction counts of a hot loop.`
7. Facts:
   - `Fact: yaml events bench | 2026-12-14, HEAD 45c9fb6a3, hybrid build: HEAD runtime 90,354,007 Ir; with allocator-api2 patched to len first 87,998,822; d9e348a50^ runtime 86,753,921; lines::{closure#0} 48.78 / 46.85 / 44.93 M.`
   - `Fact: yaml events bench | allocator_api2 Vec<u8, A> is [ptr, cap, len] with a zero-sized A and [len, ptr, cap, alloc] with the old 1-byte Place enum (measured 2026-12-14); this order decides whether LLVM adds a jmp per character to escaped's loop.`
