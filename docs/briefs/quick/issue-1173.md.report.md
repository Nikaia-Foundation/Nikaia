Result: done
Files: crates/nikaia-compiler/src/check_core_stmt.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_stmt.rs tests/compiler/tests/a_value_with_a_part_taken_is_not_bound_again.nika tests/compiler/tests/a_value_with_a_part_taken_is_not_bound_again.stdout
Commit: A value with a part taken out is not bound again
Body: the second commit of the issue; the first (`x = xs.iter().collect()` builds the set, map or text its place holds) is its To build 1 and 2. Met on the way: after `b.maybe ?? []` a later `let` made the emitter write `let mut b = b;` (`view_list_rebinds`, #490), a move of a value no longer whole, NK1343 from rustc. `check_core_view_list_rebound` now leaves the rebind out where a part was taken before that `let` and not given back; given back, it stays.
Fixes: #1173
Tests: nikaia test --both-settings: `collect` and `_assigned` 54 ok (first commit), the 21 programs naming #490, #4000, #2478 or #1173 ok (second); expectations 994 green; lower-std run after the build; clippy no errors. Fails before, on $NIKAIA_OLD: a_collect_assigned_builds_what_the_place_holds NK1105, a_value_with_a_part_taken_is_not_bound_again NK1343; a_collect_assigned_that_does_not_fit_is_refused is refused on both, by intent.
Gate: green
Deviation: none
Found: a pausing chain collected warns "Unreachable call." on a correct program that runs and prints 3. Probe (whole file, `nikaia run w.nika`, built from HEAD 2026-12-23): `use std::time` / `fn p(x: i64) -> i64 {` / `time::sleep(0.millis())` / `return x / 2` / `}` / `fn main() throws {` / `let xs = [1, 2, 3]` / `let all: Vec[i64] = xs.iter().map(fn(x) { p(x) }).collect()` / `println(f"{all.len()}")` / `}`. Today: `warning: Unreachable call.` at the `let`, then 3; expected: 3 and no warning, since the call is reached. The same with a `HashSet[i64]` target and with an assigned field. Cause unknown.
Found: no decision yet: `collect()` of plain items into a declared `HashSet[i64]?` is refused, where ADR-collections-v4 D35 names a set the items fit, and `C[T]?` only for items of `T?`. Probe (whole file, `nikaia check d.nika`): `use std::collections` / `fn main() throws {` / `let xs = [1, 2, 3]` / `let o: collections::HashSet[i64]? = xs.iter().map(fn(x) { x + 1 }).collect()` / `println(f"{o == null}")` / `}`. Today: NK1103 "This value is `Vec[i64]`, but the `let` declares `collections::HashSet[i64]?`."; expected if decided so: the set is built and wrapped, prints false, as `self.maybe = v.drain().collect()` into a `Vec[i64]?` field already does. Traced: `collect_by_use` (check_numbers2.nika) unwraps the option only where the items are `T?`.
Needs: none
Changelog: A value with a part taken out is not bound again. After `b.maybe ?? []`, a later `let` and a use of another field of `b` could end in NK1343, rustc's "use of partially moved value"; it builds now (#1173).
Issue: wrong I5: the probe of the 2026-12-22 state used a `Vec` field, which works on a local and on `self`; the NK1105 needs a target that is no `Vec` (a set, a map, a `String`, a `C[T]?`)
Friction: none
Disk freed: none (target/nikaia-project-tests 4.3G, 19G free on /; entries over 100 MB written in this run, by any agent: rlib/e0a26771 423 MB, rlib/4f5e82b2 1818 MB, build-time/4f5e82b2 408 MB)
Reviewed: 4200805354bff6d0debf39e8a5ab9f8ef7dd123bbfad7b1dddcabdf62da4adeb
Pushed: local d8b9842f0c6df6203bb0a871d5077d9ffef97365
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDx7GuZeyoBgsidSUJk
