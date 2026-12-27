Result: done
Files: tests/compiler/tests/a_tuple_part_viewing_a_temporary_beside_a_real_view_is_refused.nika tests/compiler/tests/a_tuple_part_viewing_a_temporary_beside_a_real_view_is_refused.stderr
Commit: A tuple's part that views a temporary beside a real view stays refused, with a test
Body: No refusal test of #5467 held a tuple or a list, so this one does: a part that is a view of a temporary, itself or through a `??`, is NK1104 and not NK1343. The fix is the commit before, "A tuple of a view and a call's own text is handed back again".
Fixes: #5559
Tests: `nikaia test --both-settings --project tests/compiler` with the filters either_text, a_view_and_text, temporary, a_choice_, tuple: 183 passed, no `.stderr` of #5467 changed; on `$NIKAIA_OLD` `either_text_tuple_return` and `a_view_and_text_of_its_own_leave_in_one_tuple` fail, and the refusal test passes there with the same text; pre-push green (expectations 1256 tests), clippy and lower-std fixpoint clean
Gate: green
Deviation: none
Found: Text or a field read by index out of a call's list, or a field through `.first()?.`, is accepted when returned and stops in rustc. Probe (`nikaia run`): `fn names(n: i64) -> Vec[String] { return [f"a{n}"] }` / `fn one(n: i64) -> String { return names(n)[0] }` / `fn main() throws { println(one(3)) }` gives NK1343 "Rustc output: cannot move out of a shared reference"; the same NK1343 with `struct Made { name: String }`, `fn mades(n: i64) -> Vec[Made] { return [Made { name: f"m{n}" }] }` and `return mades(n)[0].name`, or `return mades(n).first()?.name ?? ""`. Expected: a refusal by the checker, NK1104 as `return names(n).first() ?? ""` draws today. Not new: `$NIKAIA_OLD` (d1b9554313) gives the same. Cause suspected: `views_a_temporary` and `a_dropped_side` in `crates/nikaia-compiler/src/text_tiers.nika` have no arm for `Expr::Index` or a safe field; settled by adding the arms and running the three probes.
Found: A list handed back with a real view beside an element of a call's list is accepted and stops in rustc. Probe (`nikaia run`): `fn names(n: i64) -> Vec[String] { return [f"a{n}"] }` / `fn one(s: String, n: i64) -> Vec[String] { return [s.trim(), names(n).first() ?? ""] }` / `fn main() throws { println(one(" x ", 3).len()) }` gives NK1343 "rustc output: cannot return value referencing temporary value"; the same with `[s.trim(), names(n)[0]]`. Expected: NK1104, as the tuple `(s.trim(), names(n).first() ?? "")` and the list `[names(n).first() ?? ""]` draw today. Not new: `$NIKAIA_OLD` (d1b9554313) gives the same for both forms. Cause unknown.
Needs: none
Changelog: none
Issue: complete
Friction: none
Disk freed: none; `target/nikaia-project-tests` 2.3G, 30G free, no new cache entry over 100 MB
Reviewed: 06609683bb8a1c401463638c523a98de64cac35201e3ad3df6c9209e897c44e2
Pushed: local 2b011f171d0d84c9010d40e612501fa5e10b1fd3
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDw69QkeTyDqdYwvAE5
