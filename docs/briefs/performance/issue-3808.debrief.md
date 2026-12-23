1. **Most turns:** tracing the checker facts behind each of the three helpers, across `check_core_stmt`, `check_reads`, `check_binds`, `emit_core_flow` and the `index.rs` impls of `Or`. Next came the `nikaia fmt` detour: emit_stmt.nika was not in fmt's style, so I had to commit the format on its own first.
2. **Looked up:** where each helper is emitted (`emit_stmt_loop_copies`, the `??` arm in emit_core_flow, `emit_core_key`); which facts exist (`copied_loop_bindings`, `compared_numbers`, `copied_jump_reads`, `copied_tuple_parts`, `FactKeyForm::Viewed`); ADR-text-representation-v2 D13-D15; and the `Array[i64, 3]` syntax. The issue could have named the emitting functions.
3. **Checks run:** fails-before on the old binary, `it lending::`, the `tests/compiler` loop/for_/walk filters (297), clippy, pre-push, and callgrind at O0 and O3. None was wasted. The first probe's syntax errors and the unused-`k` warning (an empty `.stderr` pins warnings) each cost a rerun.
4. **One change:** before editing a `.nika`, run `nikaia fmt --check` on it. If it is already off-style, commit the format alone first.
5. **What the issue lacked:**
   - `broke I3`: the issue named the helpers but not the emitter function that writes each one, or the checker fact to start from.
   - `knowledge: Lowering | num::value's associated Out hides an open list's element type from rustc, so `let mut xs = []` beside an i64 sum infers i32 (NK1343).`
   - `rules-gap`: no rule asks an issue that recounts a doc table to give the kernel and the scratch-project setup it was measured with.
6. **Traps:**
   - `Fact: Core | An empty NAME.stderr pins "no warnings", so an unused binding in a new test fails it.`
   - `Fact: Core | Several compiler .nika files are not in fmt's style; fmt them and commit the format alone before your edit.`
   - `Fact: Lowering | An emitter change to a common form rewrites about 120 lowered files; check that the diff holds only that form (plus LOWERED_DIGEST) before listing them all under Files:.`
7. **Work area (generated code):**
   - `Fact: Generated code cost | Measure in a scratch project per opt level ([build.x86_64-linux] opt-level = 3, codegen-units = 1 against no table) with callgrind over a 10^6-turn kernel; the rows are in docs/generated-code.md §3/§4.`
   - `Fact: Generated code cost | for x in xs { t += x } over 10^6 elements, 2026-12-14: O0 152,615,945 Ir at 1737ad19 against 141,618,358 at 4b341401; O3 21,081,877 at both.`
   - `Fact: Generated code cost | index::or and as_text need a recorded Rust-form fact (option form, text tier) before they can be replaced; neither exists as of 4b341401.`
