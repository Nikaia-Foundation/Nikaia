1. **Most cost:** contract probes on the program's `Vec` that hung. Each ran for 10–30 minutes (exit 124) before I found the cause: the block `List` drop does not finish under `--dfcc`. After that, a harness that verified but checked nothing (cover 0 of 1) cost another round.
2. **Looked up:**
   - The program's `Vec` is task-block's `List`.
   - Kani 0.68 crashes (ICE) at `intrinsics.rs:243`, and main fixes it.
   - A frame on `&mut Vec` covers only the header, so the buffer must be named too.
   - The prover's frames (`Around.frames`) are never published.
   - Kani main clears `RUSTC_WORKSPACE_WRAPPER`.
3. **Checks:**
   - Useful: the std-`Vec` control crate, the `forget` A/B test, `kani::cover!`, the header-only frame (expected to fail), the kani-filtered tests, the `lower-std` fixpoint.
   - Wasted: three long timeouts on buffer-frame variants before isolating the drop, and the `std::vec::Vec::from(a0)` drop variants.
   - Also wasted: the first "SUCCESSFUL" results (`pairsF`) were vacuous, but I treated them as proof.
4. **Change to builder.md:** a rule that every Kani harness carries a `kani::cover!` on the path it claims to check, and passes only with the cover satisfied. That would have caught the vacuous passes at once.
5. **What the issue lacked:**
   - `wrong I7`: its *Limits* name `emit_contracts.nika`, but the code is in `emit_function.nika` (`kani_contract`, `emit_kani_harness`).
   - `broke I5`: no probe of Kani 0.68's `catch_unwind` crash, and no note that it reaches every `Vec` harness.
   - `rules-gap`: it says nothing about whether the prover's frame is published, so "frames from the prover" was not buildable without `bounds_*` edits.
   - `knowledge: Core | Kani main (since 2026-11-21) drops RUSTC_WORKSPACE_WRAPPER, so nikaia test --kani cannot build on it.`
6. **Traps:**
   - Fact: Kani | `kani::vec::any_vec` has capacity equal to its length, so a push under a capacity-bounded `requires` is unreachable; check with `kani::cover!`.
   - Fact: Kani | The block `List` drop does not finish under `proof_for_contract` (`--dfcc`); the harness `forget`s it, otherwise CBMC hangs.
   - Fact: Kani | `kani::modifies(v)` on `&mut Vec` covers the header only; name `slice_from_raw_parts(v.as_ptr(), v.capacity())` as well.
7. **Work area:**
   - Fact: Kani | Kani main build: `cargo build-dev` on nightly-2026-11-23, with CBMC 6.11.0 binaries from the 0.68 bundle on PATH. Pairs contract SUCCESSFUL in 1.5 s (2026-12-19, Kani 9bf41c8, Nikaia efb94994).
   - Fact: Kani | The emitter is `emit_function.nika`: `kani_contract`, `emit_kani_harness` and `emit_kani_argument`.
