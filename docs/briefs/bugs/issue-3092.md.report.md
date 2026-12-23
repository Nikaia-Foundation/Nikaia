Result: done
Files: crates/nikaia-std/src/compiler/ledger_items.nika crates/nikaia-std/src/compiler/lowered.rs crates/nikaia-std/src/compiler/lowered/ledger_items.rs tests/compiler/tests/a_computed_option_default_is_proved_with_its_value.nika tests/compiler/tests/a_computed_option_default_is_proved_with_its_value.stdout
Commit: A computed option default is evaluated before the panics proof, so the lowering takes the ledger's proof
Body: ledger_infer_package (ledger_items.nika) ran ledger_evaluate_defaults last, after infer_panics, so the panics proof saw a computed default (`limit: i64 = big()`) as "" in the signature, while the lowering's question_of (bounds.rs, ledger_digest over c.signature) saw the value: the questions differed and proven_taken walked the unit a second time (ADR-prover-loops-v1 D16). Moved ledger_evaluate_defaults ahead of the throws copy and infer_panics, per the supervisor's decision on #3092; host.computed_literal reads no ledger column, so nothing it needs is computed later. Probe (scratch project, `fn sum(xs: Vec[i64]; limit: i64 = big())` with a guarded loop, `NIKAIA_NO_CACHE=1 NIKAIA_WORK_LOG=w.log nikaia run`): before 3 WORK lines (walks 6, 7, 6), after 2 (7, 6), as a literal default `= 3` gives 2. benches/lowering copied and built with NIKAIA_WORK_LOG: before 3 lines, 3632 walks, 6651 asks; after 2 lines, 2422 walks, 4434 asks (2026-12-14, old 501a2d443 vs this commit).
Fixes: #3092
Tests: new tests/compiler/tests/a_computed_option_default_is_proved_with_its_value green --both-settings; it also passes on $NIKAIA_OLD (the defect changes the proof walks, not output; no program test sees the count), the work-log probe above is the fails-before check; lower-std fixpoint holds (second run unchanged); pre-push green incl. expectations (859); cargo clippy --all-targets red on runtime/lowered/table.rs 191, 322, 565 (needless deref, file unchanged here, red on HEAD)
Gate: green
Deviation: the pinning test cannot fail on the unfixed tree: the defect shows only in NIKAIA_WORK_LOG's walk lines, which tests/compiler has no expectation kind for; the work log probe in Body is the check
Found: none
Needs: none
Changelog: Proofs: a function option whose default is computed is no longer proved twice; the ledger evaluates such defaults before the panics proof, so the lowering reuses its proof (benches/lowering 3632 to 2422 bounds walks).
Issue: complete
Friction: none
Disk freed: none (target/nikaia-project-tests 1.8G, 8.3G free, no new entry over 100 MB)
Reviewed: 53bd75f252c55733fcc66414177538957b7dc7838e03d23774b6fb1942228094
Pushed: local c0268e0163a1ff8b3b6c85745d511756221e39c2
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Supervisor: 2026-12-14: auto-accepted (Result/Deviation as written)
