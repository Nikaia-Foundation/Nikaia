1. **What cost the most:** following the lowering path by hand, from `build.rs` to `compiler_identity`, then to `sysroot.rs` `lower_package` and on to `emit_function.nika`, so I could see where a trace could go. The run itself was short: about 12 tool calls and no builds.
2. **What I had to look up:**
   - the identity chain: `compiler_fingerprint` in `build.rs`, `compiler_identity` in `lib.rs`, and `LOWERED_DIGEST`, written by `sysroot_package.nika`;
   - `sysroot_cache.nika` building the key (`sysroot_names`, `sysroot_named_key`);
   - `emit_function.nika` writing every function header;
   - that `hash::sha256_hex` exists;
   - that the `tools/` to `compiler/` move had already landed.

   The brief could have named all of these.
3. **Checks:** `ls` for the move, `grep`s of the fingerprint, outlines from `where.nika`, and a grep for `OnceLock`/`thread_local` in the host and the lowered code. The grep that turned up the caches decided the run. Nothing was wasted. I ran no probe and no build, because the block came from reading code. So the `Found:` rests on reading code, not on a run, which the rules usually ask for.
4. **One change:** builder.md should say that for a soundness or design issue, the issue's own stated conditions (here "no globals") are checked by grep before planning, as the first-turn blocked check. I found the block by luck of order.
5. **What the issue lacked:**
   - `broke I7`: "No state outside the trace" is stated but never checked, and the host already keeps several shared caches of results computed by lowered code. A grep settles it.
   - `rules-gap`: the issue asks for no hand-written Rust, yet its *To build* names `sysroot.rs` and `build.rs`, which are Rust.
   - `rules-gap`: `compiler_identity()` also keys the project-tests cache, and the issue does not say whether `lower-std` gets its own identity.
   - `knowledge: Measuring | the hit rate over the last N tools commits means building N compilers (about 10 minutes each), so it does not fit one run.`
   - `wrong I7`: the order "build after the move" names no issue, and the move had already happened.
6. **Traps for the next builder:**
   - `Fact: Core | Host Rust holds memos of lowered-code results (Parsed::bounds_beside OnceLock, text_tiers METHODS, comptime_run REMEMBERED/KNOWN thread_locals), so any per-file trace or cache keyed on "code that ran" must account for them.`
   - `Fact: Measuring | compiler_identity() keys both the lower-std cache and target/nikaia-project-tests, so narrowing NIKAIA_COMPILER affects both caches.`
