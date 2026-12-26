1. **Cost:** The one build cycle with `lower-std` took about 8 minutes, and the background run of clippy, pre-push and tests came on top. The probe matrix cost the most turns. I wrote the first batch with `ref h: Holder` parameters (NK1406), and lost the next batch because a shell function does not survive between calls.
2. **Looked up:** ADR-382 D4/D5, ADR-views-v5 D18/D23, the `mut_view_reads` sites in `check_core_stmt.nika`, and the bits of `emit_expr_narrowed`. The report of #3815 would have helped most: it held the fix and the undecided move-out question.
3. **Checks:** Probes on three binaries, `test --known`, eight test filters, both settings, `lower-std` fixpoint, clippy and pre-push. Partly wasted: the `view`, `lent` and `option` filters overlap with each other and with pre-push's expectations. `adr-refs` was red from a file I did not touch.
4. **One change:** Have the brief name the lane's latest reports and commits on the same function or topic (here #3815, `fdabbf5dc8`).
5. **Issue lacked:**
   - `broke I5`: the probe was not whole; "same Box/Holder" names no declarations.
   - `knowledge: Lowering | A let mut view of a place is noted in facts.mut_view_reads, and each site that notes one must also call check_narrow_written_through.`
6. **Traps:**
   - Fact: Probes | A parameter is written `h: Holder`, already read-only and lent where the body allows; `ref h: Holder` is NK1406 outside an `extern` declaration.
   - Fact: Probes | A plain `let got = t.xs` over a field of an owned local counts as taking it, so handing `t` on afterwards is NK2105, with or without a `T?` on the way.
   - Fact: Probes | Run the plain-field twin of a narrowed-option probe first, since a difference that shows there too is a separate defect.
7. **Narrowed options:**
   - Fact: Narrowed options | Key files are `check_narrow.nika` (`check_narrow_as_proved`, `check_narrow_written_through`), `check_arm_leaves.nika` (`a_narrowed_read_given_up`) and `emit_expr.nika` (`emit_expr_narrowed`).
   - Fact: Narrowed options | Moving a part out of a proved `T?` (`return b.xs`, `let mut got = h.b.xs` from a root without `mut`) is still NK1343 and undecided (2026-12-24, f89c6150).
