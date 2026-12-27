1. **Cost:** four `lower-std` rounds with the old binary (4m41, 2m31, 3m37, 2m07). One was a slip in my own code (NK2105 on `name`). Two came from shapes I probed only after the first build: a proved `T?` and `m.get(k)`, a choice in a `let`. The rest was reading `check_core_stmt_let`/`_assign`, `view_changes.nika` and `keeps.nika`.
2. **Looked up:** ADR-views-v5 D5, D9 and D11 (the file is `adr-views-v5.md`, lower case); which facts write the `&` (`lent_reads`) and feed the change walk (`lent_fields`); how `keeps.nika` treats an assignment.
3. **Checks:** ten `nikaia test --filter` runs, `--known`, both settings for the new tests, `it` (93), clippy, `unproved`, fixpoint, pre-push (6m37). Partly wasted: the filters overlap each other, and pre-push's 1293 expectation tests repeat many of them.
4. **One change:** in `builder.md`, have the probe matrix list the neighbour forms of a view fix (`let` beside assignment, field, element, `self`, proved `T?`, map read, choice, changed afterwards), run before the first edit.
5. **Issue:**
   - `broke I7`: the cause named only the missing `&`; a parameter kept by `keeps.nika` and the unwatched list (NK2305) were not named. My report said `complete`, which was too generous.
   - `knowledge: Checker and views | An assignment into a view is lent by putting the value's node in lent_reads (the emitter's &) and lent_fields (the change walk).`
6. **Traps:**
   - `Fact: Checker and views | keeps.nika keeps every parameter an assignment is given, so a new lending assignment needs its exception there, or the caller gets a false NK2105.`
   - `Fact: Checker and views | A test proving a T? changes its read to narrowed_reads, which emit_expr writes on a path of its own, so probe each view fix with a proved T? too.`
   - `Fact: Probes | scripts/probe.nika --file takes only a path below the checkout; run a scratchpad file with nikaia run FILE.`
7. **Next in this area:**
   - `Fact: Checker and views | Views of a run: check_core_stmt_a_run_assigned and a_whole_run_viewed (check_core_stmt.nika), lent_run_choice (check_arm_leaves.nika), vc_stored_in (view_changes.nika), run_views (keeps.nika).`
   - `Fact: Lowering and lower-std | After edits to six checker files, lower-std with the old binary took 2m07 to 4m41 and the fast build 1m35 to 6m05 (2026-12-26, run of issue-5061, 9878f2d7).`
