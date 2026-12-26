Result: done
Files: crates/nikaia-std/std.contracts tests/compiler/tests/ordering_then_sorts_by_two_keys.nika tests/compiler/tests/ordering_then_sorts_by_two_keys.stdout tests/compiler/tests/ordering_methods.nika tests/compiler/tests/ordering_methods.stdout tests/compiler/tests/ordering_declared_keeps_its_methods.nika tests/compiler/tests/ordering_declared_keeps_its_methods.stdout benches/game/k-nucleotide/speed.nika docs/specification/adr/README.md
Commit: Ordering has Rust's then, then_with, reverse and is_eq..is_ge (ADR-traits-order-v1 D7-D9)
Body: Nine `fn."Ordering::…"` entries in std.contracts (then, reverse, is_* sync and touch nothing; then_with `sync = "sync(f)"` as Entry::or_insert_with), lowered as std::cmp::Ordering's methods of the same name with no emitter change; k-nucleotide speed.nika sorts once with `.then`; ADR index Built column of traits-order-v1 set to yes. No Rust added; lowered/ unchanged after lower-std.
Fixes: #1873
Tests: the 3 new programs green under `nikaia test --both-settings --filter`; on $NIKAIA_OLD (0d6ca13d) ordering_methods and ordering_then_sorts_by_two_keys FAIL (NK1171), ordering_declared_keeps_its_methods passes (pins the unchanged own-Ordering behaviour); speed.nika old vs new on fasta 25000 input: identical output (cmp); it tests contracts:: touch_sets:: keeps:: 112 passed
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: `Ordering` has Rust's methods: `a.compare(b).then(c.compare(d))`, `then_with`, `reverse` and `is_eq`, `is_ne`, `is_lt`, `is_gt`, `is_le`, `is_ge` (ADR-traits-order-v1 D7-D9)
Issue: complete
Friction: none
Disk freed: none (cache 2.7G, 8.3G free on /, no new entry over 100 MB)
Reviewed: 15ec85c19edf5f9d94285fdedfe0e21597b6ef97f456fa5d9caf1203460e0d7d
Pushed: local 87fdcb27f600279437a7c28666be944e58694774
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
