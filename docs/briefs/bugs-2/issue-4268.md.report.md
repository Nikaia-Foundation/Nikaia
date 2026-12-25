Result: done
Files: tests/compiler/tests/a_let_of_a_parameters_field_moves_it_however_it_is_handed_back.nika tests/compiler/tests/a_let_of_a_parameters_field_moves_it_however_it_is_handed_back.stderr
Commit: Test: a let of a parameter's field moves it, through a second let and out in a struct or a tuple
Body: The probe is already refused with NK2105 on develop at bcc80ab4e, by a compiler built with rustc 1.100.1. It was fixed by 0c823dc6f (text_tiers: a let of a parameter's field path stays a move, 2026-12-20 08:52). The cause was f29f47504 (#3718), after which hb_root_within in text_tiers.nika followed every let over a parameter's place, so `let k = p.items; return k` read as a view of p. let_moved_read_again (the probe itself) and a_moving_field_taken_out_of_a_parameter_still_keeps_it pin the fix; the new test adds the ways out they lack and one accepted let over an element.
Fixes: #4268
Tests: new test, let_moved_* (4) and a_moving_field_taken_out_of_a_parameter_still_keeps_it green with --both-settings. The new test was not run on an unfixed compiler: no binary from before 0c823dc6f is left, and a second target/ is not allowed. The two older tests were red on such binaries by the queue reports of 2026-12-20 (e6ce298a5, 78a93bea3). The cause is read from the two commits and those reports, not from a build of 3325d3109.
Gate: green
Deviation: The settling check the Found names (3325d3109 built with rustc 1.100.1) was not run, since it needs a clone or a second target/.
Found: none
Needs: none
Changelog: none
Issue: wrong I7: the toolchain change 4d56137e6 is not the cause: the tests were red at e6ce298a5, which does not contain it, and f29f47504 is the cause by the fix's own message. Not explained: the 3325d3109 binary (rustc 1.97.0) refused the probe although its source contains f29f47504.
Comment: #4867 The same depth limit also refuses a correct program with a let, at bcc80ab4e: `struct Q { items: Vec[i64] }` / `struct P { q: Q }` / `fn back(p: P) -> Vec[i64] { let k = p.q.items; return k }` / `fn main() throws { println(f"{back(P { q: Q { items: [1, 2, 3] } }).len()}") }` gives NK1104 "You're returning a view of a `Vec[i64]`" at `return k`, where 3 is expected, as `let k = p.items` one field deep gives. `return R { got: k }` gives NK1106 and `out.push(k)` gives NK1102 in the same place; `return p.q.items` runs (p is lent, the result is a view). Suspected: the Field arm of reached_of in keeps.nika, which names the parameter only when the base is the parameter itself, so p is not kept; settled by a trace of uses.kept in uses_in on the probe (a refused program writes no ledger to read it from).
Friction: none
Disk freed: none
Reviewed: 23362658ba05c1cbb272e3ce986f26609e96f40865d9ed540d67b3d331ac4b0d
Pushed: local f96fc6610704824ec96f48fcc5a5c80f2ab60fb4
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDu2vdXFhv7n2QcGAcj
Supervisor: 2026-12-24: auto-accepted (Result/Deviation as written)
