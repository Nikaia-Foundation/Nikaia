Result: done
Files: crates/nikaia-std/src/compiler/check_expect.nika crates/nikaia-std/src/compiler/lowered/check_expect.rs crates/nikaia-std/src/compiler/lowered.rs tests/compiler/tests/tuple_of_a_copied_receiver.nika tests/compiler/tests/tuple_of_a_copied_receiver.stdout
Commit: Copy out the named view parts of a tuple literal where the tuple of values is wanted
Body: Reproduced on HEAD ec0f7013d (`return (self, false)` in `impl Whole for u64` gave NK1104; it should print 5, ADR-387 D1). Cause traced: a plain `self` is a view (parser `Receiver { is_ref: true }`), so `self` of `u64` is `ref u64`; `a_view_copied_out` (check_expect.nika) copies a lone name of a `ref C` out where `C` is wanted (`return self` lowers to `*self`) but returned false for a tuple literal. Now a tuple literal whose differing parts are each a name of a view that copies, of the wanted part's value type, has those parts copied out (`copied_views`, so the emitter writes `*self`); any other differing part still falls to the normal check, so `(self, false)` of a `self` holding a `String` is still NK1104. Covers returns, lets, fields, assignments and call arguments (all three callers of `a_view_copied_out`), and `let c = self; return (c, false)`.
Fixes: #2738
Tests: new tuple_of_a_copied_receiver (u64 trait method, struct method, i64 3-tuple with a copied local) failed on $NIKAIA_OLD (NK1104 twice) and passes --both-settings; tests/compiler --filter copied_out 4 ok, --filter tuple 75 ok; neighbour probe (a String-holding self in a tuple) still NK1104; lower-std fixpoint stable; clippy, cargo fmt, pre-push green
Gate: green
Deviation: none
Found: none
Needs: none
Changelog: Checker: a tuple literal of copied views is handed back as values - `return (self, false)` from a by-default lent `self` of a number (and any named view of a value that copies) no longer draws a false NK1104 (ADR-387 D1, #2738).
Issue: complete
Owner: none
Comment: none
Friction: none
Disk freed: none (nikaia-project-tests 1.8G, 15G free on /, no new cache entry over 100 MB)
Reviewed: f6bc9bc515e8576be1886b7c831908eba3ed0e46389ad17163d9a0e91b2cbd9a
Pushed: local aa1b5ff9d321a984c725e32fafb4c1bbf4ed5002
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDutPTwP5Xj5HkGuidk
