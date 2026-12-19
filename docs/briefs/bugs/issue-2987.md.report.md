Result: done
Files: crates/nikaia-std/src/compiler/check_binds.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/check_binds.rs crates/nikaia-std/src/compiler/lowered/prover_loops.rs crates/nikaia-std/src/compiler/lowered/tether.rs tests/compiler/tests/a_tuple_let_part_of_a_lent_tuple_kept_is_refused.nika tests/compiler/tests/a_tuple_let_part_of_a_lent_tuple_kept_is_refused.stderr tests/compiler/tests/a_tuple_let_part_of_a_lent_tuple_reads_as_a_view.nika tests/compiler/tests/a_tuple_let_part_of_a_lent_tuple_reads_as_a_view.stdout
Commit: checker: a part a `let` takes out of a lent tuple is a view of it, so a keeper refuses it with NK1102, not rustc
Body: Probe on HEAD 56f03a4d4: `fn rebuilt(pairs: ref Vec[(u32, String)], mut into: Vec[(u32, String)]) { for pair in pairs { let (a, b) = pair; into.push((a, b)) } }` gave NK1343 (rustc mismatched types); now it gives NK1102 "part 1 of the tuple is a view of a `String`", as `let b = pair.1` already did (ADR-text-representation-v2 D2). Cause (traced, check_binds.nika `tuple_let`): a part of a lent tuple went into `lent_lets` but kept its owned type (`let z: i64 = b` said `String`; for `pair.1` it said "a view of a `String`"). Now a lent part that does not copy is bound as `as_a_view()`. Same fix covers `t.push(b)`, `let (a, b) = v.get(i) ?? return` and a `Vec[i64]` part (all NK1343 before, NK1102 now); reads, `ref String` arguments, `==` and `.clone()` still run. Re-lowering moved two tool files to the view form: prover_loops.rs `loop_scaled_offset(.., x, ..)` and tether.rs `an_argument(callee)` (no extra `&`).
Fixes: #2987
Tests: new a_tuple_let_part_of_a_lent_tuple_kept_is_refused failed on $NIKAIA_OLD ("rustc failed, not a refusal") and passes now; a_tuple_let_part_of_a_lent_tuple_reads_as_a_view passes on both; `nikaia test --both-settings --filter tuple` 84 passed; --filter lent 156 passed, --filter pair 20 passed; lower-std at a fixpoint (lowered.rs the same after the second build); clippy -p nikaia-std --features compiler --all-targets clean; nikaia fmt changed nothing
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: A tuple `let` over a lent tuple binds its parts as views: keeping one (`into.push((a, b))`) is now NK1102 with a `.clone()` hint, no longer an internal rustc error (NK1343).
Issue: complete
Owner: none
Comment: none
Friction: `nikaia test --bless --filter NAME` does not create the `.stderr` of a new refusal test (it only reports the failure); I wrote it from `nikaia check` output by hand
Disk freed: none (target/nikaia-project-tests 2.4G, / 6.9G free, no new entry over 100 MB)
Reviewed: 7f3a284c30f4ae5201d23cc440a6d598383598029bbf837322cb830a373975d4
Pushed: local 1966e389088f34124e8c3cd6729dae1375c98710
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
