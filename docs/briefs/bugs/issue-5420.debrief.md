1. Most time went into waiting: one full cycle (two `lower-std`, two builds, 21 probes), then the tests, clippy and pre-push. I also lost a cycle start because I ran `nikaia fmt` just before it and had to take out old `if` reindents. Most reading went into the compound-assignment path in the checker and emitter.
2. Looked up: the `narrowed_reads` bit meanings (comment on `emit_expr_narrowed`, `emit_expr.nika`), where a compound assignment is checked and written, ADR-382 D5, and the known-defect README.
3. Ran: 25+ probes on the old binary, the cycle, `--known`, seven `--both-settings` filters, `it -- narrow null proved`, clippy, pre-push. Wasted: `cargo test -p nikaia-compiler --lib check_` (0 tests), a second clippy run (my first filter hid the exit code), and a single-file `warnings.nika` run that pre-push repeats.
4. In `builder.md`: say to run `nikaia fmt` and drop its foreign hunks before starting the cycle, and to stop a cycle only through its own task, never `pkill -f` by command text (I did that; no other builder was running).
5. `complete`. The suspected cause was right. `knowledge: Lowering and lower-std | A proved read's flags in facts.narrowed_reads are bits: 1 copied out, 2 operand, 4 lent, 8 given up, 16 written through, 32 and 128 a reference to the option, 64 a copied view.`
6. Traps:
   - `Fact: Lowering and lower-std | An argument in relent_args gets no "&mut " from the emitter, so its text must already be the reference; mut_args gets one written.`
   - `Fact: Lowering and lower-std | check_narrow_proved weighs handed_at only for paths (narrow.root >= 0), so a mut hand-over of a plain name does not end its proof (2026-12-26, 7a1fe327).`
   - `Fact: Core | Never stop a cycle with pkill -f on its command text: it can match another agent's build or the CLI itself; stop your own background task.`
7. No topic section was named; for proved `T?` work:
   - `Fact: Null proofs (ADR-382) | Key files are check_narrow.nika, check_references.nika (lent_to_a_mut_parameter), check_core_stmt.nika (check_core_stmt_assign) and emit_expr.nika (emit_expr_narrowed).`
   - `Fact: Null proofs (ADR-382) | Test filters optional, proved, narrow, compound, null, maybe and mut_param cover the area: 60, 103, 37, 7, 71, 5 and 53 passed (2026-12-26, tree of 7a1fe327).`
   - `Fact: Null proofs (ADR-382) | Still open on 7a1fe327 (2026-12-26): a proved T? handed whole to a mut T? parameter is NK1343, and its fix must also end the name's proof.`
