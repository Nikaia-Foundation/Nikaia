1. **What cost the most.** Two things:
   - **The linker-GC design.** `env.nikaia_write` had to stay out of libraries that never print. The fix was an `OnceLock` fn pointer that only the print functions set.
   - **The JS microtask ordering.** The pending rest had to be written after the export returns and before the awaiting code runs. The fix was `queueMicrotask($ended)` queued before `settle()`.

   A full `lower-std` + build cycle (about 8 minutes) and context compaction also cost time.
2. **What I had to look up:**
   - where `cx_wrapper`'s hosted and non-hosted wrappers are;
   - `rt::hosted::run`;
   - the shape of `out_point` / `Fd::write` in `io.rs`;
   - `ext_outside_memory` in `check_extern.nika`;
   - where 15.3, 17.1 and 17.2 are in the spec;
   - that a `\n` meant for the JS needs `\\n` in a Nikaia string.

   The brief could have named those line ranges.
3. **Checks I ran:** the cycle, all 17 `--filter wasm_` tests, native `stdout`/`buffer`/`print`, the new test on the old binary, clippy, fmt, `check-unsafe-crates` and pre-push.
   - Wasted: `pre-push --only expectations`, which only reported "skipped" because nothing was staged, and a second bless round because my stdin snippet lacked `throws`.
4. **One change that would have saved the most:** the brief should list every existing test whose output the change flips. Two tests expected NK1404 on stdout (`wasm_entry_point_that_prints_is_refused`, and one case in `…_touches_a_file`). I found both only by running them.
5. **What the issue lacked:**
   - `broke I4`: the probe `pub extern fn greet(name: String) { println(...) }` does not compile. It needs `throws` (NK2605) and `ref String`.
   - `broke I3`: the existing tests whose output changes were not named.
   - `knowledge: Lowering | in a Nikaia plain string literal that emits JS, a JS '\n' is written '\\n'.`
6. Traps the next builder will meet:
   - `Fact: Core | scripts/commit.nika can fail to update the shared index when .git/index.lock is held, which leaves the committed files staged with their old blobs (a new file shows as a staged deletion); run git restore --staged on exactly your files.`
   - `Fact: Core | cargo check -p nikaia-std --target wasm32-unknown-unknown fails on getrandom; check wasm32 cfg code through a wasm_library_* test instead.`
7. Work-area facts:
   - `Fact: WebAssembly libraries | host imports live in crates/unsafe/host-io; .js text is in cexport_wasm_js_text.nika ($call/$done/$ended); refusals are in check_extern.nika ext_outside_memory; run the tests with target/fast/nikaia test --both-settings --project tests/compiler --filter wasm_ (17 green on 2026-12-20, commit 0a4058de).`
   - `Fact: WebAssembly libraries | to keep an import that only some entry points need out of a module, call it through a fn pointer that only those entry points set, as io.rs HOST_WRITE does (2026-12-20, 0a4058de); wasm_library_exports_its_entry_points still imports only env.nikaia_random.`
