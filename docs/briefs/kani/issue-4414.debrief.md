1. **Most cost:** finding the Kani crate that `nikaia test --kani` writes (it sits in the user cache under `test-places/.../kani-crate`) and then rebuilding it by hand to try a hand-written harness. The Kani build of the scratch copy took about 21 s and showed the gap at once. Everything else was reading.
2. **Looked up:** the async syntax (`async e`, no `catch` on a call that cannot fail), what `in_task` lowers to, std's `block::enter` and `Block::default`, how D5 reports a loop as `// unwound:` lines, and the `cargo kani` arguments in `project_drive_cargo_kani`. The issue named none of these places except `emit_kani_harness`.
3. **Checks:** `nikaia lower --kani` on the probe (needed); `tools/kani.nika` on the new test for a baseline (useful only because it wrote the crate I could copy); a hand `cargo kani` on that copy (decisive). Nothing was wasted, and no build was run.
4. **One change:** an issue that orders a Kani harness for a new code shape should come with a hand-written harness already compiled once by `cargo kani`. A single run of the shape the issue asks for would have shown the blocker before the issue was filed as `ready`.
5. **What the issue lacked:**
   - `wrong I5`: the probe `async bumped(n) catch { -1 }` is refused with NK1134 (`bumped` cannot fail), so it was never run.
   - `broke I5`: no run of the harness shape itself; one compile shows Kani 0.68.0 panics on async closures.
   - `knowledge: Core | nikaia test --kani writes each program's Kani crate to ~/.cache/nikaia/test-places/<hash>/<n>-NAME/project/target/nikaia/build/kani-crate, which can be copied and run with cargo kani by hand.`
6. Traps:
   - `Fact: Core | Kani 0.68.0 panics with "FIXME(async_closures): Lower these to SMIR" on any harness that reaches a Rust async closure, which every lowered Nikaia async fn contains (async || -> T { .. } in group_paused_plain and joined::erase).`
   - `Fact: Core | A lone harness runs by hand as cargo kani --output-format terse -Z function-contracts -Z loop-contracts -Z stubbing -Z unstable-options --harness NAME --cbmc-args --max-field-sensitivity-array-size 1024, under ulimit -v 7812500, in a copy of the kani-crate.`
7. Kani mode facts:
   - `Fact: Kani mode | Harnesses are written by emit_kani_harness in crates/nikaia-compiler/src/emit_function.nika; the guard pausing == "" leaves out every async fn, and tools/kani.nika counts #[kani::proof] lines and the // unwound: lines.`
   - `Fact: Kani mode | tools/kani.nika on a two-function task probe (bumped plus in_task) took 24 s wall and proved 1 harness, bumped only (2026-12-20, df66c4a45).`
