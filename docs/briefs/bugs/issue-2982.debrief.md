1. **Most turns:** my first fix was wrong. I made `cloned()` keep the static tier, and the new compiler then refused the program with NK1103. That cost a full lower-std/build cycle before I read ADR-collections-v4 D11 and switched to `demote_inside`. A second cost: the first cycle ran while I was still editing `text_tiers.nika`, so I had to run it again.
2. **Looked up:**
   - ADR-collections-v4 D11 (`cloned()` hands on owned `T`).
   - `method_kinds`, `demote_inside` and `list_walked_by` in `text_tiers.nika`.
   - The #2601 `tuple_collects` / `owned_clones` facts in `check_core_method.nika` and `emit_core_calls.nika`.
3. **Checks:**
   - Useful: the probe on the old and new binaries, the new test under `--both-settings`, the fails-before run on `$NIKAIA_OLD`, `--filter collect` and `--filter clone`, pre-push.
   - Wasted: the first build cycle (wrong fix, edited mid-cycle) and the first test draft (NK1102 on nullable map reads in f-string holes).
4. **One change:** builder.md should say "do not edit `.nika` files while the background cycle runs; finish every edit first". The rule today is only about finishing before the build.
5. **What the issue lacked:**
   - `wrong I7`: the suspected cause pointed at a shared static tier. By ADR-collections-v4 D11 `cloned()` must give owned text, so the source list has to be demoted.
   - `broke I5`: the issue did not cite D11, the decision that settles what `cloned()` returns.
   - `knowledge: Lowering | the text-tier pass in text_tiers.nika (method_kinds) decides String vs &'static str per position, and demote_inside is the tool that makes a list hold owned text`.
6. **Traps:**
   - `Fact: Lowering | cloned() of a walk of a list is owned text (ADR-collections-v4 D11); a tier mismatch after it is fixed by demote_inside on the walked list in text_tiers.nika, never by passing the static tier through (that draws NK1103).`
   - `Fact: Core | reading a map in an f-string hole (m["a"]) is nullable and draws NK1102; write m["a"] ?? default in tests.`
7. `Fact: none`
