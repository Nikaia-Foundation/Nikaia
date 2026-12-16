1. **Most cost.** Tracing the cause before the context was compacted. It took about 11 probes (v1–v12) to separate the shapes: map against Vec, insert inside against outside the loop, owned against literal against parameter view. Only then did the trace reach `decide_source` and `held_one_per_buffer`. After that, the second defect (indexed `into_either`) cost a search through the emitter for where the receiver is written.
2. **Looked up.** These could have come with the brief:
   - the keep kinds (`KeepAt::Element`, `plan.holds`, `walk.puts_into`);
   - that `Hold` is implemented only for `&str` and `Option`;
   - the `IntoEither` impls (`&String`, `&&str`, `String`);
   - where the generic method tail emits a receiver (`emit_core_calls.nika`, about line 3598).
3. **Checks.** Run:
   - probes on the old and the new binary;
   - two cycles with a fixpoint check;
   - the targeted `--both-settings` filters;
   - clippy and pre-push.
   
   The first cycle's lone fixpoint rebuild was half wasted: I had not yet found the second defect, so I rebuilt again later.
4. **One change.** builder.md could say: "probe each sibling shape of the issue (literal, parameter view, indexed read) on HEAD before the first edit". v11 showed a second, independent defect only after my first build.
5. **What the issue lacked:**
   - `wrong I7`: the suspected cause (keep plan `decide` / emit_stmt kept put) was false. The real cause is `decide_source` choosing `KeepAt::Element` while `held_one_per_buffer` holds only this source's puts.
   - `knowledge: Lowering | a keeper that sheds across a loop gets one keep per buffer (#2858), and every other text put into it must then be held too, or it falls to the frame keep.`
6. **Traps:**
   - Fact: Core | `nikaia fmt` re-indents a whole `else if` chain when one condition wraps over lines; bind a long condition with `let` before the chain.
   - Fact: Syntax gaps | a parameter typed `ref (i64, String)` is refused by the parser ("Expected identifier here, but found `(`"); the tuple goes by value, as `held_one_per_buffer` takes it.
   - Fact: Lowering | `lower-std` after a `buffers.nika` change also rewrites `nikaia.proofs`, which belongs in the same commit.
7. **Work area:**
   - Fact: Tether keeps | key files are `buffers.nika` (`decide_source`, `held_one_per_buffer`, `all_held`), `emit_keeps.nika` and `emit_core_types.nika` (the `either` check comes before `holding`), plus `tests/compiler/tests/a_map_*frees*`.
   - Fact: Tether keeps | the filter `keep` runs 192 tests green `--both-settings` (2026-12-06, b613d653).
