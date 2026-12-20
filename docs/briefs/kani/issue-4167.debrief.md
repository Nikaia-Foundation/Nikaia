1. **What cost the most:** the CBMC runs on the map loop. A `tools/kani.nika` run went 90 minutes with no output and was killed. Then unwind(9) by hand, and unwind(3) for 15 minutes, also gave no verdict. Proving that a debug binary is byte-identical (two sysroot copies, two builds each) cost the next most.
2. **What I looked up:** which `catch_unwind` sites are reachable (task-block and tether: only inside `#[test]`s; `project.rs` is the compiler itself). Also that the Kani mode writes a harness only when at least one check site is proved (`kani_all_proved`, `emit_function.nika`), and that a precondition is written `assert(...)`, not `assert x`.
3. **Checks run:**
   - Useful: the 5-line probe, `--only-codegen` on the #2732 crate (it settled step 1 in minutes), the probe of the primitive, the off-mode emit test, the std tests, clippy, pre-push.
   - Wasted: the 90-minute `tools/kani.nika` run piped through grep, which lost its output. The byte-identity binary build only showed what one could know beforehand: changing a std source shifts panic locations.
4. **One change:** the brief should say "CBMC on a map harness has no known verdict time; time-box it at 15 minutes and run with `--only-codegen` first". builder.md could add: never pipe a long `cargo kani` through grep; write to a log file.
5. **What the issue lacked:**
   - `wrong I7`: it supposed the map harness of #2732 reaches a `catch_unwind`. On HEAD it reaches none, since #4210 removed the thread-local destructor path.
   - `broke I5`: "byte-identical without cfg(kani)" is a figure no reference run backs. It cannot hold for a binary once any std source changes; "the emitted Rust is unchanged" is the property that does hold.
   - `broke I8`: *Done when* depends on how long CBMC takes on #2732, which is unknown. It should name #2732, or a time bound, as a dependency.
   - `knowledge: Kani | the mode writes a harness only for a function with at least one proved check site, so a test needs an assert or a checked operation`.
6. **Traps for the next builder:**
   - `Fact: Kani | cargo kani --only-codegen (about 2 minutes) shows an intrinsics.rs:243 ICE or an unsupported construct without running CBMC; run it before any full verification.`
   - `Fact: Kani | a HashMap harness (the #2732 map loop) gets no CBMC verdict in 15 minutes even at unwind(3) (2026-12-20, ccd06262).`
   - `Fact: Core | changing a std source changes debug binaries (panic Location lines), so "byte-identical" is checked on the emitted Rust (kani_mode_off_writes_the_same_rust), not on the binary.`
7. **For the next builder in the Kani area:**
   - `Fact: Kani | key files: crates/nikaia-std/src/rt/mod.rs (caught), tools/kani.nika, emit_function.nika (kani_all_proved ~3295); measure: cargo kani -Z function-contracts -Z loop-contracts -Z stubbing on a crate from nikaia lower --kani.`
   - `Fact: Kani | rt::caught(|| 1 + 1) harness: VERIFICATION SUCCESSFUL, 0 of 96 checks failed, Kani 0.68.0 / CBMC 6.11.0 (2026-12-20, ccd06262).`
