1. **Most time:** waiting on two lower-std/build cycles, then the measurement setup. A default `nikaia build` is unoptimised and has no `--release`, so my first callgrind count (429 M) was useless until I added `[build.x86_64-linux] opt-level = 3`. After that, it took 4 calls to show that the +2-3k instructions sat in libc start-up and not in the program.
2. **Looked up:** where block placement is decided (`check_core_place_in_block` in check_core_stmt.nika, keyed by the `func` of a call, as for `String()`). Also that `task_block::List::with_capacity_in` already exists in `crates/unsafe/task-block/src/list.rs`, and the earlier spigot figure in a7f95797's message.
3. **Checks run:** the probe; the new test on `$NIKAIA_OLD` (failed as expected) and on the new build; 8 touched tests; logic package tests (54 passed); fmt, clippy, pre-push; callgrind before and after. Wasted: the unoptimised count and the second count of both binaries (it showed the same libc noise).
4. **Brief change:** state how to build a game-style binary for callgrind (`nikaia build` plus the opt-level 3 manifest table, binary at `target/nikaia/bin/NAME`) wherever *Done when* asks for a count.
5. **What the issue lacked:**
   - `wrong I7`: the suspected cause pointed at `emit_call_room`; the real gap was that `check_core_place_in_block` never placed a `Vec` call.
   - `rules-gap`: the measuring criterion "does not rise" gave no tolerance for libc start-up noise of about 3k instructions between two binaries.
   - `knowledge: Measuring | perf_bigint_spigot never calls BigInt::to_text, so a to_text change cannot move its count.`
6. **Facts (traps):**
   - `Fact: Measuring | `nikaia build` has no --release and builds unoptimised; add `[build.x86_64-linux] opt-level = 3` to the scratch manifest, and the binary is target/nikaia/bin/NAME.`
   - `Fact: Core | `join` on PATH is the repo's benches/overlap binary; compare tables with python, not shell join.`
   - `Fact: Measuring | two builds of the same program differ by about 2-3k instructions in libc start-up (pthread_getattr_np's sscanf, tunables); compare per-function costs before calling a rise.`
7. **Facts (work area):**
   - `Fact: Measuring | perf_bigint_spigot at opt-level 3, no LTO, io-method blocking: 32,870,540 Ir at c60847ba5 and 32,872,895 at db4d3d26 (2026-11-23), the program's own functions identical.`
   - `Fact: Lowering | block placement of lets is check_core_place_in_block (check_core_stmt.nika); its emitter halves are emit_call (constructor calls) and emit_core_list_lit (literals).`
