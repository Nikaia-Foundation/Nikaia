Result: blocked
Commits: 6d6fbd9af, d03b5f9c0, b3668f563, 080a28ccc (four compiler defects met on the way, A, B, D/E, F, each with its test; Part of #2602). The run ended at max_turns before committing; the supervisor had them committed by a second builder.
Found: a grammar rule called with an owned String value draws NK1343 (&&str vs &&Text); the TOML draft's String copy fails on it, so toml.nika (items 2-3) is not built.
Needs: #3115
Supervisor: 2026-12-03: accepted as blocked on #3115; #3115 goes first in batch.txt, then #2602 runs again with the debrief's notes (typed-rule copy per value type, span-keyed facts collide between copies).
Needs: #3115
