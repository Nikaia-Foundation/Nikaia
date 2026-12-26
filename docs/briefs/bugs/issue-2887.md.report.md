Result: done
Files: crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/prover_loops.rs crates/nikaia-std/src/compiler/lowered/prover_state.rs crates/nikaia-std/src/compiler/lowered/prover_walk.rs crates/nikaia-std/src/compiler/prover_loops.nika crates/nikaia-std/src/compiler/prover_state.nika crates/nikaia-std/src/compiler/prover_walk.nika tests/compiler/tests/prove_loop_past_a_join.nika tests/compiler/tests/prove_loop_past_a_join.stdout tests/compiler/tests/prove_loop_past_a_join.asserts
Commit: Prover: a loop on one side of a branch is still known past the join
Body: Probe `let mut cut = 0; if n > 256 { cut = n - 256; while cut > 0 && b[cut - 1] != 10 { cut -= 1 } }; assert(cut >= 0)` gave NK1300 "nothing before it shows it" on HEAD e70b4f6ef (also with an `else { cut = 3 }`; the assert inside the `if` was proved). Cause traced as the issue said: prover_join_arms (prover_walk.nika) kept none of a side's new LoopRecords (renamed/rebind dropped them). Now prover_carried_loops picks the side's new records whose names the join keeps (not own, not dropped, known before), and the join carries them into the scope; where more than one side goes on, each side's term gets the tag `path#S == i` and the record's new `guard` holds it, so through_loops (prover_state.nika) adds `!guard || loop facts`. Soundness probed: `else { cut = 0 - 1 }` then `assert(cut >= 0)`, and `else { cut = 5 }` then `assert(cut <= n - 256)`, both still refused.
Fixes: #2887
Pushed: local b0ea876e409eda135fe9ba08d5d8898179eb274d
Tests: new tests/compiler/tests/prove_loop_past_a_join (+ .asserts) failed on $NIKAIA_OLD (two NK1300), passes --both-settings; `nikaia test --filter prov` 162 passed; `--filter bound` 90 passed; lower-std fixpoint (rebuild compiled nothing); clippy --all-targets and cargo fmt --check clean; pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Prover: an `assert` past an `if` sees the loop one side passed (#2887): what the loop's invariant says holds on that side's path, joined with the other sides' values.
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: none (test cache 2.1G, disk 7.5G free, no new entry over 100 MB)
Reviewed: 97ac8c21af4e99c1ed8310bd4b49584337ce62c5c32bf3ccd7fb8b16a409e741
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
