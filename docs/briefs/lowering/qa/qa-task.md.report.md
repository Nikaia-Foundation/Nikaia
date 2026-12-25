Result: done
Files: crates/nikaia-compiler/src/text_tiers.nika crates/nikaia-compiler/src/lowered/text_tiers.rs crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/nikaia.proofs
Commit: lowering: the function-field arguments are read behind a proved guard
Body: c8a776529c wrote `0..2` (range_spelling red); the text-tier code of the batch added three unproved index sites (unproved ledger red). Both fixed forward, no behaviour change meant.
Pushed: local 980fb7946ed4312dd579c6974d3cf417366f3452
Tests: unproved.nika --check green; it range_spelling:: 6/0; tests/compiler --filter a_lambda 52/0 (both settings), --filter text 407/0; clippy clean; pre-push green
Gate: green
Deviation: none
Found: the prover drops a length guard when a lambda earlier in the loop body calls `.get(at)` with the index: `nikaia check p.nika --unproved-checks=error` on `struct K { still: bool }  fn pick(flags: ref Vec[bool], given: ref Vec[K]) throws { for at in 0..<3 { let any = [1].iter().any(fn(x) { flags.get(at) ?? false }); if any && at < given.len() { println(f"{given[at].still}") } } }  fn main() throws { pick([true], [K { still: true }]) }` (each statement on its own line) gives NK1313 `given[at]` is not proved in bounds; it should prove, as it does with `at < 2` in the lambda or with the `.get(at)` outside a lambda (both run today; ADR-prover-refusals-v1 D5 asks a guard to suffice); cause unknown, suspected in the bounds walk of a closure's method call (bounds_body.nika)
Needs: none
Changelog: none
Issue: complete
Owner: none
Comment: none
Friction: each `check --unproved-checks=error` of the compiler package takes over 2 minutes and unproved.nika names only the file and count, not which sites are new
Disk freed: 4.0G cache, 16G free
Reviewed: 1f641c394936cc398ffecb70ea97ba83365d905d0871302c6ed9d07c650926f5
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDuAnAW4t6UTRVxPHB4
