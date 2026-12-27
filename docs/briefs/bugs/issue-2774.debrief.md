1. **Most time:** waiting on the build cycle and the fixpoint rebuild, about two builds in all. Tracing the bug was cheap because the lowered Rust (`nikaia lower`) showed both defects right away.
2. **Looked up:** where `opened::<T>` and `holds::<T>` are written (`emit_core_flow.nika` around line 1424, `emit_core_match.nika` around line 1081), and which code binds an argument before the statement (`emit_core_reads.nika`). The brief could have said that a "boxed catch" is decided in `emit_core_flow.nika` (`opened_as`, the #1242 block).
3. **Checks run:**
   - the probe on `$NIKAIA_OLD`, plus three shape variants (String or i64 argument, with or without `match`), which split the probe into its two defects
   - `lower-std` twice and a rebuild to reach the fixpoint
   - `nikaia test --filter catch` and the hold-rule tests, both settings
   - `cargo check` with the compiler feature, clippy, pre-push

   Nothing was wasted. The fixpoint rebuild was needed because I edited a second file while the first cycle ran.
4. **One change:** say in builder.md, "read the lowered `.rs` of the probe (`nikaia lower`) before trusting the suspected cause". The Core facts mention it only for emitter causes; it was the step that told me what was actually wrong.
5. **What the issue lacked:**
   - `wrong I7`: the suspected cause (`member_of` and `error_kind`) was false; the handler was marked boxed by the #1242 block after it had already unpacked the error.
   - `rules-gap`: the Found merged two defects into one probe; the binding of a failing argument before the statement only shows with a String argument that the call lends.
   - `knowledge: Lowering and lower-std | A catch over a nested failure unpacks its one error with opened_as in emit_core_flow.nika, and every later "is it boxed" check must respect that.`
6. Facts for the next builder:
   - `Fact: Lowering and lower-std | emit_core_hold_viewed_arguments binds arguments before the statement even under a catch; a failing argument bound there escapes the handler with ?, so check emit_call_fails before binding.`
   - `Fact: Probes | Rustc's "? couldn't convert the error to Thrown<…>" inside a catch means a failing expression was emitted outside the catch's labeled block; look for a __nikaia_held_ let.`
7. `Fact: none`
