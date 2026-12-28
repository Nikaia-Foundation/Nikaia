1. **Most turns:** `nikaia fmt` on `emit_stmt.nika` and `check_narrow.nika` re-indented multi-line `if` conditions I never touched. I had to restore HEAD's text and apply my hunks with a script. After that, the callgrind kernel: at opt-level 3 the pure write loop folded to 0, so I added read-back variants.
2. **Looked up:** how 3b5445b1 emits the read (`list_indices`, `array_lengths`, `never_negative`, the `at(..)` form), and how `check_narrow_written_through` chooses `as_mut()`. I also had to find the probe rules: a test child needs `pub fn` to avoid NK1302, a list in an f-string hole is NK1201, and a constant index past the end is NK1207.
3. **Checks run:** the lower-std cycle and fixpoint, the probe matrix, the new test (fails before, passes after), `a_list_read_is_rusts_own_index`, `it indexing:: map_reads::`, pre-push, and callgrind before and after at opt-level 0 and 3. Wasted: the `it` run. The grep already showed its `index::set` asserts are map writes, which my change leaves alone.
4. **Change that would save the most:** builder.md should say "never `nikaia fmt` a whole compiler `.nika`: HEAD's multi-line conditions are not fmt-stable; check your hunks with `--check` on a scratch copy".
5. **What the issue lacked:**
   - `knowledge: Lowering | a write through a narrowed `T?` base needs `check_narrow_written_through` to follow an `Index` base, or it emits `as_ref()` and rustc refuses the write (NK1343).`
   - `rules-gap`: the issue gave the plain form's cost (51 / 60) but not the kernel that measures it. An opt-level 3 write-only loop folds to 0 Ir, so the recount needs a read-back.
   - `wrong I1` (comment): a "`?.`-narrowed field write" cannot be written, since an assignment through `?.` is no write form. I tested the `if h.b != null` field instead.
6. Facts for the next builder:
   - `Fact: Core | nikaia fmt re-indents unrelated multi-line if conditions in compiler .nika files on HEAD; apply only your hunks.`
   - `Fact: Lowering | lower-std also rewrites crates/nikaia-std/src/bigint.rs and runtime/lowered*, so list them under Files: when the emit changes.`
7. Facts for this work area:
   - `Fact: Generated code | the files are emit_stmt.nika emit_stmt_assign_index (write) and the read in emit_core_reads.nika, both on the facts list_indices and array_lengths; docs/generated-code.md §3 holds the figures.`
   - `Fact: Generated code | measure with an #[inline(never)] kernel of 10^5 turns, callgrind --toggle-collect=kern::NAME, at opt-level 0 and 3, with a read-back per turn so 3 does not fold the loop.`
   - `Fact: Generated code | Ir a write, 2026-12-14, commit 16210884: opt-level 0 Vec 68 to 52, List 75 to 58; opt-level 3 with read-back 3.5 unchanged; index::set uses 114 to 5.`
