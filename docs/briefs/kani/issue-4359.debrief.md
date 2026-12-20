1. **What cost the most:** waiting on Kani runs. Each contract-harness run took 3 to 20 minutes before CBMC ran out of memory. Two runs outgrew the 10-minute foreground limit, and the no-field-limit run hit the background limit and had to be stopped. Rebuilding the scratch std under kani-compiler cost another 12 minutes.
2. **What I looked up:** where `cargo kani` is started (`project_drive_cargo_kani` in `project_drive.nika`, not `tools/kani.nika`). Also where the harness is emitted (`emit_kani_harness` / `kani_contract` in `emit_function.nika`), that Kani passes `--nondet-static`, and that a scratch std copy needs the workspace root `Cargo.toml`.
3. **Checks run:** `kani_driver_names_a_refusal`, pre-push, and six Kani measurements. Wasted: the first scratch run, which failed on the missing workspace root, and the 17-minute no-field-limit run, which gave no verdict.
4. **Change that would have saved the most:** builder.md could say that a run expected past 10 minutes starts with `run_in_background` and is waited on with `tail --pid`. It could also say to copy the generated `kani-crate` and `kani-target` to the scratchpad and run `cargo kani --harness X` there, instead of going through `tools/kani.nika` each time.
5. **What the issue lacked:**
   - `wrong I7`: the suspected `--dfcc` cost holds for the contract harness as a whole. The `requires`, the field limit and the allocator's statics were each ruled out, and an explicit `modifies` does not help.
   - `rules-gap`: the issue's first fix branch, "a `modifies` for the function's own allocations", cannot be written; nothing in the rules asks an issue to check that a proposed fix can be expressed.
   - `knowledge: Measuring | the generated Kani crate is at <test-places>/0-NAME/project/target/nikaia/build/kani-crate, with kani-target beside it`.
6. **Traps:**
   - `Fact: Core | Kani's proof_for_contract makes every mutable or interior-mutable static arbitrary (--nondet-static); immutable statics keep their values.`
   - `Fact: Core | a copied nikaia-std outside the checkout needs the root Cargo.toml (members cut to nikaia-std) and Cargo.lock beside crates/, or cargo metadata fails on workspace inheritance.`
7. **Kani work area:**
   - `Fact: Kani | measure one harness with cargo kani --manifest-path kani-crate/Cargo.toml --target-dir kani-target --harness H --exact --verbose -Z function-contracts -Z loop-contracts -Z stubbing -Z unstable-options under ulimit -v 8000000; --verbose shows the time of each goto-instrument pass.`
   - `Fact: Kani | map probe of #4359 at unwind 17 (2026-12-20, 951a4694e): kani::proof with the requires assumed proves in 60 s / 941 MB; every proof_for_contract variant runs out of memory near 7.8 GB, and goto-instrument --dfcc alone takes 120 s.`
   - `Fact: Kani | tools/kani.nika caps each nikaia test --kani at 7812500 KiB through sh ulimit -v (dba20ea7).`
