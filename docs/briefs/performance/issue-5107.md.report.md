Result: done
Files: crates/nikaia-compiler/src/check_core_ops.nika crates/nikaia-compiler/src/lowered.rs crates/nikaia-compiler/src/lowered/check_core_ops.rs tests/compiler/tests/known/a_list_of_maybes_is_asked_for_a_written_number.nika tests/compiler/tests/known/a_list_of_maybes_is_asked_for_a_written_number.stdout tests/compiler/tests/a_list_of_maybes_is_asked_for_a_written_number.nika tests/compiler/tests/a_list_of_maybes_is_asked_for_a_written_number.stdout
Commit: `contains` finds a number written out in a list of `T?`
Body: `[a].contains(1)` with `a: i64?` was NK1343 (mismatched types); expected `true`, as `[a].contains(b)` with `b: i64` gives since the fix for #5105. Traced cause: check_core_ops_contained_parts (check_core_ops.nika) took a number nothing typed yet (`is_open`) for a value of no known type; it now leaves out only `is_unknown`. The issue itself is finished by the commit before, "A list, tuple or type argument of `T?` compared with one of `T` is refused", which refuses `[a] == [1]` with NK1102; the suspected cause held (a_maybe_compared_with_a_value asked only the two whole types).
Part: #5107
Tests: both known defects failed with NK1343 on the before binary and pass now; tests/compiler filters maybe, compared, contains, widen green; clippy, cargo fmt, unproved, pre-push (expectations 1253 tests) green
Gate: green
Deviation: none
Found: a list literal written for an `Array` of `T?` is NK1343: `fn main() throws {` / `	let m: Array[i64?, 1] = [1]` / `	println(m[0] ?? 0)` / `}` with `nikaia run` gives "Rustc output: mismatched types. Expected enum Option<i64>, found type {integer}", expected `1`, as `let m: Vec[i64?] = [1]` takes it (Part I 3.5); the parameter form `fn f(x: ref Array[i64?]) -> i64 { return x.len() }` / `fn main() throws {` / `	println(f([1]))` / `}` fails the same way, expected `1`; suspected: check_overflow_list_into_nullables (check_overflow.nika) wraps elements only where the wanted type is named `Vec`; settle it by a trace of `wants_nullable` there
Found: `contains` on a list whose elements hold a `T?` inside is NK1343 for an argument with a plain part: `fn main() throws {` / `	let a: i64? = 1` / `	println([(a, 1)].contains((1, 1)))` / `}` with `nikaia run` gives "Rustc output: mismatched types. Expected enum Option<i64>, found type {integer}", expected `true`, since a tuple written where `(i64?, i64)` is wanted holds its part as a `T?` (Part I 3.5), as `v.push((1, 1))` on such a list does; `[[a]].contains([1])` fails the same way; a list already made, `let l = [b]` with `b: i64` and `[[a]].contains(l)`, is NK1343 too, expected a refusal with NK1102, as a `Vec[C]` where a `Vec[C?]` is wanted gets (Part I 2.3); suspected: the argument check of `Vec::contains` never reaches check_overflow_list_into_nullables and check_overflow_widened_inside (check_overflow.nika); settle it by a trace of their calls for this program
Found: a list of `null` alone, which nothing gives a type, is NK1343: `fn main() throws {` / `	println([null] == [null])` / `}` with `nikaia run` gives "Rustc output: type annotations needed", expected a refusal by the compiler's own code, as a `let` of `null` that no use gives a type gets NK1342; cause unknown
Needs: none
Changelog: `contains` takes a number written out for a list of `T?` | `[a].contains(1)` with `a: i64?` was an internal error (NK1343) and answers as it does for a number with a type.
Issue: complete
Friction: my own slip, no tool's fault: one command of this run held a needless `cp $NIKAIA_OLD /dev/null`, which the facts forbid; checked at once, `/dev/null` is still the character device, nothing to repair
Disk freed: own scratch only; target/nikaia-project-tests 4.1G, / 9.5G free; one cache entry over 100 MB newer than the brief (rlib/4f5e82b2..., 1.9G)
Reviewed: 646cd1ed937fdd9d5ca3bbf0cf1e504e2b6b2354a1786dd57445c34d02581690
Pushed: local 2eaf5d3e381d0b71f6b5ee7c47fb0b54a6f5a1c5
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDukWgopUzVU2M1TjK7
