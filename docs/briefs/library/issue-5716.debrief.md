1. **Most time:** fast-profile rebuilds of `nikaia-compiler`, about 20 minutes each. I spent roughly an hour finding out that this was LLVM on `check_claims`, already there on HEAD, and not my change. An empty-struct fix that still drew a warning cost one more cycle (39 minutes).
2. **Looked up:** the engine's `fold(.., sep, min)` and its in-place `&mut` step, its rule that a `@stream` path has one element leading to a fold, and how `said_of_the_value` hides `item N` frames.
3. **Checks:** old/new output diffs, `lower-std` fixpoint, the `--known` run, 205 touched tests, 95 `it` tests, clippy, unproved, pre-push. Wasted: `warnings.nika` run by hand (it hit the 10-minute limit once, and pre-push repeats it), one cycle I had edited under, and a cold build of my tree that my own gdb call crashed.
4. **One change:** `builder.md` should say that a cold or invalidated `nikaia-compiler` build can take 20 minutes, and that lints of generated Rust are tried with plain `rustc` before a cycle.
5. **Issue:**
   - `broke I5a`: the probe already prints the right output, so it cannot fail as a known defect.
   - `knowledge: Lowering and lower-std | The engine counts a fold in a rule with one alternative as a @stream entry's repetition, so a generated fold there needs a second alternative.`
6. **Traps:**
   - `Fact: Probes | mem::allocations() before and after a call shows a hidden list in lowered code, so a cost defect can fail as a test program.`
   - `Fact: Core | nikaia test --known has no filter and moves every known defect that passes; put back the ones that are not yours.`
   - `Fact: Lowering and lower-std | A change to emit_grammar.nika also rewrites lowered/toml.rs, but only in the new binary's lower-std, so plan one more build for the fixpoint.`
7. **Work area:**
   - `Fact: Grammars and typed reads | members[S] is lowered by emit_members_rules in emit_grammar.nika, and its error paths are written in runtime/parse_error.nika.`
   - `Fact: Grammars and typed reads | NIKAIA=$PWD/target/fast/nikaia target/fast/nikaia run benches/json/bench.nika counts the typed read in about 5 minutes: 542.4 M on compact, 466.7 M on pretty (2026-12-27, the change committed as 01100d09).`
   - `Fact: Lowering and lower-std | A cold fast-profile rustc of nikaia-compiler took 1191 s with two side by side, mostly in the codegen unit holding check_claims_lowered (2026-12-27, fd50280160).`
