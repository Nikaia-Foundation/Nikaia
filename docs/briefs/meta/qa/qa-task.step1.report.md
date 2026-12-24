Result: done
Files: crates/nikaia-std/std.contracts
Commit: std.contracts: time::HostInstant::minus touches nothing
Body: Since 40a9189034 a call to `panic` no longer makes a touch set unknown, so the inferred entry has `touches = []`, which the shipped ledger lacked.
Gate: green
Reviewed: 4fa69543e9b4aa69cc099e82d2175f7279286dcf94858b946eae438c128b5da1
Pushed: local 361d919bd05f910f2cbee2ee3e03e6761ec05061
Attribution:
Co-Authored-By: Claude Sonnet 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDurkEDq1LmBe4xh6M7
