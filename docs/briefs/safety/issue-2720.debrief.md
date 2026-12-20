1. **Most cost:** Kani runs that never ended. A harness loop over `any_vec`, and the no-invariant run that went about 610 s before I killed it. I also lost turns on the harness's `Vec` type (the prelude's `Vec` is nikaia's `List`) and on a sum overflow until I bounded the sum over `kani::index`.
2. **Looked up:** what Kani's for-loop rewrite does (loop variable at the head, empty loop skipped), read in its macro source. Also how the run cache and the shared std rlib dir are laid out, how `RUSTFLAGS` sends a build down Cargo's path, and the `proven::read` source. Finally, that `ADR-proof-kani-v1` is not in the repository, which `pre-push` refused.
3. **Checks:** `check --bounds`, `nikaia test --filter`, `pre-push`, the commit dry run, and the Kani runs. Wasted: the unbounded runs. Also the `cargo kani --version` call without `KANI_HOME`, which re-ran setup (485 MB), and a scratch `cargo run` against the std cache with no `--target` (650 MB to remove).
4. **One change:** the brief should give a ready Kani harness template: array-based input, the sum bound over `kani::index`, a `timeout` wrapper, and `KANI_HOME` on every call.
5. **What the issue lacked:**
   - `wrong I7`: it predicts `(k as usize) < xs.len()` fails on entry; Kani skips the empty loop, so it passes.
   - `broke I5`: it names `a_list_a_call_shrinks_inside_its_counted_loop_keeps_the_check.nika`, which does not exist.
   - `broke I3`: it cites `ADR-proof-kani-v1`, which is not in the repository.
   - `knowledge: Core | the emitted list for-loop is `xs.iter().copied()`, which Kani's loop contracts refuse (not KaniIntoIter).`
6. **Traps:**
   - `Fact: Core | Never point `CARGO_TARGET_DIR` at `~/.cache/nikaia/rlib/<hash>` for a scratch crate without `--target x86_64-unknown-linux-gnu`; it fills `debug/` with host artifacts.`
   - `Fact: Core | Every cargo-kani call needs `KANI_HOME` set; without it the call re-runs first-time setup into `/root/.kani` (485 MB).`
7. **Work area:**
   - `Fact: Proofs and Kani | Kani 0.68.0/CBMC 6.11.0 setup: KANI_HOME 485 MB plus nightly-2026-08-21 594 MB, about 25 s; per proof 3-5 s on 4 cores (2026-11-22, 3f133de90).`
   - `Fact: Proofs and Kani | The counted-loop invariant that passes is `0 <= k && (k as usize) <= xs.len()` plus a sum bound over `kani::index` (2026-11-22, c0563fae probe).`
   - `Fact: Proofs and Kani | Kani panics at kani-compiler intrinsics.rs:243 on a loop over `TrustedMap.values_mut()`; std's HashMap compiles (2026-11-22, 3f133de90).`
   - `Fact: CI and caches | `RUSTFLAGS="-C debug-assertions=on"` rebuilds nikaia_std and proven_index under new hashes in the shared rlib cache (2026-11-22, 3f133de90).`
