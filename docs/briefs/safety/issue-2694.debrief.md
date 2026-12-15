1. **What cost the most.** Merging run4.patch's rejects by hand. The #2773 carried-site code had moved on under `raw_sink_checked_parts`, so I rebuilt `raw_sink_checked_part` against code I had to read first. After that, the `lower-std`/build cycles waited on other sessions' builds in the shared `target/`.
2. **What I had to look up.** How the prover's two phases split the work. `OutsideProof` in `prover_calls.nika` decides whether a function hands back a proved value; the walk in `prover_walk.nika` judges each site, with option states 0 and 2. I also had to find where the run-time check ids live (-3 in `project_check.nika`, emitted in `emit_expr.nika`), and that `RawCarriedSite` is keyed by `node_key`.
3. **Checks I ran.**
   - Ran: `nikaia check` on every `scripts/*.nika` and `tools/*.nika`, 20 raw-sink and script tests with `--both-settings`, the old binary on each new case, and pre-push.
   - Wasted: one `lower-std` cycle that failed on NK1102 (`String?` compared with `String`). Checking with the old binary first would have caught it in seconds.
4. **The one change that would save the most.** The brief should list the hunks of run4.patch that touch code changed since the patch was written (#2773's carried sites), naming the function each hunk now goes into. The rejects would then have taken minutes.
5. **What the issue lacked.**
   - `knowledge: Lowering | a .patch drafted before a later issue's commit is applied with --reject and merged by hand; check git log of the files it touches first.`
   - `rules-gap`: the issue never said whether a parameter pushed into a list must carry the sink to the caller. It doesn't today, on HEAD or the old binary; I filed that as a Found.
6. **Traps the next builder will meet.**
   - Fact: Core | in compiler `.nika`, comparing a `String?` with a `String` draws NK1102; write `(x ?? "") == y`.
   - Fact: Core | an index assignment `v[i] = x` taints `v` in both `prover_outside` and `prover_stmt` only since cebfe4f5; any new form that fills a list needs a taint arm in both phases.
7. **What the next builder in this area needs first.**
   - Fact: Raw sinks | key files are `prover_calls.nika` (`OutsideProof`, `operand_result`, `guard_then`, `lists`), `prover_walk.nika` (`raw_sink_option_list`, `raw_sink_checked_part`, `raw_sink_carried_param`) and `emit_expr.nika` (the run-time check ids -3 and -4); test with `an_argument_of_process_run_is_a_raw_sink` and `…_checked_where_it_runs`.
   - Fact: Raw sinks | 2026-12-03, cebfe4f5: every `scripts/*.nika` and `tools/*.nika` has 0 option NK1308; the only warnings left are `agent.nika`'s untrusted `claude` program.
