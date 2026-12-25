1. **Cost:** four build cycles of about 10-15 minutes each. Two of them came from cases my first probe set missed: `for mut` names being written `*it`, and unresolved numbers.
2. **Looked up:** ADR-views-v5 D18, D25, D28 and D33, ADR-291 D23 and Part I 3.4. Also the match code: `check_core_flow_match`, `parts_taken_out_of_a_mut_parameter` in `check_reads.nika`, and `emit_core_match`.
3. **Checks:** 6 new tests (all fail on the old binary), 886 filtered tests at both settings, clippy, fmt, the `lower-std` fixpoint, and pre-push twice. Wasted: `cargo test -p nikaia-compiler --lib` and `test --std --filter match` (0 tests each), and the first pre-push, red on a redundant `ref` in my own test.
4. **One change:** `builder.md` should say to run `nikaia lower` on each failing probe before the first build. That would have shown `match *it` at once and saved a cycle.
5. **Issue lacked:**
   - `wrong I7`: shape 3 is called a false NK2105, but Part I 3.4 and ADR-291 D23 specify it.
   - `knowledge: Lowering | A match over a mut parameter is written over the name (a &mut), while a for mut name was written *name, so its arms moved the parts out.`
6. **Traps:**
   - `Fact: Probes | Probe a for mut or match change with an untyped number list ([1, 6]) too: its element type is still open in the checker, so a part bound through the reference is not copied out.`
   - `Fact: Core | cargo test -p nikaia-compiler --lib and nikaia test --std --filter match run 0 tests (2026-12-24, f68141092e); match lowering is covered only by tests/compiler.`
7. **Same work area:**
   - `Fact: Match lowering | The checker decides in check_core_flow.nika (check_core_flow_match, check_core_flow_arm), a_changed_place in check_boundary.nika and parts_taken_out_of_a_mut_parameter in check_reads.nika; emit_core_match.nika writes it from the facts matched_references, in_place_bindings, in_place_boxes, taking_arms and taking_guard_copies.`
   - `Fact: Match lowering | nikaia test --project tests/compiler --both-settings with the filters match, arm, for_mut, mut_, drain, guard, box, taken, view runs 886 tests, all green (2026-12-24, the tree committed as f68141092e).`
