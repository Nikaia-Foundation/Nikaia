Result: blocked
Files: none
Commit: none
Pushed: none
Tests: none run (nothing committed); probe: callgrind of `nikaia check benches/lowering/src/main.nika` at b273640f4, 6,622,650,060 Ir with the book; proven_asked is called twice, from proven_for_lowering (1.73 G, ledger time) and from proven_taken (1.04 G, 15.7 %, emit); NIKAIA_WORK_LOG gives `walks 1065 asks 3220` both with and without the book
Gate: green
Deviation: none
Found: The lowering proves both units of benches/lowering again: crates/nikaia/src/bounds.rs proven_taken misses LEDGER_PROOFS because question_of differs from the one proven_for_lowering hashed. That breaks ADR-361 D16's criterion ("the second proof is gone from the callgrind of `nikaia check`"): proven_asked runs twice, 1.73 G + 1.04 G of 6.62 G Ir. Cause traced (a debug dump of the digests per unit): ledger_items.nika ledger_infer_package runs infer_panics, whose check_units fills CheckFacts, before infer_throws. So the error type of the bare-`throws` `pub fn documents(input: ref Bytes; limits: Limits = default_limits()) -> Vec[Document] sync throws` is unknown when `read` is checked, and CheckFacts.whole_fields / whole_types lack node 3161 (`error.offset` in `let docs = documents(input; limits: limits) catch { let b = match error.kind { ErrorKind::SizeLimit => 0 else => marker_before(input, error.offset) } ...`), which emit has. The order is by design (throws adds task::Crashed only where a task can panic), so the facts are incomplete for the panics proof; no decision yet on whether to re-order, re-check after throws, or leave whole_* out of the key
Found: In one unit of benches/lowering the published-ledger part of question_of (crates/nikaia/src/bounds.rs, ledger_digest over c.signature) also differs. The config default of `documents` and `load` is `default: ""` at infer_panics and `default: "Limits { alias_nodes: 10000, bytes: 4294967295, depth: 128 }"` at emit, because ledger_items.nika ledger_infer_package runs ledger_evaluate_defaults last, after infer_panics. Leaving the default out of the digest is not safe: bounds_matched.nika:327 reads `option.default` into the walk. So the panics proof walks a signature with an empty default. No decision yet on evaluating defaults before infer_panics (traced; check: move ledger_evaluate_defaults ahead and compare the two digests)
Needs: supervisor decision
Changelog: none
Issue: wrong I7: the walk and the key hashing (proofs_normal 466 M, proofs_ask_as 878 M) run the same with and without the book (`walks 1065 asks 3220` both times), as ADR-270 D19 designs (the book saves only the solver, about 1.8 G). The overspend is the second proof, proven_taken 1.04 G, against ADR-361 D16
Owner: none
Comment: #2917 the bounds walk re-asking each key is ADR-270 D19's design (walks 1065, asks 3220 with and without the book). The overspend is ADR-361 D16's second proof: proven_taken misses LEDGER_PROOFS because question_of differs between ledger time and emit (whole_fields/whole_types lack the `catch` error.offset, since infer_panics runs before infer_throws; config defaults are still "" until ledger_evaluate_defaults, which runs last)
Friction: none
Disk freed: none; target/nikaia-project-tests 2.7G, / 11G free of 252G, no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
Needs: #3091, #3092
