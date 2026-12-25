1. **Cost:** I can count only what came after my context was compacted. There the waits were pre-push (over 10 minutes, it re-proves `std` after a checker change) and the Rust `it` filters (449 s). The build went into one fact shared by about 20 checker and emitter files.
2. **Looked up:** that `named_steps.nika` rewrites a function named as a step's argument right after the parse, which is where "`map` takes it by its bare name" lives; and that `scripts/commit.nika` takes one `Fixes:` line per issue.
3. **Checks:** issue probes on old and new binary, ten `tests/compiler` filters in both settings and with `--checks ...:keep`, 352 Rust tests, clippy, fixpoint, pre-push; all green. Wasted: a first clippy run whose output I cut, so I ran it again. The ten filters probably overlapped (`call` alone ran 336), but I did not measure that.
4. **One change:** builder.md should say to run pre-push in the background with a long timeout after a change to a `check_*.nika`, and to write the report meanwhile.
5. **Issue lacked:**
   - `wrong I5`: #5287's probe already passed on the tree (16f25b6267, the fix for #3762); the issue did foresee this by asking for each probe on the old tree first.
   - `knowledge: Lowering | A function named as a step's argument is rewritten to a lambda by named_steps.nika right after the parse, before the checker sees it.`
6. **Traps:**
   - `Fact: Core | Several issues finished by one commit need one "Fixes: #N" line each in the report, though builder.md shows "Fixes: #N[, #M]": commit.nika copies a comma list as one line, and I expect GitHub to close only its first number (not tested).`
   - `Fact: Core | nikaia fmt in place rewrites HEAD's own lines in some compiler sources (304 diff lines in emit_core_reads.nika, 2026-12-25, tree 21452980c3), so format a scratch copy and take over only your hunks.`
7. **Next builder** (the topic name is my suggestion):
   - `Fact: Function values | Key files: named_steps.nika, check_walks.nika, check_lambdas.nika, check_facts.nika (the binding's fact), emit_core_calls.nika, emit_stmt.nika.`
   - `Fact: Function values | Still NK1343 at f7ad99df (2026-12-25): an untyped lambda bound by a let and handed to map, and a function value in a field handed to map (map(h.g)); probes are in the report of issue-5287.`
   - `Fact: Function values | Measure: nikaia test --both-settings --filter lambda (135 programs) and --filter function (178) from tests/compiler, 0 failed on 2026-12-25 on the tree committed as f7ad99df.`
