Result: done
Files: tests/compiler/tests/a_call_that_fails_with_self_s_rule_broken_stops_at_the_claim_before_it.nika tests/compiler/tests/a_throwing_mut_self_method_claims_its_rule_before_each_call_that_may_fail.nika
Commit: Tests: the rule-before-a-failing-call tests of a throwing `mut self` method name the issue they pin
Body: The issue was already built by the commit "A throwing `mut self` method claims its type's rule before each call that may fail, so the rule is a fact at every entry (ADR-369 D2, D3)" (the fix for #3425, the same work filed twice). Its two tests hold exactly this issue's Done-when: `a_call_that_fails_with_self_s_rule_broken_stops_at_the_claim_before_it` (rule broken before `fail(n)`: under `unproved-claims = "warn"` the run stops with "the rule of `Ring`: four slots" before the call; after `catch`, `last()`'s `self.slots[3]` is proved) and `a_throwing_mut_self_method_claims_its_rule_before_each_call_that_may_fail` (rule intact before the call: every `self.slots[3]` proved, entry fact back). This commit only adds #2518 to their header comments (no line count changed, outputs unchanged) so the closing commit carries this issue's Fixes line.
Fixes: #2518
Pushed: local e39dd2966c65931d21d34f2d61d19e32ed933e0c
Tests: both tests pass with target/fast/nikaia test --both-settings --project tests/compiler --filter (1 passed each); pre-push green; no compiler change, so no fails-before run (the #3425 commit holds it)
Gate: green
Deviation: none
Found: A binding of a type with a rule loses the rule as a fact after a `mut self` method call on it, throwing or not (ADR-369 D2 has the rule hold at the method's end, D3 makes it a fact where the value is read). Probe (`nikaia check --bounds a.nika`, target/fast/nikaia at fab5fbf11): `enum Bad { Big, }` / `impl Error for Bad { fn message(ref self) -> String { return "big" } }` / `fn fail(n: i64) -> i64 throws { if n > 10 { throw Bad::Big } return n }` / `struct Ring { slots: Vec[i64], assert(slots.len() == 4; message: "four slots"), }` / `impl Ring { fn bump(mut self) { self.slots[0] = 1 } fn add_last(mut self, n: i64) throws { let y = fail(n) self.slots[3] = self.slots[3] + y } }` / `fn main() throws { let mut q = Ring { slots: [1, 2, 3, 4] } q.bump() println(q.slots[3]) let mut r = Ring { slots: [1, 2, 3, 4] } r.add_last(50) catch { println("failed") } println(r.slots[3]) }` prints `q.slots[3]  checked: a fixed index into a list no fact gives a length` and the same for `r.slots[3]`; both should be proved (the same index through a `fn show(r: Ring)` parameter is proved). Suspected: type_rules.nika inserts the given-rule assert at entries and after construction but not after a statement calling a `mut self` method on a local binding (check: `nikaia check --asserts` on the probe lists no given rule after `q.bump()`)
Needs: none
Changelog: none
Issue: broke I13: the issue duplicates #3425, built the same day under that number, and nothing links the two
Owner: none
Comment: #3425 The same work was filed as #2518, which the commit "Tests: the rule-before-a-failing-call tests of a throwing `mut self` method name the issue they pin" closes.
Friction: none
Disk freed: none (target/nikaia-project-tests 1.1G, disk 36G free; no new cache entry over 100 MB)
Reviewed: ff28e64d539ec769e4b11d45e410b6f97f8908f55cd45c1232441df68fc96f67
Attribution:
Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDwk9ubq9teP7QCErff
