1. **Cost:** The compiler cycle cost the most. The first `lower-std` with the old binary ran past the 120 s tool timeout while it re-proved std, then came the full cycle and one more 50 s build. After that, reading `view_changes.nika` (4786 lines) in large ranges to find where views are tracked.
2. **Looked up:** the NK2305 row of Part III (a place after the `mut` argument is refused), `VcView`/`vc_captured_view`, and how `emit_contracts.nika` runs `vc_analyse` before emission.
3. **Checks:** fixpoint, fmt, clippy, 180 `it` tests, 1069 touched tests at both settings, and pre-push with 1131 expectations. The filters were too broad and largely overlapped the expectations step. One probe round was wasted: it ran before the fixpoint build and showed a false refusal.
4. **One change:** have `builder.md`'s cycle command do the third build itself when the second `lower-std` changed a lowered file. It printed only `git status`, which looks the same either way, so I missed it.
5. **Issue lacked:**
   - `broke I7`: it named only the push argument, but the same cause also failed for an index (`w[x[1]].push(1)`) and a call (`bump(w[0], x[0] + 1)`).
   - `knowledge: Lowering and lower-std | The emitter can use what the view walk knows: vc_analyse runs in emit_contracts.nika before emission, and its answer can be put into state.facts without new Rust.`
6. **Traps:**
   - `Fact: Lowering and lower-std | After the cycle, compare a checksum of git diff before and after the second lower-std: git status looks the same whether or not a lowered file changed, and probes on a binary short of the fixpoint show false refusals.`
   - `Fact: Lowering and lower-std | Start even the first lower-std after an edit to check_facts.nika or view_changes.nika in the background: it ran past the 120 s tool timeout (2026-12-25, #4925).`
7. **Same area:**
   - `Fact: Views and calls that change a list | view_changes.nika (vc_view_reads, vc_element_of) records what is read through a view, and emit_core_calls.nika (emit_method_hoisted, emit_core_bind_indices, emit_call_hoisted) binds it before the call.`
   - `Fact: Views and calls that change a list | vc_path_in leaves the index out, so ps[0].l and ps[1].name count as apart although Rust lends all of ps; vc_element_of gives the place really lent.`
   - `Fact: Views and calls that change a list | Still NK1343 at f2c17714 (2026-12-25): a match arm over w[1], a change to ps[0].l while ps[1].name is viewed, and bump(w[w[1][1]], 1).`
