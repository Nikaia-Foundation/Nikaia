1. **What cost the most:** waiting on the build cycle. The first `lower-std` on the old binary ran about 10 minutes after the `.nika` trait change. A `Vec`/`List` alias mismatch in `comptime_run.rs` then cost a second build round. Next was the byte-identity method: it took three rewrites of my script (wrong cache path, no `--project` flag on `check`, a warm project target) before it measured anything.
2. **What I looked up that the brief could have given:**
   - where a build-time program's text lands (`<build-time>/comptime/<sha of text>/main.rs`, project-local under `target/nikaia/build-time`);
   - that `NIKAIA_CACHE_DIR` gives a private cache (bundle build about 30 s);
   - that `Vec` in `comptime_run.rs` is an alias for `List`;
   - the precedent `ptr::eq(library, std) || library == std` in `check/host.rs`.
3. **Checks:** callgrind before/after on both probes, the identity script, the comptime filter run (28 tests), `--lib emit::`, clippy, fmt and pre-push were all useful. Wasted: the first two identity runs (wrong paths), and `--lib comptime_run`/`contracts::trust`, which match 0 tests.
4. **One change that would save the most:** builder-facts should give a recipe for a "byte-identical build-time Rust" criterion: a private `NIKAIA_CACHE_DIR`, then empty `comptime-value` and `build-time/comptime` before each binary, then compare the `main.rs` md5 sets.
5. **What the issue lacked:**
   - `rules-gap`: no rule asks an issue with a byte-identity criterion to name how to observe the output (for #2150, where the program's text is written).
   - `knowledge: Measuring | a comptime-value miss is forced by deleting ~/.cache/nikaia/comptime-value (#2149 caches it), else callgrind measures a hit and sees neither derived nor emit_program.`
   - Otherwise complete: the trace was right and confirmed exactly (4 calls, 238.8 M).
6. **Traps:**
   - `Fact: Tests and the gate | A test program whose comptime must run its build-time program each time needs a fresh number in an unrelated function, since the #2149 user cache otherwise answers from disk.`
   - `Fact: Core | nikaia check takes only a FILE; check a project by running nikaia build in its directory, after removing its target/ when the run must redo work.`
   - `Fact: Lowering | In crates/nikaia/src/comptime_run.rs, Vec names the lowered List type, so .to_vec() fails E0308; collect() instead.`
