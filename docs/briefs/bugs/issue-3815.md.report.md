Result: done
Body: Four local commits: 5741da78 (the known defect), fdabbf5d (Fixes #3815), 9e082249, 0e7f58ae. The lost `&` was `emit_expr_narrowed` (emit_expr.nika) taking back a `&` or `Some(` that belonged to `b.xs`, `b[i]` or `b.m()` as a whole; cuts, map keys, lent arguments, method results and `return b.n` into an `i64?` failed the same way. 9e082249: `h.b.xs[i] += v` through a proved `T?` was NK1343 (the target is checked a second time and lost its written-through bit). 0e7f58ae: a call in a function's tail, or at an end of an `if`, `match`, `??` or `catch`, that makes a struct holding a map took the package's hasher (NK1343; #3750 covered `return` only).
Fixes: #3815
Pushed: local 0e7f58ae
Tests: new a_field_of_a_narrowed_option_is_lent_whole, a_compound_write_through_a_narrowed_option, a_seeded_call_in_a_functions_tail_takes_its_hasher: each fails on $NIKAIA_OLD with NK1343 and passes now. Filters narrow, null, option, lent, maybe, compound, mut, seed, hasher, map, struct green, each run on the commit it touches; pre-push green on the three fix commits (expectations 1032 tests); clippy without errors.
Gate: green
Deviation: none
Found: a list field moved out of a `T?` a test proved not `null` is NK1343 (rustc: cannot move out of a shared reference): `pub struct Box { pub xs: Vec[i64], }` `fn make(n: i64) -> Box? { if n > 0 { Box { xs: [n, 2] } } else { null } }` `fn list(n: i64) -> Vec[i64] { let b = make(n)` newline `if b != null { return b.xs }` newline `[] }` `fn main() throws { println(f"{list(6).len()}") }`, run with `nikaia run` on 0e7f58ae; it lowers to `return b.as_ref().unwrap().xs`. The same program with `make` returning a plain `Box` (and `if n > 0`) prints 2, so it should print 2 or be refused with an NK code. Also fails: `take(b.xs, all)` and, with `pub struct Holder { pub b: Box?, }`, `take(h.b.xs, all)`, where `fn take(xs: Vec[i64], mut all: Vec[Vec[i64]]) { all.push(xs) }`. Cause suspected: `a_narrowed_read_given_up` (check_arm_leaves.nika) marks only a value that is itself the narrowed read, never the narrowed base of a field handed over; settle it by printing `narrowed_reads` of the base `b` at the `return`. Whether the option is given up whole or the move is refused has no decision yet
Needs: none
Changelog: Parts reached through a `T?` proved not `null` are lent, wrapped and written as a whole (`h.b.xs[0]`, `count(h.b.xs)`, `h.b.xs[i] += v`), and a function may end in a call that makes a struct holding a map; both were internal compiler errors.
Issue: wrong I7: the suspected proven read path is not the cause, `emit_expr_narrowed` took back the `&` of the whole form; broke I7: the Found named only the proven index, while a cut, an unproved index, a lent argument, a map key and a method result failed from the same cause
Friction: none
Disk freed: none; target/nikaia-project-tests 6.2G, / 13G free, no new cache entry over 100 MB
Attribution:
Co-Authored-By: Claude Opus 5.6 <noreply@anthropic.com>
Claude-Session: https://claude.ai/code/session_01UVxJDtRknhwqsENZBbw9yX
