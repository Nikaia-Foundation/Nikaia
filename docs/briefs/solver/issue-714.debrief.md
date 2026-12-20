1. **Most turns:** finding out what was already built. Consumer checks for writes and literals had landed under #2766, but the issue doesn't say so. After that, probing for the gaps: no check at run time under `warn`, `with` not covered, list-changing methods not covered, `let mut` fields not followed. Then finding a path from the prover to the emitter that needed no new Rust plumbing (the `reaches` map). The interruption cost one more cycle on top.
2. **Looked up that the brief could have handed me:**
   - #2766's commit `e98b76b04` and `prover_rule_kept`.
   - `across_files` and the `open` exception in `type_rules.rs`.
   - The Rust test that pinned the old behaviour.
   - That `mut_args` lives in the checker's facts but never reaches the prover.
3. **Checks run:** probes on the old and new binaries; `lower-std` and build cycles; the `rule` (57) and `_with` (176) filters; the dependency-rule tests with `--both-settings`; `it type_rules::`; clippy; `pre-push`; fails-before on `$NIKAIA_OLD`. Wasted:
   - the first `it type_rules::` run, made before I deleted the test it was bound to fail;
   - the first recording of the test output, made stale when I narrowed the library side;
   - the rerun cycle after the interruption.
4. **One change:** give each issue's *Done when* a list of commits on other issues that already built part of it. A builder can't see that from `git log --grep='#714'`.
5. **What the issue lacked:**
   - `broke I3`: no mention that #2766 built the write and literal checks.
   - `rules-gap`: item 2 lists only writes and literals; no rule asks an issue to list every way a consumer can change a value (`with`, a list-changing method, a list handed to a `mut` parameter).
   - `knowledge: Probes | the prover follows no field of a "let mut" struct binding or a "mut" parameter, so a write that needs another field's value is not proved.`
6. **Traps:**
   - `Fact: Core | "nikaia test --filter X" passes with no ".stdout" beside the test; record it with "--bless" before trusting the pass.`
   - `Fact: Probes | a dependency type's fields reach the prover only through an immutable "let" of a literal; a parameter of that type gets none (prover_parameter_fields reads only the program's own structs).`
7. **For the next builder in this area:**
   - `Fact: Ledger and bounds proofs | consumer rule checks live in prover_walk.nika (prover_rule_kept, prover_rule_with, prover_rule_changed_lists); a run-time check reaches the emitter through facts.reaches under prover_rule_reach_key / prover_rule_after_key (emit_core_calls.nika), commit 709e892e5, 2026-12-06.`
   - `Fact: Ledger and bounds proofs | still open: a pub list handed to a "mut" parameter (pass the checker's mut_args to the prover; then drop the list case of TrDeclared::open in type_rules.nika), and a write whose base is not a path.`
